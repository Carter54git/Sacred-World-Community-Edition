# The evidence of docs/re/sets.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## Set 46's teleport at a champion, a boss and an ogre

**Seen** 2026-12-09 for #4859 under the driver of #448, in two runs, the second with its sounds playing muted (`--mute`):
- the setup: a Mage's new game on bronze under the god mode, the spell 1 learnt to the level 3 (`arts learn 1 3`), the hero put at 4133,2657 at 12:00 with the clock stopped;
  goblin warriors 76 of level 5 made peaceful about him, plain ones at +6,0 and 0,−6, a boss at −6,0 (−4,+2 in the second run) and a champion at −4,+5, and an ogre 39 of level 5, a big type, at −5,−5 (−7,−5);
  each order by the driver's `arts make 1 ID`, the regenerations ended by `arts ready` before it;
- the probes: `0x5225F5`, past the act's start of the regeneration; `0x522742`, the teleport's case; `0x52278F` with the creature's `+0x4F0` (the stats' `+0x148`) and the order's target; `0x5227C5` with the target's `+0x1F4`, `+0x2B8`, type and id;
  `0x5227F9`, the admitted creature's run; `0x522812`, the steps; `0x522CC1`, the act's end; in the second run `playSFX` (`0x693510`) with its arguments;
- without the set (`+0x4F0` 0), the order at the boss in the first run and at the champion in the second: the act went from `0x52278F` to `0x522812` and `0x522CC1`, and the hero landed beside the target (4127,2657 and 4129,2661), which moved a cell or two aside;
  the frames showed the teleport's sights at his old place and at his new;
- the five pieces 7664 to 7668 put on by the driver's `wear` (the slots 0, 5, 1, 2 and 16): `+0x4F0` read `0x1` at every act after;
- at the champion (the low byte of `+0x2B8` `0x40`) twice, at the boss (`+0x1F4` `0x80000`) twice and at the ogre (neither) once: the act went from `0x52278F` to `0x5227C5` and `0x522CC1` in the same frame, reaching neither `0x5227F9` nor `0x522812`;
  the hero and the target kept their cells, read before the order and some 5 s after, and the target its AI's and action's states;
- the frames from about 0.7 to 4.7 s after the orders of the first run showed the hero's cast, its clip and the ring at his feet, and no sight of the teleport anywhere;
- the hero's spell 1 had 19.3 to 19.5 s of its 20 s to run some 0.6 s after the order, and 10.4 to 14.4 s some 4 to 6.5 s after; his fireball (5) 4.3 to 4.5 s of its 5 s;
- the sounds: `playSFX` of 2023 at the hero 0.2 s before the act, at the refused order at the boss as at a teleport to a point of the ground clicked with the right button; in the next 5 s nothing else of the hero's or of the act's, the town's voices and ambience alone;
- at the plain goblins (`+0x2B8`'s low byte 0, `+0x1F4` 0): the act went from `0x52278F` to `0x5227C5` and `0x5227F9`, then ran again in the same frame (`0x5225F5`, `0x522742`, `0x522812`, `0x522CC1` twice);
  the goblin at 0,−6 landed at 4133,2640 and the one at +6,0 at 4151,2657, 17 and 18 cells from the hero, who did not move, the teleport's sight showing at the goblin; neither goblin held a combat art.

The claims it bears: docs/re/sets.md, "Set 46's teleport".

## Set 55's form on a Daemon

**Seen** 2026-12-10 for #4794 under the driver of #448:
- the setup: a Daemon's new game on bronze under the god mode, at 4125,2655 at 12:00 with the clock stopped; her 1097 at the level 1;
  the ten pieces 7744 to 7753 put on by the driver's `wear` (the slots 0, 15, 1, 5, 4, 2, 16, 3, 12 and 13);
  from a second Frida session her effects' list and the objects 1014 read every 50 to 200 ms, and a slot emptied through the original's equip `0x555E00`, called at the end of her stats' update `0x562730`;
- the traces: the recomputation `0x5796A0`, the adder `0x582D50`, the maker `0x5FBA40`, the take-off `0x5888F0`, the form's block at `0x563C78` and the loss's at `0x57C251`;
- at nine pieces the stats' `+0x148` read `0x1000`, at ten `0x40001000`;
- after the tenth piece's recomputation the next update reached `0x563C78`: one 1014 made by `0x5FBA40(1014, her place, 0, 0, 0)`, then the effects 3 and 1 of 0.35 keyed by `0x4321` and the effect 7 of 90 keyed by 1097, its whole value the 1014's id and its values' first word `0x1234`, each for 1,000,000 s; no effect 60;
  her `arts` gave 1097 the level 1 and the bonus 3;
- her stats at nine and at ten pieces: `A`'s multiplier 1.74 and 2.09, `D`'s 1.55 both times, the physical resistance 44.05 and 134.05;
- the frames showed a white crest of rays over her head and white ribbons winding about her body;
- the slot 3 emptied: in that frame the recomputation reached `0x57C251` and took off the keys 1097 and `0x4321`; the 1014's `+0x14` read `0x12` within 0.15 s, the list was empty 0.3 s after, the bit clear and the count 9; the frames showed her plain;
- the piece put back by `wear`: the form came again within a second, with a new 1014;
- 1098 learnt (`arts learn 1098 1`, `arts ready`) and made on herself (`arts make 1098 1`), the ten pieces worn: at the cast's first run, with its two objects 791, the take-off of the keys 1100, 1099, 1098, 1097, 1094 and `0x4321` in turn, and the set's 1014 ended;
  2.3 s later, with no take-off at the act, the act's 1014, orange, the effect 53 (its whole value 4, its value 0.871, the kind `0x100`) and the effect 60 (its whole value the new 1014's id) keyed by `0x4321`, and the effect 8 of 90 keyed by 1098, each for 48 s;
  `0x563C78` was not reached during the cast; 48.1 s after the act, 0.2 s after the cast's effects and its 1014 ended, it was, with a new 1014 and the set's three effects.

The claims it bears: docs/re/sets.md, "Set 55's form"; docs/re/arts.md, "The Daemon's" (the forms' take-off).

## Set 64's bolts and set 61's fireball at a held goblin

**Seen** 2026-12-10 for #4796 under the driver of #448, with the Daemon of the entry above, set 55's pieces taken off:
- four goblin warriors 76 of level 1 made hostile and immortal at +2,0, +5,+4, −4,+3 and +1,−5 of 4125,2655 and held still by the driver's `hold` for 150 s; the hero's blows by left clicks on the goblin at 4128,2655, three cells off;
- each set's weapon and its three rings made by the original's maker `0x5FB530` from the second session, the rings put into the weapon's three sockets by `0x5BFF60` and the weapon into the slot 13 by `0x555E00`;
- set 64, the weapon 7704 and the rings 7705 to 7707: the count 4, `+0x154 + 64` 7, the stats' `+0x148` `0x20A00000`;
  the probes: `0x53559C` (the roll passed), `0x5356F9` with the length `d`, `0x5357A5` with the direction, the fan's step and the bolts left, `0x53583D` with the caster's id, the bolt's hit block `0x5B097E`, and the driver's `strike`; the 1159s and the creatures sampled every 50 ms;
- in 41 strikes logged the roll passed 7 times; each time `d` read 0 and the direction (0, 0, 0), and three 1159 were made by `0x5FBA40(1159, the goblin's place, 0, 0, 0)`, their caster the hero;
- each 1159 lived some 1.32 s, its place within some 18 of the hero's; `0x5B097E` was never reached, and every strike logged was a blow of the hero's;
- the frames showed a large white crackling ball of lightning at the hero's right hand, following the swing, gone within a second and a half;
- set 61, the weapon 7692 and the rings 7693 to 7695: the count 4, `+0x154 + 61` 7, the stats' `+0x148` `0x6000000`;
  the probes: `0x53537A` (the roll passed), `0x53549D` with the direction, `0x535528` with the caster's id, the fireball's hit `0x5AC015` with its id and type, the maker and the driver's `strike`; the 778s sampled every 50 ms;
- in two series of 56 and 44 strikes logged the roll passed 3 times each; each made a 778 by `0x5FBA40(778, the goblin's place, 0, 1, 0)`, the direction (0.667, 0.745, −0.012), the unit line from the hero to the goblin, its caster the hero;
- in the second series the hit `0x5AC015` came 0.235, 0.235 and 0.385 s after the makings, each with a strike of the hero's on the goblin in the same frame;
- the frames showed a fireball leaving the hero's raised hand, flying to the goblin and bursting on it.

The claims it bears: docs/re/sets.md, "The blows' fireball and bolts".

## Set 61's roll at every kind of the bearer's hit

**Seen** 2026-12-10 for #4898 under the driver of #448:
- the setup: `load all-arts-daemon` on bronze under the god mode, the hero put at 4133,2657 at 12:00 with the clock stopped;
  set 61's weapon 7692 and rings 7693 to 7695 made by `0x5FB530` from a second Frida session, the rings put into the weapon's three sockets by `0x5BFF60` and the weapon into the slot 13 by `0x555E00`: the count 4, `+0x154 + 61` 7, the stats' `+0x148` `0x6000000`;
  a goblin warrior 76 of level 1 made hostile and immortal at +2,0 and held still by the driver's `hold`;
- the probes: `0x53534D`, past the set's test of the bit, with the event's sender `+0x08`, the record's weapon type and id (the event's `+0x14` and `+0x18`) and the struck one's id; `0x53536F` with the roll and its bound; `0x53537A`, the roll passed;
  the bolt's hit `0x5B097E` and the fireball's `0x5AC015` with the object's id, type and caster `+0x54`; the maker `0x5FBA40`; the driver's `strike`;
- 81 rounds, each the hero's 1103 ordered on the goblin by `arts make 1103` after `arts ready` (an order outside the form 1100 cast the form instead), in the last 65 two left clicks on the goblin after it;
  then the goblin given the effect 23 of the value 3 for 30 s by `0x582D50(23, 0, 3.0, 30.0, 0, 1, 1, 0)` from the second session, the hero its source;
- 67 makings of three 1159s: 134 bolts struck the goblin, and each hit reached `0x53534D` in its frame with the sender 1, the hero, and the record of the type 1103 and the id 1;
- each of the 35 fireballs made struck the goblin, and each burst reached `0x53534D` in its frame with the sender 1 and the record of the type 778 and the fireball's id;
- 114 blows reached it with the record of the weapon 7692 and its id, 17 of them taking nothing of the goblin's health; 29 ticks of the wounds, about a second apart, with the record of the type 0 and the id 0;
- every roll's bound read 15; the rolls passed at 17 of the bolts' hits, 12 of the blows (4 of them of no damage), 3 of the fireballs' 33 rolls read and 3 of the ticks, and each pass made a 778 by `0x5FBA40(778, the goblin's place, 0, 1, 0)` in the same frame, with no blow of the hero's in the frames of the bolts', the fireballs' and the ticks';
- a bolt's hit rolled 14 and made a fireball; its burst 0.27 s later rolled 7 and made a second; that one's burst 0.28 s later rolled 14 and made a third; the third's burst 0.27 s later rolled 91;
  a blow's roll of 5 made a fireball whose burst rolled 0 and made another, whose burst rolled 73.

The claims it bears: docs/re/sets.md, "The blows' fireball and bolts".

## Set 43's rings on a Gladiator

**Seen** 2026-12-10 for #4888 under the driver of #448:
- the setup: a Gladiator's new game on bronze under the god mode, at 4125,2655 at 12:00 with the clock stopped; his arts 1059 alone, 1015 not learnt;
  the six pieces 7648 to 7653 put on by the driver's `wear` (the slots 0, 15, 1, 2, 16 and 3); from a second Frida session his effects' list and the objects 835, 836 and 842 read every 50 to 100 ms, and the slot 3 emptied through `0x555E00` as above;
- the traces: the adder `0x582D50`, the maker `0x5FBA40`, the take-off `0x5888F0`, the taker's case 40 at `0x586EAF` and its 1015 branch at `0x5871A1`, and 842's start at `0x78F192` with the object's value and seconds and the event's `+0x2C`, `+0x30` and `+0x3C`, and past its renewal at `0x78F1BD`;
- his stats by the driver's `stats`: without the set `A`'s and `D`'s multipliers 1 and 1; at five pieces 1 and 1.15, the stats' `+0x148` `0x800000`; at six `0x820000`, and 1.7 and 1.85;
- the sixth piece's recomputation: one 842 made by `0x5FBA40(842, his place, 0, 1, 0)`, its start taking the event's `+0x2C` 2.5, `+0x30` 0 and `+0x3C` 1015, and the effect 40 of 1.5 s keyed by 1015, its whole value the 842's id;
- then every 0.9 to 1.02 s the taker's case 40 and its 1015 branch, and 842's start with `+0x2C` 2.5, `+0x30` 1 and `+0x3C` 1015, the 842's seconds read 2.5, 5, 7.5 and on to 177.5 at the seventieth renewal, 68 s after the making; no other 842 was made and no other effect added meanwhile;
- the frames showed a pale blue and white disc of rings flat under him, its rings pulsing outward; walking, the disc went with him, the 842's place his at every sample;
- `arts learn 1015 1` gave 1015 the level 1 and the bonus 8 from his items, and the multipliers became 3.3 and 3.45;
- `arts ready`, then `arts make 1015 1` with the six pieces: in the next 10 s no effect added, no object made, the effect 40 alone in his list;
- the slot 3 emptied: the recomputation's `0x582D50(40, 0, 0, 0, 1015, …)` in that frame, the taker's case 40 0.12 s later, the 842's `+0x14` `0x12` within 0.35 s, his list empty; the count 5, `+0x148` `0x800000`, the multipliers 1 and 1.15;
- `arts ready`, then `arts make 1015 1` with five pieces: an 803 at the order, and 1.0 s after it the effects 1 and 2 of 2.3, an 842 whose event's `+0x2C` was 44, `+0x30` 0 and `+0x3C` 1015, and the effect 34, all keyed by 1015 for 44 s; the multipliers 3.3 and 3.45;
- the sixth piece put on again 17 s later, the cast's effects holding: the recomputation added the effect 40 of 1.5 s keyed by 1015 and made a second 842; the multipliers 5.6 and 5.75.

The claims it bears: docs/re/sets.md, "Set 43's 1015".

## Physical dominance on a Seraphim

**Seen** 2026-11-21 (#2931) under the driver: the Seraphim dressed with items of the physical kind, her physical resistance's factor (the driver's `stats`) gained 0.15 more than the item's own bonus gave as the item that brought the count to eight went on, and lost it as it came off; the set icon's list then began with the physical resistance's line and its 15 %, an empty line after it, then the sets.

The claims it bears: docs/re/sets.md, "1. Counting the pieces: the recomputation and `0x5711F0`".

## Set 26's effect 63 on a Dark Elf

**Seen** 2026-11-22 under the driver of #448 (a Dark Elf's new game at 3250,2500, the seven pieces 7584 to 7590 put on by `wear`, a probe at the adder):

- the adder ran with the effect 63 and nothing else, `(63, 0, 0, 0, 0)`, at each world tick, a tenth of a second, while he stood, and not once in the 1.4 s of a cast;
- standing, he showed as a faint pale figure through which the grass shows, his armour and what he held with him, only his shadow on the ground and the green glow of the blade in his hand as ever;
- a hostile goblin made two cells from him stood where it was, and three hostile soldiers 279 five to seven cells off stood too, their target the hero, until a piece came off him, when they came on and struck;
- as he struck the goblin he showed plain, in the set's armour, his ring under him.

The claims it bears: docs/re/sets.md, "4. The bonuses applied elsewhere: the readers of the count vector".

## Set 32's spring on a Mage

**Seen** 2026-11-25 with the driver of #448 (the Mage's new game under the god mode, the set's seven pieces 7619 to 7625 put into his slots 1, 0, 5, 2, 16, 3 and 6 through the original's own object maker and equip, `0x5FB530` and `0x555E00`, from a second Frida session, which also read his effects' list and counted the objects 835 four times a second; the driver's trace of the recomputation `0x5796A0`):
- The seventh piece set the bit, and the same recomputation made one 835 and the effect 40 of 1.5 s keyed by 31, its whole value the 835's id, and then an effect 11 of 1.2 keyed by 31 at 10 s: the spring at his level 1 of the spell plus the set's +4 (`(95 + 5·5)/100`), with no cast.
- For 170 s the effect 40 ran down from 1.0 and stood again at 1.0 every second, the effect 11 set back to 10 s with it and never below 8.5 s; the same 835 stood at him throughout and no other was made; and the trace saw no recomputation of his stats between the seventh piece's 15 and the removal's 2.
- A right click on his body with the spring selected made nothing while a spring held (no effect, no recomputation, no regeneration of the spell started; twice: with the set's spring alone, and with a cast's while the set's held), where the same click with six pieces worn cast it: the order's test (`0x51D840`) refuses the spell 31, as it refuses the arts of its list (2, 17 to 22, 24, 25, 27, 28, 30 to 32, 37 and others), while any effect keyed by it holds (`0x582B00`, the effects' art `+0x1C`; docs/re/arts.md, "The special weapon arts"), and the set's effects 40 and 11 are keyed by 31 (**confirmed** by code).
- With six pieces the cast gave the effect `0x22` and an effect 11 of 1.2, each for 80 s (`70 + 2·5`), and an 835 of its own; the seventh piece put on 25 s later shortened that effect 11 to 10 s, renewed every second, and the set's new 835 gave a second effect 11 of 1.2 for 80 s, both counted in his regeneration speeds (5.98 and 4.22 against 4.16 and 2.73 with one).
  As the cast's effect `0x22` ran out, its entry's removal moved the list's last entry, the second effect 11, into its place (`0x562E05` to `0x562E4A`), so that it became the first and was renewed for good, while the cast's ran out 10 s later.
- Taking the seventh piece off (the slot 6 emptied through the equip) cleared the bit and removed the effect 40 and the effect 11 within a quarter of a second, the 835 ended (its `+0x14` bit `0x10`), and the speeds fell to the six pieces' 1.70 and 1.24.

The claims it bears: docs/re/sets.md, "5. The flags of `+0x148` and `+0x1FC` the sets set, and their readers".
