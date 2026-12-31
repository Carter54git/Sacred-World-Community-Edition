# AI: the creatures while no foe is near

Read from the GOG `Sacred.exe` 2.28.
Distances are in world units, 53.66563 a cell.
Status: **confirmed** on the code unless marked otherwise.
Implemented in `opensacred-game` (`ai`, `ai/behaviours`, `ai/houses`, `ai/partners`, `ai/pursuit`, `ai/struck`, `ai/tests/combat`, `attack`, `backbreaker`, `bolts`, `command`, `creature_arts`, `creature_casts`, `creature_casts/hero_spells`, `creature_casts/pseudo`, `creature_casts/summons`, `crowd`, `debug`, `effects`, `fight`, `flight`, `followers`, `groups`, `hero`, `hero_held`, `knock_down`, `lines`, `making`, `making/flights`, `mercenaries`, `npcs/arms`, `npcs/kept`, `npcs/running`, `npcs/tests/standing`, `npcs/walking`, `pickup`, `riding`, `spells`, `spider_leaps`) and `opensacred-rules` (`arts/wood_elf`, `casts`, `drops`, `equipment`, `fight/rules`, `fight/strikes`, `horses`, `minds`, `minds/casting`, `minds/idle`, `minds/pursue`, `minds/senses`, `minds/tests/behaviour`, `minds/tests/casters`, `minds/tests/combat`, `minds/tests/pursuit`, `quests`, `quests/npcs`, `ways`) (generated from the code's citations of this note).

## Two states

A creature carries two states, each a short with a sub-state after it: its AI's (`+0xFC`, `+0xFE`) and its action's (`+0x150`, `+0x152`), which the creatures' update `0x5375C0` switches on at every world tick (below).
It runs the AI only for a creature whose simulating client (byte `+0x39`) is the local player or none; the creature maker sets it to the local player for every id above 16, so in the single player's game every creature thinks.

- The AI's states: 0 idle (`0x542B20`), 1 the going to a target to act on it, a creature, a door, a container, an item or a horse (`0x53A170`; docs/re/fight.md, "The hero's attack" and "Doors in the way"; docs/re/horses.md, "Mounting"), 2 a behaviour or a walk ordered (`0x4EE030`), 4 a melee fight (`0x4E0300`), 5 (in the update), 6 a spell's cast (`0x51CFD0`, "The creatures' spells" below), 8 a fight at range (`0x4DBFC0`), 9 dead (`0x53E7C0`), 10 a talk (`0x529C60`, docs/re/netscript.md, "The talk's start"), 11 a weapon art ordered (`0x4FD0F0`, "The dispatch and the common ground" below), 12 the picking up of items (`0x4EC560`, docs/re/items.md, "The automatic pick-up (the AI's state 12)"), 13 and 14 (`0x4EA890`, `0x4EAC80`).
- The actions: 0 standing (`0x544890`), 1 moving (`0x4F4770`), 2 (`0x546690`), …, 8 (`0x4FF0B0`), 10 (`0x506770`), 14 (`0x514790`).

## The world's tick

The creatures' update (`0x5375C0`) runs on a tick of the world, not at every frame (**confirmed** by a probe).
The render loop (`cEngine::renderThread::run`, `0x60E350`) adds each frame's time to the float `0xAD6EFC`; once the sum is above 0.1 s, it calls `0x60DF00` and `0x60F130` with it and sets it to 0.
The game stands its time by the timer's pause setter (`0x641720`, thiscall with the timer that `0x6413E0` makes once and returns, and a flag; **confirmed** by code), which the key P, the options, the map and the scripts' `GameActive` call (docs/re/menus.md, docs/re/maps.md, docs/re/netscript.md): it writes the flag into the timer's first byte, which stands the world while it is set; a pause records its start (`+0x50`, the frame's time `0xCD7A58`) and a span of 0 (`+0x54`), and its end the span since the start (`+0x54`, 0 where it would be below 0) and the timer's time of the frame before as the time now (`+0x38`).
The timers' scheduler (`0x640B10`) adds the span to its timers' stamps.
The render loop takes its frame's time and its own time of the frame before (`0xAD6460`, `0x60E43E`–`0x60E450`) at every frame, the pause's too, and adds the frame's time to `0xAD6EFC` whatever the pause (`0x60E697`): the world's ticks go on through a pause (**seen**: `0x60F130`'s ticks of 0.1 to 0.133 s every 6 or 7 frames all through a pause).
Yet a resume hands the world more time than the frames' after it: an art's regeneration ran some 0.2 s more for each resume after a pause of 0.5 s and 0.3 s after one of 6 s, and none after one of a few milliseconds, whether the pause was the key P's or the timer's setter's (**seen**: by the key P some 0.3 s a resume, by the setter some 0.17, docs/re/evidence/ai.md, "A pause's resume: the Mage's spell 26 read paused").
So it is the original's own pause that hands the world that time, as much as the pause lasted up to some 0.3 s.
Where it comes from (**confirmed** by code and **seen**, below): the creatures' update is not called while the world stands, though the ticks go on, and its first call after the resume takes the time of every tick since its last call, the pause's ticks among them; it holds that time to at most 0.3 s (`0x537DB1` to `0x537DC5`, the float at `0x8907E4`, written over its own argument) before the regeneration's call (`0x562730` from `0x5395D2`) and everything after it, so that the resume's tick hands the regeneration 0.3 s where a tick hands 0.1 to 0.117 s, some 0.18 to 0.2 s more, and a pause shorter than about 0.3 s less a tick hands its whole length; what the update does with the time before that hold is not read.
**Seen**: through a pause the ticks went on every 6 or 7 frames and no update or regeneration of the Dwarf's was called; at the first tick after each resume his update took the sum of the ticks since his last, and his regeneration 0.300 s (docs/re/evidence/ai.md, "A pause's resume: the Dwarf's update and regeneration traced").
**Seen**: the hero's update came every 100 or 117 ms, its argument 0.1 or 0.117, every 6 or 7 frames at 60 a second, and the creatures' regeneration's accumulators changed at each reset of `0xAD6EFC` alone (docs/re/evidence/ai.md, "The hero's update and the regeneration's accumulators against the ticks").
`0x60F130` reaches `cCreature::update` (`0x5375C0`) through its world-tick timer pass `0x640B10(0)` at `0x60F173`, which dispatches each active creature's timer virtual `+0x04` (`0x891184`), not through `0x809170` (docs/re/movement.md, "The active sectors"; docs/re/effects.md, "Each frame"; docs/re/objects.md, "The render thread's frame").
**Seen**: every change of a goblin's action `+0x150` and of its AI's state `+0xFC` fell on a tick, its strikes' starts and ends among them, while its position changed at every frame as it walked (docs/re/evidence/ai.md, "A goblin's states and place against the ticks").
So the creatures decide, and take their chances, on the tick; they move and their clips play at every frame.
**Seen**: each of 29 changes of the hero's AI's and action's states in her attacks fell on a tick, the hit 4 ticks into the strike (docs/re/evidence/ai.md, "The hero's attack's states against the ticks").
So the actions' switches, a strike's hit and its end among them, wait for the tick as the decisions do.
**Seen**: the hero's look (`0x547070`) ran at ticks alone, 220 to 350 ms apart (docs/re/evidence/ai.md, "The hero's look against the ticks").
The hero's update, and the look within it before its AI's switch (`0x53918C`), runs before every creature's in a tick (**seen**: the hero's first in each of 2,649 ticks of `0x5375C0`, six ice druids in the hero's sector and in the next); so a look reads the creatures as their updates of the tick before left them, and what a creature does in its own update reaches the hero's look a tick later at the soonest (**hypothesis** for the creatures of the fills and the scripts, whose order was not traced).
Its timer, as every creature's, is an accumulator (`+0x208`) of the ticks' time against the period (`+0x204`) in `0x5375C0`: once the sum is above the period (not equal to it), the period is taken off it while it stays above, so that it fires once and keeps what is above, which a sum above eleven periods does not keep.
Once a period is taken off, a count still above ten periods is put to 0 (`0x537FCC`); at 7 frames a tick the looks come 3, 3 and then 2 ticks apart.
A dormant creature's own timer that wakes it then takes the jitter off what it kept (`rand() % 31 · 0.1 − 1.5`, "Dormant and awake" below).

## Dormant and awake

An idle creature (AI 0) is dormant in its sub-state 0 and looks about in 1; there is no other sleep.
Four things wake it:

- its own timer: an accumulator (`+0x208`) against its period (`+0x204`), for a creature whose flags word (`+0x1F4`) has the bits `0x3` or `0x408` (`0x53949A`, `0x5394EE`);
  the period is 5 s as a creature is made (`0x52E0A8`), 0.3 s for a player's hero (`0x52E049`), and 2.5 s for a creature of `CreateNPC` whose word has bit 0 (`0x483A28`), so not for one of its mode 2 alone, nor for a fill's creature;
  the timer tests only `+0xFC` 0 and `+0xFE` 0 (`0x53947B`–`0x53948F`, `0x5394D0`–`0x5394E0`), not `+0x150`, so it wakes a fighter whose melee strike or shot plays (the action 3 or 5) too ("The guards' mode on a hostile creature" below);
  a firing that finds the creature dormant wakes it and adds `1.5 − 0.1·(rand() % 31)` to the count, so that the next firing comes 1 to 4 s later for the period 2.5 s and 3.5 to 6.5 s later for 5 s;
  a firing that finds it awake wakes nothing and adds no jitter, the next coming a period later;
  **seen** for a thief of the period 2.5 s, the next firing 0.97 to 4.05 s after a wake and 2.38 to 2.50 s after a firing that woke nothing (docs/re/evidence/fight.md, "An archer's wakes between its shots: the hero standing, walking and far");
- `sdk_WAKE` (`0x59F580`), which `CreateNPC` calls for its creatures of the flags' bit 0, so that they look once as they are made (it skips a creature of `+0x200` bit `0x40000`), and which runs a creature's sight function (`+0x1F4` bit `0x400000`, `CreateNPC`'s, `SetNPCState`'s and `SetGroupState`'s tag `0x60`) when the local hero stands within 600 along x and 400 along y, within 1 rad of the creature's heading on the screen's plane (`0x59F810`, about ±57°) and by a straight way (`0x4FCC80`, asked as a line of sight, its flag 1: docs/re/movement.md, "The straight way"): its first `See:` entry runs with the creature as the walker's object, which no `See:` function of the class trees takes (none acts on its own creature unnamed), and the bit clears (`0x59F78F`), the entry staying (**confirmed** by code; **seen** for quest 43's orc champion);
  it wakes only a creature in the AI's state 0 and its sub-state 0, reading no `+0x150`, and sets its timer's count to the period (`0x59F5AC`–`0x59F5CF`), so that the timer fires at the creature's next update, wakes nothing, and starts its period again from there;
  a group's wake-only alarm (`0x46B336`) and the hero's look's peaceful branch (`0x547944`, `0x547B3F`) therefore wake a creature in mid-strike or mid-shot too;
  **seen**: a thief that the standing hero's looks woke after each shot had its timer fire in the tick of each of 112 such wakes, and was never woken by it (docs/re/evidence/fight.md, "An archer's wakes between its shots: the hero standing, walking and far");
  its 16 callers are the hero's look (`0x547070`: a hostile creature of the bit 0 nearer than 800, no farther than 400 while the hero walks, not fighting, at `0x547839`, its fight being the AI's state 4 or 8 with a target or the action 3 or 5 or the AI's state 6 or 11 with the action's target, `0x5477EF`–`0x547831`; one not hostile while the hero's AI state is 0, at `0x547B3F`), `CreateNPC` and `SetNPCState` for the bit 0, the group alarm, the hiring and a few others, never the creature's own timer; the sixteen are (**confirmed** by code, the references of `0x59F580`; not seen):
  - the look's two (`0x547839`, `0x547B3F`, above);
  - `CreateNPC` (`0x483A03`), for a creature whose word has bit 0, as it is made;
  - `SetNPCState` (`sdk_DIALOG_APPLY`, `0x461DE6`), where the word it writes has bit 0;
  - the group's alarm (`0x46B336` in `0x46AE70`), at each idle member that takes no target ("Foes among the creatures" below);
  - the hiring (`sdk_HIRE`): a creature's (`0x54CFD6`, a hirer of an id above 16) and a hero's (`0x54D0BB`), at the creature hired;
  - the creatures' events' handler (`0x52E590`), three: the event `0x10B` of the kind 4 with a master, `CreateNPC`'s companions of the tags `0x37` and `0x71` ("Followers" below), in its three branches (`0x52E7F8`, `0x52EB64`, `0x53043B`), the creature taking its master and the flag 4 first;
    and one in the block of a player's hero struck by a foe (`0x535FAD`): each follower of that hero's list of the flags' bit 4 with a scripts' spell (`+0x2B6`, "The creatures' spells") of 1 to 72 within 350 of the hero is stopped (`0x54E6D0(1, 0)`) and woken, the tail of the strike at the master ("Followers", "Its foes");
  - the death's action (`0x53ECA0`), four: the undead's rising in its lying sub-mode (`0x541A8F`, `0x541F0F`, `0x5423C1`, `0x542543`), each after the risen one's health, its stance and its states 0 (docs/re/fight.md, "The undead that rise again");
  - the attack action (`0x4E4CF0` at `0x4E58E4`), at the young that a creature spawns as it attacks: a type 75 at the attacker's half level plus 1, of the side of `0x52E420(1, 2)` (the giant spider's, by its type: **hypothesis**).
  So the sight runs, the hero in view, at each of those moments: a woken boss's announcement as `CreateNPC` or `SetNPCState` makes it, a group's members as the alarm wakes them, a follower as it is hired, an undead as it rises.
  A creature that fights is not woken, so that one that fights before it sees the hero keeps its sight pending; a pending sight also keeps an idle creature from going dormant as too weak (`0x543DEC`).
- the hero's look about (`0x547070`, every 0.3 s over the 3 × 3 sectors about it, within `(S + 45)·25` world units, `S` the rate of the drawn frames, at most about 2,625, docs/re/motions.md, "The fight stance"; the distance `0x4B2710`'s root rounded to the nearest), which takes each creature in range by one of two branches (`0x5472C9`–`0x54732A`).
  The peaceful branch (`0x54786D`) takes a creature dead (its AI's state 9, its action 6 or its health 0) or not hostile to the hero (`0x548F30`), unless its flags word has the bit `0x40000` of the effect 14 ("A creature turned over by the effect 14" below); the hostile branch takes every other.
  The peaceful branch takes too any creature with a script's order queued (`+0x588`), hostile or not, and does nothing to it (`0x5478E0`–`0x5478FF`).
  For a creature of the peaceful branch it asks, in this order: the hero's AI's state (`+0xFC`) 0 (`0x547905`); the creature simulated by the hero's client (its byte `+0x39` the hero's id, `0x547912`–`0x54791C`; every creature in the single player's game); the creature's slot 18 (`+0x1EC`) not the hero, so not the hero's mount (`0x547922`; docs/re/horses.md, "The types and the links").
  Where they pass, a creature within 90 of the hero (`0x54792E`) that moves under an order of its own (its action and its AI's state both other than 0) is stopped, and does not step aside (below); any other nearer than 4,000 (`0x547B31`), so any in range, is woken (`0x547B3F`).
  The stop asks nothing of the crowd about the creature: the cell's test (`0x54FCB0`, "The peaceful creatures' behaviours") is none of the look's calls.
  Where one fails, the creature gets nothing in the single player's game, neither the wake nor the idle action; on a network the branch at `0x547B49` runs (not read).
  So the look wakes no peaceful creature, and stops none, while the hero's AI's state is other than 0, whatever the creature does ("The hero's AI's state at the looks" below).
  The hostile branch wakes those of an id above 16 with bit 0 of their flags nearer than 800, and no farther than 400 while the hero walks, while the hero is not held (its `+0x200` bit `0x40000`, `0x5474AB`; the gate `0x54749D`–`0x5474E4`).
  To every other hostile one in range it gives the idle action (below), at every look in the single player's game (`0x547863`), and in one case of three on a network (`0x547843`–`0x54785B`).
  **Seen** at each of 3,593 looks at a thief 308 (docs/re/evidence/fight.md, "An archer's wakes between its shots: the hero standing, walking and far"): a look that passed the gate woke it or found it fighting, and one that failed gave it the idle action; the gate passed at 796 and 798 and failed at 801 and 804 with the hero standing, and passed at 400 and failed at 404 with her walking.
  So a hostile creature 400 to 800 off while the hero walks steps and fidgets as one beyond 800 does ("The idle action" below), and only its own timer, a call of its group or a blow wakes it.
  The hero walks for the gate while its action is 1, whatever its sub-state (`0x5474D4`), the sub-state 2 among them, in which it stands at its point after it arrives.
  So the looks of the two ticks after an arrival find the hero walking: its action turns 2 at the second, after that tick's look, which comes before the action's switch in the hero's update (the arrival's ticks **seen**, docs/re/movement.md, "The hero's orders and its stop").
  **Seen**: ten looks that found the hero at its point, unmoving, in the action 1's sub-state 2, two of them 233 ms apart (docs/re/evidence/ai.md, "The hero's AI's state at its looks through the play").
  A hero held by a hold that sets its timer makes no look while the hold lasts, the look running only at its timer's firing, which the hold puts at its end ("A held creature" below).
  The look of that firing (`0x53918C`) comes before the bit's clearing in the same update (`0x539538`), finds the hero held, and gives the idle action.
  **Seen** under a hold set from outside: no look in 10 s of the hero's hold, and the first at its end gave a thief the idle action (docs/re/evidence/fight.md, "The hero's looks through a hold: a thief beside the held Seraphim").
  **Seen** so under the knock-down's 5 s and the knock-back's 3 s (docs/re/evidence/fight.md, "The hero's looks through a knock-down and a knock-back"): no look from the blow to the hold's end, the first then giving a thief the idle action, the bit cleared in that update, and the next, 0.32 s on, waking it to its take-up.
  Meanwhile an archer's own timer wakes it, and its take-up's held-target test (`0x543E93`) refuses the held hero, so that it shoots no arrow at her until the second look after the hold's end; the knock-down's stop of the hero's near hostiles also cuts a shot that plays (docs/re/fight.md, "A knock-down").
  A creature woken while its action's sub-state is 100 or more, a fidget's among them, is left dormant again by its idle handler (`0x542CAE`, `0x5445DF`), so that the wake is lost; **seen** for 4 of 41 wakes of a thief's timer (docs/re/evidence/fight.md, "An archer's wakes between its shots: the hero standing, walking and far").
  So the idle action of the first look after a hold's end delays the take-up where it makes the archer fidget, one case in ten ("The idle action" below).
  **Seen** once in 19 holds: the thief's sub-state 102 at the next three looks, each leaving it dormant, and its take-up at the fourth, 1.2 s after the end; in the other 18 the second look took it up, 0.22 to 0.35 s after the end (docs/re/evidence/fight.md, "The looks after a hold's end: a thief's fidget").
  The look (`0x5478E0`–`0x547B13`, `0x52F019`–`0x52F035`; **confirmed** by code) tries up to 10 points at random within 200 of the creature along each axis (`rand() % 401 − 200`) for a cell that the hero, not the creature, may step on (`0x4F7CE0`) and reach by the search (`0x4F8AF0`), and sends the creature the event 4 with the first such cell's centre and the mode (`+0x14`) 0; the event 4's handler, given a point whose two coordinates are not 0 and the mode 0, stops the creature (`0x54E6D0(1, 0)`) and reads nothing more of the point; where none of the 10 cells passes, nothing is sent and the creature walks on.
  Stopped so, the creature stands in the AI's state 0, dormant, and the next look that finds the hero's AI's state 0 wakes it (`0x547B3F`), its action now 0, so that its own decisions take it up again: a townsperson's behaviour, a guard's fight.
  **Seen**: docs/re/evidence/ai.md, "The look's stop of an owned horse and of guards beside the Seraphim".
  That a step aside was meant is a **hypothesis**: the search for a reachable point, which the handler reads only as not 0, suggests it, and so do three other senders of the event 4 of the mode 0 that compute a point too, the standing action's two (`0x545750`, which sets the gait 2 first, and `0x545C19`, an owned horse's, at the first of 24 points 15° apart that the way-maker `0x4F7710` reaches) and the quests' goal check (`0x4723C7` in `0x471790`, which takes a follower out of its master's party and sends it so to an object's place).
  The walks ordered by the event 4 elsewhere carry the mode 1 or 2, which the handler copies into the order (`+0x100`, the moving action's `+0x154` after it, "The guards' mode on a hostile creature" below), and one of the point 0 leaves the AI's state 2 for 0 and puts a moving creature's action in its sub-state 100 (`0x52F19F`–`0x52F1C1`; the event's vtable `0x89095C`, the kind 4; the whole case: "An order to walk: the event 4" below).
  **Seen**: docs/re/evidence/ai.md, "Quest 1's novice and the townsfolk walking into the standing hero".
- its standing action (`0x544890`) where it shares its cell with another: its parting and the crowded wake, which write the sub-state 1 and keep its timer's count ("The peaceful creatures' behaviours" below).

Awake (`0x542B20`), a creature farther from the hero than 1,500 along the grid's x or 1,000 along its y goes dormant again.
Its count (`+0x208`) is put to −3 s (`0x544426`) and its AI's sub-state to 0 (`0x544430`), so that its timer next fires 3 s and a period later, 8 s for the period 5 s and 5.5 s for 2.5 s.
The test is strict, beyond 1,500 or 1,000 (`0x542FC6`–`0x542FEE`), and comes before every other of the awake handler's, the bit 0's of a guard among them ("The guards' mode on a hostile creature").

**The awake part's gate** (**confirmed** by code and **seen** where marked).

- The idle handler runs its awake part only for a creature in its sub-state 1 whose action's sub-state is below 100 and whose flags word holds a bit of `0x1006DCFB`: the behaviours' bits `0x1006DCF8` with the bits `0x1` and `0x2` (`0x542CAE`–`0x542CD4`).
- Every other update, a dormant creature's included, goes to the handler's end (`0x54443E`): the black horse's block, the rule of the word 0 ("The peaceful creatures' behaviours" below, its flags) and the sub-state 0 (`0x5445DF`).
- So a creature woken with none of those bits goes dormant again at its next update, having done nothing.
- In the awake part, a creature without bit 0, or one in the action 3 or 5 (a fighter in mid-strike or mid-shot, whatever its bit 0; jumped before the bit-0 clear at `0x543091`–`0x54310E`), goes to `0x544303` (`0x543069`–`0x54308B`).
  With bit `0x2` it asks for a fellow's fight where it has a group (`0x46B370`) and takes the fellow's target, or the local hero in one case of three (`0x544338`–`0x54434A`), in the AI's state 4 or 8 (`0x5443E0`–`0x5443F5`), else stays awake (docs/re/fight.md, "At range: the AI's state 8").
  Without bit `0x2` it takes its behaviour where its word has a behaviour's bit and its action's sub-state is below 100 (the AI's state 2, `0x544401`–`0x54440F`), and goes dormant either way (`0x544418`).
- So a hostile creature whose word holds neither bit 0, bit `0x2` nor a behaviour's bit never takes a target of its own, the hero or another.
- Its own timer never fires for it (its word lacks `0x3` and `0x408`), and the hero's look gives it the idle action alone (below): it stands, steps and fidgets, and raises its group's alarm while a fellow fights ("The idle action").
- **Seen**: goblins hostile with the flags 0 stood and stepped one to ten cells from the hero through the 27 to 57 s polled, in the AI's state 0 and never taking her (docs/re/evidence/ai.md, "Hostile goblins of the flags 0 after the effect 14, and a fill's soldier").
- Such a creature comes at a foe only where something sends it or gives it bit 0:
  - a blow that the strike's tail reaches, which gives it bit 0 and, hostile to its attacker, takes the attacker for its target, whoever struck ("Foes among the creatures" below; **seen** for the hero's click-strike, its flags 1 and its fight within 1.7 s, docs/re/evidence/ai.md, "Hostile goblins of the flags 0 after the effect 14, and a fill's soldier");
  - its group's alarm, which sends it the raiser's target where the raiser fights, or the local hero where the raiser is dead, by the event `0x100` ("Groups" below); the alarm's wake alone does nothing to it;
  - a script's `Attack`, which sends it the event `0x100` with its target (docs/re/netscript.md, "The other kinds, the waits and the cinema");
  - a word of `SetNPCState` or `SetGroupState` that holds bit 0, their tag `0x12`, or a behaviour's bit (docs/re/netscript.md, "`SetNPCState`"; docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`");
  - the rule of the word 0, for a creature that an `Enter` function made and whose word is 0 ("The peaceful creatures' behaviours" below).

**The trees' hostile creatures of no bit 0** (**confirmed** on the scripts' data; the hostility of a record of neither `0x08` nor `0x0E` taken from its type's default side, a **hypothesis**).
A fill's hostile creature has bit 0 (below), and so the scripts' alone are such: of the Seraphim's tree's 6,412 `CreateNPC`s, 210 make a hostile creature whose word holds neither bit 0, bit `0x2` nor a behaviour's bit, and of the add-on's 3,576, 24.

| Of them | Base tree | Add-on | What sends them at a foe |
|---|---|---|---|
| a sector's `Enter`, the word 0 (the 239s of the tag `0x24`) | 5 | 5 | the rule of the word 0, at their first update |
| a later `SetGroupState` or `SetNPCState` of their group or name gives a mode | 26 | 0 | that record (whether it comes after was not checked) |
| an `Attack` of their own function at the hero | 20 | 0 | that `Attack` |
| another `Attack` of their own function that names them or their group | 104 | 1 | that `Attack`, against another; the hero only as below |
| none | 55 | 18 | a blow, their group's alarm or a script alone |

- The other `Attack`s are the staged battles of the orcs 37, 38 and 67 against the undead 32 to 34, 44, 48 and 66 (`OMO-1rg24g1_start` and their like), quest 55's groups (`OMO55KhoradNurTor`, `OMO55WP_KhoradNur`) and quest 52's zombies 33.
  Among them is quest 10252's boss (`0x2000000`), whose `Attack` never acts (docs/re/netscript.md, "The other kinds, the waits and the cinema").
- Those of none are the start's 24 rabbits 516 of one group (the tags `0x08` and `0x14`) and one 50 (`StartCode`), 6 of quest 56's 12 gate soldiers 296, 5 of `OMO-1rg25g1_start`, `rede222`'s 132 (`0x8002000`) and `HornLiegt74`'s 6114.
  With them stand the sectors' `Init` functions' 17: the hornets 335 and 336 of `Sector73098Init`, the 125s and 126s of five others, a 597 and a 348; in the add-on, the same 17 and quest 7616's 48 (`0x2000000`).

The creatures of the last two rows come at the hero only once a blow gives them bit 0, hers, her follower's or another creature's, or by their group's alarm once a fellow fights her or dies, or by another script.

**The writers of bit 0** (**confirmed**: every store at `+0x1F4` in `Sacred.exe` that can set it).

| Writer | Addresses | Whose word |
|---|---|---|
| the creature maker of the fills | `0x480FAC`, `0x480FBE`, `0x4810A7` | a hostile fill's creature, the word 1 ("The peaceful creatures' behaviours" below) |
| the fill's black rider | `0x47EA26`–`0x47EA4C` | the rider, `0x80001`; its horse 0 (docs/re/horses.md, "The pair's making") |
| `CreateNPC` | `0x4839F6` | its tags' word, bit 0 by the tag `0x12` (docs/02 §7.3) |
| `SetNPCState`, `SetGroupState` | `0x4616B2`, `0x4620EF`, `0x462114`, `0x462121`, `0x462264`, `0x462AA4`, `0x462AAC`; `0x49F0F1` | the word of the record's tags, bit 0 by `0x12` |
| `RegionChange` | `0x4AC2BD` in `0x4ABFE0` | the record's word, `0x2000` kept (docs/re/netscript.md, "`ReplaceSpawn` and `RegionChange`: the world's changes") |
| the hire by a creature | `0x54CFBA` | the hired, the whole word 1 ("Followers") |
| `FillChest`'s ghost | `0x4A0876` | the ghost of a grave or a shrine (docs/re/containers.md) |
| the attack's young | `0x4E58DE` | the type 75 that a creature spawns as it attacks |
| the strike's tail | `0x535AC0`, `0x535DA0` | a struck creature hostile to the local hero, or that hero's follower |
| the rising undead | `0x54041F` | the risen one (docs/re/fight.md, "The undead that rise again") |
| the rule of the word 0 | `0x5445D9` | an `Enter` function's creature of the word 0, hostile to the hero |
| the type 53 | `0x544EEA`, `0x54605A` | a creature of the type 53 (not read further) |
| the summoning | `0x5B46BF` in `0x5B4680` | the summoned, before the hire's mask `0xEFF62000` clears it ("Followers") |
| the event 7 | `0x52FCB8` | a player's hero, at its own left click's order |
| the event `0x214` | `0x531D88` in `0x531D23` | sent by a melee disarm (`0x4E9900` at `0x4EA7D0`, slot 12 or 13) from the disarmed target to itself 2,000 ms later via the kernel (`0x4EA7DD`–`0x4EA855`, **confirmed**): moves slot 13 to empty slot 12 (AI state 13 sub-state 4), or sets `+0x1F4` bit 0 and enters AI state 13 sub-state 0 with thrown item `+0x18` as target `+0x104` |
| the AI's states 12 and 13 | `0x4EAB3A`, `0x4EAC32` | the whole word 1, after `0x200` at `0x4EAAB3` (not read further; docs/re/items.md, "The automatic pick-up (the AI's state 12)") |

`0x56F25E` gives a creature the bits `0x201` and the side of the stats' owner (not read further).
A save's stream (`0x54B713`), a sector's kept creatures (`0x493C7C`, `0x493EF2`), the straight way's test (`0x4FCED4`, `0x4FD09C`, `0x4FD0C8`) and an effect's end that gives a creature its type back (`0x5880AE`) write back a word kept before; every other store ANDs bits away or ORs others in, the constructor's `0x1000000` and `0x200000` among them (`0x52E1EB`, `0x52E21B`, `0x52E246`, `0x52E2DC`).
The timer, the hero's look, `sdk_WAKE`, a hero's hire (`0x54D094`–`0x54D0A7`, its mask `0xEFF62000` and `0x100`) and the end of the effect 14 (`0x58765E`, which clears its bit `0x40000` alone) give no bit 0.

A peaceful one whose flags match `0x1006DCF8` takes its behaviour (AI 2, below).
A hostile one first weighs a walk home (`0x543125`–`0x543272`), asked in this order:

- the creature and its target (the hero, or on a network the nearest player) both stand in a settlement, by `0x4D4DA0` on each: a cell of the settlement's flag (`+0x1E` bit 1), and for a creature not a player's hero (an id above 16) a side (`+0x1F0`) of 2, 5, 6, 8 to 11, 14 or 15 whose home's cell (`+0x2B9`) is no settlement's;
- the creature is alive (its AI's state not 9, its action not 6, its health `+0x4D8` not 0) and its target hostile to it (`0x423580`);
- its home's cell is no settlement's (`0x5431B3`, the same test again);
- it stands or walks (its action 0 or 1, `0x5431BD`–`0x5431CD`);
- and `rand() % 6` is 1 (`0x5431D3`–`0x5431E3`).

Then, within 200 of its home along both axes, it stops (`0x54E6D0(1, 0)`, `0x543217`) and returns.
Else it walks home at once, ordering the moving action itself (the action 1 in its sub-state 0, the point `+0x2BD`, `+0x2C1` and the floor `+0x2C5` into `+0x158` to `+0x160`, the stop `+0x174` 1, `+0x176` 100, the walk's mode `+0x164` 0, the AI's sub-state 0), and returns.
Either way it takes no target in that wake, and a walking creature takes the branch too, the walk home overwriting its walk.
So a hostile creature leaves a settlement that it and the hero stand in, about one wake in six; outside settlements it never walks home by this branch.
Otherwise it weighs its level against the hero's (by the balance's `BaseOffLevel`, `OffLevelProz` and `UnterExpAnteil`, 0.85; a monster far below the hero's level fights only when the hero comes within its reach, docs/re/fight.md): when that test fails and the hero is out of its reach (the mean of two sizes of the types, 70 to 480, 130 by default, `0x4DBC60`), it goes dormant again and in one case of three takes the idle action; otherwise it attacks, the hero its target (`+0x104`), from up to 800.

**Seen**: docs/re/evidence/ai.md, "A shot's end and the hero's next look".
Tick by tick (**seen** on three ice druids through 356 shots, docs/re/fight.md, "The archers"): the look of the end's own tick, the hero's update coming first, finds the shot still playing, and the first look of a later tick wakes the creature, one to three ticks after the end; its idle handler takes its target up in that same tick, and the shot starts at the second tick after it for the druid, at the first by code for one with a ranged weapon in a hand.
The chain of a soldier and of three ice druids within 6 cells of the hero never rose through some 440 shots (docs/re/fight.md, "At range: the AI's state 8"), so that no look sent them to their fight while a shot played; a call of a creature's group does (docs/re/fight.md, "The shots' chain").
One of those druids, its blades of light cast and its run about the hero over, stood 5 cells from the standing hero for some 150 s, awake and dormant by turns, and took its fight up as the hero walked two cells nearer.
**Confirmed** by code: after its target is taken, the idle handler attacks only where the creature is in none of the AI's states 4, 6, 8 and 11, nor in the action 4 or the action of its weapon arts (`0x955C74` by the type, the switch at `0x54402F`: the action 9 for the ice druid), and has no script's order queued (`+0x588`); it leaves an awake hostile creature of the flags' bit 0 in the AI's state 0, its sub-state 0, by three ends: the test of the levels failing where nothing spares it (`0x543E16`, the idle action in one case of three; docs/re/fight.md, "Who fights: the test of the levels"); no straight line to the target (`0x4FCC80`, then the search for a door `0x4D4800` at `0x5442E6`, idle where it finds none); and, with no ranged weapon in a hand, no way at all, the way-maker `0x4F7710` answering 0 while the bit `0x40000` of `0x182EE3C` is clear, unless the type is 203, 351 or 352 (`0x4FCC50`; the idle action at `0x544270`).
Its attack sets the AI's state, its sub-state 0 and the target alone (`0x54427A`–`0x5442A3`) and orders no action, so that the melee decides at the creature's next tick and walks or strikes at the one after: two ticks after every take-up before the fight's first walk or strike, a creature in an idle step walking on through the take-up's tick and standing at the decision's (**confirmed** by code and **seen** after a hold's end, "A held creature", "The two steps after its end"; the walk's stop **seen**, "The ticks before a fight acts").
**Seen**: in two runs of some five minutes beside the Vampiress, every end of three ice druids' looks, 328 of them, was the attack (docs/re/evidence/ai.md, "Three ice druids' looks ending in the attack").
**Seen**: three ice druids outside the chapel's wall, the hero inside, ended every look for 40 s at the second end, no straight line, their door search answering 0, and stood or stepped about, none attacking (docs/re/evidence/ai.md, "Three ice druids beyond the chapel's wall").
So a wall, or anything else that breaks the straight line with no door in it, holds a druid idle as long as it stands between them; which thing stood between the hero and the druid that stood 5 cells off for some 150 s was not seen (**hypothesis**: a static of the place, its line restored as the hero walked two cells nearer).

### The hero's AI's state at the looks

The look reads the hero's AI's state as the hero's last update and the orders since left it: it runs in the hero's update before the AI's switch (`0x53918C`, "The world's tick").
A click's order reaches the hero's handler as the engine receives the mouse's event (docs/re/movement.md, "The hero's orders and its stop"; docs/re/arts.md, "The right button"), so that the state it writes stands until the hero's next update.
The held left button's order to walk is posted at the end of every tick while the hero walks (`0x60F130`; docs/re/movement.md, "The hero's orders and its stop"), so that its AI's state 2 stands at every look of the hold (**confirmed** by code).
A shot plays in the AI's state 0, as the hero's strike hand to hand does: the state 8 orders the action 5 and sets the AI's state 0 (`0x4DC9B6`–`0x4DC9CD`; **confirmed** by code).
**Seen** at 1,792 looks: each that found the hero's AI's state 0 woke every peaceful creature that the branch tested, 12 to 25 a look, and none that found another state woke any (docs/re/evidence/ai.md, "The hero's AI's state at its looks through the play").

A row's status is seen for the run of docs/re/evidence/ai.md, "The hero's AI's state at its looks through the play", and code for a reading of the code alone.

| What the hero does | Its AI's state at the looks | Status |
|---|---|---|
| stands | 0 | seen |
| walks by a click on the ground | 2 from the click to its next update, whose look may find it so; 0 from that update to the walk's end | seen |
| walks by the left button held | as by a click for the 0.4 s after the press; then 2 at every look until the release | seen, 12 looks in a row |
| clicks a foe hand to hand | 1 from the click to its next update; 4 while it decides and comes on (docs/re/fight.md, "Melee: the AI's state 4"); 0 while its strike plays (the action 3), the button held too | seen, the come-on code |
| clicks a foe with a ranged weapon in a hand | 1, then 8 while it decides; 0 while its shot plays (the action 5; docs/re/fight.md, "The hero's attack") | code |
| casts a spell | 6 from the order through the cast (the action 4) to the tick after its end | seen |
| makes a weapon art | 11 from the order through its walk and its action; one that is a shot, with a bow or a crossbow (the action 5), to the order's run at the tick after the shot starts, then 0 (`0x4FDAD2`), and under a combo to the shot's end (`0x4FDAC8`; docs/re/arts.md, "The arts' clips") | seen; the shot code |
| talks to a creature | 1 from the click to its next update (docs/re/netscript.md, "The talk's start"); then 10 through its walk to the creature, its action 7 and the whole dialogue, the state waiting while that action stands in its sub-state 0 or 1 (`0x529C60`), until the window closes | seen, a window of some 28 s; the state 1 code |
| drinks a potion | as it was: the drink writes no AI's state (`0x54AA80`) | seen, 0 before and after |
| clicks an item on the ground | 1 through its walk and its pick-up's clip, then 0 (docs/re/items.md, "The walk") | seen |
| clicks a container, a door or a horse | 1 through its walk (docs/re/containers.md, "The walk"; docs/re/horses.md, "Mounting") | code |
| presses the Collect button | 12 (docs/re/items.md, "The automatic pick-up (the AI's state 12)") | code |
| is held by a knock-down, a knock-back or a stun | no look while the hold lasts ("Dormant and awake" above) | seen there |

So the look wakes and stops the peaceful creatures while the hero stands, walks by clicks, strikes or shoots, or drinks; it passes over them while the hero walks by the held button, goes to a foe or decides its fight, casts, makes an art, talks, or goes to an item, a container, a door or a horse.

## An order to walk: the event 4

The event's case is `0x52EE60`–`0x52F201` in the creatures' handler `0x52E590` (**confirmed** by code, and **seen** where marked).
The event carries its sender (`+8`), a mode (`+0x14`), a point (`+0x18`, `+0x1C`), the walk's mode (`+0x20`) and a floor (`+0x24`), as the builder `0x4EB670` fills them; the handler takes it at once, in its sender's own call (docs/re/objects.md, "How the strike's event is made and kept").
Its senders: the hero's click on the ground (the sender 0, the mode 2 and the walk's mode 0, **seen**; docs/re/movement.md, "The hero's orders and its stop"), the idle action's steps ("The idle action"), the look's stop (the mode 0, "Dormant and awake"), the scripts' and the quests' walks, and the push of the heroes' class (the mode 1 and the walk's mode `0x11`, docs/re/fight.md, "Stepping off its target").
The case takes it in this order:

1. A creature of `+0x200` bit `0x10`, whatever set it, drops it (`0x52EE6B`; "The bit `0x10` of `+0x200`"; docs/re/arts.md, "A walk while an art plays"); so does a player's hero (an id up to 16) in the AI's state 10, a talk, or in the action 7 (`0x52EE73`–`0x52EE8A`).
2. With Ctrl held (the key's state read at `0x52EE92`, whoever sent the event), a player's hero takes the AI's state 4 at the point, or 8 with a ranged weapon in a hand or a bit of `+0x200` `0x600000` (`0x52EEA1`–`0x52EF16`; docs/re/fight.md, "The hero's attack"), and nothing more; another creature in the world (`+0x14` bit 2 clear) whose `+0x1EC` names a creature that is no horse (`0x4266F0`), a ridden horse its rider, hands the event on to that creature (`0x52EF1B`–`0x52EF82`).
   Without Ctrl, a rider (`+0x14` bit 2 set) whose `+0x1EC` names a horse or the type 1879 (`0x757`) hands it on to that one (`0x52EF87`–`0x52EFE9`), so that a click walks a ridden horse (docs/re/horses.md, "The control and the gait").
   An event handed on is the other creature's alone.
3. A creature of `+0x200` bit 4, a rider's (docs/re/horses.md, "The types and the links"), takes no walk: out of the world it drops the event, in the world it clears the bit and drops it (`0x52EFF0`–`0x52F014`).
4. A point with a coordinate 0 takes a creature in the AI's state 2 back to 0 and a moving one's action (the action 1) to its sub-state 100 (`0x52F19F`–`0x52F1C1`); for a creature not moving it calls `0x5FC8B0`, `0x5FCCB0` and `0x44D520(1, 0)` (not read).
5. The mode 0 stops the creature (`0x54E6D0(1, 0)`, `0x52F02B`–`0x52F035`; "Dormant and awake").
6. A horse (`0x4266F0`) drops a point within 60 of its place along both axes (`0x52F03F`–`0x52F074`).
7. A creature not moving (its action not 1) whose point lies within 30 of its place along both axes takes no walk: it sets `+0x14` bit `0x400000` and its heading (`+0x70`, `0x63FDE0`) to the vector from its place to the point, and so faces the point (`0x52F07A`–`0x52F0E9`; **seen** for the pushed hero, docs/re/fight.md, "Stepping off its target").
8. Otherwise it takes the order, whatever its action and its AI's state: a ridden horse (`+0x200` bit 8) whose rider (`+0x1EC`) stands in the AI's state 1 sets that rider's state 0 (`0x52F0EE`–`0x52F136`); then the creature takes the AI's state 2 in its sub-state 0, the mode at `+0x100`, the point at `+0x104` and `+0x108`, the floor at `+0x10C` and the walk's mode at `+0x110` (`0x52F13D`–`0x52F177`), and a horse the gait 2 (`+0x1F8`, `0x52F194`).
   So an order to walk ends a creature's fight: its AI's state 4 or 8 gives way to the state 2, whose point overwrites the target's id at `+0x104`.

At its next tick the state 2's handler copies the order into the moving action, its point within 2,000 of the creature along both axes (`0x4EE220`–`0x4EE2A0`; docs/re/arts.md, "A walk while an art plays"), and leaves the AI's state 0; a creature of a behaviour runs that instead ("The peaceful creatures' behaviours", "The guards' mode on a hostile creature").
Before either, the handler drops the order where the creature's model is not loaded (`+0x14` bit `0x4000000`, `0x44C320` at `0x4EE05C`–`0x4EE063`) or its type is of the category `0x20` (`0x4EE073`–`0x4EE07B`), leaving the action 0, the AI's state 0.0 and `+0x200` bit `0x10` clear (`0x4EE2B6`–`0x4EE2EF`, "The bit `0x10` of `+0x200`").
**Seen**: off-screen fill creatures with bit `0x4000000` clear dropped every event 4 of their groups' steps at `0x4EE2B6` and walked them once their models were loaded (docs/re/evidence/ai.md, "Named and unnamed members at their groups' steps about 47,39").
The moving action takes the walk's mode as its `+0x164`: the mode `0x11` sets `+0x200` bit `0x800`, the walk backwards (`0x4F4F88`–`0x4F4F96`; docs/re/movement.md, "The walk backwards"), which the state 2's copy had cleared, and the mode 1 a flag of the walk's own (`0x4F4F7D`–`0x4F4F82`, not read).
As the walk begins (`0x4F5158`–`0x4F51BC`) a creature of the heroes' class (`0x426650`), and a ridden horse (`+0x200` bit 8) whose query `0x12` (`0x556F50`) answers the local client's id (`0x7D84A0`'s `+0x14`; **hypothesis**: the local player's horse), takes its gait from the Shift key: a run (2) becomes a walk (1) while it is held, and a walk becomes a run while it is not; another creature keeps its gait (`+0x1F8`), the one its chase left.
Nothing between the order and the walk's start writes the gait of another creature: the event 4 writes it for a horse alone (`0x52F194`), and the state 2's copy into the moving action writes none (`0x4EE220`–`0x4EE299`).
So the walk takes `+0x1F8` as its last writer left it: the melee's come-on (a run in 29 cases of 33, one of class 5 in 7 of 11, by its roll `0x4E13C4`–`0x4E13E3` and its move's upgrade `0x4E2102`; docs/re/fight.md, "Melee: the AI's state 4"), the flight's end's walk (1, `0x4E14FE`–`0x4E151D`), or 0, which walks.
So a pushed creature that moves walks backwards to the point at the gait it had, and a pushed hero would run backwards there, or walk with Shift held; then it stands, a creature taking its fight up again as its idle state takes its target (**seen** for a goblin, docs/re/fight.md, "Stepping off its target"), a player's hero waiting for the player's next order.
A pushed hero whose player holds Ctrl at that moment takes no walk but strikes at the point (step 2), as at a Ctrl click on the ground (**confirmed** by code, not seen).
A hero held by a knock-back takes the order and waits for the hold's end, as a clicked walk does ("The player's hero held").

## The idle action

`0x54EA30` (a `__thiscall` on the creature) acts only on a creature that passes these gates, asked in this order; at the first that fails it returns, before its rolls:

1. it has no mount (`+0x1EC` 0, `0x54EA53`) and is not of the type 261, the black horse (`0x54EA61`), so that neither a rider on its horse nor a black horse fidgets or steps (docs/re/horses.md, "Who steers");
2. it lacks the confusion's `+0x1F4` bit `0x20000` (`0x54EA6E`; docs/re/arts.md, "The Seraphim's spells");
3. its id is above 16 and its simulating client (`+0x39`) is the local player (`0x54EA7E`–`0x54EA9D`);
4. it stands: the AI's state 0 in any sub-state, the action 0, and the action's sub-state below 100 (`0x54EAA3`–`0x54EAC5`);
5. it lacks `+0x1F4` bit `0x8000000` (`0x54EACB`, the branch leaving where the bit is set): the bit of `CreateNPC`'s tag `0x74` (docs/02 §7.3) and of a carried creature (docs/re/netscript.md, "The other kinds, the waits and the cinema"), and of a player under the effect 15, whom the gate 3 refuses already;
6. it bears no name of its own: `sdk_REFKEY` (`0x44A1C0`, a `__thiscall` on it) answers its type `+0x10` (`0x54EADB`–`0x54EAE5`: the call at `0x54EADD`, the comparison at `0x54EAE2`), the branch at `0x54EAE5` leaving where the two differ.

**The creatures that bear a name** (gate 6):

- `sdk_REFKEY` answers the creature's key `+0x3C` where it is not 0, else its type's name key (`0x428830`: the types' table's `+0x20`), else 0.
- A creature's key is 0 until something names it (**seen**: every fill's creature of no name read `+0x3C` 0, docs/re/evidence/ai.md, "Named and unnamed fill creatures at the idle action about 48,38"), and every creature type of `items.pak` but the type 7 has its own number for its name key (docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`").
- So the gate passes a creature of no key and refuses one that a script or a fill named:
  - a `CreateNPC`'s creature of a `res:` name, its `0x01` (the number of a name of digits, the text's key of another; docs/re/cursor.md, "The chooser's tests, in order (`0x611E70`)");
  - a fill's creature that a `MakeGroup` rule names (docs/re/spawning.md, "`MakeGroup`");
  - a group's member that `SetGroupState`'s `0x01` names (docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`");
  - a creature of the type 7, whose name key is 6, which no script makes.
- No name's key is a creature's type: a rule's `1D` keeps its number (17,554 to 17,773 in the rules), its `1E` the text's id with the bit `0x80000000` (`sdk_QB_RESOLVE`, `0x672740`, 0 where the texts lack it), its `16` 0 (`sdk_FIELD_READER`, `0x472BC0`); and no `CreateNPC` of the Seraphim's tree names its creature by its own type's number.
- So a creature that bears a name never fidgets, never takes a step of its own and never raises its group's alarm by the idle action.
- Nothing else of the AI reads the key: the idle action's three calls are the only ones of `sdk_REFKEY` in it (`0x54EADD`, and `0x54F3FA` and `0x54F75E` for the homes of a step below).
  So its own timer, the hero's look within 800, a fellow's alarm and a blow wake it as any other, and it raises the take-up's and the blows' alarms (`0x5442DC`, `0x5337CE`, `0x535DD3`) as any other ("Groups" below).
- **Seen** (docs/re/evidence/ai.md, "Named and unnamed fill creatures at the idle action about 48,38"): fill creatures of the key 17554 beyond the look's gate were refused at each of some 160 looks in 50 s and stood on their cells, while those of no key beside them rolled and walked about, fidgeting now and then.
- **Seen** (docs/re/evidence/ai.md, "Named and unnamed fill creatures at the idle action about 48,38"): while a 308 of a group shot at the hero, a held 308 of its group beyond the gate raised the group's alarm at 10 of its 14 idle actions, and two 267s of the key 17557, at the same looks, none.
- **Seen** (docs/re/evidence/ai.md, "Named and unnamed fill creatures at the idle action about 48,38"): `rede222`'s `CreateNPC` creature of the tag `0x74`, its flags `0x8002000`, was refused at the gate 5 at each of 28 looks.
- A fill's creature that its sector's exit keeps and its next `Enter` puts back comes back without its key (docs/re/spawning.md, "The sectors' functions"), so that it takes the idle action as one of no name from then on.
  **Seen** (docs/re/evidence/ai.md, "Named and unnamed fill creatures at the idle action about 48,38"): two 279s of the key 17554 came back at their cells with the key 0 and passed the gate to the rolls.

How many bear a name in the 20 trees, whose sectors' `Enter` functions are alike:

- 3,320 of the 22,762 `MakeGroup` rules carry a name: the keys 17,554 to 17,557, 17,768 to 17,771 and 17,773 by `1D`, and three text keys by `1E`.
- Of the 14,000 lines of the sectors' 5,309 `FillSector`s, 8,258 hostile, 629 make a type that a rule of their own `Enter` names, all of them hostile: some 7 % of the fills' hostile creatures (**estimate**: 1,220 of 17,131 by the records' mean density and the lines' weights), of 36 types.
- Among them every 140 (the rules' 17768), 142, 143, 145, 146, 258, 264, 266, 269 to 271, 296 and 297 of the fills, and nine in ten or more of their 257, 262, 263, 265, 267, 268, 274, 278, 279 and 287 (**estimate**, the same weights).
- About the Seraphim's start, the fills to its west and north (46 to 52, 35 to 44) name their soldiers 279 and their 257, 280, 284, 286, 288, 289 and 295 by 17554, and their 264 to 267 and 269 by 17557.
- Of the Seraphim's tree's 6,412 `CreateNPC` records, 2,356 name their creature by `res:`, 992 of them hostile; 143 carry the tag `0x74`, 12 of them hostile.

After the gates comes the group's alarm, before the rolls (`0x54EAEB`–`0x54EB1E`): a creature of a group (`+0x249` not 0) of which another member fights (`0x46B370` with its group and its own id, "Groups" below) raises its group's alarm and returns.
The call (`0x46AE70` at `0x54EB19`) passes the group, the distance 0 and the creature's own id, so that the alarm runs on the group's list.
The branch takes no roll and writes nothing on the creature, no timer, no flag and no target: every idle action of such a member raises the alarm while a fellow fights, and makes it neither fidget nor step.
The raiser stands, so the alarm finds it fighting no one and wakes the group's other members in the AI's state 0 (`sdk_WAKE`), sending none a target ("Groups" below).
A standing member so woken decides by its own idle handler at its next update, as at any wake ("Dormant and awake" above): a hostile one of the flags' bit 0 takes its own target up, the local hero or a creature of its sector that its look takes ("Foes among the creatures" below), not the fighting fellow's.
Raised from the hero's look, whose update comes first in a tick ("The world's tick" above), the alarm wakes each member before its update of that tick; raised from a creature's own idle handler, it reaches a member updated before the raiser at the next tick.
The idle action's callers are the hero's look, for a hostile creature outside its gate (`0x547863`, "Dormant and awake" above); the idle handler, where the test of the levels fails in one case of three (`0x543E37`) and where no way leads to the target (`0x544270`); and the fight's specials' case of the mark `0x21A`, after its stop `0x54E6D0(1, 0)` (`0x4D9C20`).
That case idles a Fetzer where another Fetzer fights the local hero and its own target fights some other ("The other marks" below).
An archer whose shot plays stands in the AI's state 0 and the action 5 (docs/re/fight.md, "At range: the AI's state 8"), which the gate 4 refuses, so that its idle action does nothing until its shot's end.
The end writes the action 0 in its sub-state 1 and the AI's state 0 in its sub-state 0 (`0x4DFD2A`–`0x4DFD4E`), after which the archer passes the gates as any standing creature and raises the alarm where a fellow fights.
While its shot plays it counts as fighting for its fellows (the action 5 with the action's target, `0x46B370`), and the alarm of a fellow's idle action wakes it too, in the AI's state 0 whatever its action; its idle handler then takes it into its fight again or leaves it dormant (docs/re/fight.md, "At range: the AI's state 8", the awake idle handler).

Past the alarm come the rolls (from `0x54EB23`):

- In one case of ten it fidgets: half of those times with one of its model's `*_FUN_IDLE_*` clips (the slots 180 to 192, each tried with a chance of one half; 39 models have one), the other half with its attack's clip.
  In `0x54EA30` (**confirmed** by code) `rand() % 10 == 9` fidgets; the clip is first its attack's, the action 4's slot of `0x5467A0` (79 + 5 × its class), and in one case of two (`rand() % 2 == 0`) the model's slots 180 to 192 that it has, found once and kept as a mask at `+0xF8`, are tried from 180 up, each taken where `rand() % 2` is not 0, the first taken played, the attack's where none is; the standing action (`+0x150` 0) then plays that slot (`+0x154`) once, its sub-state `+0x152` 101 (`0x65`), as a script's `PlayAnim` does, and the idle action passes over it meanwhile.
- Otherwise, in one case of four (22.5 % in all), it takes a step: a creature that an `Init` function or the start script made walks to a point within 150 of itself along each axis, or home in one case of four; one that an `Enter` function made (`+0x14` bit `0x80000000`, `FillSector`'s among them) walks to its place turned about the hero by −30° to +30°, keeping its distance, and its home moves there.
  The step is an order to walk somewhere (the event 4: AI 2, then the moving action), which sets no gait: the moving action walks a creature whose gait (`+0x1F8`) is 0; one whose last come-on ran runs, standing in its band or not, since nothing clears the gait as a walk ends ("An order to walk: the event 4" below).
  The order walks only a creature of no behaviour: one of the guards' mode, a fill's hostile one of the word `0x4001`, runs its guards' behaviour at the order, and walks to its moved home by that ("The guards' mode on a hostile creature" below).
- A hostile creature of no name of its own beyond the look's gate and within its range so steps about once a second while it stands, the look giving it the idle action at each look.
  Its own timer's wake adds a roll only where it stands within 1,500 of the hero along x and 1,000 along y and the test of the levels fails, in one case of three (`0x543E37`); farther it goes dormant again at once with no roll ("Dormant and awake" above).
  So does one 400 to 800 off while the hero walks ("Dormant and awake" above): **seen**, a thief of 50,41 walking at a third of the walking hero's looks (docs/re/evidence/fight.md, "An archer's wakes between its shots: the hero standing, walking and far").
- Its home is where it was made (`+0x2B9` its sector, `+0x2BD` and `+0x2C1` its place, `+0x2C5` its layer), set by the creature maker (`0x480D40`).
- A step of a creature of an `Enter` function in a group (`+0x249`) moves the whole group (`0x54F2AE` to `0x54F725`): `0x4C4F60` copies the group's list of members from the script manager's map (`0xAB4490`).
  Every member, the stepper among them, is sent its own place moved by the step and `U[−50, 50]` along each axis by the event 4 (`0x54F712`), a member that walks already sent anew; nothing draws a group back to where its fill placed it.
  A member's home is set within 50 more of that place only where it bears no name of its own (`sdk_REFKEY` its type, `0x54F3FA`–`0x54F430`), so that a named member walks with its group's steps and keeps the home that its making gave it.
  A member of the confusion's bit `0x20000` is sent nothing, its home moved all the same where it bears no name (`0x54F436`).
  A member made off-screen starts with its model unloaded (`+0x14` bit `0x4000000` clear) and its clip in play (`+0x64`) 0, so that the AI's state 2 drops every step sent to it (`0x4EE05C`, `0x4EE2B6`) while its standing action's sub-state 0 returns without loading it (`0x545300`–`0x545307`).
  An unnamed member loads its own model off-screen at its first fidget: the standing action's sub-state `0x65` (`0x544B6A`–`0x544BAA`) runs before that check and plays the clip unblended (`+0x2C`, `0x5930B0`) where `+0x64` is 0, whose `0x44A6C0` (`0x5931F8`) calls `+0x28` with 1 (`0x5559E0` at `0x44A6D7`).
  Refused at the gate 6, a named member never fidgets, so it drops every step of its group off-screen and stands on its cell until something loads its model: its first draw (`0x599910`, `0x599919`–`0x599929`), a stop (`0x54E6D0`, `0x54E761`–`0x54E778`) or another unblended clip (`0x5930B0`).
  Once loaded, the model stays loaded while the creature's sector remains in the 3 × 3 about the hero (`0x44B9D0`; docs/re/movement.md, "No step in an idle sector"), and the named member walks every step of its group from then on, off-screen too, keeping its first home.
  **Seen** (docs/re/evidence/ai.md, "Named and unnamed members at their groups' steps about 47,39"): in three off-screen groups, six named 267s and 269s (the key 17557) took every event 4 sent by their groups' steps (`0x52F13D`) and dropped all of them at `0x4EE2B6` while unloaded, standing on their cells.
  **Seen** (docs/re/evidence/ai.md, "Named and unnamed members at their groups' steps about 47,39"): their unnamed fellows dropped their early steps alike until their first fidget loaded their models (`0x544B84`, `0x5559E0` from `0x44A6D7`), and once a paused draw (`0x599929`) loaded five of the named ones, all five walked their groups' steps off-screen while keeping their first homes.
  **Seen**: a 266 of the key 17557 walked some 27 cells in 7 s with its group's steps, refused at each of its own idle actions (docs/re/evidence/ai.md, "Named and unnamed fill creatures at the idle action about 48,38").
  So with the hero 800 to the look's range off, a pack whose members roll at each look (`1 − 0.775ⁿ` for `n` standing members of no name) walks nearly all the time, to and fro on an arc about the hero at its distance (**seen** with the thieves of 48,38).
  A creature of an `Init` function or the start script sends itself alone.
- The formation of `+0x25F` `0xD160` (`0x54F446` to `0x54F695`, `0x54F8A8` to `0x54FB08`: the first member turns, the others walk to a file behind it) is never reached in GOG 2.28: no instruction stores `0xD160` in `+0x25F`, and the scripts' tag `0x73` sets it to 64 alone.

## The peaceful creatures' behaviours

A peaceful creature awake takes the behaviour of its flags (AI 2, `0x4EF150`), run again at every tick of the world's update while it stands, a guard's whatever its action: `0x4EE030` passes on an animal (the flags `0x10` to `0x80`) only while its action `+0x150` is 0, a guard always; so its chances below are a tick's, 1 in 101 about one in 11 s at the tick's 108 ms.
The AI's state 2 (`0x4EE030`) passes it one flag, the first of its word in this order: 4 (it follows a partner, only while it stands), `0x100`, 8, `0x8000` (passed as 8), `0x10000000`, the animals' `0x10` to `0x80` (only while it stands), `0x4000`, `0x400`, `0x800`, `0x1000`; so the townsfolk's flags 8 and `0x400` run at every tick, moving or not, and a creature with both runs as 8.
After those it passes `0x20000` and `0x40000` (the effects 13 and 14, docs/re/arts.md), and only a creature of none of them is walked to the point of an order (the event 4), which the state 2 then copies into its moving action (`0x4EE220`–`0x4EE299`, **confirmed** by code); the state reads no bit 0, so a hostile creature of a behaviour that an order reaches runs the behaviour too ("The guards' mode on a hostile creature" below).
A guard's own walk to its post and its stroll leave it in the AI's state 0.0 (`0x4EFCFA`, `0x4EFC5D`), so that it decides again as it walks only once the state 2 comes back (**confirmed** by code).
That state comes back by an order (the event 4, `0x52F142`), or by the idle handler of a woken creature of the flags `0x1006DCF8`, whatever its action while the action's sub-state is below 100 (`0x544401`–`0x54440F`); a hostile one of bit 0 comes there only as "The guards' mode on a hostile creature" tells.
Its distances to the hero and to the others are straight lines (`0x5370B0`, which caps them at 32,000), not along the grid's axes as the idle creatures' (`0x542B20`):

- wild animals (`0x40`, `0x80`): dormant again farther than 1,500 from the hero, their timer by the distance over 150 ("A behaviour's far dormancy" below); they flee at a run from the nearest creature of their sector of a class other than 4 and 6, the hero among them, within 300 (800 if it attacks), and the flyers take off; farther than 380 from home along an axis they walk back within 50 of it; and by chance, or when their cell is crowded, they walk to a point within 100 of home;
  the flight goes, along each axis of the grid, away from the one feared by a number at random between half and twice the distance from it along that axis, and across by `R(0, d) − ⌊d/2⌋`, `d` the distance along the other axis, so from minus to plus half of it (`0x4F02A4`–`0x4F0339`; `R` is `0x443B20`, docs/re/items.md, "The items' values");
  the draws are whole, `(dx, dy)` its place less the feared one's in whole units and `sx`, `sy` their signs (+1 for 0): `x' = x + sx·R(⌊|dx|/2⌋, 2|dx|) + R(0, |dy|) − ⌊|dy|/2⌋` and `y' = y + sy·R(⌊|dy|/2⌋, 2|dy|) + R(0, |dx|) − ⌊|dx|/2⌋`, drawn in that order (x's along, x's across, y's along, y's across);
  so the across term runs from `−⌊d/2⌋` to `d − ⌊d/2⌋`, one more on the rising side for an odd `d`, and a distance 0 along an axis draws no `rand()` for the two terms it bounds (`R(0, 0)`);
  a flyer on the ground below 200 from it takes off instead, farther (below, "The flyers");
  the behaviours read neither the items' effect 855 nor the double 0.2 of `0x890DB0`, so that a wild animal flees whatever the one it fears wears (**confirmed** by code): 855 is pushed only at `0x4E2618`, `0x5BC352` and `0x78E4E7`, and `0x4E24EF` and `0x4E25EF`–`0x4E28A4` lie wholly in the melee state's sub-state 7 (the case 7 of `0x4E0300`'s table at `0x4E4C8C`), which no branch from outside enters, a swooping flyer's pass through its target ("The flyers", "Swooping"); `0x4E0300`'s one caller is the AI's state 4, and the behaviours' `0x4EF150` is called from the state 2 alone;
  **Seen**: docs/re/evidence/ai.md, "Two rabbits fleeing the Seraphim".
- farm animals (`0x10`, `0x20`): dormant again farther than 1,500, their timer by the distance over 250 ("A behaviour's far dormancy" below); they step away from a creature other than an animal within 200 (800 if it attacks), to the point beyond themselves; and by chance, or crowded, they walk to a point within 150 of home;
  the point is the mirror of the other's beyond itself, `2·itself − the other` (`0x4F08C6`), and the steps repeat while the other is within 200: **seen**, the pig of 50,37 stepped away from the hero 1 and 2 cells off until about 4 cells off, walked back toward home and stepped away again;
- Of the fear (`0x4EF150`, **confirmed** by code): the animal walks its sector's creatures but itself, and "attacks" is `0x4EB890` of the other, which answers its target (`+0x104`) in the AI's state 4 or 8, its action's target (`+0x158`) in the action 3 or 5 or the AI's state 6 or `0xB`, else none: so 800 holds for one that fights anyone, not the animal alone.
  An animal of the types that `0x426A30` and `0x4266F0` test counts only while it attacks, and for a farm animal so does one of the flags word's (`+0x1F4`) bit 8, the townsfolk; the nearest is taken among those within their own distance, so that an attacker 700 off is fled where a walker 400 off is not.
- guards (`0x4000`): dormant again farther than 1,500, walking or not ("A behaviour's far dormancy" below); by night those of an odd id take a torch (type `0x1600`, in the slot 12; by day they put it away); they attack a foe within 500; else by chance one without a dialogue (below) strolls to a point within 200 of its post along each axis, from wherever it stands, and one with a dialogue does nothing at that chance (`0x4F00BB`); otherwise it walks back to its post from farther than 90 along an axis, so that a stroll that ends beyond 90 brings it straight back; deciding as it walks (above), it turns back at its first decision beyond 90 of a stroll toward a farther point, so that it strays beyond 90 by hardly more than its walk between two decisions (**confirmed** in the original: the garrison of 52,39's guards stayed within 1 or 2 cells of where they stood over a minute, 5 to 10 moves; the guard by its post at 3388,2524 made eight strolls in 2 minutes toward points up to 200 off, each turned back to the post after 0.4 to 1 s as it passed 90);
  **The torches by night**: a guard takes and puts away its torch at `0x4EFA50`, a townsperson takes its own on the evening's way outdoors at `0x4F0FA8` and puts away what its left hand holds at `0x4F1898` and `0x4F1ACF`; no creature of the type 71, of the types 512 to 600, of the class 6 (`0x426A30`, the type's `Creature.pak` class) or of the category `0x20` takes one (`0x434070`: a type of the category `0x20`, the waters' crab and fish, or one whose `items.pak +0x18` names a `Weapon.pak` record, a weapon's).
  Both ways are **confirmed** by code (the guard's `0x4EFA2B`–`0x4EFAFD`, the townsperson's `0x4F0F99`–`0x4F0FF8`), and both act only while the flag `0x182EBEC` is 0.
  **Seen**: docs/re/evidence/ai.md, "The torches of the garrison of 52,39 by night".
- the flags `0x800` and `0x1000`: the creature stands;
- a creature of the category `0x20` (`+0x2E` of its type's entry, `0x426220`) takes none, whatever its flags: `0x4EE030` puts it back to idle, the AI's and the action's states 0; and its moving action (`0x4F4770`) stops as it starts (at `0x4F47DA`, `0x54E6D0`), whoever orders the walk, so it never leaves its place.
  The items' loader gives that category to the types 163 to 166 (`0x42998D` to `0x4299A5`), the waters' crab and fish, which `items.pak` gives 3, and to no other: the running game's table holds 32 for them and 3 for the boat 1879, which the cell's test `0x4EBCA0` names by its type beside the category (**confirmed** by probes).
  A fish made by the waters takes the loose farm animals' flag `0x20` at its first update all the same (the flags word 32, **seen** at `0x4EE030`); its moving action ran now and then and never reached the step's tests (`0x4EBCA0`, `0x4F7E10`) or the way's search (`0x4FABE0`).
- the townsfolk (`0x8`, `0x400`): below, "The townsfolk".

**A behaviour's far dormancy** (**confirmed** by code) is one store in five branches of `0x4EF150`: the followers' of the flag 4 (`0x4EF3BC`–`0x4EF448`), the guards' (`0x4EF998`–`0x4EFA26`), the wild animals' (`0x4EFFE3`–`0x4F0079`), the farm animals' (`0x4F065A`–`0x4F06F0`) and the townsfolk's (`0x4F0B49`–`0x4F0BCF`).
Each tests `d`, `0x5370B0`'s rounded straight distance to the local hero (its id `0x7D84A0`'s `+0x14`), against its range: above 1,500 for the first four, so that a hero 1,500.4 off counts as 1,500 and within (`0x4EF2B2`, `0x4EF98D`, `0x4EFFCE`, `0x4F0645`), and above 600 times the zoom for the townsfolk ("Range, dialogue and the far ones").
Beyond it the creature ends its tick in the AI's state and sub-state 0 (`+0xFC`, `+0xFE`) and writes nothing of its action (`+0x150`, `+0x152`), so that one that walks walks on to its point, dormant.
It plays its standing slot (`0x5467A0(0)`) by the clip player (`0x593320`) at the blend 0.2, 10,000 loops and the rate 1.0, where that slot is not the one in play (`+0x64`) already; nothing stops it (no `0x54E6D0`).
It sets its timer's count (`+0x208`) to `period − ⌊d / k⌋ + r · 0.33333334`, the period `+0x204` read and not written, and stores the sum as a float.
There `⌊d / k⌋` is a whole division of the rounded `d`, `r` is drawn from 1 to 10 (`rand() % 10 + 1`, `0x443B20(1, 10)` for the animals) and the third is the float at `0x890910`.
`k` is 250 but for the wild animals, whose `k` is 150 (`0x4F0035`, against `0x4F06AC` of the farm animals).
The townsfolk's `d` is taken again after their put into a house (`0x4F0BA0`), the others' at the same place as the test.
So the timer fires once `⌊d / k⌋ − r / 3` s are counted, the firing coming above the period ("Its timer's count"): after 2.67 to 5.67 s for a guard 1,501 to 1,749 off, 6.67 to 9.67 s for a wild animal 1,501 to 1,649 off.
That firing wakes only a creature of the flags' bits `0x3` or `0x408` (`0x539491`, `0x5394E2`; "Dormant and awake"), a hostile guard of the word `0x4001` and the townsfolk among them, and neither a guard of the word `0x4000` nor an animal of none of those bits.

A creature's dialogue is `+0x245`, a number that `sdk_STAMP_IDX` (`0x5498F0`) writes, from `CreateNPC` and the scripts, and that `0x549920` gives as its talk (or, without one, its type's dialogue of `SetRgnDialog` for a creature of the townsfolk's classes, and in the regions 50 to 69 a generic line; docs/re/netscript.md, "Dialogues"); a creature with one is held by its talk: a guard does not stroll, a townsperson keeps still, a crowded creature does not part.

A creature that stands idle (AI 0, the standing action `0x544890`) and is crowded by the cell's test below, in one tick of six, parts: it walks to a point within 100 of its home or of itself.
The cell's test (`0x54FCB0`, its creature in `ECX`) answers 0 where the cell is crowded and 1 where it is free; the parting (`0x5454E5`), the crowded wake below (`0x54647A`) and the behaviours (`0x4F0570`, `0x4F099D`, `0x4F0D44`) call it alike, and nothing else does.
It counts the other creatures of a cell's chain, the objects whose type is of the categories 2, 3 or `0x20` (`0x426610`, `items.pak +0x2E`), the hero among them, but neither the creature itself (`+0xC`) nor the one that its link `+0x570` names (docs/re/horses.md, "The types and the links"); one of them makes it crowded.
It counts its own cell on its own layer (`+0x2C`; the cell of its place, `0x6224E0`, looked up by `0x634C50`).
It counts the eight cells about it on the same layer too where its type is of the horses' class 4 (`0x4266F0`) or its type's `W` is above 60 or its `H` above 110, the first two sizes of `0x428850` (docs/re/interface.md, "The box"; `0x54FD71`–`0x54FD95`).
The third size, `D`, is not read, and nothing asks whether the creature flies.
The eight are the cells one off along x, y or both (the table `0x955F04`: the four sides, then the four corners); one that its layer's grid lacks holds nothing (`0x634C50` answering 0).
So a type counts its own cell alone where "The box" gives it 60 and 110, 30 and 70, 20 and 20, 40 and 40, 60 and 70, 50 and 80, or 15 and 50: the flight lizard and 56 to 59 at the bound, the wolves, the pigs, the wild boars, the chickens and the crows among them.
Every other type counts the eight cells about it: the default's 20 and 170 by its 170 (`0x428AC7`), the goblin warrior 76 among them (`0x428B55`).
Every type of the class 4 (201, 261, 550 to 558; docs/re/horses.md, "The types and the links") counts them by its `H` of 160 or 170 alone, so that the class's test changes nothing (**confirmed** on the code and `Creature.pak`).
**Seen**: goblin warriors 76 on neighbouring cells, none sharing its own, parted five times in three runs (docs/re/evidence/ai.md, "Goblins parting beside a held, a standing and a walking hero").
A creature on a building's floor 1, the ground floor inside (its place's floor `+0x24` 1; docs/re/movement.md, "Positions and layers"), counts the ground's own cell and the eight about it too, whatever its type (`0x634AF0`, `0x54FE65`–`0x54FFA9`).
That floor is the creature's own, whatever the hero's; on the ground or a higher floor it counts its layer's cells alone, by the rule above.
The ground's cells are counted by the same rule as its layer's, the creature itself and its link left out.
A ridden horse never meets its rider so, the rider being in no cell's chain (docs/re/horses.md, "The types and the links").
The choice between home and itself measures, of each point, its y from its x, and takes the distance of the two differences (`0x545B30`), not the distance of the creature from home: between 30 and 400 it parts about home, else about itself, and past ±32,000 for either difference it does not measure and parts about itself, which the whole world but a band along its diagonal is.
Its draw (`rand() % 6` of 4, only for an id above 16 in the AI's state 0) comes first; then it does not part (`0x5454E5`–`0x545B2A`, **confirmed** by code):

- where it is of `+0x1F4` bit `0x8000000` (`CreateNPC`'s tag `0x74`), of `+0x200` bit `0x10` or of the bits `0x4007000` (the traders, below);
- where it is ridden (`+0x1EC` not 0), of the type 261 (the black horse) or of the mark `0x218` (`+0x25F`, the prince's guards);
- where it has a dialogue (`+0x245` above 0) or a script holds it (`0x4A71F0`);
- while the local hero (`0x603E30`) is in the AI's state 1 or 10, going to a target or talking;
- where a script's order is queued (`+0x588`): its run then ends there (`0x545B1B`), with neither the crowded wake nor the turn below.

Its walk is the moving action (`+0x150` 1, its sub-state 0 where the action was another) to the point (`+0x158`, `+0x15C`, the floor `+0x160`) at the gait 1 (`+0x1F8`), and it writes the AI's sub-state 1 (`0x545CD2`–`0x545D0D`), so that the parting wakes the creature too.
**Seen**: a pig that parted stood in the AI's state 0.1 and the action 1 just after (docs/re/evidence/ai.md, "Two pigs in one cell, the hero held").
It writes nothing more, outside a flyer's take-off: neither the timer's count (`+0x208`) nor a target, and it runs no sight (`0x545C99`–`0x545D1A`, the return at `0x54525D`).
At the creature's next update its idle handler's awake part runs as at any wake, the parting's walk going on under it ("Dormant and awake", "The awake part's gate"):
- a creature of a behaviour takes its behaviour;
- a hostile one of bit 0 goes the hostile creatures' way, the hero its target, its walk's action 1 none of the 3 and 5 that turn it aside (`0x543076`–`0x54308B`): the walk home, the test of the levels, the held target, the 800 and the straight line;
- one of neither goes dormant again at that update, having done nothing.

**Seen** for goblin warriors 76 of bit 0 (docs/re/evidence/ai.md, "Goblins parting beside a held, a standing and a walking hero"): each that parted reached the awake part at the next tick, the hero its target, no wake of the look or of its timer between.
- The hero held 273 and 322 off: the held target (`0x543E93`) left it dormant, and it walked on to its point.
- The hero standing 912 and 979 off: the test of 800 (`0x543F43`) left it dormant, walking on.
- The hero walking 677, 711 and 776 off, so that the look gave it the idle action and no wake: it took the AI's state 4 against the hero at that tick (`0x54427A`), came on and struck.

**Seen**: a goblin hostile with the flags 0, its bit 0 lost under the effect 14, parted twice beside the held hero; at each next tick it reached the gate's test of the flags (`0x542CCA`) and nothing past it, dormant again and walking on (docs/re/evidence/ai.md, "Goblins parting beside a held, a standing and a walking hero").
So a hostile creature of bit 0 crowded within 800 of a hero who walks 400 to 800 off, which the look leaves idle, comes at the hero once it parts.

**The crowded wake** (`0x54646C`–`0x5464BF`; **confirmed** by code, **seen** where marked).
A crowded creature that does not part is woken by its standing action in the same run, where:

- the run reaches the block: the creature neither held (`+0x200` bit `0x40000`, `0x5448CA`) nor in a throw's flight (`+0x14` bit `0x100000`, `0x5448BE`), the action in a sub-state other than 0 and the fidgets' `0x65` and `0x67` (`0x544B6A`, the end of `0x66` falling through), and its model loaded (`+0x14` bit `0x4000000`, `0x44C320` at `0x545435`);
- it is alive (its health `+0x4D8` not 0, `0x546060`) and not the local hero in the AI's state 0, whose own block runs instead (`0x5460EB`–`0x546115`); a horse of the class 4 reaches it where its own block (`0x5455A1`–`0x545E09`) does not end the run first;
- its flags word holds a behaviour's bit (`+0x1F4` and `0x1006DCF8`: 8, `0x10` to `0x80`, `0x400`, `0x800`, `0x1000`, `0x4000`, `0x8000`, `0x20000`, `0x40000`, `0x10000000`);
- its cell is crowded (`0x54FCB0` answering 0, at `0x54647A`);
- its AI's state (`+0xFC`) is 0, whatever its sub-state;
- no script's order is queued (`+0x588`): with one the run ends there (`0x5464AB`), with neither the wake nor the turn.

It reads nothing else: not the dialogue, the tag `0x74`'s bit, `+0x200` bit `0x10`, the traders' bits, a script's hold, a rider, the local hero's AI's state nor the hero's distance, so that one that the parting's tests refuse is woken at each run that finds it crowded in the AI's state 0.
It writes the AI's state 0 and the sub-state 1 (`+0xFC`, `+0xFE`; `0x5464B1`, `0x5464B8`) and nothing else: neither the timer's count (`+0x208`), the action nor the doing, and it runs no sight.
So it is not `sdk_WAKE` (`0x59F580`, "Dormant and awake"), which wakes the sub-state 0 alone, sets the count to the period and runs the sight: one of the bits `0x3` or `0x408` woken so keeps its count, and its timer's next firing wakes it only where it is dormant again by then.
The run then skips the dialogue's turn (to `0x54656A`), which comes at its next run where its AI's state is no longer 0 ("Range, dialogue and the far ones" below).
In one update the AI's switch runs before the action's (`0x5375C0`), and in the standing action the parting before the wake: in one run a crowded creature parts or is woken, never both, and turns at neither.
Woken, it takes its behaviour at its next update by the idle handler's awake part, as at any wake: the AI's state 2 where the hero is within 1,500 along x and 1,000 along y, else dormant again, its count −3 s; a hostile one of bit 0 goes the hostile creatures' way ("Dormant and awake", "The awake part's gate").
Its behaviour (the AI's state 2, `0x4EE030`, `0x4EF150`) then runs at the update after that, two ticks after the wake:

- an animal standing (the action 0), crowded still, strolls at once as by its chance where its branch's earlier tests take it nowhere (its far dormancy, its fear, a wild one's way home), to a point within 100 of home for a wild one and 150 for a farm one (`0x4F0570`, `0x4F099D`), which leaves it in the AI's state 0.0, walking;
  one no longer crowded decides as at any wake and keeps the state 2 while it does nothing;
- a guard decides as at any wake, its branch reading no cell, its stroll and its walk back to its post leaving it in 0.0 (the guards above);
- a townsperson decides with its cell crowded: the day's way, not the evening's, and indoors it does not leave (`0x4F0D44`, "Deciding" below); a stop of its roll leaves it in 0.0 ("The roll" below), and the standing action of the same update parts or wakes it again while it stands crowded, so that it rolls at every second tick until it walks off.

It goes dormant again as any awake creature does: farther than 1,500 along x or 1,000 along y at its next update, by its behaviour's far dormancy, or at the end of what its behaviour does; standing crowded in the AI's state 0 again, it is woken again at its next run.
So a crowded creature farther than 1,500 along x or 1,000 along y, its model loaded, is woken or parted by its action and put dormant by its idle handler at every tick, its count held at −3 s, so that its own timer does not fire while that lasts.
**Seen** with pigs (the flags `0x10`) beside a held hero, whose look woke nothing (docs/re/evidence/ai.md, "Two pigs in one cell, the hero held"): two made on one cell were woken there from the AI's state 0.0 one tick apart, each took its stroll two ticks after its wake, both to the next cells, and stood dormant there alone; a pig alone on its cell was never woken so.

The flags come from `CreateNPC`'s tags (`0x2B` 8, `0x2E` `0x10`, `0x30` `0x20`, `0x2F` and `0x31` `0x40`, `0x32` `0x80`, `0x42` `0x400`, `0x43` `0x800`, `0x44` `0x1000`, `0x46` `0x4000`, `0x4C` `0x8000`, handled as 8; docs/02 §7.3), from the creature maker's lists of types for a peaceful creature made without flags, as `FillSector` makes them (a hostile one bit 0 alone), from the word of the `ReplaceSpawn` entry that changed a fill's run, `0x4000` of its `0x46` (docs/re/spawning.md, "`FillSector`"), and, for a creature that an `Enter` function made, from the rule of the word 0.

**The rule of the word 0** (`0x5444B5`–`0x5445D9`; **confirmed** by code, **seen** where marked) runs at every update that skips the idle handler's awake part, a dormant creature's too ("Dormant and awake", "The awake part's gate"), and asks, in this order:

- the flags word 0 exactly;
- an id above 16, no dialogue (`+0x245`) and none of the `+0x200` bits `0x40077C0`;
- not of the horses' class 4 (`0x4266F0`; the heroes' is `0x426650`), and not the type 1879;
- made while an `Enter` ran: `+0x2B8` bit `0x80`, which the creature maker sets on a creature it makes while an `Enter` runs (`0x481178`–`0x4811B7`), or `+0x14` bit `0x80000000`, which `CreateNPC` sets so (`0x484FE8`–`0x485022`).

Where all pass it writes the word: 1 where the local hero lives and the creature is hostile to it (`0x422820`, `0x423580`), else `0x20` for the class 6 (`0x426A30`), `0x10000000` for the jugglers (78, 79, 82, 104), else 8.
So it gives such a creature its first flags at its first update, and gives them again whenever its word falls to 0, as a turned creature's does at its effect's end ("Foes among the creatures").
**Seen**: a fill's soldier 279 whose effect 14 ended with its word 0 had the word 1 at its next update, 117 ms on, and shot at the hero within 0.5 s; 16 creatures about the hero took `0x20` in one tick (docs/re/evidence/ai.md, "Hostile goblins of the flags 0 after the effect 14, and a fill's soldier").
A word of other bits alone takes nothing by it, as `0x2000` of the tag `0x45`, `0x8000000` of `0x74` or `0x2000000` of `0x85`; nor does a creature made while no `Enter` ran, as one of an `Init` function or of the start script.

The bits `0x40077C0` are the hero's `0x40` (docs/re/motions.md), `0x100` and `0x200` of `CreateNPC`'s tag `0x1A`, `0x200` of its tags `0x70`, `0x71` and `0x72` and of `sdk_JOIN` too (`0x482510`), the traders' `0x1000`, `0x2000`, `0x4000` and `0x4000000` (below), and `0x80` and `0x400` (not read).
So the merchant of 50,40 and the novice with a dialogue keep no flags and stand on their floors all day (**seen**: the merchant's `+0x200` `0x8002000`, the novice's dialogue `0x3BF`).
A fill's critter is never without: it keeps the bit `0x1000000` of its constructor (docs/re/movement.md, "The objects in the way"), so that the rabbits' variants 592 and 593, on neither list below, take no behaviour and stand, parting as the crowded do (**seen**: their word `0x1000000` alone; one stood 32 s and took one step of a cell, another took one-cell steps within 2 cells with the hero beside it).
The creature maker (`0x480D40`) gives `0x40` to the types 512 and 567 to 570 (the wolves), 513, 589 and 590 (the crows), 514, 515 and 594 to 596 (the bats), 516 (the first rabbit; not its variants 592 and 593), 530 to 533 (the deer), 536 to 538 (the bears), 540 and 541 (the bulls), 543 and 545 (the wild boars), and `0x10` to 520 to 528 (the pigs and the cows), 544 (the sheep), 550 to 558 (the horses), 560 to 563, 565 and 566 (the chickens); `CreateNPC` writes the word of its tags over them (`0x4839F6`), so that its creatures without a tag keep none.
`Creature.pak`'s class 6 holds all these animals, wild and tame, and class 4 the horses ridden.
A creature of an `Init` function or of the start script without a tag keeps none and stands.
In the Seraphim's tree the `Enter` functions' `CreateNPC`s are mostly townsfolk (596 of `0x2B`, 570 of `0x42`), 166 guards, and animals (150 of `0x30`, 131 of `0x2E`, 26 of `0x32`, 5 of `0x2F`/`0x31`); the start's novices carry `0x42` or `0x2B`, its farmers `0x2B`, its pigs `0x2E`, its chicken and rabbit `0x30`.

### The flyers

Their code: `0x4EF150`, `0x4F75F0`, `0x5941A0`, `0x4EBCA0` and `0x4F7E10` (**confirmed** by code).
A type flies by its `Creature.pak` record's flags bit `0x01` (`0x426CF0`, through the `items.pak` record's `+0x1A`): the crows 513, 589 and 590, the giant fly 193 and the hornets 190, 335 and 336.
A creature flies while its flags word holds the bit `0x200000` (`+0x1F4`), which the network is told of (`0x54D760(0x11A)`).
- **Made flying.** The creature's constructor (`0x52DE40`) gives the bit to the hornets 190, 335 and 336 as it makes them (`0x52E2DC`; the bit `0x200000` of `+0x14` to the types 223 and 707 there), so that a fill's hornets fly from their making; `CreateNPC` writes the whole word from its tags (`0x4839F6`), so that a script's do not (**confirmed** by code).
- **Parting.** A creature of a flying type that parts (above, `0x544890`) on the ground (`+0x24` 0) takes the bit for its walk (`0x545D36`), an animal or not, in a dungeon too.
- **Taking off.** An animal of a flying type on the ground (`+0x24` 0), outside a dungeon's sector (`0x63D180`), takes off by its behaviour: on its stroll and its way home, wild or tame; a wild one fleeing from one nearer than 200 (`0x4F03A1`), a farm one stepping away from one nearer than 231 (`0x4F0953`).
  A wild flyer that flees walks rather than runs (`+0x1F8` 1, `0x4F039B`), on the ground where the one feared is 200 or farther.
  Taking off, it flies farther than it would run (`0x4F03CA`–`0x4F0451`): along each axis away from the one feared by five times a whole number at random between half and twice the distance along that axis, and on by 400 times that axis's distance over the whole distance (at least 1), that term's sign not taken, so that it always lies toward the axes' rising side; the run's draw across is not made.
  So `x' = ⌊x + 5·sx·R(⌊|dx|/2⌋, 2|dx|) + 400·|dx|/D⌋`, truncated toward 0 (`0x84A1F4`), `D` the whole distance held to at least 1, and so for y.
  The one feared 150 off along x on its falling side, a crow takes off to 775 to 1,900 beyond itself along x; on the rising side, 25 toward it to 1,100 away.
  The crows so circle the one they fear while it stays within 300, taking off again as they come down (**seen**: a crow beside the Seraphim in the starting garden flew about her, its flags word `0x1200040`, about four cells in 0.7 s; landed, it walked off on the ground from her five cells off, and took off once it was nearer than 200).
- **Aloft.** The moving action's speed (`0x4F75F0`) is 200, at the run's gait 2, whatever the type's speeds, by its pace like any other's, whoever ordered the move.
  Its cell test (`0x4EBCA0`) lets it onto a cell of the nibble 2 where a corner byte is below 2, as the Daemon's form of 1094, and through a closed trigger's door on the ground outside a dungeon; its step's test (`0x4F7E10`) is not stopped by the creatures in the cell.
  The creatures' update (`0x5941A0`) raises its model's root over the ground (`0x44D520(0, z)`): moving, below its height it climbs at 110 a second (`0x596AB7`), a whole step even past it, and at its height or above it is set at it (`0x59670E`); that height is 120 (`0x596600`), 60 for the Daemon's type 9, in the AI's state 4 with a target (`+0x104`) at most half the whole distance to it (`0x5370B0`, `SHR 1`), so that it comes down with the distance as it nears, and 0 for the bats 514, 515 and 594 to 596, whose clips fly; standing, it comes down at 110 a second (`0x598EAF`), and once that step reaches the ground it lands (`0x598FD2`–`0x59901E`, the bit cleared at `0x598FDD`): the bit cleared, the network told, its model set on the ground (`0x44D7B0`, `0x44D520(1, 0)`) and its idle clip played; the bats, the hornets and the Daemon's type 9 keep the bit (`0x598F71`–`0x598FCC`).
  The heights are in the units of the models' height; the hornets come down at 220 a second (`0x596C63`) where the bit is cleared as they move.
  Moving or coming down, a flyer plays the slot 179 (`*_FLY_LOOP`, `0x546ABF`; `0x5967C0`, `0x593320` with 0.125; standing, where its clip is not that already, `0x598F44`–`0x598F67`), but the hornets, which play their own.
- **In melee.** At each of its decisions in melee (`0x4E05DE`–`0x4E062F`), but in its sub-states 3 (its flight from the fight), 7 and 8 (its swoop, below), a flyer's bit is cleared and the network told; the hornets 190, 335 and 336 take it again at once, so that they fly through their fights.
  Its model is not set down then, as the pass's terror (below) and its death set it: moving above the ground without the bit, it comes down at 110 a second (`0x596B3D`, the hornets at 220, `0x596C63`) and is on the ground once that step reaches it (**confirmed** by code; standing alike, a **hypothesis**: the standing branch `0x599023` not read).
  **Seen**: docs/re/evidence/ai.md, "Hornets spawned beside the Gladiator".
- **Swooping** (the melee state's sub-states 7 and 8, the cases 7 and 8 of `0x4E0300`'s table at `0x4E4C8C`; **confirmed** by code and **seen** where marked).
  At a decision in melee the specials of the marks 2, `0x80` and `0x100` (`0x4D74F9`–`0x4D765B`) give a creature on the ground layer its flyer's bit, a bat always and another by a roll (below), and a flyer in neither sub-state then flies at its target: the action 1 to the target's place on the target's layer, at the gait 2 (1 for a type of the class 5, `0x426A80`), its `+0x259` the target's id, its `+0x129` 100 (the decisions it stands under the special mode, which it does not set), the sub-state 7, and the decision taken.
  The mark 2 reaches that code by the specials' table of the marks 1 to 10 (`0x4DB7E0`, its second entry `0x4D74F9`; the marks `0x80` and `0x100` by `0x4D74E0`–`0x4D74F3`), so that the types of the mark 2 swoop (**confirmed** by code and **seen**, below): the flight lizards 35, 57 to 59 and 96 to 98, the gargoyles 45, 60 to 62 and 68, and the harpies 47 and 70 (`0x43C540`), each taking its flyer's bit at a decision by the roll `rand() % 4` of 3 (`0x4D7504`–`0x4D7518`).
  The specials' dispatch (`0x4D51B1`, **confirmed** by code) takes the mark's whole word (`+0x25F`, `AND 0xFFFF`), its bits `0xF000` among them, and tests it by its value alone, a search of equalities: the values 1 to 10 by the table `0x4DB7E0` (the value less 1), `0x20` (`0x4D71A5`), `0x40` (`0x4D7660`), `0x80` and `0x100` (`0x4D74E0`–`0x4D74F3`: from a value between `0x21` and `0x1FD`, `0x40` taken away and a jump where nothing is left, again `0x40`, then `0x80`), `0x1FE` (`0x4D78E7`), `0x1FF` (`0x4D7FBA`), `0x208` (`0x4D7E5A`), `0x209` (`0x4D79E0`), `0x20A` (`0x4D8133`), `0x20B` to `0x210` by the table `0x4DB808`, `0x211` (`0x4D9674`), `0x212` to `0x21C` by the table `0x4DB820`, `0x400` (`0x4DB4B7`), `0x800` (`0x4DB7B6`) and `0x1000` (`0x4DB694`), every value above `0x20` reaching its case by the comparisons from `0x4D74AD` ("The dispatch and the common ground" below); any other value takes the default (`0x4D5F33`), no special.
  So the swoop's code is reached by the values 2, `0x80` and `0x100` alone, and no mark that merely holds the bit `0x80` or `0x100` reaches it:
  - the dark elves' and the elf magician's `0x1FF` (the types 133, 319 to 321 and 326, `0x43C540`) reach their own case (`0x4D7FBA`), which orders a weapon art of the Dark Elf's ("The other marks" below);
  - 701's `0x1FE` reaches its own (`0x4D78E7`), which orders the art 1001 or 1002 ("The other marks" below);
  - neither gives the flyer's bit, so the dark elves and 701 never take off or swoop;
  - a mark of a bit of `0xF000` beside `0x80` misses it as well: the distracting bat's `(mark & 0xF080) | 0x80` is `0x80` only while its mark holds none of those bits (**seen** 128, below).
  The other tests of the mark's bits `0x80` and `0x100` are no swoop's: the low byte's bit `0x80` of an attacker in the tail of the event 5's handler (`0x535B2A`, "Foes among the creatures"), which the marks `0x1FE` and `0x1FF` carry, and the bit `0x100` of the health's transfer to a master (`0x56F9EA`, docs/re/fight.md, "The rare effects"); the melee's decisions that clear a flyer's bit (`0x4E05DE`–`0x4E062F`), the pass and the turn (`0x4E24CC`–`0x4E2E8E`) and the behaviours' take-off (`0x4F03CA`–`0x4F0451`) read no mark (the client's reads of `+0x25F` and `+0x260` lie elsewhere).
  - 7, the pass (`0x4E24CC`–`0x4E2B7B`): within its band of its target (the two creatures' reach of `0x4DBC60` less 15) and at least 1 from it (`0x4E24E7`, the distance `0x5370B0` of the two places' whole units) it takes the sub-state 8, and, its clips' factor `+0x2C9` above the double 0.2 (`0x890DB0`, the test at `0x4E24EF`; at or below it the tick ends there), flies on to the point 350 beyond the target along the line from itself, its `+0x200` bit `0x800` cleared, and strikes the target once (`0x4EA3F0`); farther than its band, or on the target's own point (the distance 0), it flies at the target's place again, and strikes nothing.
    A hold's effect 15 sets that factor to its value (`0x5834BE`, `0x537160`), 0 for the plant cage's, and back to 1 as it ends (`0x587739`), so that a flyer that cages hold strikes no pass, and so takes no cages again, while they hold it.
    After that strike (`0x4E25E0`–`0x4E28A4`), where the target bears the effect 855 (`+0x2B7` bit `0x40` and `0x570ED0(855)` above 0, at `0x4E2616`), or else four pieces of set 41 on it make `rand() % 101` fall below `⌊20·D⌋` (`0x4E263D`; docs/re/sets.md's M16), the flyer stops what it does (`0x54E6D0(1, 0)`), loses its flyer's bit and is set on the ground (`0x44D520(1, 0)`), so that it stands.
    With 855 a second `rand() % 101` below its value (`0x4E26F1`) then makes ten plant cages 849 at the flyer's place, each with the spell 40's damage record at a third of the target's level (`0x4D2310(40)`, the level `+0x3FE`) and sent the FX event `0x49` with the target for their caster and the flyer for their target, as the spell 40's plant cage makes its cages (`0x526513`–`0x5265B8`), so that they hold the flyer by the effect 15 (docs/re/effects.md, "The plant cage": for the record's `v₀` times its factor where their caster is a hero, 3 s where it is a creature above the id 16).
    With set 41 alone the second roll is against 0, and no cage comes.
    Then, after each pass's strike whatever its target and its terror (`0x4E25FD`, `0x4E2660`, `0x4E26C3` and `0x4E270F` all come to `0x4E28A4`), an object 842 at the target's place sent the FX event `0x42` of the value 1002 at the target's neck: the green hit sparks (`0x4E28A4`–`0x4E2948`; **confirmed** by code; docs/re/effects.md, "The hit sparks").
    After the strike and its terror, its home (`+0x2B9`…`+0x2C5`, its sector's word, its place and its floor) becomes the place where it stands (`0x4E2B10`–`0x4E2B36`), so that each pass moves its home, the leash's too (docs/re/fight.md, "Melee: the AI's state 4").
  - 8, the turn (`0x4E2B80`–`0x4E2E8E`): nearer than 300 to its target and farther than 450 from its home, the place of its last pass's strike, in a straight line (or beyond ±32,000 along an axis), it flies to 350 from the target on its own side of it unless it moves already; else farther than 750 it flies at the target's place; else, the target dead or not hostile to it (`0x549080`, `0x548F60`), it leaves the fight; else, moving with its heading (`+0x70`, `+0x74`) turned more than about 37° from the target (the cosine below the double 0.8 of `0x890E80`), it flies to a point 300 off along its heading's two components mixed by the cosine and the sine of 0.05 (`0x4E2E11`–`0x4E2E6C`, the doubles `0x890F08` and `0x890E88`): the new direction's `x` is the heading's `x` times the cosine less its `y` times the sine, its `y` the heading's `x` times the cosine plus its `y` times the sine, made of the length 1, which is no turn of 0.05 rad but, for a heading not along the `y` axis, nearly the world's diagonal `x = y` on the side of the heading's `x` (**confirmed** by code and **seen**: the headings after a turn or two were (0.70, 0.70), (0.70, 0.71) and (−0.71, −0.71)); otherwise it takes the sub-state 7 again.
  The melee's decisions keep the flyer's bit in the two sub-states (above), and a swooping flyer struck by its foe may fall by the tail of the event 5's handler ("Foes among the creatures").
  No type has the marks `0x80` or `0x100` (`0x43C540`) and no script writes them, but the Vampiress's distracting bat 595 takes `0x80` as her art 1036 makes it (`(mark & 0xF080) | 0x80`, `0x5116A0`); her guarding bat 596 of 1037 takes `0x200` (`0x51092F`), and her blood bat 594 of 1035 takes `0x100` (`(mark & 0xF100) | 0x100`, `0x511FB4` to `0x511FCD`; **confirmed** by code), so that in a game of one player her distracting and blood bats swoop at her foes (the blood bat's **seen**: a bat 594 of the mark `0x100` took the sub-state 7 at a goblin that struck her and struck it 0.135 s after its strike, docs/re/arts.md, "The Vampiress's"), and the types of the mark 2 at the hero and her followers.
  **Seen**: docs/re/evidence/ai.md, "The Vampiress's bats swooping at goblins and Fetzers".
  - **Seen**: docs/re/evidence/ai.md, "A gargoyle's swoops at the standing Seraphim".
  - So a swooping flyer that comes to stand on its target's point strikes nothing, and one that stands a little off it strikes at every second tick, while its target stands; a target that moves takes it through its passes again.
- **Set down.** The pass's terror of its target's effect 855 or set 41 (above) and its death (`0x53E7C0`) clear the bit and set its model on the ground at once (`0x44D520(1, 0)`).
- **The shadow aloft** (**confirmed** by code; **seen**: crows aloft cast their shadows some 120 pixels right of them and 155 below at zoom 1, docs/re/drawing.md, "A flyer's shadow").
  The raise moves the model's position and its root alone (`0x44D520(0, z)`, `z` its height in the world, the ground's plus its height over it), while each call writes the object's `+0xF0` with the height of the ground (or its floor) under its place (`0x449950`, `0x44D56A`), and the update writes it so again (`0x596927`).
  The models' draw flattens the shadow onto the plane of `+0xF0` and the shadow dots lie on it, so that a flyer's shadow lies on the ground under it, each point moved by half its height over the ground up and to the right on the screen, and its dots on the ground straight under its root and feet (docs/re/drawing.md, "A flyer's shadow").
  A crow at its 120 so shows its shadow some 115 pixels right of it and 154 below it at zoom 1, nearing it as it comes down.
- Of the flying types only the crows have the slot 179 (`CROW_FLY_LOOP`); of the others the bats' model has it (`BATX_FLY_LOOP`), and so do those of the flight lizards, the gargoyles, the harpies and the clips `FDMN_` and `GHST_` (**confirmed** on the data, the motions' table; which types take each model, an **estimate** by the clips' names).
  Only the animals' behaviours take off: the giant fly takes the bit only as it parts and the hornets from their making (above); four more places give it (**confirmed** by code):
  - the melee state's flight of a wounded creature (`0x4E0300`, at `0x4E1271`–`0x4E1336`; it flees 700 from it, docs/re/fight.md, "Melee: the AI's state 4"): its sub-state 3, the one fled from at `+0x259`, the flags word's bit `0x200` set, `+0x200` bit `0x800` cleared and its clips' factor 1; on the ground (`+0x24` 0), a creature whose model has the slot 179 and whose type is no ghost (`Creature.pak` flags `0x20`, `0x43AD80`), outside a dungeon's sector (`0x63D180`), takes the bit and the network is told (`0x54D760(0x11A)`): every type whose model has the slot 179 and that is no ghost, the crows, the bats and the flyers of the mark 2 among them, which so fly their flight;
    the bats are no ghosts, their `Creature.pak` flags (`+6`, docs/02 §6.2) 0 for 514, 515 and 594 to 596, and the ghost's bit `0x20` is on 46, 63, 125, 126, 130, 222, 223, 597, 598, 706, 1249 and 6114 (**confirmed** on the data);
  - the dodge (docs/re/fight.md, "The dodge"), which ends on the ground in that flight's tail (`0x4E0E83`–`0x4E0EF4` into `0x4E1336`) and so gives the bit to the same types;
  - the fight's specials (`0x4D4E50`, `0x4D74F9`–`0x4D759D`), for the marks of the values 2, `0x80` and `0x100` on the ground, which the dispatch compares whole, not by their bits ("Swooping" above), on the ground floor (`+0x24` 0) alone: the bats 514, 515 and 594 to 596 always, in a dungeon too, a creature already flying alike, and another where `rand() % 4` is 3 outside a dungeon (`0x63D260`); the roll is drawn for each (`0x4D7504`); no type has the marks `0x80` and `0x100` (`0x43C540` gives none) and no script writes them (the tag `0x73`'s one value in the trees is 64), but the Vampiress's distracting bat 595 takes `0x80` and her blood bat 594 `0x100` as her arts 1036 and 1035 make them, so that it runs for those bats, which then swoop, and for the flight lizards, the gargoyles and the harpies of the mark 2 ("Swooping" above; **confirmed** by code and **seen**);
    its order: a creature off the ground floor takes the default, no swoop (`0x4D74F9`–`0x4D74FE`); `rand() % 4` is drawn for every other (`0x4D7504`);
    on a roll of 3 or for a bat, one already flying or a bat takes the bit at once (`0x4D7545`–`0x4D7571`), any other only outside a dungeon (`0x63D260` at `0x4D757F`); a creature not flying then takes the default (`0x4D75A2`), and one in the sub-state 7 too (`0x4D75AE`–`0x4D75B9`);
  - the effect 39 (`0x5838AC`), the values of the spell 47 (39 of 1, 10 of 30), which no class holds and no marked creature's special casts (no `0x2F` in `0x4D4E50`): none gives it.

## The townsfolk

The townsfolk are the creatures of the flags 8 and `0x400` (`CreateNPC`'s tags `0x2B` and `0x42`, `0x4C` as 8, and the `Enter` functions' creatures without flags that the first update does not pass over) and the jugglers of `0x10000000`; their branch of `0x4EF150` starts at `0x4F0A6A`.
Their timer's firing wakes those of the flags 8 and `0x400`, not the jugglers (`0x5394E2`, **confirmed** by code; "Dormant and awake").
Most of what they do ends in the AI's state 0, and they decide again at that firing or when the hero's look wakes them, every 0.3 s within its range while the hero's AI's state is 0 ("The hero's AI's state at the looks").

### Range, dialogue and the far ones

- One with a dialogue keeps still: its talk (`0x549920`) and its own dialogue (`+0x245`) both above 0, the branch returns at once, its AI's sub-state 0 (`0x4F0A6A`–`0x4F0A81`, `0x4F00BB`), before every other test of the branch.
  So it never goes dormant by its distance nor is put into a house at dusk; it stands in the AI's state 2 and runs the branch again at each tick.
  Its standing action (`0x544890`, at `0x5464C4`–`0x546565`; **confirmed** by code) turns it at once to the local hero's place at each of its runs (`0x603E30`, `0x44DD90` with the vector to the hero), with no range, where its id is above 16, its dialogue `+0x245` is from 1 to 99,999 (not the stables' and the trader's stamps), its type is no horse (`0x4266F0`, the class 4) and it is in the world's cells (`+0x14` bit 2 clear).
  One of the behaviours' flags `0x1006DCF8` in the AI's state 0 whose cell is crowded is woken instead and turns at its next run ("The crowded wake" above).
  **Seen**: docs/re/evidence/ai.md, "The chapel's novice facing the hero".
- Farther from the hero than 600 times the camera's zoom (`0x611400` at `0x4F0AA4`, the world view's `+0xB60`, 0.5 to 2; the float 600 at `0x891028`, the product at `0x4F0AC9`: 300 at the zoom 0.5, 1,200 at 2), in a straight line, it goes dormant (`0x4F0A87`–`0x4F0AD6`), its timer by the distance over 250 ("The peaceful creatures' behaviours", "A behaviour's far dormancy").
  The distance is `0x5370B0`'s rounded root to the local hero (`0x4F0AB8`); within the range the branch goes on to its danger (`0x4F0BDA`), beyond it to the dusk's put (`0x4F0ADC`).
  At dusk or by night, one on the ground is first put into a house there: from the nearest door within 1,500 of it (`0x4EEFA0`), 15 tries of a cell 2 to 9 cells away along each axis, either way, that a building covers (`0x6354D0`) and that it may stand on; the try farthest from the door wins, and it stands there on the building's ground floor.
  Nothing brings it out at dawn but its own day's way below, near the hero.

### Danger and the Daemon

- It is in danger when a creature of the hero's list of hostiles (`0xAD3CE0`, which the hero's look fills) is within 800 of it, the nearest such its threat, or when the nearest of that list fights, its threat then the fight's target (`0x4F0BDA`–`0x4F0C74`, the 800 at `0x4F0BFB`).
  The test runs only for a townsperson within the hero's range (`0x4F0AD6`, above; **confirmed**); **seen** at the zoom 2: two townsfolk 7 and 14 cells from a goblin warrior 30 cells from the hero ran 700 from it along the line (docs/re/evidence/ai.md, "Townsfolk in danger from a far goblin at the zoom 2").
- **The Daemon near** (**confirmed** by code): the local hero (`0x603E30`) is of the type 9, the Daemon (its `+0x10`, `0x4F0C4F`), and its rounded straight distance (`0x5370B0`) is below 500 (`0x4F0C2E`), whatever the count below (`0x4F0C5B`).
  The test comes after the hostiles' and, as they do, runs only within the hero's range, so that at the zoom 0.5, whose range is 300, the Daemon is near only within 300.
- **The count** is the hero's word `+0x2CF`, the number of its quests' rewards (`Gewinn`'s; docs/re/netscript.md, "The rewards: `AddExp`, `AddGold` and `Gewinn`"), raised by one at each `Gewinn` (`0x4AC940` at `0x4ACBB7`), beside `+0x2CD` (`0x4ACBBE`) (**confirmed** by code).
  It lies among the 253 bytes from `+0x1F0` that the creature's record keeps (docs/re/saves.md, "A creature's record"), so that a save and its load keep it; a record of a version below 23 clears it with `+0x2CD` (`0x54B686`, `0x54B8B2`).
  The hero's file holds that record too (its creature `0xC7`, docs/02 §9), so that an exported hero brings its count into the game it is imported into.
  A scan of the image for the displacement finds no other writer, and no reader but the two below (`0x4F0C65`, `0x4F0DEE`).
- With the Daemon near and the count below 25 (`0x4F0C65`, unsigned), it is in danger too (`0x4F0C6F`), and the test of the nearest hostile's fight is passed over (`0x4F0C74`): this danger names no threat of its own, the threat staying the nearest hostile within 800, or none (**confirmed** by code).
  With the count 25 or more the Daemon near puts it in no danger, and the test of the fight runs as without her (`0x4F0C79`).
- In danger a townsperson not running (its gait `+0x1F8` not 2) drops what it does but deciding, going in and arriving at a door (the sub-states 0, 7 and 2): its sub-state becomes 0, so that it decides in the same tick (`0x4F0D1A`–`0x4F0D3B`, **confirmed** by code); the Daemon near alone drops nothing.
- The danger is a flag of the tick, read by these steps of the branch, none of which reads the Daemon near (**confirmed** by code, every read of the flag in `0x4F0A6A`–`0x4F46D2`):

  | Where | In danger | Out of danger |
  |---|---|---|
  | deciding (`0x4F0D90`) | the evening's way at any hour | without the Daemon near, the day's way by day |
  | the evening's way (`0x4F0F72`) | the doing `+0x261` 8 | 7 |
  | its way indoors from outdoors (`0x4F0F7F`) | never | in two ticks of seven, `rand() % 7` above 4 |
  | outdoors, before the door's search (`0x4F1037`) | the doing 10 | 9 |
  | every walk of the evening's way and of going in (`0x4F138D`, `0x4F1691`, `0x4F17B7`, `0x4F396D`, `0x4F3B61`, `0x4F3BD5`) | the gait 2, a run | 1, a walk |
  | the walk without a door (`0x4F17BD`) | away from its threat where it has one, the doing 12 (`0x4F1875`) | to a point about itself, the doing 11 (`0x4F2FEB`) |
  | the day's way's leaving (`0x4F1B23`) | refused | in five ticks of seven |

  The day's way's test never finds danger: deciding hands that way a free cell only out of danger, and on a cell not free the way rolls before the test (`0x4F1B0F`).
- The Daemon near is read by deciding alone (`0x4F0D96`, `0x4F0DA2`), which then draws the onlookers' rolls below (**confirmed** by code).
  So before a Daemon whose count is 25 or more a townsperson takes the evening's way as out of danger: the doings 7, 9 and 11, the way indoors in two ticks of seven, every walk at the gait 1, and what it does kept until its sub-state is 0.

**The onlookers' lines** (**confirmed** by code).
Deciding with the Daemon near draws `rand() % 3` (`0x4F0DAC`): on 1 or 2 it takes the evening's way at once, with no line.
On 0 it reads the count again (`0x4F0DC1`–`0x4F0DF5`; 0 for a hero not the Daemon, which the tick's test has ruled out) and, by it, shows a line of text over itself or none:

| The count | A second roll (`rand() % 3`) | The line: its colour and its keys | Then |
|---|---|---|---|
| below 25 | none | always: red, `0xFFFF3030`, `DaeAh1` to `DaeAh6` (`0x4F0EA0`–`0x4F0F53`) | the evening's way, in danger |
| 25 to 49 | `0x4F13B1`: 0 shows none | on 1 or 2: yellow, `0xFFFFFF30`, `DaeAh1a` to `DaeAh6a` (`0x4F13C6`–`0x4F1476`) | the evening's way |
| 50 or more | `0x4F1486`: 0 shows none and takes the evening's way | on 1 or 2: green, `0xFF30FF30`, `DaeAh1b` to `DaeAh6b` (`0x4F149B`–`0x4F154B`) | the walk up, below |

- The key is the `n`-th of its row's six, `n = rand() % 6 + 1`, drawn after the second roll (`0x4F0EA0`, `0x4F13C6`, `0x4F149B`; the keys' strings at `0x9557E0`–`0x95580F`, `0x9557B0`–`0x9557DF` and `0x955780`–`0x9557AF`).
- The line is the event of the kind 6 ("The lines over the creatures"): its colour opaque, the townsperson's own place (`+0x1C`, `+0x20`), the key's text (its id with bit 31 by the text manager, `0x6725E0` and `0x672740`; 0 for a key with no text), the value 0 and `+0x1C` 0, so that it shows the text alone from the usual start.
  The eighteen keys all name texts of `global.res` (**confirmed** on the data by `tools/analysis/formats/global_res_hash.py`).
- So in each decision with the Daemon near: below 25 a red line in one of three and the evening's way in danger every time; 25 to 49 a yellow line in two of nine and the evening's way every time; 50 or more a green line and the walk up in two of nine, the evening's way in the other seven.
- **The walk up** (`0x4F1556`–`0x4F1627`) follows the green line in place of the evening's way, no torch and no door: to the Daemon's place (`+0x1C`, `+0x20`) plus `s·(50 + rand() % 101)` along each axis, `s` −1 where a further `rand()` is odd and +1 where it is even, drawn as x's size, x's sign, y's size, y's sign.
  It walks there at the gait 1 (`+0x1F8`), the action 1 in its sub-state 0, in the walk's mode 0 (`+0x164`), on the Daemon's floor (her `+0x24` into `+0x160`), its AI's state and sub-state 0 (`+0xFC`, `+0xFE`), its doing `+0x261` left as it was.
  So its point lies in one of the four squares 50 to 150 off her along both axes, 71 to 212 from her, each square alike.
  In the AI's state 0 it walks on dormant and decides again once woken ("Dormant and awake"), by the hero's look or its timer, by the rolls above while the Daemon is near.
  **Hypothesis**, by the code, not seen: so the walk up lasts about until the hero's next look, at most 0.3 s on while her AI's state is 0, and then gives way to the evening's way in seven of nine decisions.

### Deciding

Deciding (its sub-state `+0xFE` 0, `0x4F0D66`; **confirmed** by code):

- on a cell that is not free (`0x54FCB0`), the day's way;
- on a free one with the Daemon near, the onlookers' rolls ("Danger and the Daemon" above), whatever the hour and the danger (`0x4F0D96`, `0x4F0DA2`);
- else, at dusk, by night or in danger, the evening's way, and the day's way otherwise (`0x4F0D70`–`0x4F0D9A`).

So before the Daemon a townsperson takes the evening's way by day too, but in the decisions of the walk up.

- The evening's way (`0x4F0F5E`: `+0x261` 8 in danger, 7 else), outdoors, in danger or in five ticks of seven (out of danger `rand() % 7` above 4 takes the way indoors, `0x4F0F83`–`0x4F0F93`; the torch's test follows, `0x4F0FA8`):
  - by night (not at dusk), in the single player's game, with its left hand empty and not of the types 71 or 512 to 600 or class 6, it takes a torch (`TORCH_SMALL_ON`, type `0x1600`, slot 12; any odd id or not);
  - its doing becomes 10 in danger, 9 else (`0x4F1037`), and it seeks the nearest door (`0x4EE300` at `0x4F1056`, "Houses and doors" below), leaving out the one that `+0x124` names ("The door left out" below), and takes it only within 1,500 of itself, a test of the way's own on `0x5370B0`'s rounded straight distance (`0x4F1063`–`0x4F106D`);
  - every walk the way orders takes the gait 1, or 2 in danger, by the danger of the tick that orders it: the walks toward the door, to its outer and its inner point, and the walk without a door (`0x4F1691`, `0x4F138D`, `0x4F396D`, `0x4F17B7`);
  - farther than 350 from the door it clears `+0x124` (`0x4F16A5`) and walks to the door's outer point (`0x43B290` with the flag 1) on the ground (`+0x160` 0), its sub-state 1, which decides again once it stands (`0x4F333D`);
    farther than 1,000 it walks instead 700 toward the door and `rand() % 301 − 150` more along each axis (`0x4F16B1`–`0x4F173E`);
  - within 350 it writes the door's id into `+0x124` (`0x4F10B1`), sends a closed door the event `0x21` with its own id (`0x4F10CE`), which the door handles at once, and reads the trigger's state again (`0x4F1317`–`0x4F132B`);
    still closed, as for a key that the hero lacks (docs/re/fight.md, "Doors in the way"), its tick ends in the sub-state 0, so that its next decision leaves that door out;
    open, it walks to the door's outer point (the flag 1) on the building's floor (`+0x160` 1), its sub-state 7 (`0x4F1331`–`0x4F139A`);
  - the sub-state 7 (`0x4F37F2`) waits for no arrival: the AI's state 2 runs the branch at every tick whatever the townsperson's action (`0x4EE030`), and at its next run the sub-state 7 sends the door the event `0x21` again if it is closed;
    it then walks to the door's inner point (`0x43B290` with the flag 0) on the building's floor, its sub-state 2 ("Going in" below), so that the walk to the outer point lasts one tick of the AI's state 2;
    with `+0x124` 0 or 1, or naming no object of a door's type, the sub-state 7 takes the AI's state 0 instead (`0x4F363D`);
  - without a door it walks on the ground, its sub-state 1, to a point `rand() % 801 − 400` from itself along each axis, or, in danger with a threat at a distance above 0, 700 away from the threat along the line and `rand() % 201 − 100` more along each axis (`0x4F1749`–`0x4F186F`);
    its doing becomes 12 in danger (`0x4F1875`), 11 else (`0x4F2FEB`);
    in danger with no threat, as from the Daemon alone, the threat's id 0 finds no object (`0x5FE000`, `0x4F17D9`), so that it runs to the point about itself.
- The evening's way indoors (`0x4F1883`, where a creature on the first floor, `+0x24` 1, goes at once), or outdoors in two ticks of seven out of danger: it puts away what its left hand holds unless it is night outdoors (any item, not only a torch), and in 46 ticks of 101 walks to the farthest of 15 cells 2 to 9 cells from it under a building, on its floor.
- The day's way (`0x4F1AB9`): outdoors by day, or indoors, it puts away what its left hand holds; indoors, out of danger, on a free cell, in five ticks of seven it leaves: through its door (`+0x124`, "The door left out" below), or the nearest, opened if closed, to the first of 15 cells within 4 or 5 of the door's cell outside the buildings; otherwise, standing, it rolls.

### The roll

`rand() % 26` (`% 41` in a network game) at `0x4F22F0`; a juggler of `0x10000000` always rolls 9, the jugglers' types 78, 79, 82 and 104 in one case of six, any other 9 counts as 10, and a child always rolls 20.

- 0: it takes the nearest human creature for its partner (below) and follows it.
- 1: it walks to the nearest farm or wild animal of the 3 × 3 sectors (`0x4EE4E0`), and stays by it for 0 to 2 ticks.
- 2: it takes a partner as for 0 and walks home.
- 3: it walks home.
- 4, 6, 7: it goes into the nearest house (below).
- 5, 8: one of `0x400`, and one of 8 in one case of three, visits a trader: the nearest creature of the 3 × 3 sectors whose `+0x200` has the bits `0x1000` (the smiths, `CreateNPC`'s tag `0x23`), `0x2000` (the merchants, `0x24`), `0x4000` (the wizards, `0x25`) or `0x4000000` (`0x64`), the second nearest if within 800 (`0x4EE660`); it walks to within 150 of it, plays its slot 177 (`*_TALK_A`) once and goes into a house.
  In the other two cases of three one of 8 looks for a field (`SetRG`'s regions of kind 1, `0xAAD2C8`, three in each tree, at the start's farmland) to work along it; the measure of the field's distance takes its cells for world units (`0x4B2350`), finds none, and it rolls again at the next tick: the branch is dead.
- 9: a juggler plays (below).
- 10 to 25: it stops, in its idle; standing within 24 of a door's point, it walks off to a point within 250 of itself, its doing 27, and as its walk takes the sub-state 12 of a trader's visit (`0x4F3326`), it then plays its `*_TALK_A` once and goes into a house (**confirmed** by code).

So an ordinary townsperson: in 26 rolls one partner, one animal, one partner and home, one home, three houses, two traders (one of 8 rolls again instead in two cases of three), and 17 stops.

### Houses and doors

- The doors are the objects of the category 10 (`items.pak` 5650 to 5766, `Door_*`), which the `Enter` functions' `CreateObj` makes and the script manager keeps by sector (`0xAB4490`).
- **The nearest door** (`0x4EE300`, a `cdecl` of a sector, a place and a floor, the creature's `+0x18` to `+0x24`, and an id to leave out) is the nearest to that place in a straight line, its root rounded to the nearest integer, of the doors in the script manager's lists of the 3 × 3 sectors about it, ties to the first found:
  - its own sector's list first: the nearest there is taken at once where it lies below 300 (`0x4EE4AE`–`0x4EE4C1`);
  - else the nearest of the nine lists, its own sector's kept among them and then the eight of `0x634840` in their order, below 10,000 (the first best, `0x4EE320`); none, 0;
  - a door counts alike in both passes: not the id left out, its object found (`0x5FE000`), of a type of the category 10 (`0x428130`), with a trigger (`+0x34`, `0x634150`) whose state (`+0x0A`) lacks bit 15, the bar that keeps a door from opening (`0x415F00`);
    and on the creature's floor (`+0x24`), or on the other of the ground and the first floor where the creature stands on one of them;
  - a sector's list of more than 1,000 is emptied rather than read, a guard (`0x4EE38B`).
  Bit 0 of the trigger's state (`0x4FC8D0` reads the state) is open, and the event `0x21` to the door turns it (its handler `0x44BCD0`, docs/re/fight.md, "Doors in the way").
- The search has no bound but the 10,000; its callers bring their own:

  | Caller | Where | Leaves out | Takes the door |
  |---|---|---|---|
  | `0x4F1056` | the evening's way, outdoors | `+0x124` | within 1,500 (`0x5370B0`, `0x4F1068`) |
  | `0x4F39AD` | going in, the sub-state 8 | `+0x124` | within 1,500 (`0x4F39BF`) |
  | `0x4F36B7` | another door, the sub-state 5, where `+0x124` names a door | `+0x124` | farther than 150 (`0x4F36D1`), a way found to it |
  | `0x4F1B79` | the day's way's leaving, with `+0x124` 0 | none | at any distance |
  | `0x4F324A` | the roll's stop, 10 to 25 | none | where its point on the creature's side lies within 24 (`0x4B2350`) |
  | `0x4EEFCB` | the dusk's put into a house (`0x4EEFA0`) | none | within 1,500 (`0x5370B0`) |

- **The door left out** is the creature's `+0x124`, a field that the townsfolk's ways share with the moving action's retry and with the AI's states 1, 6 and 11:

  | Address | Where | Writes |
  |---|---|---|
  | `0x4F10B1`, `0x4F3A09` | the evening's way and the sub-state 8, a door within 350 | the door's id, before the door is opened |
  | `0x4F16A5`, `0x4F3BEB` | the same, a door farther than 350 | 0 |
  | `0x4F1E12` | the day's way's leaving, with `+0x124` 0 | the nearest door's id, the door opened first if closed |
  | `0x4F1E1D` | the same, the nearest door's object not found | 1 |
  | `0x4F348C` | the sub-state 2 on a building's floor, `+0x124` naming a door | 0, after the event `0x21` to the door if it is open |
  | `0x4F35EF` | the sub-state 3 on the ground, likewise | 0, likewise |
  | `0x4F24B7` | the roll's 1 | the animal's id |
  | `0x4F53CE` | the moving action in the AI's states 2 and 4, no way found and `+0x124` 0 | 1, its one try more (docs/re/movement.md, "Searching again") |
  | `0x4F56C6` | the moving action giving its walk up, outside the casters' band | 0 |
  | `0x53D0AE`, `0x53D58C` | the AI's state 1 at a creature | a count of its stands, raised at each; 0 once, above 3 (`0x53D4A9`), it orders that creature to a point within 50 of its own (the event 4) |
  | `0x5302BB` | an order of the AI's state 6 or 11 | 0 |

  So a door stays left out from the tick the townsperson comes within 350 of it until the next of these writes: chiefly its walk toward a door farther than 350, its arrival on a building's floor or on the ground (the sub-states 2 and 3), or a walk that the moving action gives up.
  A walk that finds no way while `+0x124` names a door takes no try more: the moving action takes the id for its retry's mark, gives the walk up and clears it (`0x4F53C2`, `0x4F56C6`).
  The day's way's leaving takes for its door whatever object a `+0x124` other than 0 and 1 names, at any distance and of any type (`0x4F1E2C`, `0x4F20C1`); 1 leaves it with no door.
- Each door's type has an outer and an inner point (`0x43B290`): offsets in world units added to the door's position, its `0x04` cell's centre (docs/02 §7.3).
  For 50 types the call's flag picks one of a pair, the inner point for a creature on a building's floor and the outer for one on the ground (`0x53A170` passes whether the creature's floor byte, `+0x24`, is 0, and the creature's place less the door's, which the call turns into the point's offsets; **confirmed** by code).
  For 44, the doors of the dungeons, the prisons, the dwarves, the gates, the fences, the cage, two castles' gates and one of `Door_NeuHof01`'s types, the call gives of two points the one nearer the creature.
  **Seen**: docs/re/evidence/ai.md, "The hero's points at the dungeon door 1383 of 58,1".
  The townsfolk's ways hand the call no place of the creature's: its two words are locals that their path leaves unwritten (`0x4F1339`, `0x4F1634`, `0x4F3270`, `0x4F3914`, `0x4F3B0D`, `0x4F3B6F`), so that at a door of these 44 types the point a townsperson takes rests on what the words hold (**hypothesis**: by the code, not seen).
  The other 23 types fall to a default that the client logs, 6 of them placed (48 doors, most of them the palisades').
  Over the 117 types the offsets' components reach 175 (median 67), and the points lie 53 to 218 from the door's position (median 110).
- The client's points against the doors (docs/02 §5.7), compared as a range and not copied (docs/08 §3): at the 470 houses' doors whose types give a pair (one of them by the default), the inner point lies 29 to 98 units onto the floor's side of the door's cell's centre and the outer 40 to 105 onto the ground's, from the 10th to the 90th percentile (medians 54 and 71).
  Along the heading's direction the inner lies −39 to +28 from the cell's centre (median −3), and the outer −52 to +11 (median −34).
  The inner stands on the building's floor at 467 of them and the outer on the ground at 453.
  At the other 595 doors of the types of two points, these lie on opposite sides of the leaf at 520, 41 to 129 from the door's cell's centre across it (median 68).
- **Going in** (the roll's 4, 6 and 7 at `0x4F25FA`, and the end of a trader's visit at `0x4F3E4E`) runs the sub-states 8, 9, 7 and 2:
  - the sub-state 8 (`0x4F3988`) seeks the door as the evening's way does, leaving out `+0x124` and within 1,500 (`0x4F39AD`–`0x4F39CC`), and without one takes the AI's state 0 (`0x4F3C8C`);
    farther than 350 it walks as that way does, its gait 1 or 2 in danger, but in the sub-state 9 (`0x4F3B6C`–`0x4F3C87`), which seeks again once it stands (`0x4F3CA6`); within 350 it takes that way's steps up to the sub-state 7 (`0x4F39FF`–`0x4F3B67`);
  - the sub-state 2 (`0x4F3356`): once on a building's floor (`+0x24` above 0) it takes the AI's state 0 and, where `+0x124` names a door, sends that door the event `0x21` if it is open, to close it, and clears `+0x124` (`0x4F348C`);
    an open door that a hero marked ignores the event (docs/re/fight.md, "Doors in the way"); on the ground with its walk over, the sub-state 5 (`0x4F34AD`);
  - the sub-state 5 (`0x4F3650`), where `+0x124` names a door: the nearest other door farther than 150 that a way reaches on the ground (`0x4F7710`, a second try `R(0, 100) − 50` off along each axis), to whose own place it walks in the sub-state 1 at the gait it has (`0x4F37A6`–`0x4F37E4`); with no such door the AI's state 0, and with `+0x124` naming none the sub-state 0.
- **Leaving** (the sub-state 3, `0x4F34B9`): once on the ground it takes the AI's state 0 and, where `+0x124` names a door, closes it as the sub-state 2 does and clears `+0x124` (`0x4F35EF`); on a floor, once it stands, the sub-state 0.
- **No door-flapping guard** (**confirmed** by code): townsfolk send `cEvent_object` `0x21` through `sdk_SACRED_KERNEL_RECV` (`0x8092F0`) with delay 0, which dispatches synchronously to `0x44BCD0` and flips trigger `+0x0A` bit 0 immediately.
  Each open site (`0x4F10CE`, `0x4F1BC5`, `0x4F1E6B`, sub-states 7 and 8) tests `(state & 1) == 0` first, and each close site (sub-states 2 and 3, `0x4F3356` and `0x4F34B9`) tests `(state & 1) != 0` once on arrival and clears `+0x124`.
  Nothing coordinates two townsfolk crossing the same doorway, and ordinary doors have no cooldown or lock (docs/re/fight.md, "Doors in the way"), so a townsperson arriving in sub-state 2 or 3 right after another opened an unmarked door closes it at once.

### Partners

- A partner (`+0x251`) is the nearest creature of the 3 × 3 sectors, at any distance, of class 3 (`Creature.pak`), not of the heroes' kind, other than itself and its last partner (`+0x24D`; `0x4EE9C0`).
- Following (the flag 4, `0x4EF150(4)`) runs only while the creature stands: the AI's state 2 passes it on while its action `+0x150` is 0, and gives a moving one the AI's state 0 instead (`0x4EE0BD`–`0x4EE0DD`).
  Its steps, in this order (**confirmed** by code):
  1. it sets its doing `+0x261` to 1 (`0x4EF188`);
  2. a child (`0x43F670`) of the townsfolk's flag 8 forgets its partner (`+0x251` −1, the flag 4 cleared, `+0x24D` kept) and ends its tick where the local hero's cell (`0x634AF0`) lacks the settlement's ground (`+0x1E & 2`, docs/02 §5.2), unless the hero's list of followers (`+0x39C`) names it (`0x4EF191`–`0x4EF29D`);
     the test's two other words, exactly `0x400` or exactly `0x10000000`, cannot hold with the flag 4 set;
  3. with the local hero farther than 1,500 it goes dormant, but for a follower whose partner is the local hero and that is no child (`0x43F670` at `0x4EF2D9`), which is put near it (`0x4EBF20` at `0x4EF2E8`; "Followers" below) and goes on;
     the test takes `0x5370B0`'s rounded distance to the local hero (`0x4EF2A2`–`0x4EF2E8`, the 1,500 at `0x4EF2B7`);
     dormant (`0x4EF3BC`), a follower takes the AI's state and sub-state 0, its standing clip (`0x5467A0`, `0x593320`) and its timer's count by the distance over 250 ("A behaviour's far dormancy"), and keeps its partner, a child following the hero among them;
  4. its partner's id looked up (`0x5FE000`) and taken as a creature (`__RTDynamicCast`, `0x84A961`; `0x4EF318`–`0x4EF343`), where that finds none it takes the AI's state 0.0 and its standing clip and ends its tick (`0x4F40A3`), its partner and its flag 4 kept ("The partner's lookup" below);
     else `d` below is `0x5370B0`'s rounded root from it to its partner (`0x4EF34F`);
  5. the danger, which may end the tick (below);
  6. a healer's cast ("The scripts' hired followers", the behaviour's item 5), which passes over the follow to the meeting's test;
  7. the follow, only where its action's sub-state `+0x152` is below 100 (`0x4EF4BD`): nearer than 150 the step-off, farther than 900 the forgetting, farther than 240 the walk, from 150 to 240 nothing (below);
  8. the meeting's test (below).
- **The partner's lookup** reads the id's slot of the object manager's table, and the creature keeps no stamp beside the id (docs/re/objects.md, "The objects' table"; **confirmed** by code, not seen):
  - the slot answers whatever object it holds, a destroyed one (`+0x14` bit `0x10`) among them, until the maker gives it to a new object, after at least 127 others in a game of one player;
  - so a partner dead is found as its corpse, and one destroyed, by its body's end or by its sector's exit, at the place its object last held, out of the world;
  - a partner that its sector's exit spares, an `Init`'s creature, is found where it stands off the timer (docs/re/spawning.md, "The sectors' functions");
  - a slot given to a new creature makes that creature the partner, whatever its type, side or place, and the follow goes on after it;
  - a slot given to an object that is no creature finds nothing, step 4's end.
- **A partner not found** leaves its follower standing, its own behaviour never run (**confirmed** by code, not seen):
  - the AI's state 0 gives a standing creature of the bits `0x104` the state 2 at its next tick, dormant or awake (`0x542CAE`, `0x5444B5`–`0x5445DF`, `0x5445E6`–`0x5446C9`);
  - that handler looks the partner up without the cast, and holds the creature in the state 0 for the tick where the slot's object, a creature or not, stands 150 to 240 from it;
  - the state 2 runs the flag 4 first, before the townsfolk's own flags (`0x4EE0B3`–`0x4EE0CC`), and the follow finds nothing again;
  - so the creature stands in its standing clip, in the AI's states 0 and 2 by turns, as long as its partner's id finds no creature;
  - nothing that it does by itself clears its flag 4 or `+0x251` meanwhile: the idle action and the AI's state 2 write neither, and each store that clears them (below) needs a walk, a creature at that id, its death, a master's list or a script.
  The stores of −1 at `+0x251` (a scan of the executable's stores at the displacement), each clearing the flag 4 too:

  | Address | Where |
  |---|---|
  | `0x4EF28B`, `0x4EF6CF`, `0x4EF94F` | the follow's forgettings: the child off a settlement's ground, beyond 900, the meeting's test |
  | `0x4FC4E7` | the meeting |
  | `0x4F56E0` | the moving action giving its walk up, for a partner of an id above 16 and a word of `0x1006DCF8` |
  | `0x4F63C5` | the moving action of a child on a cell off a settlement's ground and not in the local hero's list, sent home |
  | `0x53AF22` | the AI's state 1 of the creature that it follows, going to it (`0x53AEFE`–`0x53AF22`) |
  | `0x53F7EE`, `0x53FAAD` | its own death (`0x53ECA0`) |
  | `0x54D3DC` | its dismissal from its master's list (`0x54D380`) |
  | `0x52E735`, `0x52EAA1`, `0x530360` | the event `0x10B` without a master, the scripts' letting go |
  | `0x47234E` | a quest's release (`0x471790`) |
  | `0x463E3F` | the scripts' removal of the creature (`0x463A70`) |

  So such a follower takes its own behaviour up again only where its partner's slot is given to a creature, which it then follows, where it dies, where a script lets it go, removes it or writes its flags word, or where its sector's exit destroys it, an `Enter`'s creature, which that sector's next `Enter` makes anew with no partner.
- **The danger** (`0x4EF356`–`0x4EF455`) holds where one of two holds:
  - the local hero's list of hostiles holds one or more (`0xAD3BC8` above 0) and its first, the nearest, lies below 300 from that hero (`0xAD3CE4`), whoever the partner is and wherever the follower stands;
    the list and its distances are the hero's look's, every 0.3 s, each the rounded root of `0x4B2710` from the hero (`0x547070`; docs/re/motions.md, "The fight stance");
  - its partner fights: in the AI's state 4 or 8 its `+0x104` is not 0, else in the action 3 or 5 or the AI's state 11 or 6 its `+0x158` is not 0 (`0x4EF373`–`0x4EF455`), any value counting, whether it names a creature or not;
    a partner in the AI's state 4 or 8 with 0 at `+0x104` is not tested by its action;
    a hero partner is tested by the same fields, her states as she fights told in "The hero's AI's state at the looks".
- In danger a healer (`+0x2B6` 7) goes on as out of it (`0x4EF457`).
  Another, its partner farther than 500 (`0x5370B0` from the partner to it, the same root, `0x4EF466`), takes the AI's state 0.0 and ends its tick (`0x4F363D`): no follow, no forgetting, no meeting; standing, it has no walk to stop, and none is ordered.
  Within 500 it is ordered off (`0x539F60(0)`, at `0x4EF479`) and goes on to the follow as out of danger.
- **The order off** (`0x539F60` with no point; "Foes among the creatures"):
  - it runs from its partner where that is a player (an id from 1 to 16; `0x539FBA`–`0x539FD0`), else from itself, its own fight's test failing in the AI's state 2;
  - the walk (`+0x150` 1, `+0x152` 0) at the run (`+0x1F8` 2), to 700 beyond the follower along the line from the one it runs from where that one stands 10 to 1,000 off, else to `rand() % 801 − 400` along each axis from itself, on that one's floor, in the mode 0 (`+0x164`);
  - it sets the stop mode `+0x174` to 0, clears `+0x200` bit `0x800`, sets `+0x210` to 1.0, and writes the one it runs from as its step's goal (`+0x259`);
  - a follower of a partner of an id above 16 takes the AI's state 4 and its sub-state 3 too, which the melee state turns at its next tick, before it steps, into the AI's state 0.0 and the action 0 in its sub-state 1 where it has no living target at `+0x104` ("Foes among the creatures", "What the order comes to").
- So in danger within 500 (**confirmed** by code, not seen):
  - the step-off and the walk overwrite the order's point, floor, mode, gait, action and sub-state; its stop mode 0, the bit `0x800` cleared and `+0x210` stay, and for the step-off `+0x259` too (the walk's start writes the partner there, `0x4F51E6`);
  - from 150 to 240, where the follow orders nothing, the order stands and the follower runs off, but from 150 to 200 for a creature of the meeting's test, whose meeting stops it (below);
  - a follower of a partner of an id above 16 stands whatever was ordered, stopped at its next tick, unless no step-off point is found, which takes it out of the state 4 (below);
  - a follower of a player keeps its AI's state 2 and runs off or follows as ordered, and its moving action does not re-aim it at its partner while the hero's nearest hostile lies below 300 ("The scripts' hired followers", "Moving").
- **The step-off** (`d` below 150, `0x4EF565`–`0x4EF6AD`): up to 10 tries, each a point at the angle `a = rand() % 361` taken as radians (`0x4EF593`–`0x4EF5A4`), the partner's place plus `220·cos a` along the world's x and `220·sin a` along its y, each truncated toward 0 (`0x84A1F4`, the 220 at `0x89102C`).
  - A try passes where the straight way (`0x4FCC80`) leads from the follower's own place to the point, asked on the follower's own floor (the point takes its sector word and floor), with its own id and the flag 0 (`0x4EF5CC`–`0x4EF613`): a walk's line of cells that no creature stops, whose last cell, the point's, passes closed (docs/re/movement.md, "The straight way (`0x4FCC80`)").
  - No way is searched (`0x4F7710`), and nothing tests that the follower may stand on the point.
  - With a point it walks there (`+0x150` 1, `+0x152` 0) at the partner's gait (`+0x1F8` copied, `0x4EF687`–`0x4EF697`) in the mode 3 (`+0x164`), on the ground for a follower on the ground, else on a floor `rand() % (f + 1)` of its own `f` (`+0x24`), drawn after the test (`0x4EF63C`–`0x4EF681`); then comes the meeting's test.
  - All 10 failing, it takes the AI's state 0.0 and ends its tick (`0x4F00B4`): its partner kept and no meeting; an order off of the danger stands, so that a follower of a partner above 16, out of the state 4, then runs.
- **The forgetting** (`d` above 900, `0x4EF6AF`–`0x4EF6DF`): its partner a creature of an id above 16 and its own word holding a bit of `0x1006DD08`, it clears its flag 4, writes its partner −1 and ends its tick (`0x4F46D2`), `+0x24D` kept; the 900 passes over a player partner.
- **The walk** (`d` above 240, `0x4EF6E4`–`0x4EF724`): to the partner's place (`+0x1C`, `+0x20`, its floor `+0x24`) in the mode 0, at the partner's gait (`+0x1F8`, copied at `0x4EF6FD`–`0x4EF715`); then comes the meeting's test.
  - The follow writes no stop of its own (`+0x174`, `+0x176`).
  - Its moving action, at each of its ticks (`0x4F4C57`–`0x4F4F60`, for a creature with no mount, `+0x1EC` 0, and a word without `0x20000000`), re-aims it at the partner's place and floor where the partner, looked up by its slot alone, stands farther than 270 (`0x5370B0`, `0x4F4F09`), with the mode 0 and a stop within 200 (`+0x174` 1, `+0x176` 200);
    a follower of a player is not re-aimed while the hero's nearest hostile lies below 300 ("The scripts' hired followers", "Moving").
  - So a townsperson that walks after a partner farther than 270 stops within 200 of where the partner then stands, and its next run finds it there for the meeting's test.
- **The gait** `+0x1F8` is 1 a walk and 2 a run, 0 before its first writer; each order of a walk writes it or keeps it, and a walk's end clears nothing, so that a creature standing keeps its last walk's ("An order to walk: the event 4").
  - The follow copies its partner's at each walk and step-off it orders, an adult's and a child's alike, whatever its own (`0x4EF687`, `0x4EF6FD`).
  - The moving action's start, in the same update (the action's switch running after the AI's, "What the order comes to"), sets it again for a creature of `0x104` whose walk's mode is not 3 (`0x4F51C6`–`0x4F524D`).
    It takes the partner's where the partner walks (its action 1, `0x547060`) or is a player (an id up to 16), and 1 after a creature of an id above 16 that stands; a 0 so taken becomes 2 after a player and 1 after a creature.
  - That start writes the partner's id at `+0x259` too (`0x4F51E6`).
  - Each search again of the walk sets the gait so once more where the follower is in none of the AI's states 4, 8 and 1 (`0x4F6073`–`0x4F61D9`).
  - The step-off's mode 3 keeps the gait copied, a 0 made a walk at the start (2 for a type of the heroes' class, `0x4F5293`–`0x4F52B1`).
  - So a townsperson walks after a standing townsperson and walks or runs after a walking one as that one does, and a child runs or walks after the hero as her own last walk did.
    The gait 2 that the children's gathering writes (`0x4EE820`, "Children and jugglers" below), which orders no walk, lasts only until the follow's first walk copies the hero's.
  - The hero's gait is set by Shift at the start of each walk of hers and at each search again (`0x4F5193`–`0x4F51BC`, `0x4F6155`–`0x4F61B6`): a run (2) becomes a walk (1) while it is held and a walk a run while it is not, a 0 becomes a run, and she keeps it standing (0 before her first walk, then 2: **seen**, docs/re/objects.md, "The objects' table").
- **The meeting's test** (`0x4EF72B`–`0x4EF96D`), for a creature of the flags `0x8408` (the townsfolk's `0x8`, `0x400` and `0x8000`) whose partner is of no type of the heroes' class (`0x426650`) or that is itself a child (`0x43F670`); for any other the tick ends:
  - with `d` above 80 and below 200 (`0x4EF765`–`0x4EF774`), its partner found again, it meets it (`0x4FC490`; in a network game an event of it, `0x182EBEC`);
  - else it forgets its partner (`+0x24D` takes it, `+0x251` −1, the flag 4 cleared; `0x4EF949`–`0x4EF967`) where `d` is 1,380 or more (`0x4EF933`) or where it does not walk (`+0x150` not 1), and keeps it while it walks.
  - So such a creature keeps its partner while it walks after it or steps off within 80, meets it from 80 to 200, the step-off just ordered among it, and forgets it standing from 200 to 240 and at 1,380 or more.
  - So a townsperson steps off only within 80, and a child forgets the hero from 1,380 to 1,500, beyond which it goes dormant first; a follower of the scripts' flag 4 never forgets her ("The scripts' hired followers", the behaviour's item 7).
- **The meeting** (`0x4FC490`, its argument the partner's id; **confirmed** by code), in order:
  1. the creature takes the AI's state 0.0 and, where it acts, the action 0, its `+0x152` left as it was; its doing `+0x261` 0, its partner as its last (`+0x24D`), `+0x251` −1, and its flag 4 cleared (`0x4FC49C`–`0x4FC4F1`);
  2. a child ends there (`0x4FC4F7`), and so does a roll `rand() % 2` of 0 (`0x4FC504`–`0x4FC519`);
  3. its partner found, it turns to it at once (`0x44DD90` at `0x4FC575`);
  4. the partner's action's sub-state `+0x152` at 100 or more ends it (`0x4FC57A`): this alone is the partner's idleness, read of no AI's state and no action;
     so a partner walking (the action 1 below its sub-state 100), a townsperson on its own way in the AI's state 2 among them, goes on, and one playing a clip once (the standing action's sub-states `0x65` to `0x67`, its own talk's among them) does not;
  5. a creature with a dialogue of its own (`+0x245` above 0) ends it where its partner's talk (`0x549920`) bears an icon of 50 or less, compared unsigned (`0x499E90` with no creature, `0x4FC588`–`0x4FC5A6`; docs/re/netscript.md, "The icons over the creatures");
     passing no creature skips the trade bits (`0x20` to `0x23`), a partner with no talk (`0`) reads entry 0 (`0`, `10` or `13` in the release's trees), a horse or horse-trader stamp gives `4`, an Underworld generic line (`54,321`) falls past the table to `0`, and every `SetRgnDialog` dialogue bears `13`, all 50 or less;
     only a partner whose own dialogue's entry holds an icon above 50 or negative passes, in the 20 trees the 123 dialogues of `126` (the open side quests' `*_OFFEN` and Underworld `*_b` and `get_haduk_*` talks), the 19 NPC dialogues of `-1` (`0xFFFFFFFF`), and Underworld's `EndeVomLied` (`1062`);
  6. a partner of a trader's bit (`+0x200 & 0x7000`: the smiths' `0x1000`, the merchants' `0x2000`, the wizards' `0x4000`) ends it (`0x4FC5AC`): no turn of the partner, no doings and no clip;
  7. a partner alive (`0x549080`: its AI's state not 9, its action not 6, its health `+0x4D8` not 0), of none of the bits `0x490` of `+0x200` (`0x10` the holder's, `0x80` a dialogue's, `0x400` a script's text; "The bit `0x10` of `+0x200`") and riding nothing (`+0x14 & 2` clear) is stopped (`0x54E6D0(0, 0)`) and turned to the creature at once (`0x4FC5BB`–`0x4FC613`);
     any other is neither, and the steps below come either way;
  8. the stop acts only on a partner that acts or stands out of the AI's state 0 with a health of 2 or more: its standing clip, the action 0 in its sub-state 1, the AI's state 0.0, `+0x200` bit `0x10` cleared (`0x54E6D0`);
     so a partner standing idle in the AI's state 0 is turned alone, and one on its own way in the AI's state 2 is stopped and turned;
  9. the creature's doing becomes 2, or in one case of two `30 + rand() % 7`, its partner's 3, its own `+0x152` `0x65`, and it plays its `*_TALK_A` once (`+0x154` 177, `+0x158` 1), or the slap below (`0x4FC618`–`0x4FC6ED`).
- So between 80 and 200 from its partner a townsperson meets it and forgets it; in one case of two it turns to it and, its partner idle and no trader, plays its `*_TALK_A` once.
  A woman's type (`_FEM`) at 100 to 140 plays instead, in one case of 11, its attack's clip (**hypothesis**: a slap).
  Its partner then turns back where it is alive, of none of the bits `0x490` and riding nothing, and is stopped too where it acts or stands out of the AI's state 0.
  The woman's test (**confirmed** by code) is its type's `items.pak` name (`0x43CED0`) holding `_FEM` by `strstr`, the case as written, so `CITIZEN_FEM`, `FARMER_FEM`, `NOBLE_FEM`, `THIEF_FEM` and `THIEF2_FEM` and not the lowercase `_fem` of the others; it comes after the talk's doing (2, or a topic's 30 to 36) and the partner's 3, for two creatures of ids above 16, `rand() % 11 == 0` first and then the partner's distance above 100 and below 140; the slap's clip is the action 4's slot of `0x5467A0`, its doing 35 and its partner's 30, where the talk's is the slot 177.

### Children and jugglers

- The children are the types 229 to 231 and 702 to 705 (`0x43F670`); they always roll 20 (`0x4F2AD7`):
  - before a hero of type 7 (the Vampiress by night, her day form being the type 6) or 9 (the Daemon) they flee;
  - else in one case of 13, or when the hero's cell lacks bit 1 of its flags (a settlement's ground: **confirmed** on the files as to the cells it covers, docs/02 §5.2), they play: within 800 of home a point within 400 of themselves, farther than 1,000 800 toward home, else within 400 of home, at a run; every other child of the 3 × 3 sectors about the player's, in the AI's state 0 (`+0xFC`; one running after a partner is so, `0x4EE0D4`, and is taken from it), no farther than 599 rounded and without a dialogue, takes the player for its partner and follows it at a run (`0x4EE820`);
    the gathering (`0x4EE820`, its one caller `0x4F31D4`) takes the player's id, cell and sector (`+0x18`) and walks the eight sectors about it (`0x634840`) and then that one;
    it tests the AI's state 0 alone, no action and no partner, so that a child running after the hero or another player is taken (the state 2 hands a moving creature of the flag 4 back to 0 at once, `0x4EE0BD`–`0x4EE0DD`) and one standing in its follow (the state 2) is not;
    its distance is a root of its own, rounded as `0x4B2710`'s, within 32,000 along each axis first; a child taken takes the player for its partner (`+0x251`), the flag 4 and the gait 2 (`+0x1F8`), and one whose talk (`0x549920`) and dialogue (`+0x245`) are both above 0 is passed over;
  - before they gather (`0x4F2AD7`, **confirmed** by code), with the hero standing (its action not 1, `0x547060`) and Shift held (`GetAsyncKeyState(VK_SHIFT)`), within 500 of the hero a child runs off at a run to a point within 400 of itself along each axis (`R(0, 800) − 400`), its doing 11, and the hero takes its fight stance's bit (`+0x200` bit `0x8000`) and turns to it; farther than 349, so held, a child stays rather than follow the hero; the hero's `+0x148` bit `0x20` stops the gathering altogether (not read);
    - **seen** (docs/re/evidence/ai.md, "Children shooed by the standing Seraphim"):
      - **the turn**: at each shoo the hero is turned at once to the child, with no clip of a turn, so that where several run off in one tick she faces the last that the creatures' update shoos (**confirmed** by code: each shoo sets the direction anew);
      - **the bit**: each shoo set it, and the hero's next look, no hostile within 350, cleared it 0.083 to 0.333 s later: it lasts until the next look (docs/re/motions.md, "The fight stance");
      - **the stance**: her standing action took the stance's slot only where it ran between the shoo and that look, after 7 of the 14 shoos, those whose look came two or three ticks later;
      - **the defence**: Shift being held, the same run ordered her defence (docs/re/fight.md, "The hero's defence"), so that what shows is the hero turned at once to the child and raising her weapon before her for some 0.85 s;
      - **the ring**: her health ring shows for about a second after each shoo, its draw setting the ring's timer to 1 s while the bit holds (docs/re/fight.md, "The health rings");
  - else they gather about the hero: farther than 349 they follow it at a run; within 200, in one case of nine, one shows a child's line over itself and turns to it; else, in 14 cases of 15, they turn to it and stand, in one of 15 they run to a point 150 from it.
- A juggler with both hands empty takes one of the flute, the bell, the harp and the horn (5108 to 5111, `Instrument_*`) into its right hand at random and plays it once, the slot of its instrument (the flute 183, the horn 181, the harp 182, the bell 180, the models' `*_FUN_IDLE_*`); one of `0x10000000` plays on.
  The roll's 9 (`0x4F29E2`) makes the instrument only with both hands empty, and orders the play (`+0x152` `0x65`, the slot at `+0x154`) only while the action `+0x150` is 0 and its play is not already ordered (`+0x152` `0x65` or `0x66`); the slot is its right hand's instrument's, and 180, the bell's, with any other item or none in that hand (`0x4F2A70`–`0x4F2AC2`).
  With both hands empty (`+0x1D8` the right, `+0x1D4` the left) it draws one of 5108 to 5111 (`0x443B20(0, 3)`) and puts it into the right hand (`0x555E00` with the slot 13); the play takes 183 for 5108, 181 for 5111, 182 for 5110 and 180 for anything else, writing the sub-state `0x65`, the slot at `+0x154` and 1 at `+0x158` (`0x4F29E2`–`0x4F2AD2`).
  So a juggler with a torch, or with an instrument in the left hand alone, plays the slot 180.
  **Seen**: docs/re/evidence/ai.md, "The jugglers of 30,55 playing".
  An instrument's model has no `Bone_weapon_01`, the socket of the right hand, but its own `Weapon_bone01` (docs/02 §4.2), so that the lookup finds none, gives the bone 0, the skeleton's `__Root`, and attaches the instrument to it (`0x44C670`; **confirmed**, docs/re/equipment.md, "The bones").
- An adult's roll of 20 leaves at `0x4F231D` for `0x4F31E1`, which stands it: **seen**, of 291 rolls of 13 townsfolk in 40 s all 174 of 20 were the children's.

### Times

The dusk is 20:20 to 22:20 (`0x41BB50`), the night is 22:21 to 03:19 (`0x41BAB0`, `t < 200` or `t > 1340`; docs/re/daynight.md, "The phases"); the dawn counts as the day here.

## Groups

`+0x249` is a group's number (5,000 to 9,999 at random, kept in a map of the script manager's, `0x4A9EF0`), not a leader.
A group's creatures do not follow one another: when one of a group of an `Enter` function takes a step, every member walks by the same step (within 50 more) from its own place, its home moving with it.
A fill's creature takes as its group a dword of the fill's data, `+0x18` from its entry's place (`0x47EFA9`–`0x47F002`; **hypothesis**: a number that the fill's record gives the entry), entered in the groups' map where it is above 0 (`0x4A9EF0` at `0x47EFD0`).
So a fill's pack shares the alarm, and a creature of the group 0 has none.
**Seen**: one roll of the fill of 48,38 made a pack of four 307s of one group and three creatures of another beside its creatures of no group, and another roll made none of a group (docs/re/evidence/fight.md, "A fill's pack between its shots: the group's alarm traced"; docs/re/evidence/fight.md, "A fill of no groups: a soldier's take-ups at its timer").
Four calls raise the group's alarm (`0x46AE70`), each with the raiser's own group and id (docs/re/fight.md, "At range: the AI's state 8"):

| Call | Its raiser | When |
|---|---|---|
| `0x5442DC` | a member that takes a target up in its idle handler | in one case of two, its AI's state 4 or 8 and its target written first |
| `0x5337CE` | a member that a strike kills | at each such death, after the death's writes ("The strikes' alarms" below) |
| `0x535DD3` | a member that a strike leaves alive | in one case of three, at the event 5's tail after its turn ("The strikes' alarms" below) |
| `0x54EB19` | a standing member's idle action | at each, while another member fights |

The idle action's alarm is raised only by a member that bears no name of its own ("The idle action" above, its gate 6).
The alarm is a `__thiscall` on the script manager (`0xAACF80`), the group's number, a distance and the raiser's id on the stack; each of the four passes the distance 0, which takes the group's list from the manager's map (`+0x7510`).
It passes over the raiser, and each member that is no creature, whose simulating client (`+0x39`) is not the local player, or whose AI's state is not 0 (`0x46B17F`).
Idle is the AI's state 0 alone, whatever its sub-state and its action: a member whose strike or shot plays, its AI in the state 0 since that order, is reached too, and an archer sent while its shot plays raises its shots' chain (docs/re/fight.md, "The shots' chain").
Each member so reached:

- takes the raiser's target by the event `0x100` ("Foes among the creatures" below), where the raiser fights: the AI's state 4 or 8 with a target (`+0x104`), or, in another AI's state, the action 3 or 5 or the AI's state 6 or 11 with the action's target (`+0x158`), which the event carries;
- else is woken (`sdk_WAKE` at `0x46B336`, "Dormant and awake" above), where the raiser is alive (`0x549080`: its AI's state not 9, its action not 6, its health `+0x4D8` not 0);
- else, the raiser dead, takes the local hero by the event `0x100`, which carries the local client's id (`0x46B29F`–`0x46B31C`).

Of the four calls only the death's (`0x5337CE`) finds its raiser dead by a strike: the take-up's raiser fights the target it has just taken, the idle action's stands in the AI's state 0 and the action 0 ("The idle action", its gate 4), which a strike's death never leaves, and the tail's lives.
The third branch's event `0x100` writes what any event `0x100` writes, the member's AI's state, its sub-state 0 and the hero for its target, and tests neither the member's distance to the hero nor a hold ("Foes among the creatures" below).
So the idle action's alarm, raised by a member that stands, only wakes.
**Seen** in the pack: the idle action's alarm (`0x54EB19`) woke the archers between their shots through `sdk_WAKE` (`0x46B336`), and a member's take-up's alarm (`0x5442DC`) sent them the event `0x100`, which took them into the state 8 (`0x52FA63`) (docs/re/evidence/fight.md, "A fill's pack between its shots: the group's alarm traced").
A group's list of more than 1,000 members is emptied, and the alarm reaches no one (`0x46B0D1`–`0x46B0DD`).
A distance above 0 takes another branch, over the hero's list of hostiles within that distance, whose members of `+0x255` above 0 (`FillSector`'s `36:n`) in the AI's state 0 take the raiser's target; no caller takes it, so that `+0x255` serves nothing.

**The strikes' alarms** (the event 5's case, `0x531DC8`; **confirmed** by code, and **seen** where marked).

- The case resolves the strike (`0x56B130` at `0x532047`) and then goes by the struck creature's health (`0x549460(2)` at `0x532AA9`): above 0 by its living way (`0x534FAB`), else by its death's (`0x532AAF`).
  The two ways meet again only at the network's message (`0x535FE4`), so that a strike raises one alarm of its struck creature at most, the death's or the tail's.
- **The death's** (`0x5337AB`–`0x5337CE`) comes after the death's writes: the health 0 (`0x549480(0, 2)` at `0x53350F`) and, for an NPC, the AI's state 9 in its sub-state 0 (`0x533BAC`–`0x533BB5`) with its killer at `+0x100` (`0x533BC9`).
  - The action stays as the strike found it, the action 6 not yet written.
  - It takes no roll, and passes over a player's hero (`+0x200` bit `0x40`, `0x5337B6`) and a creature of no group (`0x5337C0`).
  - Every way of an NPC's death reaches it where the struck creature is simulated here (`0x533490`, the flag of `0x531F0A`); one simulated elsewhere has its health set to 1 and raises none (`0x534F8D`–`0x534FA6`).
  - The alarm's branches then go by the dead raiser's action: killed in its strike or its shot (the action 3 or 5) with a target at `+0x158`, it sends the idle members at that target; else `0x549080` finds it dead by its AI's state 9, and they take the local hero.
  - **Seen**: a thief killed standing (the action 0) sent the six other members of its group, idle and 26 to 78 cells off, at the hero by the third branch, each then in the AI's state 4 against the hero (docs/re/evidence/ai.md, "The start's thieves: their group's alarm at deaths and blows").
  - **Seen**: a thief killed in its strike at the hero sent the five idle members by the first branch at its strike's target, the hero (docs/re/evidence/ai.md, "The start's thieves: their group's alarm at deaths and blows").
- **The tail's** (`0x535DA6`–`0x535DD3`) comes on the living way, after the tail's turn, its Fetzer's phase and its fall ("Foes among the creatures" below).
  - A member of a group (`+0x249` not 0) draws `0x443B20(0, 2)` (`rand() % 3`, 0 to 2) and raises the alarm where it gives 2, so in one case of three.
  - The roll is the tail's last, drawn at each strike that reaches the group's test, a hit's or a miss's, before the alarm reads any member; the phase's `0x443B20(0, 2)` (`0x535C5E`) and the fall's `0x443B20(0, 100)` (`0x535D24`) come before it where they are drawn.
  - It is reached by an NPC that is no horse (`0x4266F0`, `0x535A83`), with no creature at `+0x1EC` or riding (`0x5359AF`–`0x5359C1`), and the local hero's follower or hostile to that hero (`0x535A89`–`0x535AAD`), whatever the tail then does with it.
  - So the creatures that the tail does not turn reach it too: one held or in a throw's flight, in the AI's state 1, not hostile to its attacker, with a script's order queued, in mid-strike or mid-shot from an attacker of no mark `0x80`, casting or in its arts' action (`0x535B01`, `0x535B36`, `0x535B49`–`0x535B78`, `0x535BC2`, `0x535C89`–`0x535CCA`, `0x535D94`).
  - A horse, a ridden horse, a creature neither the local hero's follower nor hostile to that hero (`0x535DDA`), a holder of `+0x200` bit `0x10` (`0x534FAB`), one simulated elsewhere (`0x535993`) and a player's hero outside the bit `0x20` of `0x182EE3C` (`0x5359C7`) never reach it.
  - Its raiser lives, the case's entry dropping a strike at one dead or dying (docs/re/fight.md, "A strike's resolution").
  - The raiser fights what the tail left it: its attacker where the tail turned it or gave it its attacker in the AI's state 4 or 8; its action's target in the AI's states 6 and 11.
  - Else the raiser fights what it fought before, its target `+0x104` in the state 4 or 8 or its strike's or shot's `+0x158` in the action 3 or 5; with neither, its idle members wake.
  - **Seen**: of 18 strikes of the hero at a thief of a group, each of which it lived through, all 18 reached the group's test and 5 the alarm, each from the tail (`0x535DD8`), none from the death's call (docs/re/evidence/ai.md, "The start's thieves: their group's alarm at deaths and blows").
  - **Seen**: the thief, its own strike at the hero playing in the AI's state 0, sent the idle members by the first branch at the hero, its strike's target, at each of the 5 (docs/re/evidence/ai.md, "The start's thieves: their group's alarm at deaths and blows").
- Neither reads the strike's kind: a melee's strike, an arrow, a bolt, a spell's or an art's object and a poison's tick (the kind 17) come by the same case (docs/re/fight.md, "A strike's resolution", "The poison").
- **One a strike.** Each struck creature's event 5 is a call of its own handler, so that a blow or an art that reaches several creatures raises an alarm of each, and several strikes in one tick one each.
  - The event `0x100` reaches each member's handler within the alarm (its virtual `+0x18`, `0x46B275`, `0x46B31C`), so that a member sent is in the AI's state 4 or 8 before the alarm returns, and a later alarm of the same tick passes it over (`0x46B17F`).
  - A member woken stays in the state 0, and a later alarm reaches it again.
  - **Seen**: in one frame the hero killed three members and missed one of them once; the first death's alarm sent the five idle members at the hero, and the three alarms after it, a tail's and two deaths', reached none (docs/re/evidence/ai.md, "The start's thieves: their group's alarm at deaths and blows").

Whether another member of a group fights (`0x46B370`, a `__thiscall` on the script manager, the group's number and the asker's id on the stack) is answered by the target of the first member of the group's list, other than the asker, that fights, else 0 (`0x46B3ED`–`0x46B472`).

- A member fights as the alarm's raiser does: in the AI's state 4 or 8 with a target (`+0x104`), or, in another AI's state, in the action 3 or 5 or the AI's state 6 or 11 with the action's target (`+0x158`); one in the state 4 or 8 without a target counts for nothing, whatever its action.
- It asks nothing more: not the member's simulating client, its distance from the asker, nor its target's side.
- A list of more than 1,000 members is emptied and the answer is 0 (`0x46B3C1`–`0x46B3DC`).
- Its callers are the idle action (`0x54EAFF`, "The idle action" above), which reads the answer only as not 0, and the awake idle handler of a creature in the action 3 or 5 (`0x544329`; docs/re/fight.md, "At range: the AI's state 8").

**The group's list.**
The groups' map is the script manager's `+0x7510` (`0xAB4490`, the manager at `0xAACF80`), which gives a group's list of creatures' ids by its number (`0x4C4E40`).

- `0x4A9EF0` (a `__thiscall` on the manager: the number, the id and a flag on the stack) makes the list where the number has none and appends the id at its end unless the list holds it already (`0x4AA088`–`0x4AA197`), so a list holds its members in the order they joined.
- Its callers are a fill's creature at its making (`0x47EFD0`), `CreateNPC` (`0x483A46`) and `SetNPCState` (`0x461540` at `0x4629EF`), each writing `+0x249` with it, the making again of a sector's kept creatures (`0x4939F0` at `0x493CB2` and `0x493F28`), and the network (`0x8079D0` at `0x807A0A`).
- The same map holds the sectors' lists under keys of the high word `0xFFFF` (`0x4A9E90`), which are not groups.
- `SetNPCState` takes the creature out of no list before it joins another group, so a creature so moved stays in its old group's list too.
- `0x4AA1D0` (the same arguments) takes an id out by moving the list's last id into its place and shortening the list by one (`0x4AA3A0`–`0x4AA3D0`), so after a removal the last member takes the removed one's index.
- A creature leaves its group's list as its object is destroyed (`0x463A70` at `0x463E6C`, by its `+0x249`), or by two of the scripts' records (`0x48C860` at `0x48CAE8`, and `0x49E760` at `0x49ED0A` over the members whose objects are destroyed, `+0x14` bit `0x10`), or the network (`0x8079F3`).
- Death takes no one out: a dead member stays in the list while its body lies, until the body's end destroys it (docs/re/fight.md, "The bodies' end").
- `+0x249` is written by those callers alone (`0x47EFDD`, `0x47F002`, `0x483A4B`, `0x4629FB`, `0x493CC4`, `0x493F3E`) and by three more (**confirmed**: every store at `+0x249` in `Sacred.exe`):
  - the creature's stream (`0x54B77B`);
  - the hire by a creature, which gives the hired its master's group (`0x54CFC4`, "Followers");
  - `GroupIsDead`'s 0 for a member that it takes out of the list (`0x48C860` at `0x48CB10`; docs/re/netscript.md, "Variables and groups").
- So neither a mount, an owner's link (`0x55C640`), a purchase nor a sale changes a creature's group: a horse keeps under its rider and its owner the group its making gave it (docs/re/horses.md, "Fighting from horseback").
- `CreateNPC`'s group is 0 where its record has no `0x11` (`0x482631`, tested at `0x483A39`), so that such a creature joins no list.
- **Hypothesis**: a fill makes its entries in their order, so that the first of a pack made is its list's first member.

## Foes among the creatures

**Confirmed** by code unless marked otherwise.
The creatures of hostile sides (docs/re/fight.md, "Sides") fight one another by two ways.

- A guard's foe: the guards' behaviour (`0x4EF150`), after its dormancy beyond 1,500 and its torch, takes the nearest creature of the 3 × 3 sectors about it (`0x4EEE40`: its own sector and the 8 that `0x634840` gives, each sector's list of `0x5FEAF0`), alive and to which it is hostile (`0x548F60`), the hero among them; for a guard of an id above 16 only.
  Its distance is straight from the guard, the integer square root rounded to the nearest (`0x4EEF25`–`0x4EEF4C`), and only one nearer than 10,000 is taken, where the best so far starts (`0x4EEE61`, `0x4EEF4D`).
  Within 500 of it (`0x5370B0`) it sends itself the event `0x100` with that creature at the event's `+0x14`, and sets `+0x261` to 4.
- The event `0x100` (`0x52FA63`): a creature of `+0x200` bit `0x10` ignores it; a creature in the world (`+0x14` bit 2 clear) whose `+0x1EC` names a creature that is no horse (`0x4266F0`), a ridden horse its rider, sends it on to that creature (docs/re/horses.md); one in the AI's state 4 or 8, deciding (sub-state 0), keeps its fight; any other takes the AI's state 8 with a ranged weapon in a hand (`0x54A2A0`) or the `+0x200` bits `0x600000`, else 4, the sub-state 0, its target (`+0x104`) the event's creature.
  It writes nothing else, and tests neither the creature's distance to the event's creature, nor a hold, nor that creature's life or side (`0x52FAD0`–`0x52FB2B`).
  **Seen**: members of a group 26 to 78 cells from the hero took the AI's state 4 against him by its alarm (docs/re/evidence/ai.md, "The start's thieves: their group's alarm at deaths and blows").
  The group's alarm (`0x46AE70`) sends the same event.
  - The case (`0x52FA63`–`0x52FB2B`) tests no id: the creatures' handler reaches it for any living creature, past the AI's state 9 alone (`0x52E62B`, `0x52EC35`).
  - Its forward calls the other creature's own handler (`0x52E590`, its virtual `+0x18`, at `0x52FAC8`) with the same event, at once, testing nothing of that creature but that it is no horse: a player's hero riding a horse that the event reaches takes it so.
  - A player's hero (an id up to 16) takes the event as any creature: its own bit `0x10` (an art, a cast before its act, a talk) drops it, and riding, its `+0x14` bit 2 set, it sends nothing on.
  - In the AI's state 4 or 8 deciding it keeps its fight; else it takes the AI's state 4 in its sub-state 0, or 8, its target the event's creature, the state that a left click on that creature gives (docs/re/fight.md, "The hero's attack").
  - The event's creature is the alarm's foe, so that an alarm whose raiser fights the hero, or dies (the local client's id, "Groups" above), sends a hero so reached at itself (**hypothesis** for what its melee then does; not seen).
- An idle hostile creature's target (`0x542B20`, from `0x543113` to `0x54361A`): one of the flags' bit 0 whose action is neither 3 nor 5 (one of bit 0 and of a behaviour, while the local hero lives and it is hostile to the hero, else it loses bit 0 and takes its behaviour).
  A hostile creature without bit 0 takes no target here, and of none of the behaviours' bits nor `0x2` none at all ("Dormant and awake", "The awake part's gate").
  Its target is the local hero (in a network game the nearest player), whose distance from it is the straight one rounded to the nearest (`0x542FF4`–`0x54302B`).
  Then, in this order (`0x543113`–`0x5433D6`):
  1. the walk home, whose roll `rand() % 6` is drawn only where its other tests pass, and which, taken, ends the update with no look ("Dormant and awake");
  2. the scan of its target's list of followers (`+0x39C`, the local hero's in a game of one player; `0x543278`–`0x543387`), where that list holds 1 to 99 records: the first record whose id names a creature with either bit of `+0x1F4 & 0x10100` ends it, a follower found;
     an id that names no creature is passed, and nothing else of the follower is weighed: neither its life, its distance nor its record's kind;
  3. with no follower found, the look's roll `rand() % 3` (`0x5433AB`), whose 2 gives the look; with one found, no roll is drawn;
  4. where no roll gave the look, a creature of the side 5, of the flags' bit `0x40000` or of the type 75 looks all the same (`0x5433BD`–`0x5433D6`), and any other takes no look.
  So the side 5, the bit `0x40000` and the type 75 look at every update, their roll drawn and unheeded while the list holds no such follower; any other looks in one update of three, and never while the list holds one.
  The bit `0x100` is the fighting follower's, which the hire by a hero gives ("Followers"): the scripts' `0x4B`, the summoned and the raised; the scripts' `0x37` and `0x71` take it back for the flag 4, so that their followers do not count by it.
  The bit `0x10000` is the scripts' tag `0x50` (docs/re/netscript.md, "`ReplaceSpawn`: the fills of an area"), which the hire's mask `0xEFF62000` clears, where `CreateNPC`'s event `0x10B` leaves its follower's word unmasked ("The scripts' hired followers").
  The look walks the list of the creature's own sector (`0x5FEAF0` by its `+0x18`, not the eight about it) in that list's order, and weighs each entry so (`0x5433F2`–`0x54361A`):
  1. an entry that is no creature is passed;
  2. one other than the looker is passed unless it stands within ±32,000 along each axis and nearer than 800, the root rounded to the nearest (`0x4B2710`, `0x543493`); the looker itself is not measured;
  3. one with either bit of `+0x1F4 & 0x50000` is admitted, whatever its side, its fight and its distance;
  4. one of another side than the looker's (their `+0x1F0` unequal) that fights, standing no farther from the looker than the looker's target, the hero, does (the candidate's distance at most the hero's, `0x54357F`), is admitted;
     it fights in the AI's state 4 or 8 with any `+0x104` not 0, else in the action 3 or 5 or the AI's state 11 or 6 with any `+0x158` not 0 (`0x5434C2`–`0x543508`), whatever that id names;
  5. any other, one of the looker's own side or one of another side that fails the fight's test, is admitted by the looker's own case alone, else passed (`0x543585`–`0x5435CA`):
     the looker of the side 5 admits one not of the sides 3, 5 and 6, the looker of the flags' bit `0x40000` any, and the looker of the type 75 one not of the types 75, 55, 99 and 109;
  6. one admitted, alive (its AI's state not 9, its action not 6, its health `+0x4D8` not 0) and to which the looker is hostile (`0x423580(looker, candidate)`), draws the roll `rand() % 3` and becomes the target where it is not 0 (`0x5435CC`–`0x543616`).
  The walk goes on to the list's end, a roll drawn only by an entry that passed every other test, and the last creature taken counts.
  The hero is weighed as any creature of the sector: taken, she is the target again, in the place of one taken before her in the list.
  The looker itself is never taken, `0x423580` answering no for a creature against itself.
  A candidate's bit `0x40000` turns `0x423580`'s answer over (docs/re/fight.md, "Sides"), so that the bits `0x50000` admit a turned creature of the looker's own side as a foe, and one of a side hostile to the looker as none.
  So the side 5 and the type 75 take creatures that do not fight: the side 5 any hostile to it of the sides other than 3, 5 and 6, the hero and her ridden horse among them (`0x423580` taking the rider's side); the type 75 those of its own side too, to which `0x423580` makes it hostile.
  Then, whether the look ran or not, the Underworld's pairs look among the hero's list of hostiles (`0xAD3CE0`, its entries' ids and their distances from the hero; `0x543631` to `0x543B9E`, **confirmed** by code), the target so found taking the place of the one before:
  - the types 189 and 334 take the nearest of the types 188 and 245 nearer than 500, with no roll and no test of the sides (the two pairs are each other's foes by `0x423580` anyway, docs/re/fight.md, "Sides");
  - else a creature of the class 15 (the dryads') takes the nearest of the class 9 (the guards', the Vampiress's wolves among them) nearer than 700 that is hostile to it or it to the other (`0x423580` both ways), by a roll `rand() % 2` not 0;
  - else one of the class 9 takes the nearest of the class 15 nearer it than it stands from the hero (its own entry's distance in the list, else the first entry's), with no test of the sides, by a roll `rand() % 2` not 0.

  **Seen**: docs/re/evidence/ai.md, "A 188 and a 189 by the Vampiress's start".
- **A creature turned over by the effect 14** (`+0x1F4` bit `0x40000`, docs/re/arts.md, "The spells' objects"; **confirmed** by code and **seen** below) takes its foes by its behaviour, not by the look above.
  - The bit `0x40000` is among the behaviours' bits `0x1006DCF8`, so its idle handler (`0x542B20`, its sub-state 1) asks whether it is hostile to the local hero (`0x548F30`), which the turned sides answer no; it clears its flags' bit 0 and takes the AI's state 2 (`0x544303`), and the look among the creatures of its sector (`0x54338B`, above), whose rule names the bit `0x40000` too, is never reached by it in a game of one player.
  - The state 2 (`0x4EE030`) passes it the bit, after every other behaviour's (the order of "The peaceful creatures' behaviours"), and the behaviour of `0x40000` (`0x4EF150`, its case at `0x4EFE3F`) takes the nearest creature of the local hero's list of hostiles (`0xAD3CE0`, the hero's look's, whose test of the hostility takes a creature of the bit `0x40000` as hostile, `0x5472FB`) other than itself and nearer than 1,000 (`0x5370B0`), and sends itself the event `0x100` with it, so that it fights it (above: the AI's state 4, or 8 with a ranged weapon); with none, it does nothing that tick.
  - So its foe need not fight, nor be awake, nor stand in its sector: any creature of the hero's list near it, the other goblins hostile to the hero and the other turned ones alike, the nearest first.
  - The hero's look wakes it as a hostile one (`0x5472FB`), so that after the confusion's stop (`0x54E6D0(1, 0)`) it decides at the next look's tick, a few tenths of a second.
  - Its effect's end clears the bit `0x40000` alone (`0x58765E`): its sides are its own again, its bit 0 is not given back, and it fights on against the foe it took (**seen**).
  - Then it takes the behaviour that its word still holds; with none, its word 0, one that an `Enter` function made takes bit 0 again by the rule of the word 0 at its next idle update and comes at the hero ("The peaceful creatures' behaviours"), and any other stands dormant until a blow, its group or a script sends it ("Dormant and awake", "The awake part's gate"); no wake gives the bit.
  - **Seen**: a fill's soldier 279 had its bit 0 again 117 ms after its effect's end and shot at the hero; goblins made by the driver stood hostile with the flags 0 through the 27 to 57 s polled, and the hero's blow gave one its bit 0 and its fight (docs/re/evidence/ai.md, "Hostile goblins of the flags 0 after the effect 14, and a fill's soldier").
- **A creature confused by the effect 13** (`+0x1F4` bit `0x20000`; **confirmed** by code and **seen**) keeps its foes and fights none of them: its idle handler, the hero hostile to it, takes its target as above (the hero, a fighter of another side or a creature of the bits `0x50000` of its sector, a turned one among them) and attacks, and the melee state stops it at its decision (`0x4E0509`, `0x4E05C5`: `0x54E6D0(1, 0)` and the sub-state 1), so that it stands between the AI's states 0.1 and 4.0 and strikes nothing while the effect lasts; the melee stops so a turned creature too whose target is a player (an id up to 16, `0x4E0515`).
  Its behaviour (`0x4EF150`, its case at `0x4EFD29`), which it reaches only without the bit 0 or against no hostile hero, plays its attack's clip once in one case of three, else walks or runs to a point at a random angle about it, each time its timer set to fire in 2 s.
- **Seen** (docs/re/evidence/ai.md, "Three goblins under the Dark Elf's confusion"):
  - two goblins turned by the effect 14 went from the flags `0x40001` to `0x40000` within 0.27 s and took the AI's state 4 against the nearest other goblin;
  - the confused one, the hero its target, went between the AI's states 0.1 and 4.0 and struck nothing while its effect held;
  - a turned goblin whose effect ended stood hostile with the flags 0, fought on against its target, and had its bit 0 again some 5 s later (**hypothesis**: by a blow of the goblins about it, the strike's tail being the one writer of bit 0 that reaches a creature the driver made).
- Its target taken, the test of the levels weighs it (the rider where its target is a ridden horse, docs/re/fight.md, "Who fights: the test of the levels"), and it attacks its target within 800 along a straight line as it does the hero, at the AI's state 4 or 8: a hostile creature joins a fight beside it rather than come at the hero.
- A hit turns a defender hostile to the local hero, or that hero's follower, on its attacker, by the tail of its handler; the resolution (`0x56B130` to `0x56D54A`) writes neither the AI's state nor the target; a defender of neither kind, as the start's boss below, is not turned.
  A defender that the tail reaches raises its group's alarm after the turn in one case of three; one that the blow kills, of any kind but a player's hero, raises it at its death instead (`0x535DD3`, `0x5337CE`; "Groups", "The strikes' alarms").
  The tail (`0x535A72`–`0x535C45`; **confirmed** by code and **seen**, below) runs where the handler's local flag holds, which the event 5 sets as it starts (`0x531F0A`): the struck creature's simulating client (`+0x39`) is the local player's (`0x7D84A0`'s `+0x14`), so in the single player's game every creature ("Two states"); then, for an NPC, where it has no creature at `+0x1EC` or rides (`+0x14` bit 2), so not a ridden horse, and for a player's hero only under the bit `0x20` of `0x182EE3C` (`0x535999`–`0x5359C9`).
  An NPC that is no horse, hostile to the local hero or that hero's follower, takes the flags' bit 0 there, and, hostile to its attacker, with no script's order queued (`+0x588`, docs/re/netscript.md), no cast (the action 4) and not in the action of its weapon arts (`0x955C74` by the class of `0x5500D0`, the same actions as `0x95583C`'s, "The other marks"), the AI's state 4, or 8 with a ranged weapon in a hand, deciding, the attacker its target; in the state 4 or 8 already it takes the attacker for its target, and in the states 1, 6 and 11 it keeps what it does.
  In `0x535B4F`–`0x535D89` (**confirmed** by code, and **seen** where marked) a creature in a throw's flight (`+0x14` bit `0x100000`, `0x44DED0`) or held (`+0x200` bit `0x40000`, the hold of a knock-back) is not turned either (`0x535B4F`, `0x535B5C`): it takes the flags' bit 0 and, in a group, the alarm, and keeps its state and its target ("A held creature" below; **seen**).
  Past the state and the target the tail does two things more:
  - **A Fetzer's phase** (`0x535C4B`–`0x535C84`): turned so from another state (the branch that writes the state at `0x535C32`), a creature of the mark (`+0x25F`) `0x21A`, a Fetzer 202 or 344 that has not yet taken its phase in melee ("The other marks" below), takes `0x21B` where the game's roll between two bounds `0x443B20(0, 2)` (`rand() % 3`, 0 to 2) gives 0, and `0x217` where it gives 1 or 2.
    It then calls `0x54D760(0x11A)`, which sends the network's event `0x11A` with the creature's state and returns at once outside a network game (the byte `0x182EBEC` clear) or for a creature that another client simulates: it does nothing in a game of one player.
    A Fetzer struck in the AI's state 4 or 8 already, or kept from turning by any test above, keeps `0x21A`, and so does one that the event `0x100` sends at a foe.
    Not seen: two Fetzers struck by her bats were in the AI's state 4 at each of their 12 blows, their target and with it their phase taken before the first blow came (docs/re/evidence/ai.md, "Two Fetzers struck by the Vampiress's bats").
  - **A swooping flyer's fall** (`0x535C89`–`0x535D89`): taking its attacker in the AI's state 4 or 8 (not in 6 or 11, the action 4 or its weapon arts' action), the creature takes `p = ⌊100·d/(h + d)⌋` in integers (`0x535CDD`–`0x535CF6`), `d` the damage that the strike's resolution returned (`0x56B130`'s answer, kept at `[esp + 0x30]` from `0x53204C`, 0 for a miss) and `h` its health after the blow (`+0x4D8`, `0x549460(2)`).
    Aloft (`+0x1F4` bit `0x200000`) in the melee's sub-state 7 or 8, its swoop ("The flyers", "Swooping"), it falls where `0x443B20(0, 100)` (`rand() % 101`) is below `p`, so in `p` cases of 101 and never for a blow of no damage:
    1. its `+0x200` takes the bit `0x40000`, the hold of a knock-back, and its timer (`+0x208`) is set to fire in 3 s (`+0x204` less the float 3.0 of `0x890768`), so that its AI's state 0 does nothing until that firing clears the bit (docs/re/arts.md, "The kicks");
    2. it is thrown from where it is with the velocity (1, 1, 50) and no spin (`0x44DED0(1.0, 1.0, 50.0, 0, 0, 0)`, its `+0x14` bit `0x100000` while it flies): a hop that the ground ends, some 4 units high and 0.35 s long (**estimate** by the throw's step of 1083, docs/re/arts.md, "The Dwarf's");
    3. it stops (`0x54E6D0(1, 0)`: its standing slot unless that plays already, the action 0 in its sub-state 1, the AI's state 0 in its sub-state 0, `+0x200` bit `0x10` cleared; nothing at a health below 2);
    4. its standing action plays its slot 173 (`*_DYING_A`) once, `+0x154` 173 with the count 1 at `+0x158` in the sub-state `0x65`, as a script's `PlayAnim` plays a clip (docs/re/netscript.md, "`PlayAnim`"), and its standing slot after it;
    5. it keeps its flyer's bit, which nothing here clears, and the network is told nothing.
    In a game of one player the Vampiress's distracting bats 595 and blood bats 594 and the types of the mark 2 swoop ("The flyers", "Swooping"), so that the fall is theirs: a bat of hers struck by a creature hostile to it, which its own strikes of the mark `0x80` turn on it even in mid-strike (below), and a gargoyle, a harpy or a flight lizard aloft that the hero or her follower strikes.
    **Seen** (docs/re/evidence/ai.md, "Bats of the Vampiress's 1036 felled among goblins"): at each of 90 blows `p` was `⌊100·d/(h + d)⌋`, `h` the health left after the blow, and three of the 15 blows on a bat aloft felled it.
    Felled, the bat stood in the AI's state 0 and the standing sub-state `0x65` with its `+0x200` at `0x40000`, and lay on the ground head down in the next frame (**seen**).
    In the same frame its master's alert ("Followers") sent it the event `0x100` against a goblin, which tests no hold, and at the next tick it swooped again (`0x4D761F`), the hold still set (**seen**).
    So the fall holds a bat of hers only while no foe comes at her.
    Where no event `0x100` follows, the fall lasts the hold's 3 s, its clip played out and its standing slot after (by code, not seen).
  One whose strike or shot plays (the action 3 or 5) does so only from an attacker of a mark with bit `0x80`, so from no hero, and of the creatures from the types 133, 319 to 321 and 326 (the mark `0x1FF`), 701 and a boss of the type 137 (`0x1FE`) and the Vampiress's distracting bat 595 (`0x80`; "The flyers", "Swooping").
  Then, in a group, the alarm goes in one case of three (`0x535DD3`; "Groups", "The strikes' alarms"; docs/re/fight.md, "The shots' chain").
  **Seen**: docs/re/evidence/ai.md, "Goblins struck by the Vampiress and her hired goblin".
  A struck creature that is a horse, or neither hostile to the local hero nor that hero's follower, is turned on nobody and is ordered off instead where it has no horse's link (`+0x570` 0, its own, `0x535DDA`–`0x535DE2`; for a horse its owner, for another its own horse, ridden or not: docs/re/horses.md, "The types and the links"; `0x535A72`–`0x535AAD`, `0x535DDA`–`0x535DE8`; **confirmed** by code): `0x539F60(0)` takes for what it runs from its target where it fights one (`+0x104` in the AI's state 4 or 8, `+0x158` in the actions 3 or 5 or the states 6 and 11), else itself, and orders the action 1 at the gait 2 to 700 beyond its place along the line from that one where it stands 10 to 1,000 off, else to a point within ±400 of itself along each axis (`rand() % 801 − 400`); a creature in the AI's state 4 already or of no player for its master (`+0x251` 0 or above 16) takes the AI's state 4 and its sub-state 3, the flight, and a player's follower keeps its own ("Followers", "Its flight").
  The order leaves the target (`+0x104`) as it was, sets the walk's distance to stop at 0 (`+0x174`) and makes the one it runs from its step's goal (`+0x259`), whose cell then does not stop its steps (docs/re/movement.md, "The creatures in the way"; **confirmed** by code).
  A player's hero outside the bit `0x20` of `0x182EE3C` gives its followers' alert against its attacker (`0x4E0010`, "Followers") and, on foot, sends its own horse within 350 of it running off so (`0x5359CF`–`0x535A6D`).
  An owned horse is sent so by its own standing action too (`0x544890`, `0x54589B`–`0x545921`), at every tick where it stands in the AI's state 0, unridden (`+0x1EC` 0), within 500 of its owner (`+0x570` a player's id), while that owner fights (its target at `+0x104` in the AI's state 4 or 8, or `+0x158` in the actions 3 or 5 or the states 6 and 11) or the local hero's nearest hostile (`0xAD3CE4`) stands within 300 of that hero.
  **What the order comes to** (**confirmed** by code and **seen** below): the creatures' update runs the AI's switch (`0x539833`) before the action's (`0x539928`), and the melee state that the AI's state 4 runs (`0x4E0300`) stops at once (`0x54E6D0(1, 0)` at `0x4E4C6D`: the action 0 in its sub-state 1, the AI's state 0.0) three kinds of creature before it reads its sub-state:
  - a horse, its own type of the class 4 (`0x4E044A`–`0x4E045B`; before that, one on the ground with a creature at `+0x1EC`, `0x4E041E`–`0x4E0437`);
  - a creature of the side 6 (`0x4E043D`);
  - a creature that is no hero and has no living target at `+0x104` (`0x4E06BC`, `0x4E49DA`–`0x4E49EF`).
  So the flight of the state 4.3 is stopped at the creature's next tick, before its moving action (`0x4F4770`) has run once, wherever the creature is a horse or has no living target, whether the order came once or comes at every tick; it runs only for a creature that is no horse and fights a living target, from that target, the melee's sub-state 3 waiting while the action is 1 and going back to 0 at the gait 1 after it, and for a player's follower, which keeps its AI's state.
  The melee state's walks set the gait anew as they start (`2 − 0x426A80(…)` at several places, not told apart), so that the guards below ran back to their foe at the run.
  - A struck horse, the struck hero's own horse and an owned horse that its standing action orders off never move; a struck creature neither hostile to the hero nor her follower runs off only where it fights a living target, as the start's boss 689 fighting the bears and the guards of a garrison fighting a goblin (**seen**, below), and else stands.
  - The flight's three callers for a horse, the struck hero's (`0x5359CF`–`0x535A6D`), the struck horse's own (`0x535A72`–`0x535A83`, `0x535DDA`–`0x535DE8`) and the owned horse's standing action (`0x54589B`–`0x545921`), are there to send a horse off and do nothing else, and the melee state's exit of the horses, which keeps a horse out of a fight, undoes each of them at the next tick: the order defeats itself, a defect of the original and not a rule that keeps a horse in place (the stillness and its cause **confirmed** by code and **seen**; that the horse was meant to run is a **hypothesis**, by what its callers are for).
  **Seen**: docs/re/evidence/ai.md, "The Seraphim's horse sent off at her blows".
  **Seen**: docs/re/evidence/ai.md, "The Gladiator's horses and goblins sent off".
  **Seen**: docs/re/evidence/ai.md, "A garrison's guards and the start's boss running off at their blows".
  - **The hero's blows.** The tail's flight reads nothing of the attacker (`0x535A72`–`0x535AAD`, `0x535DDA`–`0x535DE8`, **confirmed** by code), so that a blow of the hero would send such a creature off alike; but no blow of the hero's reaches one in play as read: her click attacks only a creature hostile to her (docs/re/cursor.md), and the shots and the strikes about her of the arts read take hostile creatures alone (docs/re/arts.md).
  So a creature neither hostile to the hero nor her follower that fights a living target runs about 700 from that target, at the run, at every blow it takes, and its fight takes it back at once; one that several foes strike in turn hardly fights at all.
- **Seen**: docs/re/evidence/ai.md, "The start's boss and bears in their fight".
- Of those bears: their flags word is their mode alone, `0x4000`, without bit 0, for `CreateNPC` writes its tags' word (`0x4839F6`) and adds no bit for a hostility, and wakes a creature of a word with bit 0 (`0x4839FC`: any word with it, not bit 0 alone).
  The hero's look tests the hostility by the sides (`0x548F30` with the hero, at `0x5472EC`) and gives a hostile creature without bit 0 the idle action alone (`0x54EA30`, which writes no AI state), and the update's timer wakes only the words of the bits `0x3` or `0x408` (`0x5375C0`), so neither wakes them.
  Woken, a creature without bit 0, or one in the action 3 or 5 whatever its bit, takes the behaviour that its word holds (`0x544401`–`0x54440F`, the AI's state 2), whatever its side, and one of no behaviour nor bit `0x2` goes dormant again ("Dormant and awake", "The awake part's gate"): so the bears' state 2 between their strikes, and their guards' behaviour attacks the nearest creature hostile to them within 500, the hero among them (`0x4EEE40`).
  A struck creature in a group raises its group's alarm at its death, and alive in one case of three where it is hostile to the local hero or that hero's follower (`0x5337CE`, `0x535DD3`, `0x46AE70`; "Groups", "The strikes' alarms").
  Each other member of the AI's state 0 takes the raiser's target where the raiser fights (the event `0x100`), else wakes (`sdk_WAKE`) while the raiser lives, and takes the local hero where the raiser died out of its strike or its shot.
  `sdk_WAKE`'s other callers are a dialogue's (`0x461DE6`), the hiring and the companions' (`0x54CFD6`, `0x54D0BB`, `0x52E7F8`, `0x53043B`), a struck master's followers of the flag 4 (`0x535FAD`), the risen dead's (`0x53ECA0`) and the giant spider's young (`0x4E58E4`).
  Their group's alarm wakes them (**confirmed** in the original: the bears all woken in one frame about 0.3 s after the hero's look woke the boss, from `0x46B336` in `0x46AE70`).
  The start script's `CreateNPC` puts them in one group by its tag `0x11` and its number (`0x483A46`, `0x4A9EF0`, the switch of its tags at `0x4826CA`).
  So the boss's strikes at them wake the others, a struck bear's tail raising the alarm in one case of three, and the others take their guards' behaviour.

## The bit `0x10` of `+0x200`

**Confirmed** by code unless marked otherwise, every test, store and mask of the bit in `+0x200` read.
The bit marks a creature in a doing that orders and reactions must not cut: an art, a cast before its act, a talk, a script's `Wait`, the emergence of `CreateNPC`'s tag `0x8D` (docs/re/fight.md, "Sides"), a mount's or a dismount's clip, a script's carry.
A creature that holds it is "a holder" below.

### What a holder does not take

| What | Its test | What the holder does not take |
|---|---|---|
| the event 4, an order to walk | `0x52EE6B` | any walk so ordered: the player's click, `NPC_Goto` outside the anim mode, the idle action's step, the look's stop of the mode 0, the heroes' push ("An order to walk: the event 4") |
| the event 7, the left click's order | `0x52FB88`–`0x52FB9A` | the attack, talk, pick-up or mount that the click orders, and `ActObj`'s mount; one of `+0x1F4` bit `0x2000` takes it ("The kept body's bit") |
| the event `0x100`, a foe | `0x52FA63` | a foe from a group's alarm, a guard's search, a cast's end, an art's end or a script's `Attack` without an art ("Foes among the creatures") |
| the event `0x101`, the dismount | `0x52FB7B` | the dismount of Shift with a left click on its own horse (docs/re/horses.md, "Getting off and being thrown off") |
| the event `0x105`, an art's or a spell's order | `0x52FDFE` | every such order, whoever sends it ("The orders of `0x105`" below) |
| the strike's event 5 | `0x534FAB` | the reaction and the tail, the damage taken all the same (docs/re/fight.md, "A strike at a holder of the bit `0x10`") |
| the parting | `0x545502` | the walk off a shared cell ("The peaceful creatures' behaviours") |
| a townsperson's meeting | `0x4FC5CB`, the mask `0x490` | the stop and the turn toward the townsperson that meets it ("Partners") |
| a mount's approach | `0x53D303` | a horse holding the bit, or ridden, stops the one that comes at it from beyond the mount's reach or walking (docs/re/horses.md, "Mounting") |
| the dialogue's cursor | `0x612692` | the speech bubble over it (docs/re/cursor.md) |

- The event 7's case is the event `0x101`'s too, which falls into it once its own test has passed (`0x52FB88`): with Ctrl the order's attack, without it the AI's state 1 toward the event's target (docs/re/netscript.md, "The talk's start").
- The test of the bit in the walk's case for a rider (`0x52F004`) never holds, a holder having dropped the event at `0x52EE6B` before it.

### What a holder does

- Its AI's idle state (`0x542B20`) reads no bit: it looks, wakes, takes its target and comes at it by its fight's states, which write the AI's state and the moving action themselves (**seen** for quest 74's demon, docs/re/fight.md, "Sides").
- The fight's specials write the AI's state 6 or 11 and the order block themselves ("The creatures' spells"), so a holder casts and makes its own arts.
- Its idle action (`0x54EA30`) reads no bit: it raises its group's alarm and fidgets in one case of ten ("The idle action").
- The idle action's step is the event 4, which it drops; an `Enter` function's creature has its home moved all the same, its home written before the send (`0x54F772`–`0x54F778`, the send at `0x54F7F4`; a group's member of no name of its own at `0x54F415`–`0x54F430`, the sends at `0x54F712`).
- `NPC_Goto` under the anim mode queues a walk (the kind 1, `0x59A885`) that writes the AI's state 2 and the moving action itself, with no event, so that a holder takes it (docs/re/netscript.md, "The anim mode and the creatures' queues").
- The behaviours (`0x4EE030`, `0x4EF150`) read no bit but at the townsfolk's meeting above.
- A player's horse whose rider (`+0x1EC`, an id from 1 to 16) holds no bit loses its own bits `0x490` at each tick that its standing action finds it idle (`0x544992`–`0x5449AA`).

### The orders of `0x105`

Every order of an art or a spell through the event `0x105` reaches the creatures' handler (`0x52E590`, the case `0x52FDE8`), which drops it alike for any holder:

- the engine's right button (`0x6172C0` at `0x617C2C`; docs/re/arts.md, "The right button");
- the engine's frame (`0x6105B0` at `0x610C27`, from `0x610380`; **hypothesis**: the right button held);
- an interface window's (`0x6D60E0` at `0x6D63AF`, not read);
- a hero's combo, its first step from the idle state (`0x542B61`) and its next ones from the combos' runner (`0x4FE870` at `0x4FEFF9`), which first clears the bit itself (`0x4FEF9E`; docs/re/arts.md, "A hero's combos");
- the art chooser of a creature of `+0x200` bit `0x40` (`0x5481F0`, docs/re/arts.md, "An art in a strike"), called from the strike's handler past its test of the bit (`0x535B9C`) and from the hero's look (`0x548048`, `0x54805B`);
- a script's `Attack` with an art, outside the anim mode at once (`0x4A3F9A`) and under it by its queue's step (`0x59E3D6`, the send at `0x59E66F`; docs/re/netscript.md, "The other kinds, the waits and the cinema").

The step of a queued `Attack` sends once and ends at the next tick where the AI's state is neither 6 nor 11 and the action not 4 (`0x59E573`–`0x59F2AA`), so that under the bit the entry ends with nothing done.
A player's hero (an id up to 16) also drops the event in the AI's state 6 or 11 (`0x52FDE8`–`0x52FDF8`).
No creature's own fight sends it: the fight's specials (`0x4D4E50`), the melee's approach (`0x4E1FDE`), the followers' healer (`0x4EF4E3`, `0x4F3F0F`) and the Dwarf's end (`0x514958`, the state 11) write the AI's state 6 or 11 themselves ("The creatures' spells").

### What sets it

| Setter | Where | On whom |
|---|---|---|
| an art, at its first run or at its act | the classes' executors (docs/re/arts.md, "A walk while an art plays") | its maker |
| a cast's action 4 | `0x51D3E9`, `0x51D420` | the caster, and the horse it rides |
| `CreateNPC`'s tag `0x8D` | `0x4833B1` | the creature made (docs/re/fight.md, "Sides") |
| a `Wait` of the conditions `0x58` to `0x5C` | `0x59CACE`, `0x59CC25`, `0x59CCB1`, at each tick that its condition holds | the waiting creature (docs/re/netscript.md, "The other kinds, the waits and the cinema") |
| a talk's start (`0x54CBB0`) of the mode 2, or of a mode other than 1 and 2 | `0x54CC65`, `0x54CCA5` | the hero of a `Popup`, the second creature of `NPC_TalkTo` |
| the talk's handler (`0x52AB70`) | `0x52BB18`, `0x52BD53`, `0x52BD94`, `0x52BEC4`, `0x52C711`, `0x52C74B` | the talker and the one talked to (docs/re/netscript.md, "The talk's start") |
| a mount's clip | `0x53D1FE`, `0x53D20D` (the AI's state 1); `0x4ED740`, `0x4ED75A` (an NPC's state 12) | the rider and the horse |
| a dismount's clip | `0x53AD4D`, `0x53AD5E` (the AI's state 1); `0x4EC6CB`, `0x4EC6DC` (the state 12) | the rider and the horse |
| a script's carry, the slot 255 | `0x59E253` | the carrier (docs/re/netscript.md, "The other kinds, the waits and the cinema") |
| the network's events `0x207` and `0x209` | `0x53658D`; `0x536677`, `0x536685` | **hypothesis**: another player's creature, its cast and its mount |

The re-seat of a rider on its horse (`0x52D7A0`, called by the creatures' update at `0x537DA9`) sets it on the rider and clears it again at once (`0x52D8D1`–`0x52D8E9`).

### What clears it

| Clear | Where | When |
|---|---|---|
| the stop `0x54E6D0` | `0x54E788` | a creature in an action or an AI's state other than 0 and of a health of 2 or more: a knock-back, a stun, a `Wait`'s tick, a script's stop |
| an art's end | the executors' sub-state 2 (`0x4FF257`, `0x50E8B9`, `0x51494D` through `0x4FC8E0`) and their own ends (`0x50072A`, `0x5019BD`, `0x503AF9`, `0x504886`, `0x506961`, `0x50ADE3`, `0x50B6E4`, `0x50CE92`, `0x512A06`, `0x517212`, `0x5194A8`, `0x519B78`, `0x519EC0`, `0x51A7C7`) | its maker, at the art's end or its act (docs/re/arts.md, "Which arts end at their act") |
| a combo's next step | `0x4FEF9E` | its maker, before the step's order (docs/re/arts.md, "A hero's combos") |
| a cast's act | `0x5293E4` (through `0x4FC8E0`), `0x529430` | the caster, and the horse it rides ("The creatures' spells") |
| a `Wait`'s end | `0x59CB56` and the others of docs/re/netscript.md, "The other kinds, the waits and the cinema" | any condition but `0x58` |
| a talk's start of the mode 1 | `0x54CC08` | the first creature of `NPC_TalkTo` |
| a talk's end | `0x52C2E6`, with the bit `0x80` | the talker (docs/re/netscript.md, "The dialogue's run") |
| the event `0x10C` of the value 1 | `0x53051B`; `0x52E949` in the AI's state 9 | a creature in the talk's action 7, its sub-state then 2 |
| the walk's state 2 | `0x4EE2B6`–`0x4EE2EF` | a creature whose model is not loaded (`0x44C320`) or whose type is of the category `0x20`, outside the sub-state 100: it takes the action 0, the AI's state 0 and the sub-state 0 |
| a townsperson's stop | `0x4F31FA` | the roll of 10 to 25 ("The roll"), with `+0x261` 0 and the AI's state 0 |
| the standing action | `0x544917`–`0x544948` | a player's hero, or a creature that one leads (`+0x251` from 1 to 16), idle; a player's horse whose rider holds no bit (above) |
| the melee's and the fight at range's reset | `0x4E034D`–`0x4E039A`, `0x4DC01F`–`0x4DC06C` | a fighter found not alive (`0x549080`: its action 6 or its health 0) at its fight's tick, which takes the action 0 and the AI's state 0; in a network game one simulated here alone |
| a mount's end | `0x53DC4F`, `0x53DC76`; `0x4ED3E8`, `0x4ED40F`; `0x52D8BF`, `0x52D8E9` | the horse and the rider, so that neither holds it while riding (docs/re/horses.md, "Mounting") |
| a dismount's end or a throw-off | `0x52D773`, `0x544F3C`–`0x545081`, `0x53DD6F`–`0x53E27E`, `0x4ED95A`, `0x4ED9B3`, `0x4E8F57`, `0x550455`, `0x55200E`, `0x552209`, `0x56E5BA`, `0x53F192`–`0x53FA2D`, `0x5FC07A`, `0x4A1792` | the rider (with bit 4) and the horse (with bit 8) |
| the network's events `0x209` and `0x20A` | `0x536761`, `0x53676F`; `0x5367EA`, `0x53680D` | **hypothesis**: another player's mount and dismount |
| a copy of the whole word | `0x493C87`, `0x493EFD` (a sector's kept record); `0x54B6F1` (a creature's stream) | the bit as the record or the stream holds it; the stream's other readers `0x54C06F` and `0x54C9EC` keep it as it stands (docs/re/spawning.md, "The sectors' functions") |

A `Wait` of the conditions `0x58` to `0x5C` sets the bit and then stops its creature at a tick whose AI's state is not 0 (`0x59CCB8`), whose stop clears it again: between two ticks it holds the bit only from a tick that found it idle.

## A held creature

**Confirmed** by code, and **seen** where marked.
A creature is held while its `+0x200` has the bit `0x40000`, which its timer's firing clears; among the holds are a knock-back's (the event 3, docs/re/arts.md, "The kicks"), the Gladiator's jump's stun (1003), his backbreaker's hold (1010), his bare-handed `Attacke`'s, his roar's (1014), the Dark Elf's 1042, the Dwarf's 1083 and a swooping flyer's fall ("Foes among the creatures"), each setting its timer (`+0x208`) to fire some seconds on.

- **What the hold stops.**
  - The AI's idle state: `0x542B20` returns at once (`0x542B4B`), so that the creature neither looks, wakes nor takes a target.
  - Its standing action (`0x544890`, the test at `0x5448CA`) and its moving action (`0x4F4770`, at `0x4F479E`), which return at once: it takes no step, a walk ordered standing in its sub-state 0.
  - The struck creature's reaction in the event 5's handler, which a held one passes over (`0x53588F`): its hit clip, the slot 175 at the rate 3.0 (`0x535950`–`0x535981`), or for one walking (the action 1) struck from farther than 300 with a weapon of the ranged kinds that `0x427ED0` admits (7, 12, 13 and 14), its standing clip and a stop (`0x5358E0`–`0x53594E`; docs/re/fight.md, "The struck creature's hit clip").
  - The tail's turn: one in a throw's flight (`+0x14` bit `0x100000`, `0x535B4F`) and one held (`0x535B5C`) leave for `0x535D94`, so that such a struck creature takes the flags' bit 0 (`0x535AC0` for an NPC, and `0x535DA0` for a held one of any kind) and, in a group, the alarm in one case of three (`0x535DA6`), and keeps its AI's state, its sub-state and its target.
  - `sdk_WAKE`, which skips it ("Dormant and awake").
- **What it does not stop.**
  The creatures' update runs the AI's switch (`0x539833`) whatever the hold: its one test of the bit is the timer's clearing of it (`0x53952A`), and none lies between that and the switch.
  The melee state (`0x4E0300`) tests the bit on its target alone (`0x4E0674`, a held player), the attack action (`0x4E4CF0`) not at all, and the event `0x100` tests no hold (`0x52FA63`).
  So a held creature in the AI's state 4 decides on and strikes a foe within its band, but walks to none (**seen**, the `Attacke`'s run below).
- **A held hero's foe stands off** (**confirmed** by code, and **seen** for the type 56).
  At each tick of the melee state the creature looks at its target (`0x4E066C`–`0x4E069B`): where that is a player's hero (its id `+0x0C` 16 or below) whose `+0x200` holds the bit `0x40000`, the type 56 always, and a creature of any other type where `rand() % 1000` falls below the balance's `SleepIdleSetIdleChance` (`0xAD577C`, read from its key `0x95B870` at `0x5F1F1E`; the balance's `+0x12EC`, 20 in the GOG balance), stops (`0x54E6D0(1, 0)` at `0x4E4C69`: the AI's state 0 and the action 0) and leaves the state for that tick.
  So a creature whose foe is a held hero stands off from it: the type 56 at once, and another type at 2 % a tick, some 45 % of them within a hold of 3 s (**estimate** from the roll), until its idle state takes its target again.
  **Seen** for the type 56 (docs/re/evidence/ai.md, "The type 56 standing off the held hero"): after each strike of its dash it stood in the AI's state 0.0 and the action 0.1 from the next tick for 3.2 to 3.4 s, took the AI's state 4 again some 0.4 s after the hold had ended, and struck 3.9 to 4.1 s after the dash's strike.
- **The player's hero held** (**confirmed** by code, and **seen** where marked, docs/re/evidence/ai.md, "The Vampiress held by a type 56's dash: eighteen runs"): the event 3's taker (`0x531AF7`) holds a player's hero as it holds a creature, whoever sends the event, the type 56's dash and a whirlwind's bolts alike.
  Its case (`0x531ACD`) in a single player's game first asks her the query `0x50` (`0x531AE3`–`0x531AF1`), which a set 55 of eight pieces or her bonus 861 may answer yes, and then takes nothing (docs/re/arts.md, "The kicks").
  Else it tests nothing before it holds (`0x531AF7`–`0x531BBB`): it sets the slide's count `+0x24D` to the event's value, the slide's bit `0x20000` and the sender `+0x259`, and stops her (`0x54E6D0(0, 1)`, its second argument passing over the test of the local client).
  It then sets her timer to fire 3 s on (`+0x208` the period `+0x204` less 3.0, `0x890768`) with the bit `0x40000`, clears `+0x36D` and `+0x371`, and makes the burning light 816 at her (`0x531BB6`–`0x531BBB`).
  - **The stop** does nothing to a hero standing idle, her action and her AI's state 0, nor to one of a health below 2; else it plays her standing slot (`0x5467A0(0)`) with no blend and the loops `FLT_MAX` where that is not her slot in play already (`0x54E778`, docs/re/motions.md, "A creature's first clip"), and sets the action 0 in its sub-state 1 and the AI's state 0.
    So a walk, a strike or an art that she was making as the knock came is dropped, and so is an order given during the hold where another knock comes before it ends.
  - **The slide** takes her away from the sender as far as the count falls, at about 400 a second (`0x594D12`–`0x594DC7`): the event's value and the last frame's step past 0.
    **Seen**: 60 to 75 units in 0.15 to 0.2 s for the dash's 60, one cell, in each of 17 knocks, with the god mode and without; 84 to 87 for each of a whirlwind's three knocks of 80.
  - **What she can do**: the hold stops her moving action's steps (`0x4F479E`) and her standing action (`0x5448CA`) as it stops a creature's ("What the hold stops"), and spares her the blows' damage ("No damage" below), and nothing else of hers: of the bit's tests (`0x4DC2EE`, `0x4DC375`, `0x4E0674`, `0x4F479E`, `0x53588F`, `0x535B62`, `0x535D94`, `0x53952A`, `0x542B4B`, `0x543E93`, `0x5448CA`, `0x5474AB`, `0x56E38D`, `0x59F59C` and `0x806177`, a byte scan of the executable), none lies in the click's orders, the attack action (`0x4E4CF0`), the arts' executors or the potions' drinking.
    - A walk clicked during the hold is taken, the moving action in its sub-state 0, and waits: she takes no step, and as the timer fires she walks to the clicked cell, her walk's slot 41 starting at the blend 0.125 (**seen**, 2.995, 3.020 and 3.034 s after the knock).
    - An attack clicked on a foe within her reach strikes at once: her AI's state 4, then the action 3 with her attack's slot 84 at the blend 0.25, its blow landing 1.25 s after the knock, in the hold (**seen**); one on a foe beyond her reach would wait in its approach as the walk does (**hypothesis**, by the moving action's test).
    - An art that brings her near its target waits in its approach so: the Vampiress's kick 1076 ordered 0.4 s into the hold took her AI's state 11 with the moving action's sub-state 0, and as the hold ended she played the kick's slot 151 and kicked, its event 3 of 500 reaching the 56 3.83 s after the knock (**seen**); an art made where she stands was not staged (**hypothesis** that it is made at once, no executor testing the bit).
    - The healing potion's key drinks at once: her health, 60 of 129 at the key, was 60 at 0.68 s into the hold and whole at 0.76 s, some 0.1 s after the key (**seen**; the belt's count not read).
    - Whether she turns to a foe that she strikes during the hold was not read.
    - Her terror fells no creature while she is held: the hero's look tests her own bit (`0x5474AB`; docs/re/fight.md, "The terror (852)"); not staged.
  - **No damage**: a held player takes every blow's damage as 0 (`0x56E38D`–`0x56E399`, in the knock-down's block, docs/re/fight.md, "A knock-down"), so that she is spared whatever strikes her for the hold's 3 s.
    **Seen**: docs/re/evidence/ai.md, "The held Vampiress's blows of no damage".
  - **Her clip**: nothing replaces her clip in play while she is held, her standing action, which plays her new clips as she stands, being refused (`0x5448CA`), so that the standing slot that the stop played, or the clip that she stood in, loops on (**seen**: her slot in play `+0x64`, read at `0x5448CA` at each tick, 15 throughout the hold).
    Standing idle at the dash's knock, she took her hit clip 175 over the clip in play at the rate 3 and the weight 0.1 (`0x593770`) from the strike's reaction, which comes before the event 3 in the same frame (docs/re/fight.md, "The struck creature's hit clip"); knocked as she walked, she played no hit clip, as a walking hero plays none, and the stop's standing slot took the place of her walk with no blend (**seen**: `0x5930B0` with the slot 15 and the loops `FLT_MAX` in the knock's frame).
    The blows and the bleed's ticks that struck her during the hold played no hit clip (`0x53588F`), and those after it did (**seen**).
  - **The burning light** 816 is made at her at each knock (`0x531BBB` reached at each, **seen**) and lives the hold's 3 s (docs/re/arts.md, "The kicks"); **seen** in the frames, a bright light at her head 0.1 to 0.4 s after the dash's knock, not told apart from the dash's own sparks, and a white puff at her side from 1.0 to 2.9 s, gone at 3.3 s.
  - **Its end**: her timer fires 3 s after the last knock and clears the bit where the slide is over ("Its end" below), each knock setting the 3 s anew; her own AI waits so, her orders taken up at the firing, as a creature's waits.
    **Seen**: docs/re/evidence/ai.md, "A whirlwind's three knocks and a clicked walk".
  - **A whirlwind's bolts** (**confirmed** by code and **seen** below): each bolt that meets her hands her its knock, the event 3 (`0x5AD30D`), before its strike, the event 5 (`0x5AD3A6`; docs/re/arts.md, "The Mage's other spells", the whirlwind 29), and each event runs her handler at once, on the bolt's own pass (docs/re/objects.md, "How the strike's event is made and kept").
    So the knock holds her before its own strike is resolved (`0x56B130`), and the resolution takes that blow's damage as 0 (`0x56E38D`–`0x56E399`, "No damage" above): a whirlwind that knocks her back hurts her by none of its bolts, the first bolt's hold sparing her the blows of the bolts after it as well as its own, and each later pass of a bolt, a second after the last, knocks her again before it strikes.
    What the resolution does before the damage's block it still does: the poison's roll (`0x56DFB3`, docs/re/fight.md, "The poison") may give her the effect 30 of a bolt whose blow comes to nothing.
    Each knock sets the slide's count to its value anew (`0x531AF7`), so that bolts meeting her in one frame slide her as far as one of them does, and sets the 3 s anew from its own frame.
    Where the `lord` cheat (`0x182EE3C` bit 1) or the creature's `+0x2B7` bit 8 passes over the block (docs/re/fight.md, "A knock-down"), the hold makes no blow 0.
    **Seen**: docs/re/evidence/ai.md, "A whirlwind's bolts knocking the Vampiress back".
- **The hit leaves the hold as it is.**
  Neither the strike's resolution (`0x56B130`) nor the event 5's handler writes the bit, `+0x204` or `+0x208` on a held creature's path: the handler's one write of them, the swoop's fall (`0x535D30`–`0x535D64`), lies past the hold's test.
- **Its end.**
  At the firing of the timer the creatures' update wakes an idle creature of the flags' bits `0x3` or `0x408`, its sub-state 1 with the jitter (`0x53947B`–`0x53951E`), then clears the bit where the bit `0x20000`, a slide, is clear (`0x539524`–`0x53954A`), and tells the network (`0x54D760(0x11A)`).
  The AI's switch comes later in the same update, so that a creature woken so takes its target in that tick ("Dormant and awake"), and its melee decides at the next tick and walks or strikes at the one after ("The two steps after its end" below); a blow that came while it was held gave it the flags' bit 0, one of the bits that wake it.
- **The two steps after its end** (**confirmed** by code and **seen** below).
  - The update fires the timer within the block that its count's test opens (`0x537F8E`–`0x53954F`), wakes the creature and clears the bit there (`0x53947B`–`0x53954A`), and then runs the AI's switch once (`0x539833`, one jump through its table, no second pass) and the action's switch after it (`0x539928`).
  - Woken so, the idle handler (`0x542B20`) takes its target up in that update: it sets the AI's state 4, or 8 with a ranged weapon in a hand, its sub-state 0 and the target `+0x104` (`0x54427A`, `0x544285`, `0x54429A`, `0x5442A3`), raises its group's alarm in one case of two, and returns with no action ordered.
  - At its next tick the melee's sub-state 0 decides (docs/re/fight.md, "Melee: the AI's state 4"): within the band it takes the sub-state 2 (`0x4E139C`), beyond it the sub-state 1 and its gait's roll (`0x4E13C4`–`0x4E13E3`), and returns, the creature still standing.
  - At the tick after that the sub-state 1 points the moving action at the target, or at the step back's point nearer than the band, and takes the sub-state 2, the walk beginning in that update; or the sub-state 2 strikes (the attack action 3).
  - So a creature that a hold's end lets go stands through the tick of the end and the next, and first steps in the frames after the second tick past the end, 0.2 to 0.25 s after it at ticks of 0.1 to 0.117 s; one in its band strikes at that second tick.
  - The chain is the idle handler's take-up, not the hold's, so that every take-up of a target by the idle state takes those two steps before the melee walks or strikes, the hero's look's wake and the creature's own timer's among them (**confirmed** by code; seen here for the holds' ends alone); in the state 8 the decision of the next tick shoots in its own update (docs/re/fight.md, "At range: the AI's state 8"), one step.
  - A hold that does not stop, the bare-handed `Attacke`'s, leaves the creature in its fight, and its moving action takes its first step in the update of the end (**seen**, below); the effect 15, which holds by the time's factor and not by the bit, leaves the AI running, and its remover lets the creature go on with what it did at once ("A hold set from outside" below).
  - **Seen** (docs/re/evidence/ai.md, "A goblin's updates after its hold, its stun and its kick"): let go, a goblin's update fired its timer and left it in the AI's state 4.0, the next took 4.1 with its gait rolled, the one after 4.2 with the moving action 1.1, and its first step came 0.23 to 0.31 s after the let-go; so too at a jump's stun's end and a kick's.
    A goblin kicked some 1,110 off the hero took no target at the end (beyond the 800 it attacks from, "Dormant and awake"), and the walk it had taken during its hold (the moving action 1.0) stepped in the update of the end.
- **Its timer's count** (**confirmed** by code).
  The creatures' update counts the timer only where the creature's `+0x39`, the client that simulates it, is the local one (`0x537F2F`–`0x537F34`, else on to `0x53959C` past the firing), and adds no time to it while the creature is in a throw's flight (`+0x14` bit `0x100000`, `0x537F3D`), whose firing it still tests.
  Before it adds the frame's time it sets a count below −150 to 0 (`0x537F45`–`0x537F58`, the float `0x8911C8`) and a period above 150 to 5 (`0x537F5E`–`0x537F71`).
  It fires where the count is above the period, which it then takes off until the count is no more than the period, a count still above ten periods set to 0 (`0x537F8E`–`0x537FE3`).
  So no hold lasts longer than 150 s and a period from its setting: a count set back further is put to 0 at the next update, and the hold ends a period later.
  So a hold whose creature is thrown lasts the flight's time beside its own: the backbreaker's below ended 5.5 s after the take-up (**hypothesis**: the flight was not timed).
- **The holds that stop.**
  Every hold but the bare-handed `Attacke`'s stops the creature first (`0x54E6D0`: the AI's state 0, the action 0), so that it stands in the idle state that the hold stops: the backbreaker's as it takes its target up (`0x5030E4`, on a target that `0x549080` finds alive), the jump's stun (`0x500978`), the event 3's (`0x531AF7`), 1042's, 1083's and the swoop's fall's.
  The backbreaker's let-go strikes (`0x5017C9`) after it throws its target (`0x44DED0` at `0x501769`), so that the tail finds the target both in flight and held; the roll that may bring its timer within 0.5 s (`0x501815`–`0x501845`) comes after the strike (docs/re/arts.md, "The Gladiator's").
  The jump strikes (`0x50091D`) before it stuns (`0x500978`): the tail turns a creature that it strikes while not held yet, and the stun then stops it.
- **Its clip** (**confirmed** by code; the lying **seen**).
  The standing action (`0x544890`) returns at once while the creature is in a throw's flight (`+0x14` bit `0x100000`, `0x5448B7`) or held (`0x5448CA`), and the stop of a hold (`0x54E6D0`) starts no clip but the standing slot, with no blend, for a creature that was not idle (`0x54E778`, "The player's hero held" above), so that nothing replaces a clip played once after it while the hold lasts: the clip ends on its last frame and the creature keeps that pose (docs/re/motions.md, "The fight stance").
  The backbreaker's target plays its hit clip 175 once as it is taken up (`0x50317B`) and hangs in its last pose; let go, it plays its dying clip 173 once (`0x5016D2`, the creature's `+0x2C`, `0x5930B0`, a clip with no blend), nothing queued after it, and the throw's step (`0x44DFE0`) plays nothing as it lands, clearing the flight's bit once its velocities fall below 1: so it falls and lies in the dying clip's last pose, on the ground, until its timer fires (docs/re/arts.md, "The Gladiator's").
  **Seen**: docs/re/evidence/ai.md, "The backbreaker's goblin lying in the frames".
  As the timer fires the creature wakes and its AI's switch takes its target in that tick ("Its end"); its moving action starts its gait's clip with no blend, or its standing action changes the clip at once, less than 0.15 s of the clip played once being left (docs/re/motions.md, "The fight stance"), so that it is up in a frame with no clip of its rising (**seen** below).
  **Seen**: docs/re/evidence/ai.md, "The backbreaker's goblin: its clips, its fall and its rising".
  The same holds, by the same two tests, for any clip that a creature plays once while it is held or in a throw's flight, the Dwarf's 1083's thrown target's among them (docs/re/arts.md, "The Dwarf's"); which other holds' makers play such a clip was not read one by one.
- **Seen** (docs/re/evidence/ai.md, "Goblins held by the Gladiator's backbreaker, jump and bare-handed Attacke"):
  - the backbreaker's and the jump's goblins, struck by the hero while held, stood in the AI's state 0.0 and the action 0.1 until their holds ended, took the AI's state 4 in that tick and struck the hero 1.0 to 1.7 s later;
  - the bare-handed `Attacke`'s goblin, held with no stop, struck the hero twice in the next 2.4 s; the hero walking past it, it took the AI's state 4 in its sub-state 2 and the moving action in its sub-state 0 at once but stood on its cell for 1.1 s until its hold ended (`0x539538`), then took the moving action's sub-state 1, walked a cell and struck.
- So a held creature that the hero strikes waits for its timer: the tail neither turns it nor changes its hold, and the holds that stop it leave it in the idle state, which does nothing while it is held.
  A creature that fights as it is held, the `Attacke`'s target or one that the event `0x100` sends at a foe, fights on within its band and takes no step of its moving action until its timer fires (a bat felled from its swoop and sent so swooped again while held, "Foes among the creatures": **hypothesis**, the swoop's flight not the moving action's).

**A hold set from outside** (**confirmed** by code and **seen**): a hold's fields alone hold a creature still as the knock-back does, and its count alone lets it go.
- **The fields**: a creature stopped where it is not idle (`0x54E6D0(1, 0)`, the AI's state 0 and the action 0, the idle state that the hold stops, as "The holds that stop" do), with the bit `0x40000` of `+0x200` and the count `+0x208` at the period `+0x204` less some seconds, is held for those seconds, at most 150 and a period ("Its timer's count").
  Without the stop a walking creature stays in its walk (**seen**: a goblin held so in its idle step, the AI's state 0 and the action 1, went on a cell and stood in the moving action's sub-state 1, its step refused, `0x4F479E`, until it was let go).
- **The let-go**: the count at the period lets the creature go at the next update, which fires the timer, wakes it and clears the bit where it does not slide ("Its end").
- **Seen** (docs/re/evidence/ai.md, "A goblin held by the original's driver"): a goblin warrior held so for 10 s stood in the AI's state 0.0 and the action 0.1 for those seconds and struck again as they ended; held for 60 s and let go 2 s later, it struck within 0.5 s.
- **The effect 27**, which sets the same bit (docs/re/arts.md, "The effects"), is no way to hold a creature longer: its taker leaves the bit, and the creature's own timer clears it at its next firing, whatever the effect's seconds.
- **Seen**: docs/re/evidence/ai.md, "Goblins held by their fields from a second Frida session".
- **The effect 58 does not hold** (docs/re/arts.md, "The effects"): its pace 0 makes the gait's speed and its clip's rate 0 (docs/re/movement.md, "The speed"), so a creature under it that comes at a foe stands on its cell in the moving action, frozen in its walk's pose, while it decides, turns and strikes at a foe within its band, its hit clip playing as it is struck.
  **Seen**: docs/re/evidence/ai.md, "A goblin under the effect 58".
- **The effect 15 of 0 does not hold either**: it freezes the creature's clips and its gait in whatever it does, its AI going on (docs/re/arts.md, "The effects"); **seen**: a goblin given it for 6 s as it struck the hero stood frozen in its strike's sub-state 3.2 and took the strike up where it was as the effect went.

## The ticks before a fight acts

**Seen**: docs/re/evidence/ai.md, "The ticks before a fight acts: the runs' setup".
No way into a fight orders an action: each sets the AI's state 4 or 8, its sub-state 0 and the target, and the fight's first walk or strike waits for the creature's own updates after it, the melee deciding at the first and walking or striking at the second, the fight at range shooting at the first at a target from 250 to 650, and else moving, or shooting, at the second as the melee does (docs/re/fight.md, "Melee: the AI's state 4", "At range: the AI's state 8", "The tick between the decision and the move").
So the ticks come of where in the tick the entry runs: in the creature's own update, its AI's switch run already, so that its next update is the first; in another creature's update, before or after the creature's own in that tick (the hero's first, "The world's tick"); or between two ticks, in no creature's update.
The ticks below count from the tick of the entry to the update whose action's switch (`0x539928`) starts the walk, the strike or the shot.

| Way in | Where it runs | To the first walk or strike | To the shot |
|---|---|---|---|
| the idle state's take-up (`0x542B20`, `0x54427A`–`0x5442A3`) | its own update | 2 | 1 |
| a guard's attack (`0x4EF150` of the bit `0x4000`, the event `0x100` sent to itself) | its own update, in the AI's state 2 | 2 | 1 |
| a turned creature's behaviour (`0x4EF150` of the bit `0x40000`, its case at `0x4EFE3F`, the event `0x100` sent to itself) | its own update, in the state 2, which its idle handler gives it at the tick before | 3 from that idle update, 2 from the event | 2 and 1 |
| a follower's behaviour taking its master's target (`0x4F4044`–`0x4F4248`, the event `0x100`) | its own update, in the state 2 | 2 | 1 |
| a group's alarm (`0x46AE70`, the event `0x100` to each idle member) | the raiser's update: its take-up's (`0x54428E`–`0x5442DC`) or the one in which a strike kills it or leaves it alive (`0x5337CE`, `0x535DD3`) | 1 for a member updated after the raiser, 2 for one before | 0 and 1 |
| a struck creature's turn on its striker (the event 5's tail, `0x535C32`–`0x535C45`) | where the blow lands: a strike's, and a gun's shot's at its start (docs/re/fight.md, "A gun's shot"), in its striker's update; an arrow's, a bolt's or an effect's object's between two ticks | a strike or a gun's shot: 1 for a creature updated after the striker, the hero's strike always, 2 for one before; a missile: 2 | a strike or a gun's shot: 0 and 1; a missile: 1 |
| a follower's alert of a creature coming at its master (`0x4E0010`) and a struck master's call (`0x535E8F`) | the update of the creature that comes at the master or strikes it | 1 after it, 2 before | 0 and 1 |

The column of the shot is a shot's at a target from 250 to 650; at range a move, or a shot nearer than 250 or farther than 650, comes at the ticks of the first walk or strike, the sub-state 0 of the state 8 ordering nothing for it (docs/re/fight.md, "The tick between the decision and the move").

- **The event `0x100`** (`0x52FA63`–`0x52FB2B`, **confirmed** by code): a creature of `+0x200` bit `0x10` ignores it, and a ridden horse hands it on to its rider; a creature in the AI's state 4 or 8 in its sub-state 0 keeps its state, its sub-state and its target; any other, in the state 4 or 8 of another sub-state too, takes the state 8 with a ranged weapon in a hand (`0x54A2A0`) or the `+0x200` bits `0x600000`, else 4, the sub-state 0 (`0x52FB19`) and the event's foe for its target (`0x52FB25`).
  It orders no action and stops nothing, so that a walk goes on through the tick, and its ticks are those of the update that sends it.
- **The struck creature's turn** (the event 5's tail, "Foes among the creatures"): from another state it takes the state 4 or 8 (`0x535C32`), the sub-state 0 (`0x535C39`) and the striker (`0x535C45`); one in the state 4 or 8 already takes the striker alone (`0x535CD7`), its sub-state kept.
- **The guards** (**seen** at the garrison of 52,39, a hostile goblin warrior 76 among them): the swordsmen 1497 (the type 295) and 23, standing, took the state 4.0 by the event in their own updates and walked or struck at the second update after it, five times: four walks, at 4.1 and then 4.2 with the moving action, and one strike, at 4.2 and then the action 3; the archers of the type 288 took 8.0 so and shot (the action 5.1) at their next update, 27 times, and 13 times one decided there at a target nearer than 250 or farther than 650 and took 8.1: standing, it walked at the one after, eight times, or went to melee, once; strolling, it strolled on (docs/re/fight.md, "The tick between the decision and the move").
  Between its shots an archer guard came back to the event by the idle state: its shot over and its AI in the state 0, the idle handler's sub-state 1 gave it the state 2 (`0x544303`), whose behaviour sent the event at the next tick, and the shot came at the one after.
- **The decision stops a walk** (**seen**, and **confirmed** by code): the guard 23, sending the event as it strolled, walked on through that tick, stood at the next in the AI's state 4.1 and the action 0.1, and walked at its target at the one after; two creatures of the type 567 by the Dark Elf's start, taking the hero up by the idle state in their idle steps, did the same; and the alarm's members below, walking as it reached them, stood at their decisions in that tick.
  The melee's sub-state 0 puts any action but a strike and the standing one to the action 0 in its sub-state 0 before it decides (`0x4E06DD`–`0x4E06F6`), and the standing action takes its sub-state 1 in that update's action switch; the sub-state 6 decides past that stop, and the state 8's decision stops no walk, a stroll going on into its sub-state 1 (docs/re/fight.md, "The decision's tick", "The tick between the decision and the move").
- **The turned creature** (**seen** on goblins under the Dark Elf's confusion 1051): a goblin that the confusion turned (its flags `0x40001`) and stopped between two ticks took the state 2 at its next update, its flags' bit 0 cleared (`0x544303`; its sub-state written at `0x544418`), sent itself the event `0x100` against another goblin at the one after, decided at the third and walked at the fourth.
  One that waits in the state 2 with no creature of the hero's list within 1,000 sends the event at the first tick that finds one, and acts two ticks after it, one at range (by code).
- **The alarm** (**seen** on two groups of a fill, goblin warriors 76 and creatures of the type 128): the hero's look woke the members together, and the first updated of them, the highest id, took the hero up and raised the alarm in that update (its range 0); the five others, updated after it in that tick, took 4.0 by the event there, decided in their own updates of the same tick and walked at the next, in both groups.
  The creatures' updates ran there from the highest id down, as the town's did (the order of a sector's list, not read in the code); a member updated before the raiser decides at the next tick and acts at the one after (by code; not seen, the one alarm of a lower id's raising finding its two members updated before it in a strike already).
- **The struck creature** (**seen**): the Dark Elf's Hardhit 1066 on an idle goblin that the look did not wake turned it in the hero's update, and it decided in its own update of that tick and walked at the next; four arrows of the garrison's archers turned the goblin above in no creature's update, some 70 ms after a tick's updates, and it decided at the next tick and walked at the one after each time; the Gladiator's four kicks' events 3 came in his update too (docs/re/arts.md, "The kicks").
- **The archer's take-up by the idle state**: one tick to its shot, by code (docs/re/fight.md, "At range: the AI's state 8"), as the guards' archers took it by the event, which writes the same state, sub-state and target (above); an archer's own take-up was not seen, the thieves 304 at hand holding no bow.

Where in the tick the original's scripts and spells send their creatures into a fight is not read.

## The guards' mode on a hostile creature

**Confirmed** by code where a sentence names its instructions, and **seen** where the end of this section tells: the word, the stand on guard, the attack from 500 and the torch.
A fill's run that a `ReplaceSpawn` entry of the tags `0x08` and `0x46` changes makes its creatures hostile with the flags word `0x4001`, the guards' mode beside bit 0 (docs/re/spawning.md, "`FillSector`"; docs/re/netscript.md, "`ReplaceSpawn`: the fills of an area"): quest 58's undead of the areas 1 and 10 among them.
A run changed by an entry of `0x0E` and `0x46` makes peaceful creatures of the word `0x4000`, guards as "The peaceful creatures' behaviours" has them.
`CreateNPC`'s hostile guards carry the mode alone, the start's bears' `0x4000` ("Foes among the creatures" above), and are guards whenever they wake; bit 0 makes a fill's one a hostile creature first, and a guard at its steps:

- The bit's readers, the instructions that test that bit of a word loaded from `+0x1F4` and the masks that hold it (`0x1006DCF8`, `0x1006DCFB`, `0x1006DD08`; a word handed on to another function before its test is not among them): the AI's state 2 and the guards' branch of the behaviours (`0x4EE081`, `0x4EE1A4`; `0x4EF972`), the idle handler (`0x542CCA`, `0x543091`, `0x544401`), the standing action's wake of a crowded creature (`0x54646C`), the talk of a type's dialogue (`0x5499A0`, docs/re/netscript.md, "Dialogues"), the doings' icons (`0x599F5A`, docs/re/interface.md), the step's test of a follower in the way (`0x4F80D0`, `0x4F8340`, docs/re/movement.md), the end of a walk and the behaviour of a follower of the flag 4 (`0x4F56CE`, `0x4EF6C6`), the sides that `SetNPCState` gives (`0x461CAC`, docs/re/netscript.md) and the stable horses' stamps by their trader's word (`0x462704`, `0x484FBF`, `0x5383E9`, docs/re/horses.md).
  The hero's look (`0x547070`), the fights' states (`0x4E0300`, `0x4DBFC0`), the events' handler (`0x52E590`), the group's alarm (`0x46AE70`) and the creature maker's choice of a side (`0x480D40`) hold none.
- Idle (the AI's state 0) it is a hostile creature like any of bit 0: its own timer wakes it (the bits `0x3`), the hero's look wakes it within 800, or 400 while the hero moves, and gives it the idle action farther off, and awake it goes the hostile creatures' way of `0x542B20`, the walk home, its target, the test of the levels and the attack from within 800 ("Dormant and awake", "Foes among the creatures").
  The handler takes that way for a creature of bit 0 and of a behaviour only while the local hero is there and alive (its AI's state not 9, its action not 6, its health `+0x4D8` not 0) and the creature is hostile to it (`0x543091`–`0x5430F4`), where the hero is within 1,500 along x and 1,000 along y, the far test coming first (`0x542FC6`–`0x542FEE`; "Dormant and awake"); else it clears bit 0 for good (`0x5430F6`) and gives the creature its behaviour, so that one woken while the hero lies dead is from then on a guard of the word `0x4000`, as the bears are.
  So a hero that far leaves a creature's bit 0 as it is, whatever its life.
- An order to walk does not walk it.
  The event 4 gives a creature that takes it the AI's state 2 with the order's point (`0x52F142`; a standing one nearer than 30 to the point along both axes only turns, `0x52F08C`), and the state 2 carries the order out, the point copied into the moving action, only for a creature with none of the flags that `0x4EE030` passes on (`0x4EE220`–`0x4EE299`); one of the guards' mode runs the guards' behaviour instead, whatever its bit 0 (`0x4EE1A4`), which reads nothing of the order.
  The orders that reach a hostile creature of a fill are the idle action's steps, its own and those of its group's members (`0x54EA30`, "The idle action" above), and a step moves the home of a creature of no name of its own to its point before it sends the event.
- So at the tick after a step the guards' behaviour runs (`0x4EF972`–`0x4EFD0E`), in this order:
  1. with `d`, `0x5370B0`'s rounded straight distance to the local hero, above 1,500 (`0x4EF97D`–`0x4EF992`), it goes dormant and ends its tick, walking or not (`0x4EF998`–`0x4EFA26`; "A behaviour's far dormancy" above):
     its AI's state and sub-state 0, its standing clip where that is not in play, and its timer's count `period − ⌊d / 250⌋ + (rand() % 10 + 1) · 0.33333334`, its action untouched;
     so the step is not walked, though the home has moved, and a guard that walks walks on to its point, dormant;
  2. by night, of an odd id and with nothing in its slot 12, it takes a torch, and by day it puts a torch away (`0x4EFA2B`–`0x4EFAFD`, "The peaceful creatures' behaviours");
  3. its doing `+0x261` becomes 5 (`0x4EFB03`);
  4. with the nearest living creature of the 3 × 3 sectors to which it is hostile within 500, the hero among them (`0x4EEE40`), its doing becomes 4 and it sends itself the event `0x100` with that creature, taking the AI's state 4, or 8 at range (`0x4EFB0C`–`0x4EFBD0`): neither the test of the levels nor the straight way to its target, which the idle handler wants before its attack, is asked;
  5. else, in 100 cases of 101, farther than 90 from its home along an axis it walks there, the action 1 at the gait 1 with the AI's state 0, dormant (`0x4EFCC6`–`0x4EFD0E`), and within 90 along both it does nothing and keeps the AI's state 2 (`0x4EFC96`–`0x4EFCC0`);
  6. in the one case of 101 (`rand() % 101` is 90, `0x4EFBD8`), having no dialogue, as a fill's creature has none, it strolls to a point within 200 of its home along each axis, by the same walk (`0x4EFC09`–`0x4EFC91`); one with a dialogue does nothing at that roll (`0x4F00BB`).

  The home is the step's point for a creature alone and within 50 of it for a group's member, so the walk of 5 is the step after all, at a walk.
- Left in the AI's state 2 by 5, it stands on guard: the behaviour runs again at every tick, so that it attacks the nearest foe that comes within 500, where the idle handler would send it at the hero from 800, and leaves the state by an attack, by its stroll, once in 101 ticks or some 11 s, as the hero goes farther than 1,500, or as it is struck (the defender's handler, "Foes among the creatures").
  Nothing that wants the AI's state 0 reaches it meanwhile: not the idle action (`0x54EA30`), not `sdk_WAKE` (`0x59F580`) and so not the hero's look within 800, not its group's alarm (`0x46B17F`).
  A step leaves it so where its point lies within 90 of it along both axes and beyond 30 along one, 2° to 5° of the arc's 30 either way at 1,000 from the hero: about one step in eight (**estimate**, for a creature alone).
- **A fighter woken in mid-strike** (**confirmed** by code).
  A melee strike's order sets `+0xFC` 0 and `+0xFE` 0 (dormant) with `+0x150` 3 and `+0x152` below 100 (docs/re/fight.md, "Melee: the AI's state 4"), as a shot's order does with `+0x150` 5 (`0x4DC9C6`–`0x4DC9CD`).
  While the strike plays, the creature is woken by its own timer (`0x53947B`–`0x539524`, for words with `0x3` or `0x408`), by its group's wake-only alarm (`0x46B17F`, `0x46B336` calling `sdk_WAKE`), and for a peaceful fighter by the hero's look's peaceful branch (`0x547944`, `0x547B3F` calling `sdk_WAKE`), none of which tests `+0x150`.
  Only the hero's look's hostile branch skips a creature in the action 3 or 5 with a target (`0x5477EF`–`0x547839`, action 3 or 5 at `0x54782F`).
  Awake, the idle handler jumps at `0x543076`–`0x54308B` (before the bit-0 clear `0x543091`–`0x54310E`) to `0x544303` whether the creature fights or not and whatever its bit 0:
  - with bit `0x2`, it takes a fighting fellow's target (`0x46B370`), or the local hero in one case of three (`0x544338`–`0x54434A`), into the AI's state 4 or 8 (`0x5443E0`–`0x5443F5`), else stays awake;
  - without bit `0x2`, any creature whose word holds a behaviour's bit (`0x1006DCF8`) takes the AI's state 2 in its sub-state 0 (`0x544401`–`0x544418`), and one of no behaviour goes dormant again and does nothing.
  At the next tick, unless the strike ended in the wake's own tick, the AI's state 2 (`0x4EE030`) runs before the action's switch while the action 3 still plays:
  - in the guards' mode (`0x4000`, `0x4EE1A4` into `0x4EF972`), which tests no `+0x150`, it goes far-dormant beyond 1,500 blending its standing clip over the strike (`0x4EF98D`–`0x4EFA26`, action 3 left running), handles its torch for odd ids (`0x4EFA2B`–`0x4EFAFD`), and searches `0x4EEE40` for the nearest living hostile within 500 (`0x4EFB0C`–`0x4EFB2B`);
  - with a foe within 500, it sets `+0x261` to 4 and sends itself the event `0x100` (`0x4EFB31`–`0x4EFBD0`), which writes the AI's state 4 (or 8 with a ranged weapon) in its sub-state 0 and that nearest foe at `+0x104` (`0x52FB12`–`0x52FB25`);
  - without a foe within 500, in one case of 101 without a dialogue it orders a stroll (`0x4EFC4F`–`0x4EFC6B`), or else farther than 90 from home along an axis a walk home (`0x4EFCEC`–`0x4EFD08`), either of which overwrites `+0x150` with 1 and `+0xFC` and `+0xFE` with 0 and cuts the strike; within 90 of home along both axes it does nothing and stays in the AI's state 2;
  - of the other behaviours (`0x4EE0B3`–`0x4EE21F`): an escort (`0x4`) sees `+0x150` not 0 and resets `+0xFC` to 0 (`0x4EE0BF`–`0x4EE0DD`), animals (`0x10` to `0x80`) return keeping `+0xFC` 2 (`0x4EE129`–`0x4EE1A3`), and `0x800` and `0x1000` write `+0x261` 6 keeping `+0xFC` 2 (`0x4F46C9`);
  - a turned creature (`0x40000`) sends itself the event `0x100` within 1,000 else keeps `+0xFC` 2 (`0x4EFE3F`–`0x4EFF43`);
  - a fighting follower (`0x100`, testing `+0x150 == 1` alone at `0x4F3E65`), a townsperson or juggler (`0x8`, `0x400`, `0x8000`, `0x10000000` at `0x4F0A6A`) and a confused creature (`0x20000` at `0x4EFD29`) run without checking for the action 3 and can send the event `0x100`, cast, or overwrite `+0x150` and cut the strike.
  While the AI's state 4 in its sub-state 0 runs on later ticks of the strike (`0x4E0300`, reached from a guard's or group alarm's event `0x100` or from bit `0x2`), sub-state 0 leaves the action 3 running (`0x4E06DD`–`0x4E06E8`) and clears `+0x128` to `+0x12B` and `+0x18C` (`0x4E070F`–`0x4E072A`).
  It still checks target life, hostility and sight (`0x4E09D7`–`0x4E0A45`, stopping the strike if dead or unseen), bow switch (`0x4E0C63`) and wounded flight (`0x4E0EF9`–`0x4E1180`, cutting the strike into a walk in one tick of eight).
  It skips the dodge (sub-state 6 alone) and the band and specials (`0x4E1351`–`0x4E1361`), and for an NPC (`0x426650` false) resets `+0x210` to 1.0 (`0x4E14EF`) and stays in 4.0.
  At the strike's end (`0x4E4CF0`), which never reads `+0xFC` or `+0xFE`, every non-chaining exit unconditionally overwrites `+0xFC` and `+0xFE`, whatever state stood (`0`, `2`, or `4.0`).
  A chaining exit (`0x4E76A6`, `0x4E7CD5`, `0x4E8346`) leaves `+0xFC` and `+0xFE` untouched across chained strikes (docs/re/fight.md, "Melee: the AI's state 4", "The strike's end and its chain").
  For a marked NPC (`+0x25F` not 0) with a straight line, `0x4E81E8`–`0x4E820D` writes 4.6 and restores `+0x104` from `+0x158`.
  For an unmarked NPC (`+0x25F` 0) with a straight line, the early end `0x4E7B36`–`0x4E7B9F` writes 4 (or 0) in sub-state 0 without writing `+0x104`, keeping any target that an event `0x100` wrote there during the strike.
  An NPC's shot's end (`0x4DFD47`–`0x4DFD4E`) likewise never reads `+0xFC` and unconditionally writes 0.0.
  **Seen**: a marked undead guard (`1064`, type 34, `0x4001`) was woken by its timer 25 times in mid-strike, took 2.0, ran its guards' behaviour at the next tick into 4.0, kept 4.0 across 4 chains, and had 4.0 overwritten by 4.6 at `0x4E81EB` in all 24 completed episodes (docs/re/evidence/ai.md, "Quest 58's undead of the guards' mode woken in mid-strike").
  **Seen**: an unmarked one (`1025`, type 32, `0x4001`) did the same across 15 mid-strike wakes, once chaining early at `0x4E76AC` in the wake's tick keeping 2.0, chaining 56 times in 4.0, and ending all 15 at `0x4E7B74` (docs/re/evidence/ai.md, "Quest 58's undead of the guards' mode woken in mid-strike").
- Under Alt it shows its doing's icon, the guards' 5 or the fight's 4, once its behaviour has run (docs/re/interface.md, "The labels on Alt").
- Its side is none of the mode's doing: the creature maker gives a fill's creature its type's class, or 2 to a hostile one whose class is not hostile to its player or is the animals' 6, and 3 to a peaceful one whose class is hostile and not 6 (`0x480F24`–`0x48109A`), and reads no word for it, where `CreateNPC` and `SetNPCState` put a guard on the sides 14 and 7.

**Seen** about quest 58's area (docs/re/evidence/ai.md, "Quest 58's undead of the guards' mode about the Seraphim"):
- the word: its fills' hostile creatures had the flags word `0x4001`, those of the types 313 and 567 among them;
- the stand on guard: within 1,500 of the standing hero they walked their steps and stood in the AI's state 2 for 4 to 26 s at a time, a sixth of the time (**estimate**, of one place and 80 s); farther off they stayed in the state 0 on their cells;
- the attack from 500: a magic skeleton 80 on guard attacked the hero set down 459 from it, and none from 529 to 751;
- the torch: by night two of the undead of odd ids took a torch, and none of an even id.

## Followers

**Confirmed** by code unless marked otherwise.
**Seen**: docs/re/evidence/ai.md, "The Vampiress's wolf of 1027 following her".
A follower is a creature in its master's list (`+0x39C`) with its master at `+0x251`, which `sdk_HIRE` (`0x54CF70`) makes so: hired by the scripts (`SetNPCState`'s and `CreateNPC`'s tags `0x37`, `0x4B` and `0x71`, docs/re/netscript.md), summoned (the Wood Elf's unicorn of the spell 3, the Vampiress's wolf of 1026 and 1027, both by `0x5B4680`), or raised (the Vampiress's 1034 and the raised dead's kills).

- **The list.** Records of 9 bytes: the creature's id, a kind (0 hired, by `SetNPCState` too, 1 the flag 4's of `CreateNPC`'s event `0x10B`, 100 a worn item) and a byte that keeps it at the engine's start (`0x60BAFC`, **hypothesis**: a load; the records without it, the summoned and the raised, have their creatures removed); duplicates are skipped, there is no limit, and a list of 100 or more reads as empty; the mercenaries' window shows at most 4 kept records (the byte is `sdk_HIRE`'s third argument, docs/re/interface.md, "The followers' entries").
  `sdk_HIRE` also lists the hired creature's worn items in its own list, which keeps them its own while it follows ("A hireling's own items" below).
- **Hiring by a hero** (`sdk_HIRE`): its level the greater of the hero's and the middle of its sector's range, set again for a kept one to `max(1, ⌊H·(1 + P/100) + B + 0.5⌋)` of the hero's level `H` (`0x54D14C`), `P` and `B` the difficulty's `OffLevelProz` and `BaseOffLevel` (`0xAD5648`, `0xAD5660`; "The scripts' hired followers" below).
  Its master is the hero, its flags word kept to the bits `0xEFF62000` with `0x100`, its side 3 where it was 6 or hostile to the hero, woken.
  A summoned creature takes the flags' bit 0 too, by which it is first tested against the hero as a hostile one is, and then follows.
  **Seen**: docs/re/evidence/ai.md, "The Vampiress's wolf's flags, side and master".
  The scripts' `0x37` and `0x71` clear `0x100` and set 4 (`0x462A99`), and `0x39` and `0x65` let it go (the event `0x10B` without a master, `sdk_PARTY_REMOVE`, `0x551300`); below, "The scripts' hired followers".
- **Hiring by a creature** (`sdk_HIRE` with a master of an id above 16, **confirmed** by code): the creature takes its master's side (`+0x1F0`) and group's number (`+0x249`, the group's map not told, so that its alarm passes it by), its flags word 1, is stopped (`0x54E6D0`) and woken, and goes into its master's list; it takes no master at `+0x251` nor the flag `0x100`, so that it follows no one and fights as any creature of its side, its level as it was made.
  The goblin mages' ball's ring hires so (docs/re/arts.md, "The creatures' own spells").
- **Its behaviour (the flag `0x100`)**, which the AI's state 2 passes it whatever its action (`0x4EE030`), after the first update gives a standing creature of the bits `0x104` the state 2 at every tick unless it stands 150 to 240 from its master (`0x542B20`, `0x5445E6`); it never goes dormant (`0x4EF150`, at `0x4F3E65`):
  - its distance to its master is `0x5370B0`'s (`0x4F3FCA`), along the world's x and y alone, the floors not counted, the integer square root rounded to the nearest (docs/re/fight.md, "The fight"), which the tests below take against 1,500 (`0x4F3FE1`), 240 (`0x4F424D`) and 150 (`0x4F428C`), so that a master 240.4 off stands as at 240 and one 149.6 off as at 150;
  - its master farther than 1,500, it is put near it (below);
  - its master in a fight, it takes the master's target (its `+0x104` in the AI's state 4 or 8, else its `+0x158` in the actions 3 or 5 or the states 11 or 6), or, where the hero's list of hostiles holds two or more and the second nearest stands within 350 of the master (rounded, `0x5370B0` at `0x4F40FB`), that one (the event `0x100`, as a monster takes a foe); a follower of the heroes' class goes idle instead; no mark is tested there (`0x4F4044` to `0x4F4248`), so that the Vampiress's guarding bat 596 takes her target too (**seen**: it took the AI's state 4.2 at her target 0.34 s after she was ordered at it, before her first strike, and killed it; docs/re/arts.md, "The Vampiress's");
  - farther than 240 from its master, it goes to it at the master's gait (`+0x1F8`, 2 where that is 0, "Moving" below), stopping within 200, and re-aims as it moves where the master goes farther than 270, stopping within 170;
  - between 150 and 240 it stands;
  - nearer than 150 it steps off (`0x4F42D1`–`0x4F46C7`; not the bats, 514, 515 and 594 to 596) to a point 195 from the master at the angle `θ = h·0.0174528`, `h` the master's heading in degrees on the screen (`0x450680`, as the put's below) taken along the world's axes, then `θ + 3.1415`, `θ + 1.51` and `θ − 1.51` (`0x890DC4`, `0x890E18`, `0x891018`).
    It takes the first of the three that its way reaches, else the fourth untested (`0x4F4676`), at the master's gait (`+0x1F8`, `0x4F46AB`) and the walk's mode 3 (`+0x164`, `0x4F469B`).
    Each point's coordinates are the master's plus `195·cos` and `195·sin` of its angle, each axis turned by its own roll (below), truncated (`0x84A1F4`); its three rolls (its floor's where the follower is off the ground, the y's, the x's) are drawn only as that point is tried.
    Each point's two axes are turned by rolls of their own, `(U[0, 100] − 50)/60` radians each, the y's sine of the first and the x's cosine of the second (`0x4F431D` to `0x4F4380`, 195 at `0x89101C`, 1/60 at `0x891020`), so that a point lies within the turn along each axis rather than on the circle of 195.
    Each point's floor, which its way's start `0x4F7710` takes with it, is rolled before the point: the ground where the follower stands on the ground, else one at random from the ground to its own floor (its byte `+0x24`, `rand() % (f + 1)`, at `0x4F42E1` and before each later point; **hypothesis**: a way down the stairs).
  A follower takes its master's pace (`0x585070`): the getter of the pace (the stats' `+0x40`) answers, for a creature with a master of the flags `0x104` that its master's list holds, its master's pace by the same getter;
  its branch for one that the list does not hold and whose master is a player (an id below 17) is never taken: it first passes over a creature whose `+0x251` is the master's id (`0x585137`–`0x585143`), which the master looked up by that id always has, so that a child following the hero keeps its own pace;
  a mounted one (`+0x1EC`) of the types of `0x4266F0` keeps its own (not read), and the Daemon under an effect keyed by 1097 takes another value (not read); its time's factor stays its own (`0x537160`).
- **Its foes.** A creature coming at the master, within 350 of it, or 600 where it has a ranged weapon, a mark of `0x25` or a scripts' spell (`+0x2B6`; `0x4E0084`–`0x4E00B5`), gives the first follower of the flag `0x100` not fighting and hostile to it the event `0x100` against it (`0x4E0010`).
  The alert's callers are the melee at `0x4E0663`, the fight at range at `0x4DC34C` and the hit on a creature with followers at `0x535A08`.
  The alert (`0x4E0010`, on the master, with the creature that comes at it) runs only where the master's list holds 1 to 99 records; its distance is `0x5370B0`'s, rounded, and its 600 is for a comer with a ranged weapon in a hand (`0x54A2A0`), a mark (`+0x25F`) of any bit of `0x25` (the marks 1, 4 and `0x20`) or a scripts' spell (`+0x2B6` not 0).
  It walks the master's list in its order, and may end before that follower ("Its flight" below).
  The tail of a strike at the master (`0x535E8F`, **confirmed** by code) sends each of its followers of the flag `0x100` not fighting (`0x4EB890` 0) the event `0x100` against the second nearest of the hero's list of hostiles (`0xAD3CE8`) where that list holds two or more (`0xAD3BC8`) and that one stands within 300 of the master (rounded, `0x5370B0` at `0x535EAE`), else against the attacker.
  The same tail (`0x535F77` to `0x535FAD`), for each follower of the list that it did not send so (one without the flag `0x100`, one fighting, or one of the mark's bit `0x200`), stops (`0x54E6D0(1, 0)`) and wakes (`sdk_WAKE`, `0x59F580`) the one of the flag 4 (`+0x1F4` bit 4) whose `+0x2B6` is from 1 to 72 and which stands within 350 of the master.
  - The byte `+0x2B6` is the scripts' spell of the creature (`CreateNPC`'s and `SetNPCState`'s tag `0x67`, "The creatures' spells"), the healer's 7 among them; the test takes it unsigned, non-zero and below 73 (`0x535F80` to `0x535F8C`), so that the 255 of no spell and the 0 fail it, and 72 is the last case of the spells' act (`0x522480`'s switch).
  - The distance is `0x5370B0`'s from the master to the follower, the integer square root rounded to the nearest, and the test is strictly below 350 (the root at `0x535F94`, `cmp 0x15E`, `jnc`, at `0x535F99`), so that a follower at 349.4 is woken and one at 349.6 is not.
  Neither the alert nor that tail sends a follower of the mark's bit `0x200` (`+0x260` bit 2; `0x4E0183`, `0x535E8F`), the Vampiress's guarding bat 596, which takes her strikes' damage on itself instead (docs/re/arts.md, "The Vampiress's", the bats' guard, `0x54E350`).
  Struck by a creature hostile to it, a follower of the local hero is turned on its attacker by the tail of the event 5's handler as a hostile creature is, and takes the flags' bit 0 there ("Foes among the creatures"; **confirmed** by code and **seen**: the Vampiress's bat 595, its flags word `0x1200100` before its first blow and `0x1200101` after, took the attacker for its target in its swoop), and one whose strike plays keeps its target (**seen**, there).
  It fights in the AI's state 4 as a monster does, but is never sent home (`0x4E0300` wants `+0x251` below 1 for that) and gives up as a monster gives up.
  In the state 8 a follower of a player (`+0x251` from 1 to 16, the flag 4's too) fights otherwise (**confirmed** by code, and **seen** for two hired archers through 80 shots; docs/re/fight.md, "A player's follower at range"): it decides as any archer, shooting from 250 to 650 in its decision's update, and at its next update, standing or moving, shoots wherever its target stands, a line to it or not, cutting a walk after its master; it never backs off, comes on, goes round or gives up by its distance, and `0x4D4B70` never sends it to melee (`0x4D4BFC`–`0x4D4C06`).
  Each shot leaves it in the AI's state 0, from which its idle handler gives it its behaviour again outside its band, so that it shoots again while its master fights, three ticks after the shot's end at the soonest.
  **Seen**: it shot from 55 to 1,474 from wherever it stood or walked, wasting its arrows on a goblin beyond their reach and on a copse between them, and `0x4D4B70` refused each of its 67 decisions, 14 of them under its target's blows; each shot left it in the state 0, and a foe's alert or blow sent it again, in its band at once, outside it after its behaviour had begun to walk it after its master.
- **Put near the master** (`0x4EBF20`): the master is the creature's `+0x251`, or where that is below 1 the creature that its link `+0x570` names, a horse's owner (docs/re/horses.md, "The types and the links"); with no master found it is put back where it stands.
  - A rider (`+0x14` bit 2) with a mount in its slot 18 (`+0x1EC`) is not put itself: its mount is put, the rider's `+0x251` lent to the mount for the put and −1 there after.
  - A horse (`0x4266F0`) is not put where the master's sector, by its word `+0x18`, is one of the places of `0x63D260` (`0x63D180`; **hypothesis**: the dungeons).
  - It tries the angles from `a = h·0.0174528 + 3.1415` radians on by 0.1 while below `a + 6.28`, 63 of them, `h` the master's heading in degrees on the screen (`0x450680`), each point at the cosine and the sine of its angle along the world's x and y from the master's place, its floor number the master's (`+0x24`, `0x4EC12C`).
    That heading is the angle `atan2(−sy, sx)` of the vector at the master's `+0x70` taken through the iso plane's projection `0x622620` (docs/re/maps.md, "Its projection (`0x6CB3B0`)").
  - So the first point lies anywhere from straight behind the master to straight ahead of it by its heading: 26.6° off straight behind for a master heading along the world's x, 116.6° off for one along its y (**estimate**, reckoned by the projection of docs/re/maps.md).
  - The radius is 1,024 over the camera's zoom (the current world view's, `0x611400`; `0x4EBFB6` the 1,024, `0x4EBFCE` the zoom, the quotient at `0x4EC0C9`–`0x4EC0D1`): a larger zoom shows more of the world, so the radius shrinks as the view widens, 2,048 at 0.5 and 512 at 2, where the townsfolk's range is a product, which grows ("Range, dialogue and the far ones").
    A follower teleported with its master takes its own size instead (`0x4DBC60` with no second), over 1 (`0x4EBFD7`–`0x4EC001`), not over the zoom, by the `+0x2B8` bit 2 that `sdk_ENGINE_TP` sets and the put clears.
  - Each point takes the follower's cell test (`0x4EBCA0`, `0x4EC144`–`0x4EC173`) on the layer of the master's floor number at the point (`0x6354D0`): that floor of the building there, else the ground, where the point's ground cell is no building's or its building has fewer floors (docs/re/movement.md, "Which cells may be walked on").
  - Where it passes, `sdk_ENGINE_TP` (`0x4EC17C`–`0x4EC1A6`) moves the follower to the point's cell with its own floor number (`+0x24`), testing the cell again on that number at the point (`0x54DC37`–`0x54DC7A`, the ground for 0) and refusing the move where that fails.
    Moved, it stands on the floor of its own number of the building at the point, else on the ground, and its floor byte becomes that floor's, 0 on the ground (`0x5FCCB0`; docs/re/movement.md, "Changing layers", "The given floor").
  - The move's answer is not read: the way is asked at once from wherever the follower stands, its own place and floor, to the master's place and floor (`0x4F7710`, `0x4EC1AB`–`0x4EC1CC`), and any way it answers ends the put, its straight line or its fallback's line on the follower's own floor among them (docs/re/movement.md, "The way"); else the next angle is tried.
  - So a point whose two tests read different cells, on a building's footprint where the master's floor number and the follower's differ, can end the put with the follower not moved.
  - So the floors are taken at the point: a follower on a building's floor whose master stands outside is put on the ground about him, its floor 0; one on the ground whose master stands upstairs is put on the ground about him, at a point off the buildings, and its walk then seeks his place and floor (`+0x160` his `+0x24`, `0x4F4262`); with both on the ground the floors play no part.
  - Put so, the master's own horse (its `+0x570` the master's id) is stopped (`0x54E6D0(1, 0)`) and walks (the action 1) to the master's place and floor (`+0x160`), its stop mode 1 within 350 (`+0x174`, `+0x176`), its gait left as it was; any other stands where it was put.
  - With none of the 63, a horse or one teleported with its master (its radius below 1,024) is put on the master's place with the master's floor number (`0x4EC21A`–`0x4EC234`), and any other back where it stood before the put, with its own (`0x4EC29F`).
  Its callers: the behaviour beyond 1,500, the moving action beyond 1,500 from a player, the master standing with `+0x200` bit `0x40` for every follower beyond 2,000 even fighting, `sdk_ENGINE_TP` for every follower of the hero it moves, and the horse's call (docs/re/horses.md, "The horse's button, the call and the horse left alone").
  Those of the 1,500 and the 2,000 take the distance along the world's x and y alone (`0x5370B0`, and a root of its own at `0x545F30`–`0x545FCD`), so a master straight above or below his follower on another floor is near it.
- **A dead master.** A hero's followers stay, following its corpse's place, and its rising (`0x53E460`) fills every listed follower's health; a creature's (of an id above 16) are dismissed (`0x54D380`: its master −1, its record removed, stopped, its home moved to it beyond 600).
  That is the first run of its AI's dying state (`0x53E7C0`, at `0x53EAD6`–`0x53EBFE`), for a list of fewer than 100 records: it dismisses the creature of its first record, or drops a record of no creature, until the list is empty, so that a dead hireling's records of its own items go too.
  The run tests only the dead creature's id, above 16 (`0x53EAD6`), and its health, still 0 (`0x53E964`: a health above 0 by then, as where a script bound to its death has risen it at `0x53E94D`, skips the rest of the run); neither its master nor `+0x2B7` is read there.
  So a follower that `+0x2B7` bit 8 keeps to rise loses its records as any other: the bit's own test (`0x53EA11`) makes its butterflies and its voice's line and falls through to the loop.
  The dismissal (**confirmed** by code) stops it only where it does not fight (the AI's state 4 or 8 with a target at `+0x104`, the actions 3 or 5 or the states 11 or 6 with one at `+0x158`), and moves its home to its place where that lies farther than 600 from it.
- **The raised dead** (1034, `+0x1F4 |= 0x2000000`): its kill of a creature of an id above 16 raises the victim as the raiser's follower in one case of two (`0x52F4CD`), its level the killer's less 1, without the effect 29's timer, so that the raising chains.
  The one case of two is the game's roll between two bounds, `0x443B20(0, 1)`, a 0 leaving the victim dead, in both paths that raise: the death of the event 9 (`0x52F528`) and the death of a strike's resolution (`0x534DBE`), each after the master is found (**confirmed** by code), and **seen**: ten kills by raised creatures of a master, all in the resolution's path, rolled 0, 0, 1, 0, 1, 1, 0, 1, 0, 1, and the five of 1 rose as the hero's followers (docs/re/effects.md, "The Vampiress's domination and raising").
- **A healer** (`+0x2B6` 7, from `CreateNPC`'s tag `0x67`): its master within 350 at two thirds of its health or less, it casts `HEILKRAFT` (7) at the hero (the AI's state 6, `0x51CFD0`); it does not flee from the danger of its behaviour ("The scripts' hired followers", the behaviour's item 4); the alert's flight takes it as any escort (`0x4E0230` reads the master's `+0x2B6`).
  This behaviour's test (`0x4F3E73` to `0x4F3F0F`) and the flag 4's (`0x4EF47E` to `0x4EF4E3`) are the same (**confirmed** by code): the follower's `+0x2B6` 7, its master nearer than 350 (`0x5370B0`'s rounded root, at `0x4F3EE7` and `0x4EF466`), the master's health at most `⌊2·most/3⌋` (`0x549460(2)` against `0x549460(1)`), and the follower standing (`+0x152` below 100); then the state 6 with the spell 7 at the local hero's id and place, the hero for whom it fights after it.
  It keeps no wait of its own: the cast's clip runs, the state 0 follows, and at the next tick the same test casts again while the master is as wounded.
  The behaviour itself runs only out of the band of 150 to 240 about the master (the state 0's `0x5445E6` gives the state 2 only there), so a healer standing in its band beside a wounded master does nothing.
  **Seen**: docs/re/evidence/ai.md, "The Vampiress's novice healing her".
- **The flag 4's** (the scripts' `0x37` and `0x71`) follow by the partners' rules ("The townsfolk" above), but with the hero for its partner it is put near it rather than going dormant beyond 1,500, a child but excepted ("The scripts' hired followers", the behaviour's item 2); it takes up no fight of its own and runs from the fight by its master's alert ("The scripts' hired followers" below).
  But a blow turns it on its attacker as any of the hero's followers: the hit's tail turns a struck NPC that is no horse whose master `+0x251` is the local player's id, or that is hostile to the local hero (`0x535A89`–`0x535AAD`).
  So such a follower takes the flags' bit 0 (`0x535AC0`) and the AI's state 4, or 8 with a ranged weapon, against an attacker hostile to it, under the tail's other tests ("Foes among the creatures").
- **A dead hired follower** leaves the hero's list as it dies (`0x53FB40`, `0x54D380`), unless `SetNPCState`'s `0x6B` keeps it to rise 20 s later.

### The scripts' hired followers

**Confirmed** by code unless marked otherwise.

- **The tags** (`SetNPCState`'s reader `0x48BB40`): `0x37` sets the record's bit `0x100`, `0x4B` `0x300`, `0x71` `0x900`; `0x39` clears `0x300` and sets `0x400`, `0x65` clears `0x200` only and sets `0x400`.
  The bits add up, so a record of `0x37` and `0x4B` hires as `0x4B`, and a `0x65` after a `0x37` leaves the hire standing.
  The number 0 takes the local hero for the master (`0x603E30`); the applier takes the local hero too for a master left empty or the creature itself (`0x462A34`, `0x462A6A`; **hypothesis**: so another number also gives the hero).
- **`SetNPCState`'s hire** (`0x462A1F` to `0x462AAC`, after the flags word, the group and the other tags, before the stats `0x5796A0`): `sdk_HIRE` (`0x54CF70`) by the hero, with the keep byte 1:
  - its level is the greater of the hero's and the middle `lo + (hi − lo)/2` of the sector's range at the hero's place (1 where `hi` is below 2), through the setter without its scaling but with its hold (`0x564D60(L, 1, 0)`);
  - then, kept, it is set again the same way to `max(1, ⌊H·(1 + P/100) + B + 0.5⌋)` of the hero's level `H` (`0x54D14C`, the tables `0xAD5648` and `0xAD5660` by the difficulty, the balance's `OffLevelProz` and `BaseOffLevel`, their index 5 for bronze, 0 to 3 from silver to niobium; the hero's level on bronze);
    for a kept hire alone (the keep byte), its floats 0.01, 1 and 0.5 at `0x890CB0`, `0x89066C` and `0x890670`, truncated by `0x84A1F4` (`0x54D14C`–`0x54D1DA`);
    the balance's parser fills `0xAD5648`–`0xAD565F` from `OffLevelProz` (`0x5EF22D`–`0x5EF258`) and `0xAD5660`–`0xAD5677` from `BaseOffLevel` (`0x5EF2DA`–`0x5EF305`), six words each, read at the difficulty `0x182EE44`, whose bronze's words are 0 (their values: docs/re/fight.md);
    **seen**: a Seraphim of level 15 hired a creature of level 2 at her start on bronze, which then stood at its sector's highest, 4 (docs/re/evidence/ai.md, "A hire's level held by its sector's highest");
  - its master `+0x251` is the hero's id, and its word becomes `(F & 0xEFF62000) | 0x100`: every bit of the low 16 but `0x2000` is gone, so its townsfolk's, guards' and animals' modes go, and so do the boss's `0x80000` and the juggler's `0x10000000`;
    the bits it keeps hold on: the kept body's `0x2000` ("The kept body's bit" below), the confusion's `0x20000` and the effect 14's `0x40000`, the flyer's `0x200000`, a sight pending `0x400000`, the raised dead's `0x2000000`, the parting's hold `0x8000000` (the tag `0x74`) and the rest of the high bits (**confirmed** by code, `0x54D088`–`0x54D094`; **seen**: the Dark Elf's first quest's master, his word `0x2000`, took the word `0x2100` hired, docs/re/evidence/ai.md, "The Dark Elf's first quest's master hired");
  - its side becomes 3 where it was 6, or where it is alive and hostile to the hero (`0x548F30`);
  - it is woken (`sdk_WAKE` `0x59F580`: the AI's state 0 takes the sub-state 1 where it was 0, 0);
  - the record `(id, kind 0, keep 1)` goes into the hero's list (`0x54B200`, skipped if already there), and its worn items go into its own list as records of the kind 100 ("A hireling's own items" below).
- **The meaning of `0x200`**: it only keeps the word's `0x100`, so `0x4B` makes the fighting follower of "Followers"; `0x37` and `0x71` then clear `0x100` and set 4 (`0x462A99`), even when no hero was found.
  `0x71`'s `0x800` marks it in the first quest of the table (`+0x31C`) whose creature list (records of `0x2C` at `+0x1C`) holds it: the quest's `+0x10` goes from bit 1 to bit 2, and the record's `+4` from `0x20` to `0x40` (`0x462AC2`).
- **`CreateNPC`'s** differ (`0x484774`): `0x4B` calls `sdk_HIRE` the same way; `0x37` and `0x71` instead send the creature the event `0x10B` (`+0x14` 4, `+0x18` the given master's id or the local player's).
  The handler (`0x530415` for a living creature, `0x52E7D2` and `0x52EB3E` for a dead one) sets `+0x251`, adds 4 to its own word, which stays unmasked, wakes it and lists it as `(id, kind 1, keep 1)`; level and side stay as they were.
- **When the flag 4's behaviour runs**: only standing.
  The state 2 passes the flag 4 first, before `0x100`, while the action `+0x150` is 0, and puts a moving one back to the state 0 (`0x4EE030`).
  The state 0's handler gives a standing one (`+0x152` below 100) the state 2 unless its master stands 150 to 240 from it (`0x5445E6`).
  The hired word holds none of the bits `0x1006DCF8` that give the state 2 otherwise (`0x544303`; `0x20000` and `0x40000` would, if kept), so inside that band it does nothing, in danger or not.
  The state 0's dormancy (`0x542CAE`, bits `0x1006DCFB`) passes it by.
- **The behaviour** (`0x4EF150(4)`), with the local hero for its master, in order:
  1. it sets `+0x261` to 1;
  2. with the hero farther than 1,500, it is put near the hero (`0x4EBF20` at `0x4EF2E8`, with no setting's test) and goes on, its distance measured afterwards; a child of the types `0x43F670` goes dormant instead;
  3. with its master gone, it takes the state 0 and its idle clip (`0x4F40A3`);
  4. danger: the hero's count of near hostiles (`0xAD3BC8`) above 0 with the nearest (`0xAD3CE4`) below 300, or the master fighting (the AI's state 4 or 8 with `+0x104`, or the action 3 or 5 or the state 11 or 6 with `+0x158`):
     - a healer (`+0x2B6` 7) skips this test;
     - its master farther than 500, measured from the master, gives it the state 0 for the tick (`0x4F363D`), so it neither follows nor flees while the danger lasts;
     - within 500 it is ordered to flee (`0x539F60`, below), and the follow's step-off or walk overwrites that order's point, mode and gait, which stands where the follow orders nothing ("Partners" above, the danger);
  5. a healer within 350 of a master at two thirds of its health or less casts `HEILKRAFT` (7) at the local hero (the state 6);
  6. the follow (`+0x152` below 100):
     - nearer than 150, it steps off to the first of 10 points 220 from the master, at an angle of `rand() % 361` taken as radians, to which the straight way leads from it (`0x4FCC80`, "Partners" above, the step-off); the floor is the ground, or a random one up to its own; it goes at the master's gait `+0x1F8`, the move's mode 3; with no point found it takes the state 0, and a flight already ordered goes on;
     - farther than 240, it walks to the master's place at the master's gait (mode 0);
     - in between, it stands;
  7. it never forgets the hero: the 900 holds only for partners of an id above 16 with a word of `0x1006DD08` (`0x4EF6AF`), and the meeting only for words of `0x8408` (`0x4EF72B`).
- **Moving** (`0x4F4770`), for a follower of `0x104` not in the states 4, 8 or 1 and of a mode other than 3:
  - with its master farther than 270, it is re-aimed at every tick at the master's place, to stop within 200 (`0x4F4F09`: `+0x174` 1, `+0x176` 200);
  - a flag 4's of a player master is not re-aimed while the hero's list of hostiles holds one below 300 (`0x4F4F10`–`0x4F4F34`), its master's fight not counted, and a flag 4's of a creature master always is;
  - when its way is recomputed, its gait becomes the master's, or 2 where that is 0 (`0x4F6100`);
  - farther than 1,500 from a player (its master's id 1 to 16, its word of `0x104`) it is put near (`0x4F5E92`–`0x4F5EBB`), as the `0x100` behaviour's (`0x4F3FCF`–`0x4F3FEA`, the bit tested before the distance); both test `0x182EE3C` bit `0x10000`, which `initApp` sets at every start (`0x816B8A`) and nothing clears;
    `initApp` (`0x815F70`) clears the word and, after its command line's tests, sets the bit unconditionally (`0x816B8A`–`0x816B97`), beside the search for `sedtp` that sets `0x182EE54` alone; no other store of the word touches the bit (its stores: docs/re/arts.md, "An art in a strike").
- **Its flight**: a creature coming at the master, within 350, or within 600 with a ranged weapon, a mark of `0x25` or a `+0x2B6`, raises the alert (`0x4E0010`).
  The alert walks the master's list (`+0x39C`) in its order from its first record:
  - a follower of the flag `0x100` that is no guarding bat (`+0x260` bit 2, the mark `0x200`) ends it where its target is the comer already (`0x4E01D8`–`0x4E01DB`), is passed where it fights another target, and else, hostile to the comer (`0x548F60`), is sent the event `0x100` against it, which ends it (`0x4E027F`);
  - any other of the flag 4, where the master's own `+0x2B6` is not 7 (`0x4E0230`), ends it where it stands farther than 400 from the master (rounded, `0x4E0244`) or moves (`+0x150` 1, `0x4E024F`), and else runs (`0x539F60(0)`, `0x4E0260`), the walk going on;
  - any other is passed.
  The run: the action 1 at the gait 2, to 700 beyond its own place along the line from the master, its point's floor number the master's (`+0x160` his `+0x24`, `0x53A0F7`), its AI state kept.
  Where the master is nearer than 10 or farther than 1,000, it runs instead to a random point within ±400 of itself along each axis, of the master's floor number all the same.
  So a healer of the flag 4 (its own `+0x2B6` 7) runs as any escort, and the escorts listed after one beyond 400 or moving, or after a fighting follower sent or already at the comer, do not run in that alert.
  The run goes on while the hero is in danger; otherwise the move turns it back once it is farther than 270.
  Its moving action asks the way from its own place and floor to that point and floor (`0x4F4F9C`–`0x4F4FD1`, `0x4F5399`): the way's straight line and its fallback's line take the escort's own floor and layer, and the window's search alone takes the point's floor number, on which it must end (docs/re/movement.md, "The way", "The search").
  So an escort on another floor than its master's runs on its own floor where its line is open; where it is not, its search seeks the master's floor number at the point, which off the buildings names the ground, reached from another number only through a change of floor, and failing that it runs to the last cell of its fallback's line that passes on its own floor, 14 cells at the most.
  That such a search mostly fails is a **hypothesis** (as the walk of docs/re/movement.md, "The chapel's west exit").
  For a partner that is no hero, the source of `0x539F60` is the creature itself: it is ordered to a random point within ±400 of itself and takes the state 4 with the sub-state 3.
  Where it has no living target at `+0x104`, the melee state stops it at its next tick before it takes a step, so that it stays ("Foes among the creatures", "What the order comes to"; **confirmed** by code, not seen for a partner).
- **Fights**: it never fights by its own decisions, and the alert gives an event `0x100` only to followers of `0x100`.
  An idle hostile's look picks it only if it fights or holds `+0x1F4` bits `0x50000`, so it is no target of theirs, but for the looks of the type 75 and, where it is not of the sides 3, 5 and 6, of the side 5 ("Foes among the creatures"); a hostile's guard behaviour (`0x4EEE40`) may take it as the nearest creature hostile to it within 500 (**hypothesis**).
  Struck, it does not answer by its own decisions; the tail of the event 5's handler turns it on an attacker that it is hostile to as any follower of the local hero (**confirmed** by code for the followers, "Foes among the creatures"; not seen for a partner).
- **Its death**: at the death's step (`0x53FB40`) its master dismisses it (`0x54D380`: master −1, `+0x1F4 &= 0xDFFFFEFB`, record removed, its given items thrown down, "A hireling's own items" below), so a dead hired follower leaves the hero's list.
  With `+0x2B7` bit 8 (`SetNPCState`'s `0x6B` above 0) and a player for its master, it stays and rises 20 s after its death (`0x53E460` at `0x53FBDC`).
  The step dismisses a follower whose master is a creature (above 16) or a player without that bit (`0x53FB40`–`0x53FB63`, `0x54D380` at `0x53FB8F`), and one of no master not at all.
  Kept so, it is not dismissed, so that its given items stay on it, none thrown; but the dying state's first run has emptied its own list ("A dead master" above), so that it rises with its given items and no record of its own ones ("A hireling's own items" below).
  As it falls so, the AI's dying state makes the butterflies' object 874 at it for those 20 s and asks its voice the line of one that falls unconscious (`0x53E9FA`–`0x53EAD1`; docs/re/sound.md, "The fight's sounds").
  With that bit and no player for its master, the strike's resolution skips the fall of its health (`0x56F859` to `0x56F9B0`), which stays as it was: the strikes leave it unharmed (**confirmed** by code).
  **Seen**: docs/re/evidence/ai.md, "Sharifa unharmed by the hero's strikes".
  Earlier in the same resolution a player's strike (its attacker's id 16 or below) clears the bit (`0x56B296` to `0x56B306`) where the creature has no dialogue (its `+0x245` 0 or past the dialogues' table), no event of the scripts bound to it but `Take:`, `See:` and `Use:` (`0x4A71F0` on the scripts' bindings at `0xAACF80`) and no player for its master, so that strike and those after it harm it; a creature's strike never clears it.
  A creature of the type 697 (Sharifa) takes the bit at every strike on it (`0x56B316`).
  Whether the damage that takes no strike's resolution (a poison's, a burning's) spares it is not read.
- **The hero**:
  - dead, its count of hostiles is 0, so there is no danger, and the follower keeps to the corpse's place;
  - risen, the hero fills every listed creature's health (`0x53E460`'s loop);
  - teleported (`sdk_ENGINE_TP` `0x54D9D0`), every listed follower takes the hero's new place for its home (`+0x2B9`), `+0x2B8` bit 2 and its timer, and is put near the hero, or on the hero's place where no point is found;
  - the hero's own setting of its level raises the followers it keeps: at its end the level's setter (`0x564D60`, for a creature of an id below 16 with followers in its list) takes the hero's level scaled by the difficulty (`0x552230(L, 0)`), and each follower of the list whose keep byte (`+8` of its record) is set and whose level stands below it is set to it through the setter without its scaling but with its hold (`0x564D60(L, 1, 0)`), so held by the follower's own sector's highest and the difficulty's `LevelKap` (**confirmed** by code).
- **Letting go** (`0x462BB9`, the bit `0x400` without `0x100`):
  1. it calls the quests' hook `0x471790(master, id, 2, +0x94)`: in a quest of the type 1 whose record of the creature has the flag 8, the quest takes `+0x10` bit `0x80`, or, its byte `+9` being 0, goes from the state 2 to 4 through `0x471000` (**hypothesis**: an escort delivered);
  2. it then sends the creature, as controlled by the local player, the event `0x10B` with no master;
  3. the handler has the master's `sdk_PARTY_REMOVE` drop its record (the last moved into its place), throw its given items down and put its own back on (`0x5563D0`, "A hireling's own items" below), rises it where it has `+0x2B7` bit 8, sets its master to −1 and clears `+0x1F4` bits 4 and `0x100`;
     its three copies are alike: a living creature's (`0x530309`–`0x530380`), a dead one's (the AI's state 9, `0x52E6DE`–`0x52E755`), and a dead one's that keeps its body (`+0x1F4` bit `0x2000`) or has a dialogue of the table (`0x52EA4A`–`0x52EAC1`);
  4. the rise (`0x53E460(0)` at `0x530352`, `0x52E727` and `0x52EA93`) tests the bit alone, neither the creature's life, its action, its AI's state nor its master, so a living creature of the bit rises too:
     - its AI's state and sub-state become 0 and its action 0, the action's sub-state 0 where the action was another or the sub-state above 1;
     - its gold (the stats' `+0x46`) loses the difficulty's share that a hero's rise takes (docs/re/fight.md, "Health"), nothing where that share is 0;
     - every effect 23, 30 and 31 is taken away with its bit (`0x582B30(0)`: `+0x1F4` bit `0x4000000`, `+0x2B8` bit `0x20`), so its bleeding, its poisons and its knock-out end (docs/re/arts.md, "The effects");
     - its stats are recomputed with the most health (`0x5796A0(0, 1)`), and its health and the health shown are set to that most (`+0x4D8` and `+0x4D0` from `+0x4D4`);
     - `+0x5C` is set to 0, and `+0x200` loses the fight stance's bit `0x8000` and takes the bit `0x100000`;
     - the bit `0x100000` is read only where a creature is made again from the network's packet (`0x6016E0` at `0x60184C`, which clears it and sets the AI's state and the action 0; **hypothesis**: no other reader, by a scan of the tests of `+0x200`);
     - the argument 0 tells the network nothing, where the death's 20 s rise passes 1 (`0x54D760(0x169)`, which does nothing outside a network game);
     - the hero's part of the rise (the event `0x109`, the listed creatures' health filled) runs for a creature of the heroes' class (`0x426650`) alone;
     - so a living follower of the bit, let go, stands where it is with its health full and those effects gone, and loses a share of its gold where it holds any;
  5. a dead one of the bit rises so at once, at the letting go, at its full health, as a follower kept in the list does after its 20 s ("Its death" above):
     - its standing action, at its next tick, clears its body's mark `+0xB0` bit 2 (`0x5448D6`, unless held) and in its sub-state 0 plays its standing clip at the blend 0.15 (docs/re/motions.md, "Where a clip starts in its loop");
     - its butterflies (the object 874 of 20 s made as it fell) end only with their own seconds, so they circle its head until 20 s after its fall (docs/re/effects.md, "The butterflies over a head");
  6. last, the copies' common end stops it (`0x54E6D0(1, 0)` at `0x5303EB`) only where it is in an action or out of the AI's state 0 and its health is 2 or more: its standing slot where that does not play already, the action 0 in its sub-state 1, the AI's state 0.0, `+0x200` bit `0x10` cleared;
     so the stop halts a living creature without the bit, leaves a body without the bit lying, and does nothing to one that the rise has just put in the action 0 and the AI's state 0;
  7. its side, level and home stay (the home is moved by a teleport of the hero), and so does the word that the hire stripped: it stands idle unless a mode in the same record (applied before) or the scripts move it.
- **A quest's release** (`0x471790` mode 1, `0x472300` to `0x47245E`): in a quest of the type 2 (`+9` 1, state bit 2) with enough of its creatures in the hero's list, each record of the flags 4 or `0x10` is let go: flag 4 cleared, master −1, removed from the list, `+0x200` bit `0x200` cleared, and an order (the event 4) to walk to the hook's creature's place (**hypothesis**: the quest's giver at its solution).

**Seen**: docs/re/evidence/ai.md, "The Dark Elf's first quest's master hired".

**The kept body's bit** (**confirmed** by code: every load of the flags word `+0x1F4` followed by a test or a mask of `0x2000`; **seen** for the hire alone).
The flags word's `0x2000` is the tag `0x45` of `CreateNPC` and `SetNPCState` (docs/re/netscript.md), which `SetNPCState`'s `0x80` clears (`0x462252`); what reads it:
- the dead creature's state (`0x53ECA0`) tests it at each of its ticks of lying (`0x540081` to `0x54299D`), so that its body lies on, neither vanishing at its time nor taking any of the ends at once, and so makes no soul 780 as it would vanish (docs/re/fight.md, "The bodies' end");
- the death of a creature of no most health does not burn it away (docs/re/fight.md, "Burning away");
- the sector's exit (`0x4954C0` at `0x4956E8`) sends a creature that has neither a dialogue (`0x549920`) nor life (`0x549080`) to `0x4957AC` unless it holds the bit, with which it goes on to the tests of the marks that a living creature takes (docs/re/spawning.md, "The sectors' functions");
- two cases of the creatures' events' handler branch on it (`0x52E64F`, past a dialogue's call where it holds the bit, **hypothesis**: a kept body's talk, not read further; `0x52FB91`, where a creature of `+0x200` bit `0x10` takes the event 7, the left click's order, only with the bit, "The bit `0x10` of `+0x200`");
- the scripts' writers of the word keep it as they write the rest (`0x4616A4`, `0x4AC2AF`: `(F & 0x2000) | new`), and so does the hire (`0x54D094`, `0xEFF62000`, above).
So the bit is a body kept where it lies, its talk and its script with it, until a script lets it go; the quest 2101's five bodies are such (docs/re/netscript.md, its tags `0x45` and `0x80`).

Not read: what reads a record's kind 0 or 1 (the kind 100: "A hireling's own items" below); the quests' hook beyond the branches above; the creature's `+0x5C`, which a rise sets to 0.

### A hireling's own items

**Confirmed** by code unless marked otherwise.
**Seen**: docs/re/evidence/ai.md, "A hireling's own crossbow".

- **Listed at the hire** (`0x54B200`, which `sdk_HIRE`, `CreateNPC`'s event `0x10B` and the rebuild of the local hero's list at `0x60BAFC` call): after the master's list takes the record, or finds it there already, it walks the hired creature's 19 slots (`+0x1A4`).
  Each item there without `+0xB0` bit `0x10` takes bit 8 and goes into the creature's own list (`+0x39C`) as `(the item's id, kind 100, keep 0)` (`0x54B30D`–`0x54B3B5`).
  Nothing comes off and the stats are not recomputed, so the items stay on its model and in its stats.
  A second walk over one creature lists again its items that still lack `0x10`, and nothing takes such a duplicate away.
  **Seen**: a garrison archer's heavy crossbow (the type 1731, of the kind 12), its one item, stayed in its left hand, and its damage stayed as it was but for its level's new value (docs/re/evidence/ai.md, "A hireling's own crossbow").
- **Bit 8 holds an item back**: the take-off of a slot (`0x556A30`) empties the slot, unfastens its item and recomputes the stats as for any item, but answers 0 for one of bit 8 (`0x556E91`).
  So its caller gets nothing, and the item stays out of the world, held by its record alone.
  The bit's other readers are a thrown item's flight and landing (`0x44E396`, `0x44E487`, `0x44F5CE`); its writers are the hire, `sdk_EQUIP` below and `0x4D94AF`, a dagger's (not read further).
- **`sdk_EQUIP` on a follower** (`0x555E00`, a creature of `+0x1F4` bits `0x104`): the item put on takes `+0xB0` bit `0x10`, the mark of a given item (`0x556305`).
  Where the slot's old item came off with an answer and lacks `0x10`, its id goes into the follower's own list as kind 100, the new item takes bit 8 (`0x55633D`–`0x556351`; **hypothesis**: a slip for the old one), and `sdk_EQUIP` answers 0.
  An own item answers 0 as it comes off, so only an item that neither the hire nor a giving marked reaches that branch, such as a hand's default item of a hero's type (`0x426580`).
- **Put back** (`0x5563D0`, its `this` the master or the follower itself, its argument the follower's id):
  1. each slot whose item has `0x10` is taken off (`0x556A30(slot, 1)`), and an item that it answers is thrown from the follower's place:
     - its model is made anew (`0x44D7B0` at `0x55649F`), which unloads it (`+0x14` bit `0x4000000` cleared) and sets its float place `+0x7C`, `+0x80`, `+0x84` to 0, and its `+0x2C` and `+0x34` are set to 0 (`0x4498F0(0, 0)`, `0x449940(0)`);
     - it goes into the world at the follower's own place `+0x18`, its cell and floor, with no offset (`0x5FCCB0` at `0x5564C3`);
     - the lift `0x44D520(0, 6.0)` (`0x5564D1`) returns at once, the model not being loaded, so that the 6 is never written, as a death's drop's 60 is not (docs/re/items.md, "On the ground");
     - five rolls of the runtime's `rand()` (`0x849B40`) follow in this order: `vx = rand() % 51 − 25` (`0x5564D6`) and `vy = rand() % 51 − 25` (`0x5564F2`), each a whole number from −25 to 25, then `rand() % 31 − 15` three times (`0x556516`, `0x556532`, `0x55654E`), each a whole number from −15 to 15;
     - the mark `+0xB0` bit `0x8000000` is set after the fifth roll (`0x556565`) and takes none;
     - the throw `0x44DED0(vx, vy, 80, s₁, s₂, s₃)` (`0x55659C`, 80 the float `0x42A00000`) stores the velocity `(vx, vy, 80)` at `+0xB4`, `+0xB8`, `+0xBC` and the spin about the three axes `(s₁, s₂, s₃)` at `+0xC0`, `+0xC4`, `+0xC8`, in the units of a death's drop's;
     - its fourth argument is never −1000, so that it flies by its velocities, not along an arc to a point;
     - the flight starts at the zeroed float place (`0x44DED0` copies `+0x7C` to `+0x84` into `+0xCC` to `+0xD4`), at the height 0 of the world, not over the ground, as a death's drop's does;
     so it is a death's drop's throw (`0x559BF0`) with other numbers: the velocity `(R(−25, 25), R(−25, 25), 80)` against the drop's `(10·R(−75, 75), 10·R(−75, 75), 190)`, and the spin `R(−15, 15)` against `R(−6, 6)`;
     on the ground at 0 it rises to `80²/(2·290.81)`, about 11.0, at 0.275 s and is back at 0 at 0.55 s, moving at most about 1.4 along the ground; on ground higher than its first step, some 1.3 at 60 frames a second, it lies on the ground at its first frame (**estimate**, by the step of docs/re/items.md, "On the ground");
     that its velocity along the ground turns back at every frame, as a death's drop's does from the same start, is a **hypothesis**, not seen;
     in a network game the event `0x140` tells of it (`0x5565AD`);
  2. an own item put back on earlier, of both bits, comes off there answering 0 and is not thrown;
  3. each record of the kind 100 (`0x556791`, the only compare of a record's kind with 100) whose id names an item goes by `sdk_EQUIP(slot, id, 1)` into the first of the 19 slots that takes it (`0x43EFC0`), and the item that it answers is taken out of the world (`0x5FC8B0`, unless its `+0x14` bit 2) and destroyed (`0x5FBDB0`);
     the slots are tried from 0 to 18 (`0x5567E7`–`0x556801`), and `sdk_EQUIP` puts the item into the one found (`0x556809`), whatever hand it came off and whatever the follower's skills;
     `0x43EFC0` gives no slot below 12 an item of the categories 5 (the weapons) or 13 (the shields), so that a weapon or a shield goes into a hand:
     - the left hand (12) takes a shield, a weapon of the kinds 7 (the bows), 12 (the crossbows), 13 (the pistols) and 14 (the muskets) (`0x427E30`: 7 or 13; `0x427E80`: 12 or 14), and the torches 5632 and 5633, which no other slot takes;
     - the right hand (13) takes a weapon of any other kind: those of one hand (1), the daggers (5), the blades (10), the two-handed (2), the two-handed axes (3), the staves (4) and the throwing weapons (6);
     so an own sword, mace or axe goes back into the right hand, a shield into the left, a bow or a crossbow into the left with no test of the right hand, and the skill of two weapons plays no part;
     that hand is the one the client gives a type (`0x54ACC0`: a shield and the kinds 7 and 12 the left, any other weapon the right) but for the pistols and the muskets, which `0x54ACC0` gives the right and no creature of the campaigns holds (docs/re/fight.md, "The archers");
  4. no record leaves the list, so the own items go back on at every put-back;
  5. two items of one kind of slot each go into the first such slot, in the list's order, which is the hire's walk of the slots from 0 to 18: the second's `sdk_EQUIP` takes the first off (`0x556A30(slot, 0)` at `0x55605B`), which answers 0 for it (its bit 8), so that the first stays out of the world, held by its record, and nothing is destroyed (not seen);
     so of two rings the second goes into the first's slot and the first is left out;
     where the second still sits in a slot of its own, as a ring worn since the hire, nothing takes it out of that slot, `sdk_EQUIP` seeking the item in no other slot (**hypothesis**: it is then held in both; not seen);
     and of two own weapons of one hand, one in each hand, the left one goes into the right hand first and the right one then takes its place, so that where both hands were empty before, as at the update's put-back, the left hand stays empty (whether a creature wears two at its hire is not read).
- **When**:
  - the letting go (`sdk_PARTY_REMOVE`, at `0x551389`);
  - the dismissal of a dead follower (`0x54D380`, at `0x54D471`), after the first run of its dying state has dropped its records ("A dead master" above), so that it throws the given items and puts nothing back;
  - the follower's update (`0x5375C0`, at `0x53954F`–`0x539597`), on itself, at every tick where its master `+0x251` is a player (1 to 16), both its hands (the slots 12 and 13, `+0x1D4` and `+0x1D8`) are empty and its own list is not.
  **Seen**: a press on the archer's entry with the cursor empty took its crossbow off with the answer 0, the cursor holding nothing, and the update put the crossbow back in the same frame (docs/re/evidence/ai.md, "A hireling's own crossbow").
- **So in the play**:
  - the player never takes a hireling's own item: a press on its entry lifts it onto nothing ("A hireling's hands" below), and it is back at the hireling's next update unless a given item holds a hand;
  - a given item of one hand that empties the other hand of an own item of both hands leaves that one off, held by its record (**seen**: the archer took a sword into its right hand, its crossbow came off with the answer 0, and its damage became the sword's; docs/re/evidence/ai.md, "A hireling's own crossbow");
  - the letting go throws the given items to the ground and puts the own ones back on;
  - its death throws the given items to the ground and drops its records, so that an own item it lost to a given one stays out of the world for good;
    the own ones it wears stay on its body, but for those that a put-back put on again, of both bits, which the dismissal takes off and nothing puts back;
    **seen**: the sword lay on the ground at the hero's feet, two cells from the body, and the crossbow, still out of the world, was saved with no owner (docs/re/evidence/ai.md, "A hireling's own crossbow");
  - the death of one that `+0x2B7` bit 8 keeps to rise, its master a player, drops its records and throws nothing ("Its death" above), so that, risen (**confirmed** by code, not seen):
    it keeps its given items and the own ones it wears, and an own item it lost to a given one stays out of the world for good;
    its update never puts anything back, its own list being empty, so that a press that lifts an own item off its hand loses that item;
    a letting go throws its given items and puts nothing back, and an own item that a put-back had put on again, of both bits, comes off there for good;
  - a save keeps the list and the bits with the creature (docs/re/saves.md, "A creature's record"; **seen**: after a save and its load the second archer's crossbow came off and went back on as before, and that archer's saved record was 9 bytes, one record, longer than its fellows'; docs/re/evidence/ai.md, "A hireling's own crossbow").
  **Seen**: the load of that save ran no hire's walk of the items, so not the rebuild at `0x60BAFC` (docs/re/evidence/ai.md, "A hireling's own crossbow").

### A hireling's hands

**Confirmed** by code unless marked otherwise.
The portraits' column (`cUI_Mercenary`) takes a left press on a follower's entry, 1 to 4, in its input `0x6D6C70`.
Its test `0x6D6B90` sends the press to `0x6D6760` with the cursor empty or holding no item (its kind not 1), with a shield held (the category 13), and with a weapon held (the category 5) whose kind's first attack's slot the follower's model has (`0x956F80` by `Weapon.pak +0x1E`: 79 + 5·kind for the kinds 0 to 12, 241 for 13, 139 for 14; `0x4117B0` on the model of its type `0x426250`).
Any other press with a potion held (the category 9) uses it (`0x54AA80`, the follower its `this`: the follower drinks it) and empties the cursor; any other item does nothing.
**Seen**: docs/re/evidence/ai.md, "A potion pressed on a wounded novice's entry".

`0x6D6760`:

- **The cursor empty.** The item of the right hand (the slot 13), else of the left (12), comes off (`0x556A30(slot, 1)`) onto the cursor.
  An own item ("A hireling's own items" above) comes off onto nothing, its take-off answering 0, so that the press goes on to the left hand after a right hand of an own item, and the follower's next update puts both back where both hands are then empty.
  A creature of no hero's type has no default item in a hand (`0x426580` answers the types 1, 2, 3, 6 and 8 alone), so an emptied hand stays empty.
- **An item held** that the follower may not use (`0x54ABE0`): the event (8, `0x11`, the follower's id), which the sound manager plays nothing for (docs/re/sound.md), and nothing else.
- **An item held that it may use.** Its grip: `0x5CEC00` answers 1 for the kinds 3, 7 and 12, 3 for 0, 1, 5, 6 and 10, else 2 (the pistols, 13, and the muskets, 14, among them), and 2 for the types 4067 to 4072 by their record's parent, else their own (`+0x24`); a shield's is 1; the grips 2 and 3 take the right hand, 1 the left.
  `0x5CECD0` marks an item of both hands: the kinds 2, 3, 4, 7 and 12 and those six types.
  - An item of one hand goes into the hand of its grip (`sdk_EQUIP`, `0x555E00`), or, with the follower's skill of two weapons (6, `0x582450`, its level above 0), into the right where the left holds an item or the right none, else into the left.
    The item the hand held comes off onto the cursor; where it held none, an item of both hands comes off the left, else the right; an own item comes off onto nothing.
  - An item of both hands goes into the hand of its grip where one hand is empty, the other hand's item first coming off onto the cursor; with both hands full nothing moves and the cursor keeps it.
  - The remark: the event (8, `0x10`, the follower's id, `⌊100·s⌋`), `s = (v/(v₁₂ + v₁₃) − 1)/2 + 1/2` held between 0 and 1 (`0x6D6660`, the float 100.0 `0x890998`), `v` the item's query 4 and `v₁₂`, `v₁₃` the hands' old items', each at least 1; a weapon's query 4 is the sum of its record's four most damages (`+0x24` to `+0x2A`, `cWeapon3D`'s `0x5CED50`), any other item's 0 (`0x5C70C0`).
    It is posted after any item held that it may use, also where both hands were full and nothing moved.
- Who may use (`0x54ABE0`, `0x5BF810` with the follower's type): the rules of docs/re/inventory.md, "Who may use an item", whose class tests a hireling's type passes but for the kind 3; the bit 6 refuses only the types below 32, and the types 1800 to 1804 take it and lose the classes' bits; the classes' bits test the types 132 (the Seraphim's), 133, 319 to 321, 326, 327 and 693 (the Dark Elf's), 105 and 134 (the Wood Elf's) and the heroes', and refuse every other type an item of some classes but not all; then the level, the attributes and the skill asked, of the follower's.

**Seen**: docs/re/evidence/ai.md, "A sword pressed on a hireling's entry".

## The creatures' spells

**Confirmed** by code unless marked otherwise.

- A creature does not choose its spells from its arts' list, which `Creature.pak` leaves empty (docs/02 §6.2): the casters and their spells are compiled in by the creature's type.
  `0x43C540` gives each type a mark, kept at `+0x25F` (the creature maker, `Morph`, the scripts' tag `0x73`), and the fight's specials (`0x4D4E50`) switch on it, and inside it on the type, and order a cast by writing the AI's state 6 and its order block `+0x100`…`+0x13F` themselves.
  They never order it through the event `0x105` ("The orders of `0x105`").
  Every writer of the state 6 (a byte scan): 16 in `0x4D4E50`, one in the melee's approach (`0x4E1FDE`, the big demons) and the followers' healer (`0x4EF4E3`, `0x4F3F0F`).
- The order block: `+0x100` the target, `+0x104` its sector's word, `+0x108`/`+0x10C` its place, `+0x114` its floor, `+0x110` whom it fights after the cast, `+0x120` the spell, `+0x13C` a variant (the magic skeletons' fireball); the state 6 (`0x51CFD0`) copies it into the action 4 (the spell, `0x51D150`), waits while that runs, and, as the action ends, sets the state 0, its sub-state 0, and sends the creature the event `0x100` against `+0x110` where that lives and is hostile and the caster is no player's hero (`+0x200` bit `0x40`, docs/re/motions.md, "The fight stance"; `0x51D041`–`0x51D076`); a refused cast ends the state 6 otherwise (docs/re/fight.md, "Across a building's levels").
- The specials run from the melee (`0x4E0300`) alone, at each of its decisions (the sub-states 0 and 6) while the creature stands or walks; the ranged state 8 calls them for marks that cast nothing.
  Their answer 0 has the melee write its sub-state 2 or 1 at once: the strike or the come-on under the special mode 0, the band's walk below under the mode 1 ("The dispatch and the common ground" below); 1 is handled; 2 leaves the melee.
  A caster keeps a band from its target (the special mode, `+0x128` bit 0; its entry and its walk below), and stands facing it for `+0x129` decisions of the melee's sub-state 6 (docs/re/fight.md, "The stand under the special mode").
  It casts by a roll where a straight way (`0x4FCC80`) leads to the target and its own deadline `+0x24D` has passed; else it walks to a point 280 about the target (the mark 8 300, at a run but for a type of class 5) or stands.
  The mark 1's run (`0x4D5845`–`0x4D58E3`): the count 10, a point 280 about its target at `rand() % 360` degrees, the stop mode 1 within 20, the gait `+0x1F8` 1 for every type (`0x4D58B4`, `0x4D58DB`), its sub-state kept, the answer 1.
  It runs only by a second roll `rand() % 3` of 2, not walking, with its deadline passed, and renews the deadline as a cast does (`0x4D57AB`–`0x4D57D5`, `0x4D584E`).
  The mark 8's run writes the gait `2 − 0x426A80(type)` (`0x4D6C00`–`0x4D6C12`), a walk for a type of the class 5 and a run for any other; the demon prince's run (`0x4D85B5`–`0x4D8652`) and the ice druid's stroll (`0x4D7DC2`–`0x4D7E55`) join that tail (`0x4D6C00`, `0x4D6BF6`), a run for their types.
  Of the mark 1 the class 5 holds the mummies 44, 64, 65 and 66 and the magic skeletons 48 and 80; of the mark 8 the goblin mage 143.
  - **The band's entry** (the mark 1's, `0x4D54FD`–`0x4D5543`): nearer its target than 240 with an order given (`+0x12B` 2), or farther than 300, while its moves `+0x12A` stay below 25 and its clips' factor `+0x2C9` is above the float 0.1 (`0x8907DC`), it takes the melee's sub-state 1 (`+0xFE` 1), and the specials answer 1.
    Its distance is `0x5370B0`'s, in whole units, and its 240 and 300 are immediates of its own code (`0x4D5508`, `0x4D5515`); the bosses' and champions' keep-back runs the same test in code of its own (`0x4D501A`–`0x4D5054`, below).
  - **The band's walk** is that sub-state where the mode's byte `+0x128` is exactly 1 (`0x4E1BBD`); each walk it orders sets `+0x12B` 1 and counts a move in `+0x12A`.
    It measures its distance anew, the rounded root of the squared distance in whole units (`0x4E1AE3`–`0x4E1B58`), against immediates of its own:
    - nearer than 240 (`0x4E1BC7`), unless a walk is ordered already (`+0x150` 1), it walks to the point 270 from its target on the line through itself, `target + 270·(self − target)/d` by integer division, at a walk (`+0x1F8` 1) for a type of class 5 (`0x426A80`) and at a run (2) for any other, whatever the decision rolled (`0x4E1C80`–`0x4E1CB3`);
    - farther than 300, 800 for Anducar's demon (183; `0x4E1CC6`–`0x4E1CE1`), it walks to the same point at the gait it has, and clears `+0x200` bit `0x800`;
    - between the two it orders nothing.
  - **The walk's end** (`0x4E2102`): every path sets the sub-state 2 (`0x4E210A`), over the 6 written between 240 and 300 (`0x4E1DC7`) and past 25 moves (`0x4E1DDA`).
    With a walk ordered, a type not of class 5 then runs in two cases of three, its roll `rand() % 3` drawn even where it runs already (`0x4E2119`–`0x4E215B`; docs/re/fight.md, "Melee: the AI's state 4").
  - **The band's sub-state 2** (`0x4E41A5`–`0x4E438B`, after the leash of docs/re/fight.md, "Melee: the AI's state 4"), where `+0x128` is exactly 1, standing or moving, measures its distance anew (`0x4B2350`) against immediates of its own, and strikes nothing and asks no way:
    - nearer than 240 (`0x4E41C7`), unless a walk is ordered already, it walks to the same point 270 from its target, the walk's sub-state `+0x152` 0, `+0x200` bit `0x800` set and the gait `+0x1F8` left as it is (`0x4E41E0`–`0x4E4283`); walking already it orders nothing; either way it counts a move (`0x4E4289`);
    - farther than 300, 800 for Anducar's demon (183; `0x4E4291`–`0x4E42AC`), it walks to that point, `+0x152` kept where it walks already, clears `+0x200` bit `0x800` and counts a move (`0x4E42B2`–`0x4E436A`);
    - between the two it writes the sub-state 6 at once (`0x4E436F`): no walk, no turn and no move counted;
    - past 20 moves it writes the sub-state 6 (`0x4E4378`–`0x4E4382`); else a walk ordered keeps the sub-state 2, which steers it again at its next update;
    - it writes neither `+0x12B` nor `+0x129`.
  - **Standing between 240 and 300** after its entry, the band runs three updates (**confirmed** by code):
    1. the sub-state 1 orders nothing, and its end writes the sub-state 2 (`0x4E1DC7`, `0x4E210A`);
    2. the sub-state 2 writes the sub-state 6 (`0x4E436F`);
    3. the sub-state 6 decides (`0x4E09D7`), its mark's specials with it.
    So the creature stands through two updates, turning, striking, asking a way and counting a move in neither, and decides at the third, some 0.3 s after the decision that took its entry ("The world's tick" above).
- **The mark 8's decision** (`0x4D5F54`; Anducar and his demon by a copy of their own, `0x4D6CA1`, alike unless said): it sets the special mode, its count `+0x129` to 0 and counts a move in `+0x12A` (`0x4D5F79`–`0x4D5F90`, `0x4D6CA8`–`0x4D6CC4`).
  - The plant cage at the hero comes first (the holds below); Anducar's copy has none.
  - Its band's entry: nearer than 350 with an order given (`+0x12B` 2) or farther than 600, its moves below 20 and its clips' factor `+0x2C9` above 0.1, it takes the melee's sub-state 1 and answers 1 (`0x4D61F8`–`0x4D622E`, `0x4D6C90`; `0x4D6CC7`–`0x4D6D05`).
    Its first half never holds (**confirmed** by code): the mark's stores of `+0x12B` 2 (`0x4D61E4`, `0x4D6A70`, Anducar's copy's `0x4D6FA0`) each come with an order of a cast, whose end takes the melee up again in its sub-state 0, which clears the byte before it decides (`0x4E0726`; docs/re/fight.md, "The stand under the special mode"), and the band's walk stores 1 (`0x4E1CAC`, `0x4E1D6E`).
    So it takes the band's walk only farther than 600.
  - Walking (its action `+0x150` 1, whatever the walk's kind `+0x152` or its sub-state), it answers 1 there (`0x4D6234`): from the sub-state 6 it takes the sub-state 1 (`0x4D6C82`–`0x4D6C9C`), from any other it keeps it (`0x4D8976`); Anducar's copy answers 1 with its sub-state kept (`0x4D6D0A`, `0x4DB7D4`).
    So a walking caster may cast its plant cage and take its band's entry, but reaches none of what follows: the moves' reset, the deadline's cap, the dryad druid's blink, the cast's rolls, the run and the turn.
  - Its target gone, it clears the mode and answers 0 (`0x4D6256`); else its moves go back to 0 (`0x4D625C`), and a deadline more than 100 s ahead is set to 0 (`0x4D6299`–`0x4D62AF`; "The casters' deadline" below).
  - The dryad druid (216) may blink about its target here, before the cast (`0x4D62E0`–`0x4D682F`).
    The blink (**confirmed** by code): after its deadline's reset and before the cast's roll, the dryad druid in one case of six (`rand() % 6` 0), with a straight way to its target (`0x4FCC80`) and its target fighting it (`0x4EB890`), blinks (`0x4D6350`…`0x4D6824`): about its target at `rand() % 361` degrees, three times the reach of the two (`0x4DBC60`'s mean) from the target's point, teleported there through `0x54D9D0` (the point over 53.67 a cell, its level and 1), and nothing more where it may not stand there.
    Blinked, it makes the battle fog's sight (868, the FX event `0x5C`) at the point it left and at the one it reached, sets its deadline to the real clock's whole seconds and 2 (`0x4D6760`), and sets thorns (`0x4D2E10`, called from nowhere else): a group at its target's point of the thorns' record at the spell's level `L/5 + 1` of its own level `L`, and five more at `L/7 + 1`, each 100 from it at 0, 72, 144, 216 and 288 degrees (π/180 at `0x890EC8`, 100 at `0x890EB8`).
    A group (`0x4D2E10`) makes the record's ratio of its values 0 and 2 at its level (`0x4D26E0`), at most 20, of the object 848, each at `rand() % 101` beyond the centre along each axis (not about it) where a creature may stand there (`0x636890`), else at the centre, given the event `0x48` of the record at that level and the factor 1.0, the sound 2061 at every fifth.
  - It casts where a roll `rand() % 3` gives 1 with a straight way (`0x4FCC80`) and its deadline passed, or else, its target fighting it (`0x4EB890`), where a second roll `rand() % 3` gives 0 (`0x4D6834`–`0x4D68F3`, `0x4D6D93`–`0x4D6E48`).
    So a target that fights it, with the way and the deadline passed, has it cast in 5 decisions of 9, and in 3 of 9 without them.
  - Not casting, it runs about its target where a roll `rand() % (k + 1)` gives 1, `k` 9 while its deadline runs and 1 once it passed (4 and 1 in Anducar's copy), where it stands nearer than 400, or where no straight way leads to its target (`0x4D6A7E`–`0x4D6B0C`, `0x4D6FAE`–`0x4D703C`).
  - Else it turns to its target and answers 1 (`0x4D6C22`–`0x4D6C4E`).
    The run's own test of a walk, which would turn it rather than run (`0x4D6B17`; `0x4D7047` in Anducar's copy, before its count), never meets a walking caster: none writes `+0x150` between the walk's answer and that test.
    The god (144) answers 1 there in one case of four and 0 in the others (`0x4D6C53`–`0x4D6C7D`), Anducar's copy 1 in three cases of four and 0 in the fourth (`0x4D7152`–`0x4D71A0`).
  - The run (`0x4D6B27`–`0x4D6C18`, `0x4D7057`–`0x4D714D`): its count 3, the action 1 to a point 300 from its target at a whole degree `rand() % 360` (700 for Anducar's demon, 183), the stop mode 1 within 20, at a run or at a walk for class 5, the melee's sub-state 6 and the answer 1.
  - **In the band between 240 and 300** (**confirmed** by code):
    - standing, at the band's third update ("Standing between 240 and 300" above), it counts a move, fails its entry's test, finds no walk, puts its moves back to 0 and casts or, nearer than 400, runs (`0x4D6AB9`): it never loops there standing;
    - walking still, it answers 1 at its walk's test (`0x4D6234`), before its moves go back to 0, and takes the sub-state 1, so that it loops through the sub-states 6, 1 and 2, a decision every three updates, until its walk ends and the next decision casts or runs;
    - in that loop each decision counts a move and the band's sub-states count none, and the tests of 20 and 25 moves change nothing there: the entry's test fails without them, and the sub-states 1 and 2 write the sub-states they write in the band anyway (`0x4E1DDA`, `0x4E4378`);
    - each decision puts `+0x129` to 0 and nothing of the band writes it, so that the shared decision's stand (docs/re/fight.md, "The stand under the special mode") never takes it in that loop, only after the run's count 3;
    - Anducar's copy, which keeps its sub-state while it walks (`0x4D6D0A`), decides at each update of a walk decided in the sub-state 6.
    So it stands 3 decisions as it runs, in which a target that fights it has it strike or flee (docs/re/fight.md, "The stand under the special mode").
  - Anducar's demon farther than 400 instead stays in two cases of three, its count 3 and its sub-state kept, neither turning nor walking (`0x4D706A`–`0x4D7097`).
- The deadline `+0x24D` is whole seconds of the real clock (it runs on through a pause), counted from the specials' first decision in the run of the game ("The casters' deadline" below): now + `⌊(6 + rand()%3 + k)·(1 − level/300)·b⌋` (`0x4D4670(1)`), `b` 0.8 for a boss or a champion, `k` the hero's hostiles of the marks 8 and `0x200` fighting hand to hand.
  The god (144) and Anducar (182) halve the absolute deadline and Anducar's demon (183) quarters it instead, so that they cast as without one once the clock is past `D` (below).
  It has passed where it is strictly below the whole seconds of the moment, at every test of it in the specials (below), so `D` to `D + 1` s after its renewal for a wait of `D` s.
  `k` (**confirmed** by code) walks the hero's list of hostiles (`0xAD3BC8`, `0xAD3CE0`) and counts a creature whose mark (`+0x25F`) is 8 or `0x200` as values, not bits, and whose AI's state (`+0xFC`) is 4, its melee.
- The holds on the hero: a caster of the mark 1 (the flesh to stone, 25) or 8 (the plant cage, 40; Anducar's guard its fire 70 on the same path, a homing bolt rather than a hold, docs/re/arts.md "The creatures' own spells") casts at its target from 400 to 1,500 away by a roll of 1 in `k + 4` (`0x4D4670(2)`), its level above 5 (7) and at least the hero's, the hero not held already (`+0x1F4` bit `0x8000000`) and a way to it.
  The hold tests no deadline, and its order renews the deadline as a cast does, the ice druid's and the prince's guards' cages too ("The casters' deadline" below).
  Where its target answers the query `0x4F` (the stats' `+0x4F0` bit `0x800`, set 52 at six pieces), the order of the hold, the mark 1's stone and the mark 8's, the ice druid's (`0x209`) and the prince's guards' (`0x218`) cages, is turned in one cast of three onto the caster itself or onto the hero's nearest hostile by a coin, its point still the hero's, while the mark 8's chooser's turn of its cage is lost (docs/re/sets.md, "The holds turned by set 52"; a **hypothesis** in play until seen).
- The casters (types of `0x43C540`):

| Types | Mark | Spells |
|---|---|---|
| 44, 64, 65 mummies | 1 | 29; 25 on the hero |
| 66 mummy 03 | 1 | 13; 25 |
| 48, 80 magic skeletons | 1 | 5; 25 |
| 67 orc shaman | 1 | 26; 25 |
| 52, 74, 88, 100 to 103 dragons | 4 | 26 beyond their reach + 500, in one decision of two |
| 53, 94 big demons | 4 | 49 or 50, also as they approach |
| 127, 143 goblin mages, 144 the god | 8 | 53; 40 |
| 105 wood elf 02 | 8 | 38 or 34; 40; heals and shields |
| 216 dryad druid | 8 | 39; 40; a blink with thorns; heals and shields |
| 258, 262 to 270 black magicians | 8 | by type: 5, 34, 43 or 3, 39, 5 or 40, 26, 23, 13; 40; heals and shields |
| 311 priestess, 312 priest | 8 | 26 or 34, 23 or 34; 40; heals and shields more often |
| 182 Anducar, 183 his demon | 8 | 5 or 52, 52 or 69 |
| 212 terror sprinter mage | 8 | 72 |
| 693 dark elf M 01 | 8 | 39 or 5; 40; heals and shields |
| 697 Sharifa | 8 | the heal 7 as the hero falls under a third of his health, on the weakest of the hero's hostiles about her or on herself; else 5, 34, 40, 13, 39 by rolls |
| 700 Sharifo | 8 | 52; heals and shields |
| 271 black magician 10 | `0x20` | 34, and a teleport away within 200 |
| 140 ice elf | `0x208` | 13, 15, 22 |
| 141 ice druid | `0x209` | 40, 17 |
| 145 god's child | `0x20B` | 33, 13 |
| 185, 250 to 252 the demon prince | `0x20C` | 71 |
| 184, 249 Anducar's guard | `0x212` | 70 |
| 187, 205 to 208, 253 to 255, 330 to 332 the prince's guards | `0x218` | 40 |
| 34 lich, 81 animated conjurer | `0x1000` | the Dark Elf's trap 1052 (1049 for 81) by the weapon arts' order |

  The mark 8's chooser (`0x4D31C0`) picks by type, a non-zero `+0x2B6` (the scripts' tag `0x67`) being the spell itself; where its roll of 101 falls below 30 (60 for 311 and 312 without a spell of `+0x2B6`, `0x4D33B2`, `0x4D3422`) it heals a friend under three quarters of its health (7) or shields one that fights (24 or 2) instead; the spells 4, 30, 32 and 33 become 13, and 35 becomes 11.
  The aid's chance (**confirmed** by code, `0x4D31FF`–`0x4D32AE`) is set only on the path of the types without a case of their own, so that the goblin mages 127 and 143, the god 144, Anducar 182, his demon 183, the terror sprinter mage 212 and Sharifa 697 never aid, and every other caster of the mark does, the dryad druid 216, the dark elf 693 and Sharifo 700 among them.
  Those three have their cases in the chooser's second switch, after the chance is set.
  A type whose own choice is the heal or a shield (7, 2, 24) gives up the aid for that decision, the chance put to −1 after the search (`0x4D36CD`); the aid's roll `rand() % 101` is drawn for every caster of the mark, the chance −1 included (`0x4D36D5`).
  The friends (`0x4D3580`…`0x4D36CD`, `0x4D36D5`…`0x4D37F7`; **confirmed** by code): the creatures of the list at `0xAD3CE0` (8 bytes an entry, its count at `0xAD3BC8`) but the caster, not hostile to it (`0x549000` of the caster), nearer than 700 to it (`0x5370B0`), each by its share of health, its query 7 over its query 8 (its health over its most).
  The 700 is strict, of the rounded distance (`0x4D360F`–`0x4D3614`, `jae`).
  That list is the hero's look's of every 0.3 s: the creatures alive and hostile to the hero (`0x548F30`) or of the word `0x40000` (`0x5472C9`–`0x547305`), nearest the hero first, at most 55 (docs/re/motions.md, "The fight stance"); so the hero is never among the friends, and a caster on the hero's side has none.
  Where the type's choice is the heal 7 or a shield 2 or 24, the cast's target becomes the friend of the least share for the heal and of the greatest for a shield, the caster itself (and its own share) where none is below, or above, it.
  The aid instead, in the chance's roll of 101 (30, 60 for 311 and 312 without a spell of `+0x2B6`): the first friend in the list under three quarters takes the heal 7; else the last that answers its query `0x11` (fights) takes the shield 24 in two cases of three (`rand() % 3` not 0), else 2.
  Sharifa (697) takes the heal 7 where the local hero's health (`0x549460(2)`) is under a third of its most (`0x549460(1)`), taken whole (`health < ⌊most/3⌋`, the most divided by 3 in integers, `0x4D345C`–`0x4D3480`), the hero's id at `+0x110` (`0x4D3482`–`0x4D3497`).
  The friends' search then makes the cast's target the friend of the least share, herself where none is below her (the hero, never in the list, is not healed).
  After the cast she takes the hero up by the event `0x100` against `+0x110`, which a hero not hostile to her leaves her idle (the state 6's end, above).
  The search (`0x4D358C`–`0x4D36C1`) starts from the caster and her own share and walks the list, the one of a lesser share taking the place; the heal's target (the order's `+4`) is the last so kept (`0x4D36B9`–`0x4D36C1`).
  So a hostile Sharifa heals the weakest of the hero's hostiles about her, or herself, as the hero falls under a third; one on the hero's side finds none and heals herself; neither heals the hero.
  For the goblin mage 127 the chooser moves the order's point off its target's by `rand() % 201 − 100` along each axis; where a creature may not stand on that point (`0x4EBC40`), it tries five points about the target, 10 aside along `x` one side and the other in turn and from 10 short to 10 beyond along `y` by fives, the first that it may stand on, else takes the sixth, 10 aside and 15 beyond, untested (**confirmed** by code).
  Before the chooser, a magician's cast whose target is a creature that follows the local hero (its `+0x251` the hero's id) is at the hero where the hero stands nearer than 750 to the caster (`0x4D6939`, `0x5370B0`, the float 750 at `0x890EB0`; **confirmed** by code).
  The byte `+0x2B6` is the low byte of the value that the records' reader gives the tag `0x67` of `CreateNPC` (`0x483D0A`, its high half a summon's type at `+0x261`) and of `SetNPCState` (`0x493C98`) (**confirmed** by code): it starts from 255, takes 3 for a name whose first 13 letters are `ECS_BIGSUMMON` (a type after a space in its high half, `0x43CD90`), and then compares the name whole, case aside, with 27 names (`0x473306` on): `ECS_TELEPORT` 1, `ECS_SUPERFLUID` 4, `ECS_FIRESTRIKE` 5, `ECS_PENTAGRAMMKILLER` 6, `ECS_HEALING` 7, `ECS_KUGELBLITZ` 8, `ECS_FIRECIRCLE` 11, `ECS_GROUNDPOISON` 12, `ECS_LIGHTNING_STRIKE` 13, `ECS_FREEZE` 14, `ECS_HOLYLIGHT` 15, `ECS_HOLYSHIELD` 22, `ECS_FIRESKIN` 24, `ECS_METEOR` 26, `ECS_TWISTER` 28, `ECS_WINDSTRIKE` 29, `ECS_FLASH` 33, `ECS_ICEBULLETS` 34, `ECS_CIRCLEOFICE` 35, `ECS_CHANGELING` 36, `ECS_BUBBLETRAP` 38, `ECS_KILLERPLANTS` 39, `ECS_PLANTCAGE` 40, `ECS_LOSTSOULS` 41, `ECS_NATUREHEALING` 42, `ECS_REANIMATE` 43, `ECS_NOSPELL` −1; another name, as `ECS_HELLFIRE`, `ECS_SPEEDUP` or `ECS_MAGICSHIELD`, stays 255, which the chooser takes for a spell of none.
  The Sacred campaign's `CreateNPC`s give it to the priests 312 (5, 11, 26), the priestess 311 (3, 24), the black magicians 265 (26), 266 (3) and 267 (255), and the dark elf 693 (34) of the mark 8, and to creatures of other marks, which do not read it (`OMO_hetz`, quest 13, `undweiter`, the start's); no `SetNPCState` of the 20 trees carries it.
  The rules of `MakeGroup` give it to the creatures that the fills make, for each rule that names the type one of the rule's spells at random (`0x47F048`–`0x47F0A6`; docs/re/spawning.md, "`MakeGroup`").
  The two values of no spell work the other way round there and in `CreateNPC` (**confirmed** by code):
  - `CreateNPC`'s −1 (`ECS_NOSPELL`) clears the creature's mark (`+0x25F` 0, `0x483D01`), and its 255 of a name not known is kept (`0x483D0A`), which the chooser takes for a spell of none;
  - a rule's 255 clears the mark (`0x47F08A`), and its −1 is kept, its low byte 255 at `+0x2B6` (`0x47F09B`), the rule keeping the reader's whole value (`0x4AB940`);
  - a creature whose mark is cleared runs no specials and fights hand to hand ("The Underworld's bosses' specials", the default).
  A summon (3) the chooser places on the circle about the caster that passes through its target: its radius `r` the rounded root of the squared distance between the two (`0x4D3927`–`0x4D3975`), its point `caster + r·(cos a, sin a)`, each coordinate truncated (`0x84A1F4`), `a` a whole degree times 3.1415/180 (the doubles at `0x890E08` and `0x890E00`).
  Its search draws a start `s = rand() % 361` (`0x4D391A`) and tests from `s + 1` on, a degree at a time modulo 360, until it comes back to `s`, taking the first point on which the caster may stand (`0x4EBC40` with 1; `0x4D397D`–`0x4D3A23`).
  For `s` from 0 to 359 it so tests once each of the 359 whole degrees but `s`, which it leaves untested.
  For `s` 360 (90 of the 32,768 values of `rand()`) it starts at 361, which is 1°, never meets 360 again, and goes round until it finds a point, without end where there is none.
  The tested point's floor byte is the low byte of the caster's `y` (`0x4D39AC`, `0x4D39E1`), not its floor `+0x24`: on a building's cells the test is of that building's floor of that number where it has one, and else, as everywhere off a building, of the ground's cells (`0x6354D0`; docs/re/movement.md, "Which cells may be walked on").
  The point found becomes the order's place (`+0x108`, `+0x10C`), with the target's id, sector's word and floor byte (`0x4D3B4A`–`0x4D3B62`), as for every spell.
  With none found, the chooser chooses again (`0x4D3A29`–`0x4D3A49`):
  - it clears the AI's state and sub-state (`+0xFC`, `+0xFE`), jumps back to `0x4D3209`, the read of the type that begins its type's switch, and runs the whole choice again, the target read anew from the decision (`0x4D38ED`);
  - only what comes before that read is not run again: the first look-up of the target, the mark's test and the chance's −1 (`0x4D31CD`–`0x4D31F9`);
  - each pass draws anew, in this order:
    - the type's switch and its rolls, or the spell of `+0x2B6`, the same at every pass (`0x4D3293`–`0x4D32AE`);
    - the cage's turn, its `rand() % 3` and its coin (`0x4D3541`, `0x4D3552`);
    - the aid's chance, set again on the path of the types without a case of their own (`0x4D3299`), its roll `rand() % 101` (`0x4D36D5`) and, where it finds a friend that fights and none under three quarters, the shield's `rand() % 3`;
    - the rolls of a spell out of 1 to 72 (`0x4D37F7`–`0x4D386B`);
    - the followers' turn of the summon into 43 where `rand() % 5` gives 1, else 5, for a caster of 1 to 99 followers (the count `(+0x3A0 − +0x39C)/9`, `0x4D3885`–`0x4D38EA`);
    - the summon's start `rand() % 361` (`0x4D391A`);
  - a type of no case of its own whose `+0x2B6` is 0 keeps the spell of the pass before (`+0x120`, which the caller sets 0 before the first pass, `0x4D698E`), so that once its rolls of a spell out of 1 to 72 have given the summon, every later pass keeps it;
  - nothing bounds the loop, neither a counter nor a flag against the summon: a pass ends it only where its choice is not the summon when the placement comes, or where its search finds a point;
  - each pass has the circle, the world and the followers of the one before, so that the same points fail but for the one degree that each search leaves untested;
  - so a caster whose choice is always the summon (`+0x2B6` 3: 266 and 311 by `CreateNPC`, 311 and 312 by the rules that name it), with no followers and no point to stand on, leaves only by the aid: in 30 of its 101 rolls (311 and 312 too), to a friend under three quarters of its health (7) or one that fights (24 or 2);
  - with no such friend, as for a caster on the hero's side or one with no other of the hero's hostiles within 700 (the friends above), the chooser never returns, nor the creatures' update that runs it;
  - a pass that ends with another spell returns it with the AI's state and sub-state 0, which the caller does not write again (the state 6 written before the chooser, `0x4D6976`; its return `0x4D6A61`–`0x4D6A79`), so that the decision ends in the AI's state 0 with the order written, and the state 6 that would cast it does not run (**hypothesis**, not seen);
  - the caster's deadline is renewed before the chooser (`0x4D69B1`–`0x4D6A2F`), whatever it chooses.
  The creature it makes is of `0x426F60` of the caster's type: 543 or 567 by a `rand()` for the black magicians 258 and 262 to 271, 68 or 70 for the priest 312, 76 or 118 for the goblin mage 127, 587 for the wood elf 02 (105) and 325, 142 for 143, 145 for the god (144), 545 for any other (the Wood Elf's unicorn 72 and the Vampiress's wolf 588 the heroes').
  **Seen**: docs/re/evidence/ai.md, "A black magician 264's summon".
  So the summoned creature stands of its caster's level and side (**hypothesis**, of the one case seen), and while it lives its caster counts it among its followers, by which its next summon becomes the fireball or the raising (**hypothesis**: the list `+0x39C` holds it, as the one summon in 40 s suggests).
- The spells that the tag `0x67` gives the magicians of the mark 8 that read it (all but 127, 143, 144, 182, 183, 212 and 697), by the rules of `MakeGroup` and by `CreateNPC`, over the 20 trees (a count of their records, every tree's sectors alike; the casters' types as the fills make them):

| Spell | Its casters, and by what | What it does | Its note |
|---|---|---|---|
| 1, the teleport | 269 by the rules of the lightning or the teleport, under which all 13 fills of the 269 in each tree fall | the caster moved along the line to its target, to the last point there that it may stand on | docs/re/arts.md, "The Mage's other spells" |
| 3, the summon | 311 and 312 by rules; 266 and 311 by `CreateNPC` | a creature of the caster's type's choice about the target; 5 or 43 while the caster has followers | the summon above; docs/re/arts.md, "The Wood Elf's spells" |
| 5, the fireball | 266, 270, 311 and 312 by rules; 312 by `CreateNPC` | a bolt of fire at the target | docs/re/arts.md, "The Mage's spells" |
| 7, the heal | 267 by rules | the friend of the least share of health healed | the friends above; docs/re/arts.md, "The Mage's spells" |
| 11, the fire spiral | 268 by the rules of the ice splinters or `ECS_CIRCLEOFICE` (35, which the chooser makes 11), under which 17 of the 22 fills of the 268 in each tree fall; 312 by `undweiter`'s `CreateNPC` | five flames turning about the caster for 25 s, striking what they touch once a second | docs/re/arts.md, "The Mage's other spells" |
| 13, the lightning | 263, 264, 267, 268 and 269 by rules | a lightning on the target | docs/re/arts.md, "The Seraphim's spells" |
| 24, the fire skin | 266 and 270 by rules; 311 by `CreateNPC` | the shield of fire on the friend of the greatest share | the friends above; docs/re/arts.md, "The Mage's other spells" |
| 26, the meteors | 265 and 270 by rules; 265 and 312 by `CreateNPC` | a hail of meteors about the target | docs/re/arts.md, "The Mage's other spells" |
| 34, the ice splinters | 268 by rules; 693 by `CreateNPC` | a fan of splinters at the target | docs/re/arts.md, "The Mage's other spells" |
| 38, the bubble | 262 by rules | a bubble of poison flying at the target | docs/re/arts.md, "The Wood Elf's spells" |
| 39, the thorns | 262, 263 and 264 by rules | thorny plants about the target | docs/re/arts.md, "The Wood Elf's spells" |
| 40, the plant cage | 262 by rules | the target held in cages | docs/re/arts.md, "The Wood Elf's spells" |
| 43, the raising | 258, 311 and 312 by rules | a dead monster hostile to the hero raised | docs/re/arts.md, "The creatures' own spells" |
| none, the mark cleared | 265, 266, 270 and the black magician 10 (271) by the rules' `ECS_SHIELDED` or `ECS_HELLFIRE` (255), one creature in two under a rule of two spells | no specials: hand to hand | the values of no spell above |
| none, the chooser's rolls | 311 and 312 by the rules' `ECS_NOSPELL`; 267 by `CreateNPC`'s `ECS_HELLFIRE` | 5, 3, 34 or 43 by the chooser's rolls | the chooser above |

  The wood elf 02 (105), the dryad druid (216) and Sharifo (700) take no spell of the tag, and the spells 4, 30, 32 and 33, which the chooser would turn into 13, reach no magician of the mark.
- The cast is the hero's path: the action 4 (`0x51D150`), the cast `0x51E110`, whose launch-type test (`0x51D840`) runs for every creature in the single player's game, so that a creature's cast is refused as the hero's is (a hold not cast again on a held hero, the stone and the cage refused on a target above `0.4·caster's level + 5L`); the clip by spell and type (`0x522030`: 163 for 1, 2, 4, 16, 18, 27, 35; 160 for 3, 8, 14, 42; 155 for 5, 29, 33, 37, 41, 58, 59, 61, 64, 65; 164 for 6; 161 for 7, 12, 36; 156 for 11, 55; 158 for 13, 28, 40, 56, 66; 154 for 15, 23, 43, 52, 57, 60, 62, 63, 67, 69 to 72; 157 for 17, 20 to 22, 25, 26, 30 to 32, 34; 159 for 19, 39; 162 for 24, 38; 144 for 49, 145 for 50, 84 for 53; the ice elf and its champion (140, 146) 147 for 13, 15, 22, the ice druid 154 for 17, Anducar's demon 154 for 26, Anducar and his demon always 154, the dragons always 81), played at the creature's cast speed (stats `+0x3E`) times its time factor; the act at the spell's share of the clip (docs/re/arts.md, "The spells' cast").
- The spell's level for a creature lacking it is `⌊level/5⌋ + 1`, ×1.4 for a boss and ×1.2 for a champion (`0x580A10`); its objects' damage is multiplied by `MagieAll` at `5L − 2` (`0x56A800`: 0.60 at L 1, 0.79 at L 5, toward 0.76 above), and they strike what is hostile to the caster.
  The spells 43 (a dead monster hostile to the hero raised whole), 49, 50, 52, 53 and 69 to 72 are the creatures' own (docs/re/arts.md, "The creatures' own spells").
- The cast's action 4 sets the caster's `+0x200` bit `0x10` (`0x51D3E9`), and the spells' executor clears it at the cast's act (`0x5293E4` calls `0x4FC8E0(0x10)`, the store at `0x4FC8EE`), before the state 6's own event `0x100` at the action's end, which the caster so takes.
  While it holds, the caster takes none of the orders and reactions of "The bit `0x10` of `+0x200`", and still attacks by its idle look.
- Which casters' models lack their spells' clips, and what their casts then play: docs/re/motions.md, "Where the model lacks the slot".
- A dragon's sub-state 9 between its reach and 400 more, its attack at a target with a ranged weapon, is its breath, which it takes again and again standing off its target (**seen**: a dragon of level 10 came on and struck with the hero 2 and 5 cells off, was in its special state, the AI's state 4 of the sub-state 10 with the action 3 of 5, in 10 samples of 16 at 9 cells, and stood idle at 14; docs/re/evidence/ai.md, "A dragon's breath at 2, 5, 9 and 14 cells").
  Its entrance (`0x4D5C8F`…`0x4D5CC7`, **confirmed** by code): a creature of the mark 4 but the big demons and the medium spider, and the giant spider and the crab queen where their own roll leaves them to it (below), standing beyond the two creatures' reach (`0x4DBC60`) and nearer than 400 more, takes the sub-state 9 in two decisions of three (`rand() % 3` not 0), and in the third where its target holds a ranged weapon (`0x54A2A0`) or is the Mage (the type 3); else it fights hand to hand, too near for its meteors.
- **The giant spider's and the crab queen's spit at their decisions** (**confirmed** by code and **seen**): the case of the mark 4 (`0x4D5B95`) has a branch of the giant spider (55) and the killer crab queen (348) alone (`0x4D5BB6`), where a roll `rand() % 3` of 2 gives the sub-state 9 and answers 1 (`0x4D5BC4`–`0x4D5BC8`), whatever the distance, and any other roll takes them to the dragons' entrance above (`0x4D5C23`).
  There, beyond the two creatures' reach and nearer than 400 more, the sub-state 9 comes in two cases of three (`0x4D5CC7`), and in the third against a target with a ranged weapon or the Mage; else the test of the class 10 (`0x426B70`, by which a dragon casts its meteors) fails for their class 2, and they fight hand to hand, the special mode cleared (`0x4D5CDA` to `0x4D5F33`).
  So a decision of their melee spits in one case of three within the reach and in seven of nine within the band, at every decision against an archer or the Mage, beside the roll below 5 of 101 at each tick of their coming on from 371 away ("The creatures' spit" of docs/re/effects.md).
  - The specials run at a decision only while the creature stands or walks (the action 0 or 1, `0x4E1351`), not at a strike that chains (docs/re/fight.md, "The strike's end and its chain").
    An answer of 1, the spit's as any other, is turned into the places' sub-state 5 where the creature is the second, third or fourth of the hero's hostiles and stands nearer than the band to the first of them, the special mode `+0x128` being clear, as the spit leaves it (`0x4E13F4`–`0x4E1435`; docs/re/fight.md, "Melee: the AI's state 4").
  - The sub-state 9 runs the block of the coming-on spit (`0x4E3464`) at the next tick: the clip 0x4F, the attack action's sub-state 5, and the spit once 0.6 of the clip is left, or the giant spider's young in its place by a roll `rand() % 3` of 2, and the crab queen's ten cages on its target by an odd roll before its spit (docs/re/effects.md, "The creatures' spit"); the sub-state 10 then waits for the attack action's end, and the sub-state 6 decides again.
  - **Seen**: docs/re/evidence/ai.md, "A giant spider's and a crab queen's spits at the Seraphim".
- The medium spider (75, `med_spider.grn`) shoots as a big demon casts coming on (**confirmed** by code): a creature whose own mark word is 4, on its target's layer and coming on to it from 371 away, at each tick by a roll below 5 of 101, takes the melee's state 9 (`0x4E1FC4`, the big demons apart).
  The test compares the creature's word `+0x25F` whole with 4 (`0x4E1F5C`, a word's equality), then its layer `+0x2C` with its target's (`0x4E1F6A`), the distance above 370 (`0x4E1F73`) and `rand() % 101` below 5 (`0x4E1F8B`); the type is read only after, for the big demons' cast (53, 94, `0x4E1FB7`–`0x4E1FBF`).
  So a creature whose mark word is not 4 neither shoots nor casts as it comes on, whatever its type's mark of `0x43C540`, and one of another type given the word 4 takes the state 9.
  Such words: 0 by `CreateNPC`'s −1 and a rule's 255 of the tag `0x67` (above) or by the Vampiress's raise 1034, which keeps the bits `0xF000` alone (docs/re/arts.md, "The Vampiress's"); a spider's `0x400` in a group (below); any of the scripts' tag `0x73`.
  The state 9's block (`0x4E3464`) plays the clip 0x4F (`0x593320(0x4F, 0.25, 1, 1)`; the fire ghoul 73 its 0x50, the types 186 and 333 their 0x91), turns the creature to its target and, for the spider alone, makes the railgun's bolt 801 at it toward the target (the FX event `0x21`, its level the spider's over 3 plus 1, `0x4E369E`) and plays its shot's sound (docs/re/sound.md).
  The fire ghoul's state 9 shoots a fireball: its block makes an object 778 (`0x4E3A84`, `0x5FBA40`; **seen**: a ghoul of level 10 struck and left some 8 cells off shot three fireballs within six seconds, each system starting with the event's variant 1, the level 2 and `+0xA9` 2, the ghoul in the AI's state 4 of the sub-state 10 with the action 3 of 5 as it shot).
  The spider's shot of the ranged state (`0x4D3CD0`) comes to nothing in play: a creature takes the AI's state 8 with a ranged weapon or the `+0x200` bits `0x600000`, which no fill and no rule gives a spider (**seen**: a spider of level 10 struck by the Seraphim fought in the AI's state 4 alone, of the sub-states 6, 9 and 10, never 8).
  **Its melee is its shot** (**confirmed** by code and **seen**): the fight's specials (`0x4D4E50`, run at each decision of its melee, "The creatures' spells" above), whose case of the mark 4 (`0x4D5B95`) has the medium spider's own branch (`0x4D5BD9`), give a spider the sub-state 9, its shot, and answer 1 (`0x4D5BC8`, the value 9 set at `0x4D51D9`) where it has no group (`+0x249` 0, "Groups" above) or a roll `rand() % 3` gives 2.
  Otherwise, in a group, it turns its mark from 4 to `0x400`, tells a network game (`0x54D760(0x11A)`) and fights hand to hand (`0x4D5F33`), and the case of the mark `0x400`, the goblins', turns a spider's mark back to 4 (`0x4DB55C` for a group's member that does not strike, `0x4DB65F` without a group).
  - No record of the 20 trees makes a type 75 but the fills (**confirmed** on the converted trees), whose creatures take no group (**seen**: the fill's spider below), and the giant spider's making of its young writes none (`0x4E5894`–`0x4E58E4`; **hypothesis** that its maker leaves it 0 as theirs do, which play bears out: three young of a giant spider came to the shot's answer at `0x4D5BC8` at their decisions 0.43 to 0.65 s apart); so in play a medium spider shoots at each decision of its melee, at its target's side as from afar, and never takes the attack action's strike.
  - Were the strike taken, it would land nothing: at its first hit the step sends a creature of the type 75 no event (`0x4EA341`), an NPC leaves the step after its first hit (`0x4E726C`; docs/re/fight.md, "Melee: the AI's state 4"), and the spider's model holds no attack's clip (the slots 1 and 27 alone), so that the state 9's clip, the slot 79 (`0x4F`), plays nothing and its standing clip goes on (docs/re/motions.md, "Where the model lacks the slot").
  - **Seen**: docs/re/evidence/ai.md, "A medium spider's shots at the Seraphim".
  - **What paces its shots** (**confirmed** by code and **seen**): the coming-on's roll (`0x4E1FC4`) and the specials (`0x4D5BC8`) both set the sub-state 9, whose block (`0x4E3464`) runs at the next tick: it asks the clip 0x4F, turns the spider to its target, makes its one bolt at once, and sets the melee's sub-state 10 and the attack action 3 in its sub-state 5.
    The attack action's sub-state 5 (`0x4E55FD`–`0x4E574D`), at each tick from the shot's own, waits while a blend runs (`+0x22D` above 0 with `+0x241`) or a clip is queued (`+0x214`), and else takes what is left of the current loop of the clip in play by its Granny control (`+0x48`), 0 where the control has ended: below 0.05 the action ends, the action 0 in its sub-state 1, its standing slot asked anew (`0x5467A0(0)` through `0x593320` at the blend 0.25, the loops 1.0 and the rate 1.0).
    The sub-state 10 takes the sub-state 6 at the first tick that finds the attack action ended (`0x4E3F52`), and the sub-state 6 decides at the tick after, so that a shot comes three ticks after the last at the soonest, about 0.32 s.
    The spider's clip in play is its standing clip, the getter giving nothing for 0x4F: `MESP_IDLE_BH`, 0.317 s, so 0.253 s at `GameSpeed`, which ticks of 0.100 to 0.117 s sample at phases about 0.4 to 0.46 of it apart, so that a tick finds less than 0.05 of it left only now and then.
    **Seen** (docs/re/evidence/ai.md, "A medium spider's shots in pairs"): over 64 shots no blend and no queued clip held the action, and the shots came in pairs; the first of a pair found the share 0 at its own tick and ended there, and the next, three ticks after it, found 0.08 to 0.15, its standing clip playing again by then (**hypothesis** as to which call started it), the shares at its ticks stepping round the loop until one fell below 0.05.
    So the spider shoots about once in 1.4 s, in pairs; a spider second to fourth among the hero's hostiles and nearer than the band to the first has its shot's answer turned into the places' sub-state 5 (`0x4E1435`; docs/re/fight.md, "Melee: the AI's state 4") and strikes hand to hand, landing nothing (**seen** on two young of a giant spider beside a third).
- A big demon (53, 94) casts with no deadline: coming on, from 371 away at each tick by a roll below 5 of 101 (`0x4E1F5C`, as the medium spider above), the eye lasers beyond 500 and nearer the fire in four cases of five (**hypothesis** for the lasers' and the fire's rolls).
  Standing, in one decision of three (`rand() % 3` of 0) with a straight way, it casts the lasers in two cases of three (`rand() % 3` not 0) or the fire (`0x4D5D96`–`0x4D5E94`, **confirmed** by code).
  In the other two decisions of three it takes the specials' default (`0x4D5F33`) and fights hand to hand (`0x4D5DA5`, **confirmed** by code).
  In the decision of three without a straight way it orders a walk to a point 280 about its target at `rand() % 360` degrees, the gait 1, stopping within 20, with the count 50 and the sub-state 6 (`0x4D5E99`–`0x4D5F2D`, **confirmed** by code).
  Its path then runs on into the default, which clears the special mode and answers 0, so that the melee decides in that update and writes its sub-state 1 or 2 over the 6, and the count reaches no stand (docs/re/fight.md, "The stand under the special mode").
  From its next update the melee turns the walk at its target: the sub-state 1 points a move begun before at the target, and the sub-state 2 steers a moving creature by its target (docs/re/fight.md, "Melee: the AI's state 4").
- The flesh to stone gives the hero the effect 15 keyed by 25 for 3 s, whatever the caster's level, refused while an effect of the stone holds the hero already, which the casters' path A sees too: its action 7 gives the record's value 0 in seconds (14 + L, at most 30) to a hero's cast alone, a caster of the id 16 or below, and 3 s to a creature's (`0x5B5CC8`); the plant cage alike, 3 s for a creature's.
  **Seen**: docs/re/evidence/ai.md, "The hero under the driver's effect 15".
- A mummy's whirlwind knocks the hero back at each strike as the hero's knocks the creatures (docs/re/arts.md, "The kicks"): the hero takes the event of the kind 3 as a creature does, the query `0x50` exempting it not.
  **Seen**: docs/re/evidence/ai.md, "A mummy's whirlwinds sliding a Vampiress".
  A bolt's beat (**confirmed** by code) is 1 s whatever the level, its `+0x11C` set to 1.0 after each pass over its targets (`0x5AD3D2`); the event's sender is the bolt's caster (`+0x54`, `0x5AD27A`), which the taker keeps at `+0x259`, and the slide goes away from that object's place (`0x594D12`–`0x594DC7`): away from the mummy, along the bolts' way.
  **Seen**: docs/re/evidence/ai.md, "A mummy's whirlwind sliding a Wood Elf".
  Not read: why the original's bolts meet her again after their beat, the slide at 400 a second taking her 80 along a bolt that flies 200 a second (the bolts' reach, and the slide's speed term of `+0x379`, `0x594DA1`).
- The fireball's variant (`+0x13C`, 1 for the type 48 and 2 for the type 80) changes nothing (**confirmed** by code and **seen**): the state 6 copies it with the order block to `+0x190` (`0x51D12D`, the block from `+0x154`), the action 4 clears it as its sub-state 1 begins (`0x51D3E3`), and nothing between reads it; **seen**: the casts of the two types of level 10 entered `0x51E110` with `+0x190` 1 and 2, and their fireballs' systems took the event's variant 0 (`0x76BEA2`), the level 3 and `+0xA9` 2, so that they fly at `130 + 8·L` (docs/re/effects.md, "The fireball (778)").
- **Seen** (docs/re/evidence/ai.md, "A magic skeleton's and a mummy's casts by the Seraphim's start"): a magic skeleton 48 of level 10 cast its fireball every 8 to 25 s, some 16 s on average, and a mummy 44 of level 10 with the hero 20 cells off came on and cast nothing; a fireball struck her for 79 and a whirlwind's bolt for 12 (**hypothesis** that the event of the objects' hits takes the factor of a creature's strike on the hero, as its blows do).
- Not read: the float parts of the boss's scaling in `0x51D840`.
  An ordinary creature's `+0x3E` starts at 120 (docs/re/movement.md, "The speed").

## The Underworld's bosses' specials

**Confirmed** by code over `0x4D4E50`…`0x4DB8A0` and its helpers, unless marked.

### The dispatch and the common ground

- `0x4D4E50` first runs the keep-back of the bosses and champions (below), then switches on the mark `+0x25F`.
  It takes the mark's word (`+0x25F`, `AND 0xFFFF`; `0x4D51B1`–`0x4D51E6`): 1 to 10 by the table `0x4DB7E0`, `0x20` to `0x4D71A5`, and every value above `0x20` to `0x4D74AD` (`0x4D51C9`), which finds each case by comparisons (`0x4D74AD`–`0x4D74F3`, `0x4D79C5`–`0x4D79DA`, `0x4D81E7`–`0x4D81F5`):
  - above `0x211` to `0x4D9763`; `0x211` to `0x4D9674`; `0x20B` to `0x210` by the table `0x4DB808`; `0x20A` to `0x4D8133`; `0x1FF` to `0x4D7FBA`, `0x208` to `0x4D7E5A` and `0x209` to `0x4D79E0`; `0x1FE` to `0x4D78E7`; then `0x40` to `0x4D7660`, and `0x80` and `0x100` to `0x4D74F9`;
  - from `0x4D9763`: `0x400` to `0x4DB4B7`; above it `0x800` to `0x4DB7B6` and `0x1000` to `0x4DB694` (`0x4DB67E`–`0x4DB68E`); `0x212` to `0x21C` by the table `0x4DB820` (`0x4D9774`–`0x4D9782`);
  - any other value takes the default `0x4D5F33`: 0, 3, 5 to 7, `0x200` to `0x207` and every value between the cases.

| Table | Value: entry |
|---|---|
| `0x4DB7E0` | 1 `0x4D51ED`, 2 `0x4D74F9`, 4 `0x4D5B95`, 8 `0x4D5F54`, 9 `0x4D5AC8`, 10 `0x4D5923`; 3, 5, 6, 7 the default |
| `0x4DB808` | `0x20B` `0x4D81FC`, `0x20C` `0x4D8385`, `0x20D` `0x4D8C4F`, `0x20E` `0x4D8657`, `0x20F` `0x4D89F2`, `0x210` `0x4D8980` |
| `0x4DB820` | `0x212` `0x4DAD41`, `0x213` `0x4DB7B6`, `0x214` `0x4DAB44`, `0x215` `0x4D9789`, `0x216` the default, `0x217` `0x4DA90D`, `0x218` `0x4DA3CE`, `0x219` `0x4D9C2F`, `0x21A` `0x4D9A62`, `0x21B` `0x4DA9EC`, `0x21C` `0x4DAA8A` |

  The default `0x4D5F33` clears the special mode (`+0x128` bit 0) and answers 0, so the melee decides; `0x4D5F37` answers 0 keeping it.
  A mark of none of the cases, 0 among them, takes the default (`0x4D51D8`–`0x4D51E0`), after the keep-back of the bosses and champions, which counts the mark 0 among its own (below).
- The melee's decision calls the specials only while the action is 0 or 1 (`0x4E1351`–`0x4E1361`) and takes their answer 0 the same way whatever they wrote before it (`0x4E1393`–`0x4E14F9`):
  - it writes the sub-state 2 where its target stands within its band (`0x4E139C`), its band measured before the specials (`0x4E1367`–`0x4E1387`: its target on its own layer, from `R − 15` to `R + 15`, `R` the two's reach), else the sub-state 1 and the gait `+0x1F8`, a run where `rand() % 11` is above 3 and a walk else (`0x4E13C4`–`0x4E13E3`);
  - under the special mode 0 it may then take the sub-state 5 of the hero's list (docs/re/fight.md, "Melee: the AI's state 4"); it sets `+0x210` to 1.0 and returns, writing no AI's state and reading no order.
  - Under the special mode 1 those sub-states are the casters' band, its walk and its sub-state 2 ("The creatures' spells" above), which strike nothing; under the mode 0 they are the strike and the come-on.
  - A walk ordered before the answer goes on under the band's walk while the creature stands nearer than 300 to its target, and beyond 300 is turned to the band's own point 270 from the target (`0x4E1CC6`–`0x4E1DC2`, `0x4E4291`–`0x4E436A`); under the mode 0 the come-on points it at the target.
  - An order of a cast before the answer keeps the AI's state 6, its sub-state now 1 or 2, which the state 6 (`0x51CFD0`) reads as its own: at the sub-state 1 it finds no action 4 and takes the sub-state 2, and at the sub-state 2 it ends, the AI's state 0, its sub-state 0 and the event `0x100` against `+0x110` (`0x51D041`–`0x51D076`).
  - So the action 4 never starts and the cast is dropped: the creature spends one update in the state 6 where the melee's band test, made before the specials, found it within `R − 15` to `R + 15` of its target on its layer, and two where it did not (`0x4E1367`–`0x4E139C`; the casters' 240 and 300 play no part).
    Then it takes its fight up again from the sub-state 0 by that event, or idles where `+0x110` is dead or not hostile; the deadline and `+0x12B` 2 that the order wrote stay.
- The ranged state 8 calls the specials only for the marks `0xA`, `0x20E` and `0x210` (`0x4DC441`).
- Every distance that the specials measure is a root rounded to the nearest whole unit: `0x5370B0` in all 44 of its calls in `0x4D4E50`–`0x4DB8A0` (the keep-back's at `0x4D5015`), and `0x4B2350` once.
  So a band's `d < N` passes below `N − ½`, `d ≤ N` below `N + ½` and `d > N` from `N + ½`.
- `+0x129` is the count of the updates that the creature stands under the special mode, `+0x12A` its moves, `+0x12B` 2 an order given; a walk's order sets `+0x150` 1, its point `+0x158`/`+0x15C`, its floor `+0x160`, its stop `+0x174`, `+0x176` 20 and its gait `+0x1F8` (2 a run, 1 a walk).
  Which of its stores stand the creature: "The stand count's stores" below.
- The specials' blinks, the dryad druid's (`0x4D6459`), the black magician 10's (`0x4D73C9`) and the minimummies' (`0x4D9070`), go through the teleport `sdk_ENGINE_TP` (`0x54D9D0`), which answers 0 and moves nothing where its point's cell may not be stood on at the creature's floor (`0x4EBCA0`).
  - Where it moves the creature, it also sets its AI's state 0, its sub-state 0, the action 0 and the action's sub-state 0 (`+0xFC`, `+0xFE`, `+0x150`, `+0x152`), so that the creature leaves its fight until its idle handler takes its target up again (`0x542B20`; "Dormant and awake").
  - **Seen** for the minimummies' blink (docs/re/evidence/ai.md, "A boss minimummy's blinks").
- A weapon art ordered (the AI's state 11, `0x4FD0F0`) takes the order block (`+0x100` the target, `+0x108`/`+0x10C` its point, `+0x114` its floor, `+0x120` the art) and the action of `0x95583C` by `0x5500D0` of the type: 146, 190, 202, 203, 247, 344, 351, 352 and 354 the Dark Elf's action (10); 192, 204, 329, 342, 343, 350 and 363 the Gladiator's (8); 218 and 219 the Wood Elf's (11).
  `0x5500D0` (**confirmed** by code) gives a hero's type below 10 its own kind, 2 for the Gladiator's types above, 3 for 137 and 701, 1 for 141, 5 for 218 and 219, 7 for 80, and 4, the Dark Elf's, for 34, 48, 81, 186 and 202 by name and for every other type of 10 or more.
- The casters of `0x1000`, the lich (34) and the animated conjurer (81) (**confirmed** by code and **seen**): their decision (`0x4DB689`…`0x4DB7B1`, from `0x4D4E50` through `0x4D74AD`, `0x4D9763` and `0x4DB67E`) takes a roll `rand() % 3`, and on any value but 1 goes to `0x4D5F33`, which clears the special mode and fights hand to hand; on 1, with its deadline `+0x24D` passed, it orders a weapon art (the state 11, `+0x110` the local hero, `+0x100` left 0 so that the art aims at the order's point, the hero's place of the moment), 1049 for 81 and 1052 for any other type of the mark (`0x4DB710`), sets the special mode (`+0x128`), the count 10 (`+0x129`) and `+0x12B` 2, and renews its deadline as the casters do (`0x4D4670(1)`); no test of the distance nor of the way.
  Its deadline has passed strictly below the whole seconds of the moment, with no cap (`0x4DB6E5`–`0x4DB6F0`; "The casters' deadline" above).
  The count reaches no stand: the art's end gives the AI's state 0 and its sub-state 0, and the melee takes its target up again in its sub-state 0, which clears the count (docs/re/fight.md, "The stand under the special mode").
  The order is the Dark Elf's executor's (`0x5500D0` 4): the trap's record asks no distance, so the creature throws where it stands; its clip the first of the slots 109, 84 and 79 that its model has (`0x50A0FA`…`0x50A1A1`, 79 tried as the hero's path does not), at the blend 0.5 and the rate 1.0, and with less than 0.7 of it left the ball 867 from its right hand to the point (`0x509987`); the venom's ground poison 792 lies there `min(24 + L, 50)` s and strikes within 80 and the target's size once a second for `4 + 5L` physical and `4 + 5L` poison, through the caster's spells' factor (`0x5ABD80`, `0x56A800(5L − 2)`) and the traps' factor `F` of the caster's skills and third attribute (`0x5AC6E9` to `0x5AC7A3`; docs/re/arts.md, "The Dark Elf's").
  **Seen**: docs/re/evidence/ai.md, "A lich's and an animated conjurer's traps at a Daemon".
  `L` is the art's level: a creature's is `⌊M/5⌋ + 1` of its level `M`, times 1.4 for a boss and 1.2 for a champion.
- The rolls that the difficulty scales take `p` of 20, 60, 80, 100 and 130 from bronze to niobium and pass where `R(1, 100)` falls below `⌊b·p/100⌋`: `b` 40 for a plain minimummy (`0x4D2D90(40)` at `0x4D8DA1`), 30 for `0x219` (`0x4D9C2F`), 50 for `0x217` and 30 for its type 344 (`0x4DA90D`), 15 for `0x21B` (`0x4DAA03`) and for `0x21C` (`0x4DAAA1`).

### The casters' deadline

**Confirmed** by code: every read and write of `+0x24D` in the specials (`0x4D4E50`–`0x4DB8A0`, a scan of the code, 49 accesses); the melee (`0x4E0300`) and the mark 8's chooser (`0x4D31C0`) touch it not.

- **The clock.** Each test and each store takes the moment as `n = ⌊(t − t₀)/1000⌋`, `t` the timer's milliseconds at its last tick (the low 32 bits of `0x6413E0`'s count `+0x10` times 1,000 over its frequency `+0x20`, inline or by `0x4EB5C0`), the difference and the division unsigned.
  `t₀` (`0xAB80B4`) is `t` at the first run of the specials in a run of the game: they write it where it is 0, and no other code writes it (`0x4D4EC0`–`0x4D4EF1`).
  So the deadline counts the whole seconds since the first decision of a run, not since the computer's start.
- **Its test.** Every test is signed and strict: the deadline has passed where `deadline < n`; the run's `k` of the mark 8, of Anducar's copy and of Anducar's guard takes its larger value where `deadline ≥ n`.
- **Its cap.** The marks 1 and 8, Anducar's copy, `0x209`, `0x212` and `0x219` first put to 0 a deadline that lies more than 100 s ahead (`deadline > n` and `deadline − n > 100`, signed), and their tests read it after, so that it has passed in the same decision.
  No store of a run lies so far ahead: `D` is at most 63, `k` counting at most the 55 of the hero's list; such a deadline comes from a load or from the field's other uses (below).
- **Its stores.** Every store is `n + D` (`0x4D4670(1)`, taken to 16 bits), `n + 2`, 0 by the cap, or the halved or quartered `n + D`; none keeps a fraction of the second.

| Mark | Where | Addresses | Its test or its store |
|---|---|---|---|
| 1 | the stone at the hero | `0x4D53C9` | `n + D` |
| 1 | after its count, before its band's entry | `0x4D54DD`–`0x4D54F3` | the cap |
| 1 | the cast | `0x4D5622`, `0x4D569E` | passed; `n + D` |
| 1 | the run | `0x4D57CF`, `0x4D584E` | passed; `n + D` |
| 8 | the plant cage | `0x4D616C` | `n + D` |
| 8 | after its moves' reset | `0x4D6299`–`0x4D62AF` | the cap |
| 8, the dryad druid 216 | the blink that moved it | `0x4D6760` | `n + 2` |
| 8 | the cast | `0x4D6898`, `0x4D6A05` | passed, read after the cap; `n + D`, then for 144 `⌊(n + D)/2⌋` (`0x4D6A12`) and for 183 `⌊(n + D)/4⌋` (`0x4D6A2F`) |
| 8 | the run's `k` | `0x4D6A7E` | 9 where `deadline ≥ n`, else 1 |
| 8, Anducar's copy (182, 183) | after its moves' reset | `0x4D6D73`–`0x4D6D89` | the cap |
| 8, Anducar's copy | the cast | `0x4D6DF3`, `0x4D6F35` | passed; `n + D`, halved for 182 (`0x4D6F42`) and quartered for 183 (`0x4D6F5F`) |
| 8, Anducar's copy | the run's `k` | `0x4D6FAE` | 4 where `deadline ≥ n`, else 1 |
| `0x209`, the ice druid | the plant cage | `0x4D7BAA` | `n + D` |
| `0x209` | after its moves' reset | `0x4D7CB7`–`0x4D7CCB` | the cap; nothing of the mark reads it after |
| `0x208`, the ice elf | the cast | `0x4D7EE1` | passed |
| `0x208`, `0x20C`; `0x1FF`, `0x20A`, `0x20B` | the tail of their orders (`0x4D7F68`; `0x4D810B` into `0x4D7F95`) | `0x4D7FAF` | `n + D` |
| `0x1FF`, the dark elves | the art | `0x4D8041` | passed |
| `0x20D`, a plain minimummy | 1059 | `0x4D8EA8` | `n + 2` |
| `0x20D`, a boss, a champion or Tuktuk | the blink that moved it | `0x4D9374` | `n + 2` |
| `0x20D`, a boss, a champion or Tuktuk | the dagger | `0x4D939B`, `0x4D9480`, `0x4D9578` | passed, or Tuktuk; `n + 2` as it makes one and as it throws |
| `0x219`, the brain-footers | the stare | `0x4D9D0E`–`0x4D9D26`, `0x4D9D8D`, `0x4DA3BE` | the cap, after its roll and its target's test and before the way's; passed; `n + D` |
| `0x218`, the prince's guards | the plant cage | `0x4DA67F` | `n + D` |
| `0x212`, Anducar's guard | its fire on the cage's path | `0x4DAF21` | `n + D` |
| `0x212` | after its moves' reset | `0x4DAFDD`–`0x4DAFF3` | the cap |
| `0x212` | its fire by its rolls | `0x4DB083`, `0x4DB177` | passed, read after the cap; `n + D` |
| `0x212` | the run's `k` | `0x4DB251` | 9 where `deadline ≥ n`, else 1 |
| `0x1000`, the lich and the animated conjurer | the trap | `0x4DB6E5`, `0x4DB7A6` | passed; `n + D` |

- The demon prince's fan of flames, the god's child's casts and the ice elf champion's arts renew the deadline at their tails, which no path of theirs tests; a plain minimummy's store is tested by none of its paths; each renewal of `n + D` draws the `rand()` of `0x4D4670`.
- A halved deadline `⌊(n + D)/2⌋` lies below the moment of its own store where `n` is above `D`, and a quartered one where `n` is above `D/3`, so that each has passed at the next decision; before, in a run's first seconds, each waits to its halved or quartered second.
- **The field's other uses.** `+0x24D` is also the count of a creature's slide (docs/re/arts.md, "The kicks") and a peaceful creature's last partner ("Partners"), and a creature is made with −1 there (`0x52DFDF`), passed at its first decision.
  - The kicks of the heroes' arts, the event 3 of a knock (`0x531AFC`), a slide of 150 that a strike's resolution starts (`0x56E6C2`, its case not read), the horses' knock (`0x5974D3`) and the roar 1014 (`0x4FFCC5`) write it on the creature they reach, a caster among them.
  - A slide takes its steps from it and leaves −1 at its end (`0x594E82`, `0x594F02`), and a kick of 10 or less, or one that the target's bit `0x40` turns aside, leaves −1 at once (docs/re/arts.md, "The kicks"), so that a caster knocked back has its deadline passed once it fights again.
  - The roar writes `52 + 4·L`, at least 10, on every creature it reaches and knocks only those that its roll passes (`0x4FFCC5`–`0x4FFD22`), so that a caster not knocked keeps that value for its deadline, passed once `n` is past it.
- **A load.** The creature's record keeps the field raw among its 253 bytes from `+0x1F0` and the load copies it back as it was (`0x54B788`; docs/re/saves.md, "A creature's record"), and no part keeps `t₀`, so that the deadline stays whole:
  - loaded in the run that saved it, it stands on the same clock, passed or nearer by the time since the save;
  - loaded in another run, it stands as the saving run wrote it on the loading run's clock, ahead by the saving run's `n` at the save, its wait left added, less the loading run's own `n`;
  - so ahead, a mark of the cap puts a deadline more than 100 s ahead to 0 at its first decision that reaches the cap and casts as if it had passed, and waits out one up to 100 s ahead; the marks without the cap (`0x1FF`, `0x208`, `0x20D`, `0x1000`) wait until the loading run's `n` passes it.

### The stand count's stores

- A count of `+0x129` stands the creature only where a decision of the melee's sub-state 6 finds it under the special mode (docs/re/fight.md, "The stand under the special mode").
- The decision's tail after an answer 1 turns nothing (`0x4E13F4`–`0x4E14F9`): a path that orders nothing leaves its facing as it was.
  The tail sets `+0x210` to 1.0, and under the mode 0 the sub-state 5 for the second to fourth of the hero's list nearer than `R − 15` to the first; a turn comes only from a path's own call (`0x44DD90`: the mark 8's turn `0x4D6C4E`, the keep-back's, the black magician 10's `0x4D749E`) or from the stand branch (`0x4E0BEE`; docs/re/fight.md, "The stand under the special mode").
- So a count stands where its path sets the mode and writes the sub-state 6 itself, where it answers 1 with its sub-state kept in a decision of the sub-state 6, or where it leaves the mode 1 to the band's walk.
- The band's walk is the sub-states 1 and 2 under the mode 1 (`0x4E1BBD`, `0x4E41A5`); it ends in the sub-state 6 (`0x4E436F`, `0x4E4382`), the count kept.
- A path that answers 1 with its sub-state kept in a decision of the sub-state 0 stands nothing: the next update's sub-state 0 stops its walk, clears the mode and the count, and decides again (`0x4E06DD`–`0x4E0726`).
  - **Seen** (docs/re/evidence/ai.md, "The stands after a decision of the sub-state 0"): of the walks so decided, 17 runs of the mark 1 went 10 to 13 units, 10 of a boss's keep-back 12 to 16 and 131 goblins' runs round a member 0 to 39, each in its one update; the next stopped each and decided again.
  - So such a path keeps the creature in the sub-state 0, deciding at every update, until a decision writes another sub-state or orders a cast or an art.
  - A walk ordered there lasts its update, and the next decision may order another to a point of its own roll, so that the creature steps or turns toward a new point at each update that orders one.
  - **Seen** (docs/re/evidence/ai.md, "The stands after a decision of the sub-state 0"): a boss goblin whose hold ended 262 off the hero ordered its keep-back's walk 10 times in 29 updates, each to a point at its own angle; goblins ordered their run round at up to 20 updates in a row, 41 of 131 with no step.
  - **Seen** (docs/re/evidence/ai.md, "The stands after a decision of the sub-state 0"): an orc shaman (67), two goblin warriors striking her and a boss goblin about her, stayed in the sub-state 0 for 385 updates over 56 s, turning 376 times, casting 7 times and running twice as its deadline passed, and stood no count.
  - **Seen** (docs/re/evidence/ai.md, "The mark 1's first test with a goblin nearer the hero"): with a goblin warrior nearer the hero, an orc shaman's decisions all took the casting path, the list's first not hers, and none reached the roll; beside the hero, the shaman heading the list, they reached it (`0x4D5462`–`0x4D5487`).
    The test (`0x4D5462`–`0x4D5476`): where the hero's list of hostiles holds more than one (`0xAD3BC8` above 1) and its first (`0xAD3CE0`) is not the caster (`+0xC`), the caster takes its casting path with no roll (`0x4D548D`); else the roll `rand() % 3` (`0x4D5478`–`0x4D5487`) of 0 takes the default (`0x4D5F33`), hand to hand.
- Decided in the sub-state 6 the same paths stand: **seen**, the mark 1's turn stood its 10 updates and its run walked 25 updates to its point, a boss's keep-back walk 12 to 26 updates, a goblins' run round its 15, each count taken down a tick (docs/re/evidence/ai.md, "The stands after a decision of the sub-state 0").
- A count never stands where its path orders a cast or an art (the AI's state 6 or 11, whose end takes the melee up again in its sub-state 0), where its path runs on into the default `0x4D5F33`, which clears the mode, or where it sets no mode on a mark whose paths set it only with an order of a cast or an art.
- The melee writes the mode only to clear it (`0x4E070F`, `0x4E2040`), and the specials set it only on the paths that the table marks with it and in their orders of a cast or an art (their stores of `+0x128`).
- The table holds every store to `+0x129` in `0x4D4E50`–`0x4DB8A0`, each path to its answer (**confirmed** by code).
- Its column "It stands" is **seen** for the paths decided in the sub-state 0 or 6 of the rows `0x4D500F`, `0x4D509E`, `0x4D549B`, `0x4D5845` and `0x4DB5A6` (docs/re/evidence/ai.md, "The stands after a decision of the sub-state 0"); the stands after the band's walk, and every other row, are not seen.
- The plain minimummy's run round (`0x4D8EB6`) ends in the goblins' tail `0x4DB628` and answers as theirs.

| Store | Mark | Count | Its path | It stands |
|---|---|---|---|---|
| `0x4D500F` | the keep-back's (below) | 2 | each keep-back's decision, the mode set: its band's walk (the sub-state 1, `0x4D5046`), its turn or its walk (below) | after the band's walk; else decided in the sub-state 6 |
| `0x4D509E` | the keep-back's | 25 | its walk to 280 from the hero, its sub-state kept | decided in the sub-state 6 |
| `0x4D5327` | 1 | 10 | the stone's order (the state 6) | never |
| `0x4D549B` | 1 | 10 | each decision of its casting path, the mode set: its band's walk (the sub-state 1, `0x4D5535`), its cast (the state 6, `0x4D56BB`), its run (below) or its turn to its target (`0x4D5919`) | after the band's walk; after the turn decided in the sub-state 6; not after the cast |
| `0x4D5845` | 1 | 10 | its run about its target at a walk (the gait 1), its sub-state kept | decided in the sub-state 6 |
| `0x4D5D52` | 4, the dragons | 10 | the meteors' order (the state 6) | never |
| `0x4D5E99` | 4, the big demons | 50 | the walk about the target, on into the default | never |
| `0x4D5F8C` | 8 | 0 | each decision's start, the mode set | none |
| `0x4D6B27` | 8 | 3 | the run about its target, the sub-state 6 (`0x4D6BDD`) | always |
| `0x4D6CC0` | 8, Anducar's copy (182, 183) | 0 | each decision's start, the mode set | none |
| `0x4D7057` | 8, Anducar's copy | 3 | the run, the sub-state 6 (`0x4D7117`); Anducar's demon's stay beyond 400, its sub-state kept | after the run; after the stay decided in the sub-state 6 |
| `0x4D71BF` | `0x20`, the black magician 10 (271) | 10 | each decision, the mode set: beyond 350 its band's walk (the sub-state 1, `0x4D71EB`); within 200 its blink; else its ice splinters by a coin (the state 6, `0x4D7440`) or its turn to its target alone | after the band's walk; after the turn, or the blink that the teleport refused, decided in the sub-state 6; not after a blink that moved it, which leaves it idle (above), nor after the cast |
| `0x4D7628` | 2, `0x80`, `0x100`, the swoopers | 100 | the swoop (the sub-state 7), no mode | never |
| `0x4D76B5` | `0x40`, the type 71 | 10 | beyond twice its reach, the mode and the sub-state 1, then the default, which clears the mode | never |
| `0x4D79FF` | `0x209`, the ice druid | 0 | each decision's start, the mode set | none |
| `0x4D7DAE` | `0x209` | 10 | its blades of light (the state 6) or its art (the state 11) | never |
| `0x4D7DC2` | `0x209` | 3 | its stroll about its target, the sub-state 6 (`0x4D7E3C`) | always |
| `0x4D7F72` | `0x208`, the ice elf; `0x20C`, the demon prince | 10 | the tail of their casts (the state 6; `0x4D8573` the prince's) | never |
| `0x4D810B` | `0x1FF`, `0x20A`, `0x20B` | 10 | the tail of the dark elves' and the ice elf champion's arts (the state 11) and of the god's child's casts (the state 6, `0x4D82A8`) | never |
| `0x4D82CD` | `0x20B`, the god's child | 3 | beyond its reach and 30, a run about its target with the sub-state 6, on into the default (`0x4D5F2D`) as the big demons' | never |
| `0x4D85B5` | `0x20C`, the demon prince | 3 | within its reach and 30, a member of its group counted (below), a run about its target, the sub-state 6, no mode | never |
| `0x4D896F` | `0x20E`, the dryads | 5 | the leap 1003 or the far arts (the state 11) | never |
| `0x4D8E7C` | `0x20D`, a plain minimummy | 10 | 1059 (the state 11) | never |
| `0x4D8EB6` | `0x20D`, a plain minimummy | 15 | its run round, the mode set, at a run, its sub-state kept (`0x4DB628`) | decided in the sub-state 6 |
| `0x4D954E` | `0x20D`, a boss, a champion or Tuktuk | 10 | the daggers' throw 1013 (the state 11) | never |
| `0x4D95BC` | `0x20D`, a boss, a champion or Tuktuk | 15 | its run to 3·reach about the hero, the mode set, the sub-state 6 (`0x4D9666`) | always |
| `0x4D9A40` | `0x215`, the larvae | 10 | its run to its hiding point, no mode | never |
| `0x4D9A54` | `0x215` | 10 | walking, in one decision of three, or after its stop without a straight way, no mode | never |
| `0x4D9B4B`, `0x4D9C0B` | `0x21A`, the Fetzers | 1 | the choice of its phase, no mode | never |
| `0x4DA3B5` | `0x219`, the brain-footers | 15 | the stare's tail, its deadline renewed, no mode | never |
| `0x4DA7EC` | `0x218`, the prince's guards | 25 | its walk to its place beside the first member of its group (below), no mode | never |
| `0x4DA89D` | `0x218` | 10 | within 10 of that place, its turn as that member faces, no mode | never |
| `0x4DA9DB` | `0x1FE`, `0x217`, `0x21B`, `0x21C` | 10 | the tail of their arts (the state 11) | never |
| `0x4DABBC` | `0x214`, the hornet queen | 10 | walking 100 or more from its way's first point, no mode | never |
| `0x4DAD36` | `0x214` | 10 | its run to 480 from the hero, no mode | never |
| `0x4DAD60` | `0x212`, Anducar's guard | 0 | each decision's start, the mode set | none |
| `0x4DB2EE` | `0x212` | 3 | its run about its target, the sub-state 6 (`0x4DB412`) only where it walks farther than 80 (below) | after the run beyond 80; within 80, where it was decided in the sub-state 6; or after the band's walk where its answer is 0 |
| `0x4DB5A6` | `0x400`, the goblins | 15 | its run round a member of its group (below), the mode set, at a run, its sub-state kept (`0x4DB628`) | decided in the sub-state 6 |
| `0x4DB73F` | `0x1000` | 10 | the trap's order (the state 11) | never |

- The count 100 is the greatest stored, so that the branch's bound (`0x4E0BA2`) changes none.
- Anducar's guard decides as the mark 8's magicians do, by a copy of their decision (`0x4DAD41`–`0x4DB4B2`): the cast of its fire 70 at the cage's path or by its roll (the state 6, `0x4DAEBD`, `0x4DB103`), the band's entry (`0x4DAF56`–`0x4DAF99`) and the run (`0x4DB2D9`–`0x4DB43D`); its whole decision under "The other marks" below.
  - Its run's point lies 300 from its target at `R(0, 359)` degrees, or at its group's place (below); nearer than 80 to itself it orders no walk.
  - Each of its paths but its target gone and the third roll ends in `0x4DB4A0`, which answers 1 where `rand() % 11` is not 0 and 0 where it is, where the mark 8's run answers 1 always (`0x4D6C18`).
  - Under that answer 0, its mode 1 kept, the melee writes the sub-state 1 or 2, the band's walk ("The dispatch and the common ground" above), whose end in the sub-state 6 stands the count: 3 after its run, 0 after its other paths, which set it to 0 at the decision's start.
  - After an order of its fire the same answer drops the cast ("The dispatch and the common ground" above).
- The goblins of `0x400` in a group (`0x4DB4B7`–`0x4DB65A`) count the other members whose action is the strike (3), along the group's list (`0x4EB8E0` on `0xAACF80`, `+0x249`); at the second, they run to a point at `R(0, 360)` degrees about that member, at `⌊3·r/2⌋`, `r` the reach of the goblin and that member (`0x4DBC60`); with fewer they fight hand to hand (`0x4D5F33`).
  - The point is laid about the striking member's place (`+0x1C`, `+0x20`), on the goblin's own floor (`+0x24`), the angle's degrees times π/180 (the double `0x890EC8`; `0x4DB594`–`0x4DB622`).
  - The walk's order is the common tail `0x4DB628`: `+0x150` 1, `+0x152` 0, `+0x164` 0, the stop mode 1 (`+0x174`) within 20 (`+0x176`), at a run (`+0x1F8` 2); it answers 1, the sub-state kept.
  - A creature of the type 75 that took this path would change its mark to 4 at a member not striking, or with no group (`0x4DB55C`–`0x4DB570`, `0x4DB65F`–`0x4DB672`); the maker gives the type 75 the mark 4 (`0x43C540`), so that none does.
- The demon prince (`0x4D8385`–`0x4D8656`) sends the event `0x100` at the local hero to each member of its group within 1,000 of it that lives, is hostile to the hero and fights nothing (`0x4EB890` of 0), and counts each member within 1,000 that lives and is hostile to the hero, fighting or not.
  - The members are its group's list (`0xAB4490`, "Groups" above), the prince itself among them: it lies 0 from itself (`0x5370B0` of its own id), and where it lives, is hostile to the hero and fights it counts itself and sends itself nothing.
  - Beyond its reach and 30 it casts its fan of flames by a coin (`rand() % 2` of 0), with no test of a deadline or a way, else answers 1 where it counted a member and 0 where none (`0x4D8578`–`0x4D8583`).
  - Within its reach and 30, with no member counted, it answers 0 keeping the mode (`0x4D5F37`); with one, it runs about its target, 280 off at `R(0, 359)` degrees (the float `0x890EC0`).
  - Its run has no test of a walk: a decision that finds it still within its reach and 30 orders a new point at a new angle.
  - It writes the special mode only in its cast's tail (`0x4D7F68`), whose end takes the melee up again in the sub-state 0, which clears it, so that the mode is 0 at each of its decisions and its answer 0 is the plain melee's: the strike within its band, else the come-on.
  - It answers 0 only before writing any order: for a target that is no creature (`0x4D5F33`) and at the two answers above.
  - So a prince in its group's list and hostile to the local hero never answers 0: beyond its reach and 30 it casts or stands at each decision, and within it it runs about its target; its answer 0 is that of a prince of no group.
  - The add-on's scripts make the princes 185, 250 and 251 in three quests' groups, one of them with two of the guard's champions 249, and others with no group (`CreateNPC`'s tag `0x11`; **confirmed** on the converted scripts).
- A member that the prince's event `0x100` reaches takes the local hero for its target, unless it casts (`+0x200` bit `0x10`) or stands in the AI's state 4 or 8 in its sub-state 0 (the events' handler, `0x52FA63`–`0x52FB2B`).
  - It takes the AI's state 8 where it has a ranged weapon (`0x54A2A0`) or `+0x200` bits `0x600000`, else 4, its sub-state 0 and the hero at `+0x104`, whatever its AI's state before: a dormant member too, with no `sdk_WAKE` and so no sight run ("Dormant and awake" above).
  - At its next update the melee's sub-state 0 decides: it comes on, casts or runs its own specials as at any take-up of a target.
- The prince's guards (`0x4DA3CE`–`0x4DA908`) beyond seven times their reach from a target that fights nothing, with more than nine tenths of their health, stop (`0x54E6D0(1, 0)`, the AI's state 0 and the action 0) and answer 1 (`0x4DA4A4`).
  - Farther than twice their reach (`0x4DBC60` of the two), in a group whose list (`0xAB4490`) holds more than one member and whose first member, the index 0, is another, they take a place by that first member (`0x4DA70B`–`0x4DA7E1`).
  - `i` is their own index in the list, from 0 over every member, so that the second member stands nearest; the first member answers 0 there (`0x4DA765`–`0x4DA76C`), and one not found in the list takes the default.
  - The place lies `⌊2·i·s/3⌋` from the first member's place, `s` their own size (`0x4DBC60` of themselves with themselves), at the angle `θ = h·3.1415/180 + 1.57075` along the world's axes, `h` that member's heading in degrees on the screen (`0x450680`; docs/re/drawing.md, "The step"; the floats `0x890E18`, `0x890E14`, `0x890E90`).
  - So they stand in one file from the first member, each some `2s/3` beyond the one before, a quarter turn from its heading as far as the screen's angle and the world's agree (**hypothesis** for the look in play).
  - Nearer than 10 to that place, the rounded root of the squares, they take the first member's facing: `0x44DEC0` gives its direction (`+0x70`), and `0x44DBF0` with the flag 1 writes it as their own direction and their model's at once, with no clip (docs/re/drawing.md, "The models' turn"); they take the count 10 and answer 1 (`0x4DA88C`–`0x4DA8A6`).
  - Else they walk there on the first member's floor at its gait (`+0x1F8`), the walk's sub-state 0 unless walking already, the stop mode 1 within 20, their target's id at `+0x259`, the count 25, and answer 1 (`0x4DA8AB`–`0x4DA908`).
  - The first member need not live: its body counts while it lies, until its destruction takes it out of the list ("Groups" above), and then the member that takes its index is the first.
  - Else they answer 0 (`0x4D5F37`) or take the default; no path of theirs sets the mode, so that both are the plain melee's decision.

### The keep-back of the bosses and champions (`0x4D4EF6`–`0x4D51AC`)

- A boss (`+0x1F4` bit `0x80000`) or a champion-levelled creature (`+0xB0` bit `0x400`) missing less than a twelfth of its most health, of the marks 0, `0x200`, `0x400`, `0x800`, `0x1000`, `0x212` or `0x217`, keeps back (**confirmed** by code), in this order:
  1. where the hero's list holds fewer than two or it is their first, or where the hero targets it, it clears the mode and answers 0, the plain melee's decision, its mark's own special not reached (`0x4D4FE6`, `0x4D51A1`);
  2. else it sets its count 2 (`0x4D500F`) and counts a move;
  3. while its moves are fewer than 25, nearer its target than 240 with an order given or beyond 300, at a pace above 0.1 (`+0x2C9`), it takes the band's walk by the casters' entry test (`0x4D501A`–`0x4D5054`; "The creatures' spells" above);
  4. else in one case of three, not walking, it walks to 280 from the hero at a random angle and stands 25 decisions;
  5. else in one case of six it clears the mode and answers 0;
  6. else it turns to the hero where the list holds more than three, or where `rand() % 6` gives 4 or 5, two cases of six (`0x4D5147`–`0x4D5160`).
  - Every path that leaves the mode clears `+0x128` and answers 0 (`0x4D4FE6`, `0x4D506E`, `0x4D51A1`, to `0x4D5F37`): the plain melee's decision, the strike within the melee's band or the come-on; the keep-back answers for the specials, so that the mark's own is not reached.
  - Its band's entry (`0x4D501A`–`0x4D5054`) writes the sub-state 1 with the mode 1 kept (`0x4D5046`) and answers 1: the casters' band's walk (`0x4E1BBD`; "The creatures' spells" above), a walk to 270 from its target nearer than 240 or beyond 300 that strikes nothing.
  - Its count 2 stands only after the paths that keep the mode: the band's walk, the walk of 280 and the turn ("The stand count's stores" above).
  - Its roll of three is drawn before its test of a walk (`0x4D5077`–`0x4D5091`).

### The hornets and the larvae

- **`0x20F`, the hornet 190** (`0x4D89F2`): along the hero's list, the first other hornet of its mark whose action is 3, 5 or 10, or else by `R(0, 2)` of 0 for each, sends it at a run to the hero's place and the line from the hero to it, of the length `50·((id & 3) + 8)` (400 to 550 by its id), turned 45° one way for an odd id and the other for an even one, its floor the hero's, and the decision is taken; with none it fights in melee.
  Its melee (`0x4E05DE`–`0x4E062F`) keeps the flyer's bit `+0x1F4` `0x200000` on the hornets 190, 335 and 336, which they have from their making ("The flyers").
- **`0x213`, the hornet hunter 335** (`0x4DB7B6`, as the minotaurs' `0x800`): `R(0, 2)` of 2 starts the melee's sub-state 11, the black rider's charge (docs/re/horses.md, "The black riders"), whatever it does; the effect 24 of a charge again is the mark 10's alone (`0x4E33B5`).
- **`0x214`, the hornet queen 336** (`0x4DAB44`): walking, 100 or more from its way's first point, it walks on; else, where another hornet (190, 335, 336) lives in the hero's list, it runs to 480 from the hero at its own angle from the hero turned by 0.4 rad, one way for an odd id and the other for an even one; else it fights in melee.
  Its walk and its run answer 1 with the count 10 under no mode, so that it decides again at its next update and stands none ("The stand count's stores" above).
  - Its walk's test (`0x4DAB44`–`0x4DABBC`) asks the action 1 (`0x547060`) and its distance, the rounded root in whole units, to its way's point 1 (`+0x2F5`, `+0x2F9`), the first after the place it searched from (docs/re/movement.md, "Searching again"); it orders nothing (**confirmed** by code).
  - The run's point is no roll: 480 (`0x890E8C`) from the hero along the hero's bearing to the queen turned by 0.4 rad (`0x890E94`), at a run (`+0x1F8` 2), the stop mode 1 within 20, the hero's id at `+0x259`; its walk's sub-state `+0x152` is put to 0 only where it does not walk already (`0x4DAC72`–`0x4DAD30`; **confirmed** by code).
  - Decided in the sub-state 6, its next decisions find it walking and let it walk on while it is 100 or more from its point; within 100, its next point lies 0.4 rad on about the hero, ordered without a stop, which its walk searches at once (docs/re/movement.md, "Searching again", its first case).
    So it circles the hero at 480 in arcs of 0.4 rad, never reaching a point, while another hornet lives in the hero's list (**confirmed** by code).
  - Decided in the sub-state 0, where it stays from its entry until a decision writes another sub-state, each update stops its walk and decides again (`0x4E06DD`–`0x4E0726`), and the run orders its point anew from where it stands, 0.4 rad on (**confirmed** by code).
    So it takes a new walk at every update, its point moving on with it, and its course runs on about the hero without a turn back; that it shows as one steady run is a **hypothesis**, not seen.
  - It leaves the sub-state 0 only as no other hornet lives in its hero's list: its decision then fights in melee (`0x4D5F33`), and the end of a strike that does not chain gives it the sub-state 6 (docs/re/fight.md, "Melee: the AI's state 4").
- **`0x215`, the insect larva 191 and the small slime worm 248** (`0x4D9789`): walking, or in one decision of three, it answers 1, walking on or standing that update; without a straight way to the hero (`0x4FCC80`) it stops, the AI's state 0 and the action 0 (`0x54E6D0(1, 0)`, `0x4D9A4F`), out of its fight until it takes it up again; from twice its reach on it fights in melee; nearer, by a coin or where the hero targets it, it hides: from `rand() % 360` degrees by 20° at a time, 18 tries, the point 800 from itself on the ground (`0x635C40`) that it may stand on, with no straight way from it to the hero, to which a path leads (`0x4F7710`); it runs there; with none it decides in melee.
  Each of these answers 1 with the count 10 under no mode, so that it decides again at its next update and stands none ("The stand count's stores" above).
  The first test (**confirmed** by code) passes the larva's own id (`0x4D97EB`), so that no creature stops its line, and the hiding point's passes the hero's (`0x4D9950`) with the larva itself as the caller (`0x4D9995`), so that every creature on the line other than the larva and the hero stops it (docs/re/movement.md, "The straight way").
  - Its order of the hiding point (`0x4D99E6`–`0x4D9A40`) is made by the way's search of that test (`0x4F7710`): the action 1 to the point, its sub-state `+0x152` 0, at a run (`+0x1F8` 2), the stop mode 1 within 20, the hero's id at `+0x259` (**confirmed** by code).
  - Walking, it answers 1 before any roll or test (`0x4D97C7`–`0x4D97D0`): decided in the sub-state 6, it runs on to its hiding point unchanged, and draws its rolls anew only once its walk has ended (**confirmed** by code).
  - Decided in the sub-state 0, where it stays from its entry, each update stops its walk and decides again (`0x4E06DD`–`0x4E0726`), so that it is never walking there: at each update it stands that update in one case of three, else draws a new angle `rand() % 360` for a new hiding point and a new walk, or fights in melee, or stops out of its fight (**confirmed** by code).
    So in the sub-state 0 it turns toward a new point at most updates, as the runs of "The stand count's stores" above do; that a player sees it twitch so is a **hypothesis**, not seen.
  - It leaves the sub-state 0 by a decision to fight in melee, whose strike's end gives it the sub-state 6, or by its stop.
- **`0x216`** (195, 353): no code reads it; they fight in melee.

### The other marks

- **9, `TYPE_NPC_TATZELANNOY` 56**, the one type of the mark (`0x43C540`), by the ninth entry of the table of the marks 1 to 10 (`0x4DB7E0`, `0x4D5AC8`; **confirmed** by code, not seen): in one decision of eleven (`rand() % 11` of 0), its target farther than 150 and nearer than 700 (`0x5370B0`) with a straight way to it that no creature blocks (`0x4FCC80` at `0x4D5B20`–`0x4D5B65`, its own id and the flag 0), it takes the melee's sub-state 13 (`0x4D5B77`, `+0x150` 0, `+0x152` 1) and the decision is taken.
  The sub-state 13 (`0x4E1522`–`0x4E1ADE`), its target a creature, turns it to the target (`0x44DD90`) and, within the two creatures' reach (`0x4DBC60`), takes the sub-state 2 and strikes it once with no clip (`0x4EA3F0`, a record of zeros), sends it the event 3 of the strength 60 (a knock-back and its hold, with its burning light: docs/re/arts.md, "The kicks"), and makes an object 842 at the target's place with the FX event `0x42` of the value 1002 at the target's neck, the green hit sparks (`0x4E166B`–`0x4E1716`; docs/re/effects.md, "The hit sparks").
  Beyond the reach it dashes: along the line of cells from its place to the target's (its steps the longer of the two distances, at most 110), at its first step and every 19th after it, six at most, it puts itself on that step's point (`0x5FCCB0`), on the ground (`0x44D520(1, 0)`), and makes an object 856 there with the FX event `0x50` of the variant 0 and the colour `0xFF842222`, a figure of red sparks standing where it was (`0x4E1A1F`; docs/re/effects.md, "The generic system's flashes"); so at each tick some 96 nearer, until the reach.
  **Seen**: docs/re/evidence/ai.md, "The type 56's dashes at the Vampiress".
  Its code sets its Granny sequence's position at each point (`0x44D520(1, 0)`) and poses it no further (no `0x401660` or `0x401920` there, where the Vampiress's dash poses her again at each figure, docs/re/arts.md, "The Vampiress's"), so that each figure takes its vertices as last drawn (**hypothesis** for the pose; **seen**: its standing figure at each point).
- **`0x40`, the spider 71**, the one type of the mark (`0x43C540`), which the Wood Elf's 1006 makes (docs/re/arts.md, "The Wood Elf's"), at `0x4D7660`–`0x4D78E2` (**confirmed** by code unless marked):
  - Without a living target (`+0x104`) it takes the default (`0x4D5F33`).
  - Farther than twice the reach of the two (`0x5370B0`, `0x4DBC60`) it sets the special mode, the count 10 and the sub-state 1 and takes the default, which clears the mode, so that the melee decides (`0x4D76AB`–`0x4D76C3`).
  - Within twice the reach it leaps at its target: it clears the mode, writes the melee's sub-state 14, sets its model at the height 15 of the world, not over the ground (`0x44D520(0, 15.0)`), throws itself (`0x44DED0`) and answers 1 (`0x4D76C8`–`0x4D78E2`).
  - The throw's velocity is `(10·dx, 10·dy, 150)`, `dx` and `dy` the target's model's place less its own along the world's axes (`+0x7C`, `+0x80`), each taken as `R(0, 100) − 50` where its magnitude is below 10 (the double 10.0 `0x890C78`, the float 50.0 `0x8907D0`, the float 10.0 `0x89076C`).
  - Its spin is three whole rolls `R(0, 30) − 15` for the type 71, 0 for another type of the mark (none), which the throw's step adds to the model's three angles each second as it flies (`0x44DFE0`; **hypothesis** that they are radians a second).
  - For a target that rides (`+0x14` bit 2, its mount at `+0x1EC`) a horse (`0x4266F0`) or the type 1879, it reads the mount's place and uses it not (`0x4D76E8`–`0x4D7744`).
  - The throw's step (docs/re/arts.md, "The Dwarf's") moves it `(dx, dy)` a second at first, a tenth less each second, and lifts it at 150 against the fall of 290.81, so that from 15 over a ground at 0 it would fly some 1.1 s and land some `1.06·(dx, dy)` on (**estimate**).
  - The melee's sub-state 14 (`0x4E3F78`–`0x4E401E`, from the switch's table `0x4E4C8C`) does nothing while its model stands 30 or less over the ground or floor under it (`+0x84` against `0x449950`, the float `0x890F18`).
  - Above 30 it strikes its target and then itself, each a plain blow with no clip (`0x4EA3F0`, records of zeros naming the target's id and its own at `+4`), and takes the sub-state 6, so that it decides again at its next update.
  - So the spider hops at its target and is thrown again before it lands, each decision within twice its reach setting it back at the height 15; its blows at itself hurt it as any blow of its own would (docs/re/fight.md, "A strike's resolution").
  - **Seen**: a hostile spider of level 5 leapt at the Wood Elf at decisions 0.24 to 0.33 s apart, 29 to 31 over the ground an update after each throw and 39 to 41 after two, and struck at the first update that found it above 30, her once and itself once each time (docs/re/evidence/ai.md, "The spider's leap").
  - **Seen**: its blows at itself missed three times in five and hit for 19 and 12, the last killing it; the two spiders of a 1006 at an immortal goblin warrior missed it ten times and killed themselves by six hits of 4 to 12 within 6 s (docs/re/evidence/ai.md, "The spider's leap").
  - On a ground or a floor higher than 15 (a building's floors 2 and 3, docs/re/movement.md, "The height"), the throw's first step would find the model under the ground, set it there with no velocity and end the flight, so that the sub-state 14 never strikes and holds the spider (**hypothesis**: not seen).
- **`0x1FF`, the dark elves 133 and 319 to 321 and the elf magician 326** (`0x4D7FBA`, **confirmed** by code unless marked): it decides only where its target is a creature nearer than the two creatures' reach and 30 (`0x5370B0`, `0x4DBC60`), by `R(0, 2)` of 0, and with its deadline `+0x24D` below the seconds of the moment; else it takes the default (`0x4D5F33`) and fights hand to hand.
  Its deadline has passed strictly below the whole seconds of the moment, with no cap (`0x4D8041`–`0x4D804C`; "The casters' deadline" above).
  It aims at the local hero where it and the hero are hostile either way (`0x548FB0`), else at its own target, both `+0x100` and `+0x110` (`0x4D8052`–`0x4D8096`); no test of a straight way.
  It orders the AI's state 11 with a weapon art by two more rolls (`0x4D80BB`–`0x4D80FB`): `R(0, 2)` not 0 gives 1068 or 1067 by `R(0, 1)` of 1 or 0, else `R(0, 2)` not 0 gives 1049 and 0 gives 1052, so 1067 and 1068 in a third of the orders each, 1049 in two ninths and 1052 in one.
  A type 701 would take 1002 instead (`0x4D80A4`), but no type of this mark is 701 (`0x43C540` gives 701 the mark `0x1FE`).
  It then sets the special mode (`+0x128` bit 0), the count 10 (`+0x129`) and `+0x12B` 2, renews its deadline as the casters do (`0x4D4670(1)`, at `0x4D7F95`; "The creatures' spells" above) and answers 1.
  The count reaches no stand, the art's end taking its melee up again in the sub-state 0, which clears it (docs/re/fight.md, "The stand under the special mode").
  The state 11 runs the art by the Dark Elf's action 10 (`0x5500D0` gives these types the class 4), his executor `0x506770` having the cases of 1049, 1052, 1067 and 1068 (docs/re/arts.md, "An art in a strike").
  The kick and the `Attacke`, of the record's distance 130, walk it to within the two creatures' reach of the hero before it makes them, at any distance (docs/re/arts.md, "The order's distance"); the traps, of the distance 0, it makes where it stands.
  The order sets no point: the trap flies to the order's point (`+0x108`, `+0x10C`, copied into the action's `+0x15C`, `+0x160` and read at `0x509577`), which the order leaves as it was (**seen** on its own target's cell, not the hero's, docs/re/evidence/ai.md, "The dark elves' arts while they fight a follower").
  **Seen** (docs/re/evidence/ai.md, "The dark elves' arts while they fight a follower"), two hostile dark elves 319 fighting the Seraphim's hired wolf, 91 orders, each aimed at the hero (`+0x100`), 83 of them with the wolf its own target (`+0x104`):
  - 32 `Attacke`s, 28 kicks, 18 bombs and 13 venoms, as the rolls give a third, a third, two ninths and a ninth;
  - with the hero 7 to 8 cells off on open ground, a kick's order and an `Attacke`'s each made it leave the wolf and run to the hero, the kick striking him 1.65 s after its order, the `Attacke` not at all;
  - with the hero 2 to 3 cells off, each of 15 kicks struck him 0.5 to 0.65 s after its order, and an `Attacke` some 4.5 s after it in 10 orders of 13, in 3 not at all;
  - after the art, any of the four, it struck the hero hand to hand 0 to 4 more times, once 7, before it struck the wolf again, its target `+0x104` the wolf throughout (**hypothesis**: its melee follows `+0x110`, which the order set to the hero, until the wolf's blow gives it its attacker);
  - every bomb and venom landed on the wolf's cell, also with the hero 11 cells off, the venom's pool striking the wolf once a second and the hero, 5 cells off, never;
  - with the hero 8 to 9 cells off inside the chapel, four orders moved it two cells at most and struck nothing at him;
  - one order came in every 8 to 10 s of the fight.
- **`0x1FE`, the type 701 and a boss of the type 137** (`0x4D78E7`, **confirmed** by code unless marked): it decides only where its target is a creature nearer than the two creatures' reach and 30 (`0x5370B0`, `0x4DBC60`) and by `R(0, 1)` of 1, a coin; else it takes the default (`0x4D5F33`) and fights hand to hand.
  It aims at the local hero always, both `+0x100` and `+0x110`, whether hostile or not, and orders the AI's state 11 with the art at `+0x120` (`0x4D794B`–`0x4D79C0`): for 701 a second coin, `R(0, 1)` of 1 giving `Hardhit` 1001 and 0 giving `Attacke` 1002; for 137 always 1001; any other type keeps the art the field holds.
  It then sets the special mode, the count 10 (`+0x129`) and `+0x12B` 2 and answers 1 (`0x4DA9D2`), the count reaching no stand, as the dark elves' above; it neither tests nor renews a deadline, so that it may order the art at each decision the coin passes.
  The state 11 runs the art by the action 12 of the class 3 (`0x5500D0` gives 137 and 701 the class 3, `0x95583C` its action 12), the generic executor of 1000 to 1002 (`0x50CD10`; docs/re/arts.md, "An art in a strike").
  Both arts are of the record's distance 130, so that the order walks it to within the two creatures' reach of the hero before the strike (docs/re/arts.md, "The order's distance").
  **Seen** (docs/re/evidence/ai.md, "The dark elves' arts while they fight a follower"): a hostile 701 of level 2 fighting the hero beside it ordered 10 arts in 40 s, 3 to 7.5 s apart, each aimed at the hero, its order's point on his cell; each `Attacke` struck him five times within some 1.3 s, each `Hardhit` once.
- **`0x20A`, the ice elf champion 146** (`0x4D8133`): within its reach and 30, by `R(0, 2)` of 0, it makes the Dark Elf's art 1067 or 1066 by a coin at the hero.
- **`0x20D`, the minimummies 192, 329, 342, 343 and Tuktuk 363** (`0x4D8C4F`): walking it walks on.
  A boss, a champion or Tuktuk (`+0x1F4` bit `0x80000`, `+0x2B8` bit `0x40`, the type 363; `0x4D8C64`–`0x4D8C84`) decides by its distance to its target (`+0x104`), `r` the reach of the two (`0x4DBC60`; **confirmed** by code unless marked):
  - Nearer than `⌊3·r/2⌋` it blinks: the teleport to `3·r` from its target at `R(0, 360)` degrees, the point over 53.67 a cell, on its own floor (`0x4D8F49`–`0x4D9070`; "The dispatch and the common ground" above).
  - Where the teleport moved it, a battle fog 868 by the FX event `0x5C` at the place it left (variant 1) and at the one it took (variant 2; the event's `+0x3C`, docs/re/effects.md, "The battle fog"), and its deadline `+0x24D` the whole seconds of the moment and 2 (`0x4D907D`–`0x4D9374`).
  - Either way the blink answers 0 keeping the mode (`0x4D5F37`, from `0x4D9077` and `0x4D937A`), so that the melee's decision writes the sub-state 2 where its band's test, made before the specials, found it in its band (`0x4E139C`), else 1 (`0x4E13C4`).
  - A blink that moved it so leaves it in the idle state with that sub-state: it stands until its idle handler takes its target up, and from `3·r` it then runs about its target or throws its daggers (below).
  - A blink whose point it may not stand on leaves it in its melee: it comes on and strikes hand to hand.
  - **Seen**: of 15 blinks of a boss minimummy at the Gladiator, the 12 that moved it left it in the AI's state 0, idle 0.3 to 4 s or, out of its target's reach, longer, and struck no blow hand to hand after them; after each of the 3 that the teleport refused, by a building's walls, it struck her hand to hand 1 to 3 times (docs/re/evidence/ai.md, "A boss minimummy's blinks").
  - Else, its deadline below the whole seconds of the moment (`0x4D939B`, strictly) or Tuktuk (`0x4D939F`), by a coin (`R(0, 1)` of 0, `0x4D93B1`), it makes or throws a dagger; else, or by the coin's 1, it runs (below, `0x4D959D`).
  - With its right hand empty (slot 13, `0x4EB870(13)` of 0, `0x4D93C5`) it makes a dagger 1712 there (`0x4D93C1`: the item maker at its level, the key 0, `R(1, 4)`; `0x4D93DB`–`0x4D9453`), its deadline the whole seconds and 2 (`0x4D9478`), and answers 1, throwing nothing (`0x4D9486`).
  - With a dagger there it marks it (`+0xB0` bit 8, a thrown item that strikes players alone, `0x4D94AF`), turns to its target (`0x4D94E1`) and throws it at its target's place by the art 1013, the local hero the order's target (`+0x100`, `+0x110`), and 2 to 4 more after in a volley (`+0x2B3` `R(2, 4)`, `+0x2B4` 250; `0x4D94B6`–`0x4D9598`), answering 1.
    The order is the AI's state 11, its sub-state 0 and `+0x120` `0x3F5` (`0x4D9521`–`0x4D9531`), with `+0x12B` 2, the mode set and the count 10 (`0x4D9547`–`0x4D954E`), its deadline renewed the same way (`0x4D9571`–`0x4D9578`).
  - So a boss's first dagger is made at one decision and thrown at a later one, its deadline passed again and its coin 0 again; Tuktuk, untested by the deadline, throws at its next decision whose coin is 0.
  - The runner `0x4FE870`, at each end of the throw's action while `+0x2B3` lasts, makes a fresh dagger 1712 in its empty hand (with `0x5D5080`'s ninth argument `rand() % 4 + 1` at `0x4FEEC8`, **confirmed**; docs/re/items.md, "The item maker `0x5D5080`") and counts down.
  - Else it runs to `3·r` about its target at `R(0, 360)` degrees on its own floor, the mode set and the count 15, at a run (`+0x1F8` 2) with the stop mode 0 within 20 (`+0x174`, `+0x176`), and writes the sub-state 6 (`0x4D959D`–`0x4D966F`).
  A plain one in a group counts the other members whose action is the strike (3) or the action of the arts of its own class (8, the table `0x9555AC` by `0x5500D0`), along the group's list (`0x4D8C8A`–`0x4D8D99`).
  - At the second it runs to a point at `R(0, 360)` degrees about its target (`+0x104`), at `⌊3·r/2⌋`, `r` the reach of the minimummy and that second member (`0x4DBC60`), on its target's floor, by the goblins' tail `0x4DB628` (`0x4D8EB3`–`0x4D8F44`).
  - With fewer, or with no group, it makes the Gladiator's art 1059 by its roll (`b` 40), else fights hand to hand.
    The art's order sets its deadline to the whole seconds of the moment and 2 (`0x4D8E80`–`0x4D8EA8`), which no path of a plain one tests.
  The run to 3·reach writes the sub-state 6 and stands 15 updates after it; the plain one's run round keeps its sub-state and stands 15 only where it was decided in the sub-state 6 ("The stand count's stores" above).
  The dagger's hit names no thrower (**confirmed** by code unless marked).
  For an item of `+0xB0` bit 8 the flight's hit (`0x44E487` to `0x44E4BD`) puts as the attacker of its event 5 the local hero's answer to the query `0x47` (`0x55D260`), the first creature of the hero's list of hostiles (`0xAD3CE0`); a hero's own throw puts the item's `+0x39` there (docs/re/arts.md, "The Gladiator's", 1013).
  The resolution so takes that creature as the attacker: the dagger's own record goes by its stats (`0x56ACD0` at `0x56BCE2`), the factor is 1013's at that creature's level in play of it (`0x580A10` at `0x56BE95`: `⌊level/5⌋ + 1` for a creature that lacks it, times 1.4 for a boss and 1.2 for a champion), and the arts' roll `A·(1.3 + 0.125·L)` against `D` holds only where that creature is then in its class's action of the arts or the action 5 with an art of the second table at `+0x120` (`0x56BF8E` to `0x56BFCB`); else the dagger takes no roll and lands.
  `0x5500D0` gives a creature's class by its type, by which `0x95583C` and `0x956C48` give its action of the arts: a hero's type is its own class; the minimummies 192, 329, 342 and 343, the hell golems 204 and 350 and Tuktuk 363 take the Gladiator's (2, the action 8), 141 the Seraphim's (1), 137 and 701 the Mage's (3), 218 and 219 the Wood Elf's (5), 80 the Vampiress's by night (7), and every other type, 34, 48, 81, 186, 202, 319 to 321, 333 and 344 among them, the Dark Elf's (4, the action 10).
  Where the thrower heads the list (**hypothesis** that it often does, being the nearest), the run after each throw of a volley goes to the runner `0x4FE870` (`+0x2B4` is 250), which for the mark `0x20D` sets `+0x16C` 0, the action 0 and the AI's sub-state 0 and arms the fresh dagger, and at the next tick the AI's state 11 begins 1013 again: the thrower is in the action 0 from about 0.1 s to about 0.2 s after each throw and in the action 8 otherwise, so that a dagger, passing its target about `d²/750,000` s after its throw (its flight crosses 750 in `d/1000` s; docs/re/arts.md, "The Gladiator's", 1013), 0.06 to 0.14 s from 4 to 6 cells, strikes before that window within some 5 cells and takes the arts' roll there, and in it beyond (**hypothesis**, as the window); the volley's last throw keeps the action 8 to its clip's end.
  Where another creature heads the list, a goblin fighting in melee (the action 3) say, the dagger takes no roll and goes by that creature's attributes.
  The flight (`0x44DED0`, its update `0x44DFE0`) stores its end, the arc's height, its time `T` and its start (`+0xB4`, `+0xB8`, `+0xC4`, `+0xC8`, `+0xCC`, `+0xD0`), and at each update of the arc mode adds the update's time to `+0xF4`.
  While that stays below `T`, at the share `s = t/T` it samples the line from the start toward the end at the shares `s/15`, then `s/5` further each, below `1.1·s` (`0x44E149`, `0x44E3F0`), and strikes the first creature of a cell it reaches that the item may strike (the event 5).
  So the item crosses the line at a steady pace, a target `d` off is passed at the share `d/750` of a creature's throw, and its hit lands at an update, the first whose samples reach the target's cell; a player's throw, its end `d + 200` off, passes its target at about `d²/(1000·(d + 200))` s.
  **Seen** (docs/re/evidence/ai.md, "Tuktuk's volleys at the Gladiator"): volleys of 3, 4 and 5 strikes from 4 to 6 cells, each just after a dagger 1712 was made, 0.67 to 0.77 s apart, some 3.6 s between volleys; Tuktuk in the AI's state 11 and the action 8 played its stance with an item (the slot 2), its model having no slot 147 of the throw, and no dagger lay on the ground after.
- **`0x20E` and `0x210`, the dryads 218 and 219** (`0x4D8657`, `0x4D8980`): near (within twice its reach), in one decision of three, a dryad seeks a point 300 to 500 from itself in some 603 tries from a random angle, one it may stand on, with no straight way back to itself where the creatures block, and from which a path leads to the hero; it leaps there by the Wood Elf's art 1003, after whose landing the mark is `0x210` (`0x50B70E`); the search leaves a dryad at a point whose path test failed (`0x4D884E`, a defect).
  Far, in one decision of six, it makes the art 1062, 1004 or 1008 at the hero; of the mark `0x210`, within twice its reach it takes `0x20E` again, and beyond it shoots with a bow (`0x4D4A80`).
  With a bow in the AI's state 8, a far art ordered from 250 to 650 gives way to the band's plain shot in the same update, and farther a standing dryad makes it from where it stands, a shot that raises its chain where it starts beyond 1,000 (**seen**: docs/re/fight.md, "The shots' chain"; docs/re/evidence/fight.md, "The shots' chain: a dryad's far arts from beyond 1,000").
  The search's point is tested from where the dryad stands: the straight way back from the point counts the living creatures as blocking it (`0x4FCC80`, its flag 0), and the order's own check (`0x4FD0F0`) needs a straight way from the dryad to the point that the creatures do not block (the flag 1, the flyer's bit), so that a dryad leaps where creatures stand between it and the point, its line forward a flight's, which the water and the fences pass, and its way back a walk's (docs/re/movement.md, "The straight way (`0x4FCC80`)"); where the path test fails, the original leaves the dryad moved onto that point (`0x5FCCB0`) and goes on searching about it, so that a search without a point leaves it there.
  **Seen**: docs/re/evidence/ai.md, "Five dryads spawned beside the Gladiator".
- **`0x212`, Anducar's guard 184 and 249** (`0x4DAD41`; **confirmed** by code, not seen): a copy of the mark 8's decision ("The mark 8's decision" above), its spell always its fire 70.
  - It sets the special mode, its count `+0x129` to 0 and counts a move (`0x4DAD4D`–`0x4DAD64`).
  - Its fire comes first on the plant cage's path: at its target from 400 to 1,500 by the roll of 1 in `k + 4`, its level above 7, the hero not held, a straight way to the hero and the hero's level no higher than its own (`0x4DAD6C`–`0x4DAF51`; "The creatures' spells" above, the holds).
  - Its band's entry, its walk and its target gone are the mark 8's, its moves then set to 0 and a deadline more than 100 s ahead to 0 (`0x4DAF56`–`0x4DAFF3`), which its fire's test below reads after (`0x4DB083`).
  - It casts its fire where a roll `0x443B20(0, 2)` gives 1 with a straight way (`0x4FCC80`) and its deadline passed, or else, its target fighting it (`0x4D3140`, the test of `0x4EB890` on the target's id), where a second roll `0x443B20(0, 2)` gives 0 (`0x4DB020`–`0x4DB0AE`).
    These are the mark 8's two rolls: 5 decisions of 9 with the way and the deadline passed, 3 of 9 without them, where its target fights it.
  - Where its target is a creature that follows the local hero (its `+0x251` the hero's id) and is not the hero, it writes the hero's id over its target `+0x104` before the order, so that `+0x110`, whom it fights after the cast, is the hero, with no test of the distance (`0x4DB0B4`–`0x4DB10C`).
    The order's own target and point stay that creature's (`+0x100`, `+0x108`, `+0x10C`, `+0x114`), and `+0x104` then takes its sector's word (`0x4DB150`–`0x4DB195`); the order renews its deadline (`0x4D4670(1)`) and sets `+0x12B` 2.
    The fire of its plant cage's path takes its target for `+0x110`, with no such turn (`0x4DAEBD`–`0x4DAEC6`).
  - As the cast ends, the AI's state 6 sends it the event `0x100` against `+0x110` where that lives and is hostile to it (`0x51D041`–`0x51D076`, "The creatures' spells" above).
    The cast's act has cleared its `+0x200` bit `0x10` before the action 4 ends (`0x5293E4` in `0x522480`, from the action's sub-states 1 to 3, `0x51D150`), so that the handler takes the event (`0x52FA63`–`0x52FB2B`): the AI's state 4, or 8 with a ranged weapon, its sub-state 0 and the hero at `+0x104`.
    So it leaves the follower it burnt and fights the hero from then on, wherever the hero stands.
  - Not casting, where its target fights it and a third roll `0x443B20(0, 2)` gives 2, it sets to 0 the mark `+0x25F` of each creature in its group's list (`+0x249`, the script manager's map `0xAB4490`), its own among them, and answers 0 keeping the mode 1 (`0x4DB1AB`–`0x4DB24C`); with no group, or an empty list, it answers 0 alone, the mode kept.
    So that decision takes the band's walk ("The dispatch and the common ground" above), and at their next decisions it and every member of the mark 0 take the default, hand to hand, after the keep-back where they are bosses or champions (`0x4D51D8`–`0x4D51E0`).
    The mark 0 also puts their strikes on the unmarked early chain of four cases in five, and takes from the guard the mark's bit `0x10`, the dodge's (docs/re/fight.md, "The strike's end and its chain", "Melee: the AI's state 4").
    The list holds whatever types joined it: one quest's group of the add-on puts two of the guard's champions 249 with four demon princes, whose marks the roll clears too (**confirmed** on the converted scripts).
  - Nothing of the fight gives the mark back (the stores to `+0x25F`, and to `+0x6F` of the block `+0x1F0`):
    - the one code that writes `0x212` over a group's marks, in one case of four at a strike of the types 184 and 249 (`0x4E683B`–`0x4E6931`), lies in the strike's branch of the heroes' class alone (`0x4E675E`; docs/re/fight.md, "Stepping off its target"), which neither type takes, and is never reached;
    - a save keeps the 0, the creature's record holding its bytes from `+0x1F0` (`0x54B7DC`; docs/re/saves.md, "A creature's record"), and the undead's rise writes no mark;
    - the type's mark comes back only where the type is set or the creature made anew: `Morph` (`0x4642F8`, `0x43C540` of the new type), `SetNPCState`'s tag `0x73` (`0x461F32`), and the maker of a creature made again, a fill's kept creature at its sector's next `Enter` (`0x4939F0`, docs/re/spawning.md, "The sectors' functions") or an `Enter`'s `CreateNPC`.
  - Else it runs about its target where a roll `0x443B20(0, k)` gives 1, `k` 9 while its deadline runs and 1 once it passed, where it stands nearer than 400, or where no straight way leads to its target; else, or walking, it turns to it (`0x4DB251`–`0x4DB46B`).
  - Its run takes the count 3 (`0x4DB2EE`) and a point 300 from its target (`0x890E88`) at `0x443B20(0, 359)` degrees, or, at the index `i` of its group's list, at `120·i` degrees for `i` below 3 and `120·i + 60` from 3, the degrees times the float `0x890DC4` (`0x4DB2FB`–`0x4DB37F`).
    `i` counts from 0 over the whole list, itself at its own index, members of other types and dead ones not yet destroyed among the others ("Groups" above): the first member takes 0°, the second 120° and the third 240°, and from the fourth on 60°, 180° and 300° over and over.
    The roll of the angle is drawn whether the list replaces it or not; a guard not found in its list keeps it.
    It writes the point into the action's block (`+0x158`, `+0x15C`, its floor `+0x160`) before its test of 80, walking there farther than 80 (`0x4B2350`) with the stop mode 1 within 20, its target's id at `+0x259` and the sub-state 6, at a walk for class 5 and a run for any other (`0x4DB3E7`–`0x4DB437`); nearer, it orders no walk.
  - Every way but its target gone and the third roll ends in a roll `0x443B20(0, 10)`: it answers 1, but 0 in one case of eleven, the mode 1 kept (`0x4DB4A0`–`0x4DB4B2`).
    That answer takes the band's walk after the run, the turn, the walk and the band's entry, and drops the order of its fire ("The dispatch and the common ground" above).
- **`0x219`, the brain-footers 203, 351 and 352** (`0x4D9C2F`): by its roll (`b` 30), with a straight line to the hero and its casters' deadline passed, it beams from its bone 24 to a bone of the hero (the beam's variants 10, 11 and 12), lengthens the regeneration of the hero's arts of its kinds by `10·w` seconds, `w` its strength by the levels' weighing (`0x551530`: 0.1 to 1), gives the hero the effect 57 (its regeneration frozen as long), stops and burns the hero's sight (816 `FX_BURNINGLIGHT`); 203 sounds 2074.
  Its tests in order (`0x4D9C2F`–`0x4D9D95`): the roll, its target `+0x104` a creature, its deadline more than 100 s ahead put to 0 (`0x4D9D0E`–`0x4D9D26`), the straight way (`0x4FCC80`, the flag 1), and its deadline strictly below the whole seconds of the moment (`0x4D9D8D`); any failing takes the default (`0x4D5F33`).
  Its stare's tail renews its deadline and answers 1 with the count 15 under no mode, so that it decides again at its next update and stands none (`0x4DA352`–`0x4DA3C9`; "The stand count's stores" above).
- **`0x21A`, `0x217` and `0x21B`, the Fetzers 202 and 344 and the queens 247 and 354**: a Fetzer starts of `0x21A` (`0x4D9A62`, `0x4D9BFA`, the struck reaction `0x535C78`) and takes, where another Fetzer of the hero's list fights the local hero, `0x21B` in one case of three if its own target fights it, else `0x217`.
  Where its own target fights another, it stops and takes the idle action, its mark kept; where no other Fetzer fights the hero, it takes `0x217` (below).
  `0x217` makes the Dark Elf's art 1067 by its roll (`b` 50, 30 for 344), `0x21B` by `b` 15.
  The case of `0x21A` (`0x4D9A62`) runs in the single player's game alone, a network game taking `0x217` at once (`0x4D9A69`).
  It looks through the hero's list (`0xAD3CE0`) for another creature of the type 202 or 344 whose target, by its fight's states, is the local hero (the AI's state 4 or 8 and `+0x104`, else the action 3 or 5 or the AI's state 11 or 6 and `+0x158`; `0x4D9AB8`–`0x4D9B17`).
  None found, it takes `0x217`, calls `0x54D760(0x11A)`, sets its stand count `+0x129` to 1 and answers 1 (`0x4D9B2A`–`0x4D9B4E`).
  One found, it reads its own target (`+0x104`, `0x4D9B53`–`0x4D9B6B`): where that one lives and its target by the same states is this Fetzer, it takes `0x21B` where `rand() % 3` is 0 and `0x217` else, with the same call, count and answer (`0x4D9BD9`–`0x4D9C0E`).
  Where its own target is gone or fights another, it stops (`0x54E6D0(1, 0)`, `0x4D9C19`) and takes the idle action (`0x4D9C20`), answering 1.
  So while a fellow Fetzer fights the hero, a Fetzer whose own target fights another leaves its fight (the AI's state 0) and fidgets or steps by the idle action, and its idle handler takes its target up again at its next wake.
- **`0x21C`, the hell golems 204 and 350** (`0x4DAA8A`): by its roll (`b` 15) the Gladiator's art 1059.
- **`0x20`, the black magician 10 (271)** (`0x4D71A5`): beyond 350 while its moves stay below 25 and its clips' factor above 0.1 it takes the band's walk (`0x4D71CB`–`0x4D71F9`), its count 10 under the mode set at each decision (`0x4D71BF`).
  Nearer than 200, its clips' factor above 0.1 (`0x4D7209`–`0x4D7225`), it blinks to the first of 15 points that a straight way reaches, each `rand() % 1001 − 500` world units about it along each axis, a square of ±500 (`0x4D722B`), and puts itself there at once, leaving the object 856 of the colour `0xFF80FF80` where it stood (the event `0x50`, the magician its target, of the variant 0, made before it moves, `0x4D72E8`: the generic sparks of its figure, pale green; **seen**, a bright figure of sparks where it stood).
  The 350 is the rounded distance, strictly, and the band's path has no test of a walk; the mark 8's entry is another, nearer than 350 after an order or beyond 600 while its moves stay below 20 (`0x4D61F8`–`0x4D622E`).
  Else (`0x4D73E3`–`0x4D74A8`, **confirmed** by code), on a coin (`rand() % 2` of 1) it orders its ice splinters (34) at its target (`0x4D7412`–`0x4D746E`), and either way turns to face the target (`0x4D749E`); no deadline is tested.
- **`0x208`, the ice elf 140**: within its reach and 30, by a roll of 1 in 3 with its deadline passed, it casts of nine the lightning at the hero in six, the holy light at the hero's place in two and the holy shield on itself in one (13, 15 and 22; `0x4D7E5A`–`0x4D7FB5`, **confirmed** by code).
  Its deadline is passed strictly below the whole seconds of the moment (`0x4D7EE1`–`0x4D7EEC`), and its cast's tail renews it (`0x4D7F68`–`0x4D7FAF`), the tail that the demon prince's fan of flames takes too (`0x4D8573`).
- **`0x209`, the ice druid 141**: it casts the plant cage as the mark 8's; then (`0x4D7C31`–`0x4D7E55`, **confirmed** by code) it keeps its band as the mark 8's (`0x4D7C3C` as `0x4D6203`), and nearer its target than five times the two's reach (`0x4DBC60`), by a roll `rand() % 3` of 0, orders itself: by a roll of 3 not 0 the blades of light about itself (the AI's state 6 at its own id), their key on it for their time, while which they are refused, else the Seraphim's art at the local hero (the state 11), 1018 by a roll of 6 not 0 and 1019 by 0 (`0x4D7D7E`); after either its count is 10 with an order given (`+0x129`, `+0x12B` 2), which reaches no stand, the order's end taking its melee up again in the sub-state 0 (docs/re/fight.md, "The stand under the special mode"); else, farther or by the roll, it sets out for a point 280 about its target at `rand() % 360` degrees, stopping within 20, and stands 3 decisions (`+0x129` 3), at the mark 8's run's gait, by its tail (`0x4D7E55` to `0x4D6BF6`–`0x4D6C12`): a run, 141 not of the class 5; no deadline and no straight way count.
  Its cage's order renews its deadline (`0x4D7BAA`), which it caps as the mark 8 does after its moves' reset (`0x4D7C97`–`0x4D7CCB`) and tests nowhere.
  The arts are the Seraphim's executor's, whose clip is the slot 154 for the type 141 (docs/re/arts.md, "The Seraphim's"), and their effects 16 and 17 send it to fight at range, shooting their bolts ("A creature's shots with them" there).
  **Seen**: docs/re/evidence/ai.md, "Ice druids' orders by a Vampiress's start".
- **`0x20B`, the god's child 145**: within its reach and 30, by a roll of 1 in 3, it casts the chain lightning at the hero in three cases of four, else the lightning (33 and 13), with no deadline's test (`0x4D81FC`–`0x4D82A8`, **confirmed** by code); the chain leaps as the hero's does, to the nearest other creature hostile to the god's child, the hero among them (docs/re/arts.md, `BLITZSCHLAG`).
  **Seen**: docs/re/evidence/ai.md, "A god's child's chain lightning".
- **`0x20C`, the demon prince 185 and 250 to 252**: beyond its reach and 30, in one decision of two, it casts its fan of flames (71, docs/re/arts.md, "The creatures' own spells"), with no deadline's test (`0x4D8503`–`0x4D8573`, **confirmed** by code).
- **`0x218`, the prince's guards 187, 205 to 208, 253 to 255 and 330 to 332**: they cast the plant cage (40) as the mark 8's (`0x4DA4B3`–`0x4DA706`, **confirmed** by code).
- **`0x1000`, the lich 34 and the animated conjurer 81**: by a roll of three of 1 with their deadline passed, wherever they stand, they throw their traps, the venom 1052 and the conjurer's explosive charge 1049, by the weapon arts' order, and take their melee up again from its start at the art's end (`0x4DB689`–`0x4DB7B1`, **confirmed** by code; the casters of `0x1000` above).

The hell golems' and the minimummies' arts do not take their classes' slots (docs/re/arts.md, "The arts' clips"): the hell golems play 211 or 212 by what they hold, or by a coin their first attack 79, 84 or 89, and the minimummies their own 144 to 146, so that both make the art and strike with it whatever they hold.
**Seen**: docs/re/evidence/ai.md, "Minimummies and hell golems making their arts bare-handed".

## The lines over the creatures

**Confirmed** by code unless marked; the start, the rise and the fade **seen**, below.
The engine's event of the kind 6 shows a line of text over a creature; "The lines' senders" below gives every sender and what each puts in the event.

- **The event**: `addExperience` builds a `cEvent_engine` (its virtual table `0x890B38`) at `0x57E850`–`0x57E8AD`: the kind 6, the colour `0xFFFFFF20` (yellow, opaque), the creature's world point (its `+0x1C`, `+0x20`), the text 0x42F (the game's word for experience), the value the points gained, and its `+0x1C` 0; it goes through the kernel (`0x808E50`, `0x8092F0`) to `cEngine_receiveEvent` (`0x618090`), whose case 6 (`0x619093`, by its table at `0x619AA0`) takes the first free of its slots (`0x619093`–`0x6190B0`) and fills it (`0x6190B5`–`0x61919B`).
- **Its slot**: the engine keeps 32 lines (its `+0xBC`), and the event takes the first free one, whose `+0x8` bit 1 is clear.
  With none free (`0x6190B0` to `0x6191A4`) a line is dropped (`0x6191AB`), but an experience's (the text 0x42F), which takes the first slot whose text (`+0x0`, below) is 0, a bare number's such as a damage's, and is dropped where none is (`0x6191B1`–`0x6191CF`).
  The slot's constructor (`0x41E4D0`) gives it no speed across, a speed of −25 pixels a second down the screen (`0xC1C80000`), that is 25 up, and a fade of 60 of the alpha a second (`0x42700000`).
- **Where it starts**: the creature's world point at the height 0 (`0x6190E7`), through the view's projection at the zoom 1 (`0x622620`), moved 20 pixels right (the float at `0x890798`) and 120 up (`0x890B50`).
  The event carries no height and `0x622620` maps the plane's two coordinates alone, copying the third (`0x622620`–`0x622659`), so the line starts over the ground point, not over the head, whatever height the creature stands at.
  By the event's text (`+0x14`, `0x619104`–`0x61912B`): the gold's word (the text 0x3EC) a further 20 up; the text −1 a further 80 up (the float at `0x89078C`), made the text 0 and so no word; any other, 0 among them, nothing more.
  A line whose event's `+0x1C` `n` is above 1, by an unsigned test, goes a further `90·n` up (`0x619150`–`0x619175`, `n·5·9·2` in a word), and one of `n` 0 or 1 nothing more.
  Only a pick-up sends an `n`, the picker's floor, the byte `+0x24` of its position (`+0x18`): 0 on the ground, 1 on a building's ground floor, `k` on its floor `k` (docs/re/movement.md, "Positions and layers").
  So a pick-up's line starts 180 higher on a building's floor 2 and 270 on a floor 3, and no higher on the ground or a floor 1.
  **Seen**: the hero's pick-ups sent `n` 1 in the start's chapel and on a house's floor 1, and 2 on its floor 2 (docs/re/evidence/ai.md, "The pick-ups' lines").
  **Seen**: at the zoom 1 a gold pile's line started 200 pixels over an experience line sent with it on the floor 2, the gold's 20 and the floor's 180, and 20 over it on the floor 1 (docs/re/evidence/ai.md, "The pick-ups' lines").
  **Seen**: on the house's floor 1 both lines stood over the hero's legs, and on its floor 2 the experience line over the floor far below her, the gold's at her chest (docs/re/evidence/ai.md, "The pick-ups' lines").
  The slot keeps the text at its `+0x0` and the value at its `+0x4` (`0x41E800`).
  So the experience line starts with its top 120 pixels over the creature's feet at the zoom 1, about a hero's chest, its middle 20 pixels right of them, and a strike's damage, of the text 0 and the `+0x1C` 0, there too (docs/re/fight.md, "A strike's resolution").
  Each of these offsets is in the screen's pixels at the zoom 1, as the draw divides the start's distance from the view's point by the zoom (below): at the zoom `z` the base's 120 and 20 are `120/z` and `20/z`, the gold's 20 is `20/z`, the −1's 80 `80/z` and a floor's `90·n/z`; the rise alone is not scaled.
  **Seen**: a reward's gold line stood 20 pixels over its experience line at the zoom 1 and 40 at the zoom 0.5 (docs/re/evidence/ai.md, "A reward's gold and experience lines at three zooms").
- **Its run** (`0x41E520`, each frame of the render thread): its clock grows by the frame's time, its alpha falls by 60 times it, and the slot is freed once the alpha is below 0: from 255, after 4.25 s at a steady 60 frames a second, but the alpha is kept whole and truncated at each frame (below), so that its time hangs on the frame rate.
  The frame's time is the render thread's real time between two frames (`0x60E611`–`0x60E62F`), 1/24 s a frame while the game captures (`0x66EAF0`, `0x60E63C`), not the world's: the lines rise and fade while the world is paused.
- **Its draw** (`0x41E590`, called for every slot at each frame, `0x60E8FE`): across, the point less the camera's, over the zoom, plus 512, the text centred on it by its width; down, the point less the camera's, over the zoom, plus 384, less 25 times its clock (the rise in pixels of the screen, which the zoom does not scale); the text's top at that line (`0x64E9C0`, of the flags `0x40`, which centres it across alone), in the event's colour at its alpha, in the font 1, AntiquaSSK of the size 13 (an em of 17 pixels; the font table at `0xA1CDB4`, records of `0x44` bytes).
  So a line rises 25 pixels a second and fades evenly from its first frame, half gone at 2.1 s at a steady 60 frames a second and sooner at the original's usual rate (below).
  Its words: the value alone where the slot's text is 0 (`" %d "`, `0x8EB478`), the word alone where the value is 0, else the value and the word (`0x41E609`–`0x41E669`).
- The gold's line, the children's and the onlookers' are the same event and rise and fade alike, the gold's 20 pixels higher.
- **Several lines at once**: each starts at its own start, and nothing of the event's case moves one for another.
  The render's layout alone does, anew at each frame, in the slots' order, which is that of the first free slots and not of the sending (docs/re/fight.md, "A strike's resolution", the layout).
  It moves a line whose box touches one laid before it to its search's first free place, so that two lines of one place stand 14 pixels apart, the later in the slots' order up.
  A gold line 20 over its experience line at the zoom 1, or 40 at the zoom 0.5, touches nothing and stays at its start.
  At the zoom 2 the two start 10 apart and touch, and the search's try of 6 moves the later one, so that they stand 16 apart.
  **Seen**: docs/re/evidence/ai.md, "A reward's gold and experience lines at three zooms".
- **Seen**: docs/re/evidence/ai.md, "An experience line in the frames of a level-up".
- **Seen**: docs/re/evidence/ai.md, "An experience line timed under the console's level".
  So it goes in some 3 s, not 4.25: the run keeps the alpha whole, at each frame the alpha less 60 times the frame's time truncated toward 0 (`0x41E54F`–`0x41E55C`, `_ftol`), so that a frame longer than 1/60 s takes 2 from it and a shorter one 1; with the two runs' frame times that leaves it below 0 after 173 frames (3.00 s) and 162 (2.93 s).
  Its time so hangs on the frame rate: some 255 frames where each takes 1, 4.25 s at 60 frames a second and 1.8 s at 144; some 128 where each takes 2, 2.2 s at 58 and 4.25 s at 30; between those where the frames' times fall about 1/60 s, as in the runs above (**estimate** from the code).

### The lines' senders

The event's senders are these, of all the references to its virtual table `0x890B38` and all the calls of its builder `0x4FC760` (kind, colour, point, text, value, `n`); each sends its creature's own point.
So the Daemon's countdown alone sends the text −1, and the pick-ups alone an `n` above 1.

| Sender | Where | Colour | Text (`+0x14`) | Value | `n` (`+0x1C`) |
|---|---|---|---|---|---|
| The experience gained (`addExperience`), for a receiver of the id 16 or below, a player's hero (`0x57E840`) | `0x57E850` | `0xFFFFFF20` | 0x42F | the points | 0 |
| The network's experience event `0x10D`, over its receiver and over the creature that its `+0x14` names | `0x53182C`, `0x531921` | `0xFFFFFF20` | 0x42F | the points | 0 |
| A strike's damage (docs/re/fight.md, "A strike's resolution") | `0x5325BD` | by the struck creature | 0 | the damage | 0 |
| The sets' two numbers of a strike (docs/re/sets.md §5) | `0x5321F9` to `0x532520` | `0xFFFFFF00` and the bit's | 0 | the parts | 0 |
| The Vampiress's burn under the sun (docs/re/arts.md, "The Vampiress's") | `0x560C27` | its own | 0 | the burn | 0 |
| A script's `AddGold` (docs/re/netscript.md) | `0x48DC92` | `0xFFFFFF80` a gain, `0xFFFF4040` a loss | 0x3EC | the amount | 0 |
| A script's `Gewinn`, its gold | `0x4ACF4B` | `0xFFFFFF80` | 0x3EC | the gold | 0 |
| Gold picked up (`0x558080`'s branch 4; docs/re/items.md, "What becomes of the item (`0x558080`)") | `0x55841A` | `0xFFFFFF80` | 0x3EC | the pile's amount | the picker's floor |
| An item picked up into a hand, the selected weapon set's half (branch 5) | `0x55862B` | `0xFFFFFF80` | the item's name (below) | 0 | the picker's floor |
| An item picked up into a slot of the equipment (branch 5) | `0x558A09` | `0xFFFFFF80` | the item's name | 0 | the picker's floor |
| An item picked up onto the cursor (branch 6) | `0x558B27` | `0xFFFFFF80`, red `0xFFFF0000` where the picker may not use it (below) | the item's name | 0 | the picker's floor |
| An item of the category 14 picked up into its list (branch 8) | `0x558D18` | `0xFFFFFF80` | the item's name | 0 | the picker's floor |
| An item picked up into the backpack (branch 9) | `0x559005` | `0xFFFFFF80`, red `0xFFFF0000` where the picker may not use it | the item's name | 0 | the picker's floor |
| An element stone or an item of `+0x14` bit `0x800` picked up into the list of the main quest's items, the line before it (branch 2, `0x5590D3`) | `0x5591D4` | `0xFFFF80FF` | the item's name | 0 | the picker's floor |
| `CreateObj`'s item given straight to the hero (docs/re/netscript.md) | `0x486854` | `0xFFFF80FF` | a key of its record | 0 | 0 |
| The Daemon's onlookers ("Danger and the Daemon") | `0x4F0EC4`, `0x4F13E7`, `0x4F14BC` | `0xFFFF3030`, `0xFFFFFF30`, `0xFF30FF30` | a text by its key (`0x672740`) | 0 | 0 |
| The children's line ("The townsfolk") | `0x4F2E3C` | `0xFF30FF30` | a text by its key | 0 | 0 |
| The Daemon's countdown of her effect 50, in its last seconds (docs/re/arts.md, "The effects") | `0x5636AD` | yellow to red | −1 | the seconds | 0 |
| An art's name, three times in the engine's frame input (`cEngine_scrollViewAndWarpCursor`, `0x6105B0`) | `0x610DC6`, `0x610F0A`, `0x611015` | `0xFFFFFF20` | the art's name (`0x4D2690`, `0x4D1D00`) | 0 | 0 |
| A network packet's line (`0x7DC260`) | `0x7DDD9B` | `0xFF30FF30` | the packet's text | 0 | 0 |

The pick-ups' lines (`0x558080`; **confirmed** by code, and **seen** where marked; docs/re/evidence/ai.md, "The pick-ups' lines"):

- **The item's name** is `sdk_REFKEY` of the item (`0x44A1C0`): its key `+0x3C`, which its making sets to its type's name key and the namer may replace with a composed one (docs/re/items.md, "The made item's name"), else its type's name key.
  With the value 0 the line shows that text alone (`0x41E609`–`0x41E633`), the name that its label on Alt and the hand's name show, without the difficulty's icon, the sockets or the set's name of its tooltip (docs/re/inventory.md §9).
  **Seen**: the weapon 1711's line showed its made name, the armour 3080's and an element stone's their types' names (docs/re/evidence/ai.md, "The pick-ups' lines").
- **The red** is the whole test of `0x54ABE0` (its second argument 0): the classes, the weapons' kinds and the requirements, the level asked, the four attributes and the skill (docs/re/inventory.md, "Who may use an item (`0x54ABE0`, `0x5BF810`)"), the test that tints the grid.
  Red where it refuses the picker, else `0xFFFFFF80`; asked at the cursor's and the backpack's sites alone, as the hands' and the slots' branches take only an item that it allows.
  **Seen**: the armour 3080, which the Seraphim's class's variant refuses her, red into the backpack and onto the cursor; the weapon 1711 pale yellow (docs/re/evidence/ai.md, "The pick-ups' lines").
- **The gold's line** follows the gold's add (`0x57FD80`) with the pile's whole amount, whatever the purse held: a purse held at `0x7FFFFFFE` shows the amount all the same.
- **No line**: a quest's item of `0x4AAAE0` (branch 1), an item that finds no room (branch 10, `0x5592B0`), and an item that `0x558080` refuses or does not take.
- **The pickers**: `0x558080` asks nothing of its picker before the gold's line, so any creature that runs it shows its gold.
  The items' lines need their branches' pickers: the hands and the slots a creature of the heroes' class (`0x426650`), the cursor the local player of that class, the backpack, the category 14 and the list an inventory entry (an id below 32).
  Its callers are the state 1's take for a creature of `+0x200` bit 6, the state 12's for one of the heroes' class, in a network game, riding or without `PICKUPANIM`, and the network's creature event `0x20C`.
  Another creature of the state 1 or 12 takes its target into the slot its type gives without it, and so without a line (docs/re/items.md, "The take", "The automatic pick-up (the AI's state 12)").
  So in a game of one player the pick-ups' lines are the hero's.
- **Several at once**: each call sends its line at once, as the kernel hands an event of the kind 6 of no delay straight to the engine (`0x8092F0`), so the collecting's pass over its 3 × 3 cells sends one line an item in one frame, in the order of its take, each at the picker's point, the layout stacking them ("Several lines at once" above).
  **Seen**: two gold piles and the weapon 1711 taken by one collecting sent their three lines in one frame; 0.85 s on the weapon's line stood at its start, the first gold's 20 over it and the second gold's 14 over the first's (docs/re/evidence/ai.md, "The pick-ups' lines").

## Open

The AI's states 13 and 14, 13 beyond its handing of its target on to 12 (docs/re/items.md, "The automatic pick-up (the AI's state 12)").
Of the guards' mode on a hostile creature, none of them seen: the attack on a creature of another side made within 500, the cut of a strike when woken with no foe within 500, the loss of bit 0 before a dead hero and the icon under Alt (docs/re/evidence/ai.md, "Quest 58's undead of the guards' mode about the Seraphim").
Of the run off of a struck creature: what leaves a guard standing where its run ended with its foe gone beyond its reach (docs/re/evidence/ai.md, "A garrison's guards and the start's boss running off at their blows", the guard 34), and what takes a run's walk into a closed cell (docs/re/movement.md, "The walk's step into a closed cell").
Of a behaviour's far dormancy ("The peaceful creatures' behaviours"): which clip a creature that walks on through it shows until its moving action's next leg plays its gait's slot again (`0x4F695B`–`0x4F69A2`), the walk's own plays (`0x5941A0`) not read.
Of the crowded wake ("The crowded wake"): whether a creature farther than 1,500 or 1,000 from the hero keeps its model loaded (`+0x14` bit `0x4000000`), on which its alternation of wakes and dormancy at every tick rests; and a guard's and a townsperson's crowded wakes and the townsperson's roll at every second tick, read in the code alone.
Which creatures carry a horse's link (`+0x570`) on foot, beside the heroes and the stables' trader, which keeps a struck one from its run off ("Foes among the creatures").
Of the swoop: what the fall's hop is in units and in time, why a flyer standing 2 or 9 from its target's point ends each flight beyond it at once, and a Fetzer's phase taken by a blow, which no run has shown.
Of the spider's leap ("The other marks", `0x40`): whether a spider over a ground or floor higher than 15 stands in its sub-state 14 without striking, and the unit of its spin.
Of the dark elves' and 701's orders ("The other marks", `0x1FF`, `0x1FE`): who writes the order's point `+0x108`, `+0x10C` that a dark elf's trap flies to, seen on its own target's cell; what the melee strikes by after the art; and a 701 fighting another than the hero, which no run has shown.
Of the ticks before a fight acts: the order of the creatures' updates in a tick, seen from the highest id down, which decides whether an alarm's member or a struck creature acts one tick or two after its sender.
Of the event `0x100` ("Foes among the creatures"): what a player's hero sent at himself does in his melee state, which a ridden horse's alarm alone would order (docs/re/horses.md, "Fighting from horseback"); not read past the state's entry, never staged.
Of the stand count's stores: what took the orc shaman of docs/re/evidence/ai.md, "The stands after a decision of the sub-state 0", hand to hand beside one goblin, its probes at the specials' return and not at the mark 1's first test, which a later run with a goblin nearer the hero did not reproduce (docs/re/evidence/ai.md, "The mark 1's first test with a goblin nearer the hero").
Of the bit `0x10` ("The bit `0x10` of `+0x200`"): what the engine's frame (`0x610380`) and the interface window `0x6D60E0` send `0x105` for, whom the network's events `0x207`, `0x209` and `0x20A` reach, and whether anything leaves a fighter at the health 0 or in the action 6 outside the AI's state 9, for the fights' resets to clear it.
A caged wild animal's flight ("The peaceful creatures' behaviours"), the behaviours testing no factor: the cage's value 0 is made 1e-4 for the factor `+0x2C9` (docs/re/arts.md, "The spells' lock and their objects' tables"), the gait's speed takes that factor (`0x4F75F0`, docs/re/movement.md, "The speed"), and a factor of 0 freezes a creature in whatever it does ("A held creature", "The effect 15 of 0 does not hold either").
Its moving action (`0x4F4770`) sets a clips' factor below 0.01 (`0x890F58`) back to 1 where no effect 15 is held (`0x4F4A44`–`0x4F4A80`), but only on a ridden horse (`+0x1EC` non-zero and `+0x14` bit 2 clear, `0x4F480F`–`0x4F4821`), not on unmounted creatures (**confirmed** by code).
`0x4F4770` multiplies a speed by the factor at `0x4F510F`, `0x4F551B`, `0x4F6DDC` and `0x4F761B`, so that an animal that a cage holds would flee at a pace of 1e-4 while the hold lasts (**hypothesis**: a caged animal's flight has not been seen).
Of the flyers: which types take each model of the slot 179 beyond the crows and the bats (the flight lizards', the gargoyles', the harpies', `FDMN_`'s and `GHST_`'s), told only by the clips' names.
Of the scripts' hired followers: whether any `CreateNPC` escort (the tags `0x37`, `0x71`) is of the side 6 or hostile to the hero, whose side and word the event `0x10B` keeps; and what a master's own `+0x2B6` of 7 is, which the alert's flight reads (`0x4E0230`), for a creature master with followers of its own.
Of Sharifa (697): on which side the game makes her, and whether the event `0x100` at the hero after her heal turns a hostile Sharifa on him at once, her target already.
Of the demon prince: whether his new point at each update, within his reach and 30 with a member counted, makes him twitch in place (**hypothesis** by code, not seen).
Of the specials' answers 1: which paths beyond the mark 8's, the keep-back's and the black magician 10's turn the creature (`0x44DD90`), not read one by one.
Of the minimummies' daggers: whether the thrower's action 0 of some 0.1 to 0.2 s after each throw lets the far daggers miss the arts' roll ("The other marks", `0x20D`), which a run with the strike traced at 4 and at 6 cells would settle.
Of the lines over the creatures: what a slot's first word (`+0x0`) holds, by which a 33rd experience line takes a slot.
Of the lines' senders ("The lines' senders"): which key of its record `CreateObj`'s line names; which keys reach the arts' three lines of `0x6105B0` in a game of the release, sent beside the view's moves of 200 (`0x610932`); what the network's packet line of `0x7DDD9B` carries; and the −1's 80, read in the code alone.
Of the Daemon's onlookers ("Danger and the Daemon"): none of it seen; how long a townsperson's walk up toward her lasts before a wake makes it decide again, and the yellow and green lines, which a Daemon of 25 and of 50 quests' rewards would show.
Of the townsfolk's doors ("Houses and doors"): which of the two points of a gate, a fence or a dungeon's door a townsperson walks to, the point's call handed words that its way leaves unwritten; and what the day's way's leaving does with a `+0x124` that names the animal of a roll's 1, whose `+0x34` it reads for a trigger's index (`0x4F1E50`).
Of the partners ("Partners"): a follower standing by a partner's slot that an object of no creature took, and one walking after a dead or destroyed partner's object, neither seen; whether a meeting with a dead partner goes past its step 4, by the action's sub-state `+0x152` that a body holds (not read); and whether the partner's search (`0x4EE9C0`) takes a dead creature of the class 3, whose life it tests only for a type of the heroes' class.
Of the writers of bit 0 ("Dormant and awake", "The writers of bit 0"): the type 53's two (`0x544EEA`, `0x54605A`), `0x56F25E`'s bits `0x201`, the event `0x214`'s receiver and the AI's states 12 and 13's whole word 1, none read past the store.
Of the trees' hostile creatures of no bit 0 ("Dormant and awake"): whether each of the 26 later `SetGroupState`s and `SetNPCState`s that give a mode runs after its `CreateNPC`, and the default side by type of the 116 records of neither `0x08` nor `0x0E`, neither checked; none of these creatures seen in play.
Of the group's alarm at a far hero ("The strikes' alarms"): what took four thieves sent at the hero 30 to 57 cells off by a death's alarm back to the AI's state 0 within 0.4 s of their world's running, while one 25 cells off came at him (docs/re/evidence/ai.md, "The start's thieves: their group's alarm at deaths and blows").
Of the start's bears ("Foes among the creatures"): why the alarm that woke them found its raiser fighting no one, where a bear struck by the boss and hostile to him would take him for its target in its tail before its alarm, which then sends the others at him.
Of the strikes' alarms, by code alone ("The strikes' alarms"): the tail's of a held member, of one in a throw's flight and of the local hero's follower, and the death's of a member killed in its cast or its art, which sends the others at the local hero.
Of a hireling's own items ("A hireling's own items", "Its death"): the risen follower that `+0x2B7` bit 8 kept through its death keeping its given items and losing its own-item records, read in the code alone; whether the put-back's thrown item turns back along the ground at every frame; and whether a ring worn since the hire is held in two slots after a put-back; none seen.
