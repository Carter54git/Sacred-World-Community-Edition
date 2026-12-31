# The evidence of docs/re/horses.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## A second horse taken bareheaded and helmeted

**Seen** 2026-12-13 for #5091 under the driver (docs/03 §3.8), in a Gladiator's new game of the Ancaria campaign on bronze, the hero at its start's cell 3790,349 with nothing in his slot 0.

- Traced: `0x55C6CC` in the horse link's setter, reading the new owner (`esi`), the horse he let go (`edi`) and the owner's slot 0 (`eax`); and `0x55C6D6`, the old horse's throw of its slot 0.
- The driver made two horses 551 of the level 1, peaceful: the ids 1257 at 3793,349 and 1258 at 3796,349.
- A click on 1257 (the driver's `point`) mounted it, no probe reached; the horse button at 1002,102 set the hero down.
- A click on 1258 mounted it: `0x55C6CC` read the hero, the old horse 1257 at 3792,350 and the slot 0 empty, and `0x55C6D6` was not reached.
- The horse button set him down; the driver put a helmet 1270 into his slot 0 (the id 1259, `wear --slot 0`) and made a bridle 3197 on the ground beside him (the id 1260), which a click picked up and a right click on it in the backpack used.
- A click on 1257 mounted it: `0x55C6CC` read the hero, the old horse 1258 at 3796,349 and the slot 0 holding 1259, and `0x55C6D6` was reached in the same frame.
- The frame after showed 1258 standing bare and the bridle lying on the ground beside it.

The claims it bears: docs/re/horses.md, "The types and the links".

## A horse left 2,250 cells away, saved, loaded and called

**Seen** 2026-12-13 for #5089 under the driver (docs/03 §3.8), in the game of "A second horse taken bareheaded and helmeted", after it.

- The hero got off his horse 1257 at 3792,350 by the horse button and was teleported by the driver to 3191,2519, some 2,250 cells off, beside a pond.
- Traced from then on: `0x537A62`, the unregistering of a creature beyond 6,900 from the hero.
- The driver's save through the menu; then the horse button: within 4 s the horse stood at 3208,2510, 19 cells from where the hero had stood, and the hero had run to it and mounted it at 3207,2509.
- The main menu, then the save's load: the hero stood on the ground at 3191,2519; the horse button again brought the horse, which stood at 3207,2510 walking to the hero 6 s later, the hero at 3209,2510.
- The probe was not reached from the teleport through the save, the load and both calls.
- Later in the same game, the horse last seen walking to the hero at 3207,2510 and the hero teleported to 4235,2074, some 1,130 cells away, the probe traced again: a second save through the menu, the main menu and its load; teleported back to 3205,2512, the hero found the horse at 3196,2514, and the probe had not been reached.

The claims it bears: docs/re/horses.md, "The horse's button, the call and the horse left alone".

## Stealing quest 602's knight's horse

**Seen** 2026-11-09 in the original (the Gladiator by the knight's horse at 1560,3316): the window in the state 6 with the knight's portrait, the class's text, the deal's word and the leave; after the theft the knight hostile, and peaceful again some 25 s later.

The claims it bears: docs/re/horses.md, "The horse window".

## Mounting a spawned horse in the starting chapel

**Seen** 2026-11-08 in the original, beside the Seraphim in the starting chapel: a click on a horse that the driver spawned mounted her at once, on its floor too; the portraits' column showed the horse's button and the mount's bar.

The claims it bears: docs/re/horses.md, "Mounting".

## The rider's attack: Seraphim without riding skill

**Seen** 2026-11-09 under the driver of #448: a Seraphim at the start, without the skill, `A 28.5 times 1` on foot and `times 0.675` on a 551, her statistics window's Attack 28 and 19.

The claims it bears: docs/re/horses.md, "Fighting from horseback".

## Hardhit on horseback: Seraphim turning and playing slot 194

**Seen** 2026-11-19 (#2908) in the running original (the driver of #448, a Seraphim of level 1 on a horse 551 of level 1, her `Hardhit` 1070 by the right button on an immortal goblin warrior behind the horse, within reach; `0x4DBAD0` and `0x593320` traced): `0x4DBAD0` ran twice, then the slot 194 played with the blend 0.2, once, at 1.54, her attack speed of 154 (the 1.0 read before is the clip's count); in the frames the horse and its rider turned together to face the goblin behind them before the strike, as the rider sits on its horse's bone.

The claims it bears: docs/re/horses.md, "Fighting from horseback".

## The mount's turns across four classes

**Seen** 2026-12-02 for #4045 in the running original (the driver of #448, a new game of each class at its start under the god mode, a horse 551 of level 5 made beside the hero by the driver's `spawn` and mounted by a click on it, or by the horse's button once a hostile's blows had cut the first approach short, goblin warriors 76 made by its `spawn`; `0x4DBAD0`, `0x4DBB70` and `0x4DBC10` traced with their vectors, `0x44DD90` with its caller and the vector it was handed, and frames):
- the Dark Elf's trap 1050 on the empty ground three cells to the screen's lower right: `0x4DBAD0` with (161, 0, 0), the mount handed (113.3, −114.4, 0), the vector turned by −0.79; the horse, which had faced down the screen to its left, faced the screen's right, the rider throwing toward the camera, and the ball landed under the cursor;
- his 1047 on the empty ground three cells to the lower left: (0, 161, 0) became (114.4, 113.3, 0) and the horse faced straight down the screen, the point ahead to its right; his 1047 on a goblin: (0, 0, 0) and the horse faced the screen's right, as the vector 0 shows a man on foot;
- his `Hardhit` 1066 on a goblin two cells to the lower right: `0x4DBAD0` twice in one frame with (101, 0, 0), handed (71.1, −71.7, 0);
- his plain attack on that goblin by a left click, the horse facing the screen's lower left: no `0x4DBAD0`, the mount handed (73.9, −74.6), the vector (105, 0) turned by −0.79, from `0x4E5170` once and from `0x4E6681` at each tick after; the horse faced the screen's right, the goblin ahead of it to its right, as he struck;
- the Vampiress's plain attack (her type 6) on a goblin to the screen's right: the mount handed (91.1, 16.7) from the same two places, the vector (76, −53) turned by +0.79;
- the Mage's fireball 5 on the empty ground three cells to the lower right: `0x4DBC10` with (162, 1, 0) and the mount handed the same (the call at `0x4DBC57`); the horse, which had faced down the screen to its left, faced the cursor; her 33 on a goblin two cells to the upper left: (−126, 1, 0), toward the cell under the cursor a little beyond the goblin, the horse faced it, and the lightning struck the goblin for 32;
- the Wood Elf's 1004 with her short bow on a goblin four cells to the lower right: `0x4DBB70` with (215, 0, 0), the mount handed (19.7, 214.1, 0), then the shot's turns of the mount with the same vector as it started (`0x4DD097`) and at each tick (`0x4DD7D1`); the horse, which had faced down the screen, faced its lower left, the goblin off its left flank, and her arrow flew to the goblin; her plain shot at that goblin turned the mount the same way from the same two places.

The claims it bears: docs/re/horses.md, "Fighting from horseback".

## Equipping and removing a bridle from a ridden horse

**Seen** 2026-11-09 under the driver of #448: a Seraphim on a 551 made at the start, with a bridle 3197 made at her level picked up; used from the backpack, her physical resistance rose from 1.86 to 9.86 and her poison one from 1.44 to 3.44 (before their multipliers); the button's right click put the bridle back into its cell and the values back.

The claims it bears: docs/re/horses.md, "The horse's button, the call and the horse left alone".

## Healing a ridden and an unridden horse by potion

**Seen** 2026-11-22 in the running original (the driver of #448, bronze, #3097): a hero of 101 of 1,444 health riding a horse of 5 of 75, one small healing potion (5171) took both to their most; with the hero at 700 of 1,444 the horse still went from 5 to 75, so the potion's share, not the rider's gain; a rider whole and a horse hurt, nothing drunk and the horse not healed; an owned horse not ridden, not healed (5 of 75 stayed, the hero from 300 to 1,423).
On bronze every healing potion's share is 100, so a share below it is not seen (the driver's silver game did not start, #3374).

The claims it bears: docs/re/horses.md, "Health, harm and death".

## What strikes a ridden horse: melee and spells under god mode

**Seen** 2026-11-22 (the driver of #448, bronze, the god mode on; the Mage of level 15 on a 551 of level 1 mounted at 3188,2511 in the sector 49,39; the strike's resolution `0x56B130` traced with its attacker and defender, the handing on by its reach `0x532016` with the horse, the gate's refusal by its reach `0x531E6B`).
- The cell under the pair held the horse alone in its chain, the hero in none.
- Three goblin warriors, three soldiers 279 and five thieves 304 of level 15 made hostile beside her, all hand to hand: 100 strikes, each with the hero the defender, none handed on, none refused.
- Three ice druids 141 shooting their bolts in the sector of the mount: 46 strikes on the hero, 4 of them through the horse, each of those in one frame with a strike of the same druid on the hero himself.
- After a ride into the sector 50,39, three ice druids: every strike on the hero came through the horse, one handing on to a strike, 57 frames of one each; three orc shamans 67: their spells' 16 hits each through the horse, one strike each, their hand-to-hand strikes on the hero himself.
- Got off and mounted again in that sector, without a crossing, three orc shamans: 26 of their spells' hits struck the hero twice in a frame, once himself and once through the horse, in 18 frames of one hit and 4 of two.
- The horse's health never fell: 48 of 48 at its level 1, whole at each reading to its 95 of 95 at the level 5.
- Not seen in that run: an arrow, the driver's creatures holding no bows; the guards' choice of the horse; the strikes' damage, the god mode sparing the hero each.

The claims it bears: docs/re/horses.md, "Health, harm and death".

## What strikes a ridden horse: arrows, spells, knock-down and lethal blows

**Seen** 2026-11-23 (#3083, #3517; the driver of #448, bronze, the god mode off for the hits; the Seraphim on horses 551 of level 1 that the driver made, against the two soldiers 279 of level 25 of the fill of 48,38, whose rule gives them a bow of the pool 125, every item of which is a bow; the strike's resolution `0x56B130` traced, the handing on probed at `0x532016` with the horse and its rider, the gate's refusal at `0x531E6B`, the lethal blow's fall of the horse at `0x56F923` with the horse):
- **The arrows.**
  Mounted at 3140,2461 in the sector 49,38, beside the archers' sector: 37 strikes of one archer's arrows, every one on the rider himself and none through the horse.
  A second horse mounted in 49,38 and ridden across the border into 48,38: 37 strikes of both archers' arrows, every one handed on from the horse to the rider in its frame.
  The gate refused none.
- **The damage.**
  The hits on the rider: 143 at the level 22 on a horse in the mount's sector, 131, 135 and 145 through the horse after the crossing, each the rider's own resolution against his `D` and resistances; the horse's health stood at 48 of 48 at every handing on.
- **The horse in its rider's place.**
  The rider at the level 22 set to 10 health, which her regeneration raised to 23 before the next hit, an arrow's lethal blow in the mount's sector left her 1 (23 to 1) and reached `0x56F923` with the horse, which died in that frame with its health whole (48 of 48) and read 0 of 48 in its dying state (the AI's state 9, the action 6) after; after the crossing, the same through the horse (15 to 1, the horse 1560 felled).
  The rider stood on foot beside the dead horse, her most health back to 700 from 711, the horse's button gone from the portraits' column.
- **The knock-down first.**
  At the level 1, 125 of 125 health on the horse, an arrow of the soldier 24 levels above her left her 13 (a ninth of 125, a blow of 112): she was knocked down and thrown off, the horse unhurt at 48 of 48 where it stood and still hers, its button in the portraits' column, and she mounted it again.
  So a hero's horse falls in his place only where no knock-down takes the blow first: an attacker that the knock-down's test of the levels and its roll pass over, some 4 or 5 levels above him at most, or a hero knocked down twice already (docs/re/fight.md, "A knock-down"); an NPC rider is never knocked down.
- **The spells.**
  Three orc shamans 67 of level 22, made hostile beside the rider of level 22 in the sector of her mount, 50,39: each hit of their spells struck her twice in one frame, once herself and once through the horse, 102 each, three pairs in two frames, and a fifth hit's lethal blow felled the horse (74 to 1).
  So a spell's hit does twice its damage to a rider in the sector where he mounted.
  A thief 313 of level 2 in the same fight: 5 strikes in melee, each on the rider himself.
- **The rider's listing**, which the reading above gives by the code, borne out: at each of the three throw-offs in the sector of the mount (the knock-down and the two lethal blows) the game's own log reported an object put into its sector a second time, as the rider, still listed there, came back into the world; at the fall after the crossing it reported nothing.
- Not seen: the guards' choice of the horse; an arrow turned aside by the horse's stats after a crossing.

The claims it bears: docs/re/horses.md, "Health, harm and death".

## A ridden horse levelling from its rider's kills

**Seen** 2026-11-22 in the run of "What strikes a ridden horse: melee and spells under god mode": the horse of level 1 stood at the level 4 with 3,058 experience after its rider's kills of eleven creatures of level 15, and at 5 after seventeen, its most health rising with it, 48, 55, 66, 75 and 95.

The claims it bears: docs/re/horses.md, "Health, harm and death".

## Ownerless stable horse keeping the last opening's title and portrait

**Seen**: the first horse of the stable at 3180,2788 opened under another stable's dealer's title and portrait.

The claims it bears: docs/re/horses.md, "The horse window".

## Rider's current health kept across mount and dismount

**Seen** 2026-11-08: the Seraphim of the level 30 at 403 of 992 mounted a horse of the level 1 and rose by her regeneration toward 1,005; at 401 of 1,005 she got off at 403 of 992.

The claims it bears: docs/re/horses.md, "Fighting from horseback".

## Black riders seen in the fill of 48,22

**Seen** 2026-11-08 for #2288 in the original at 48,22:
- the horse of a woken pair came beside the hero while its rider's cell stayed where it stood, the rider striking from the saddle;
- a rider of the level 31 had 7,206 health and its horse 1,579.

The claims it bears: docs/re/horses.md, "The pair's making".
