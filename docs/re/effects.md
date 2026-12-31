# Effects: the FX objects and the particle systems

Status: **confirmed** by the code of the GOG `Sacred.exe` 2.28 unless marked otherwise; **seen** where marked, in the running original (docs/re/evidence/effects.md).
Builds on docs/re/arts.md ("The spells' objects", "The objects' actions", "The objects' hits", "The objects' systems"), docs/re/weather.md ("The butterflies and the birds"), docs/re/daynight.md ("The light", "The glows") and docs/re/drawing.md (the draw lists, the engine's switch of render states `0x643430`/`0x643470`).
Implemented in `opensacred-convert` (`gltf`), `opensacred-game` (`ai`, `arrow_elements`, `arrow_sights`, `arrows`, `arsenal`, `banishing_runes`, `battle_fogs`, `beacons`, `beams`, `bite_sights`, `blood_fountains`, `blow_sights`, `body_parts`, `bolt_hands`, `bolt_looks`, `bolt_trails`, `bolts`, `breath`, `bubble_prisons`, `bubble_traps`, `buildings`, `burning_bones`, `butterflies`, `cast_sights`, `chain_bolts`, `change_sparks`, `changeling_rings`, `choirs`, `creature_casts`, `creature_casts/homing`, `dark_helices`, `dark_sights`, `dark_wards`, `daynight`, `demon_deaths`, `demon_fires`, `demon_forms`, `demon_illusions`, `doom_signs`, `dragon_fires`, `dryad_ghosts`, `dwarf_armours`, `dwarf_berserks`, `dwarf_burrows`, `dwarf_fires`, `dwarf_greeds`, `dwarf_magics`, `element_stones`, `elf_sights`, `explosions`, `fight`, `fire_skins`, `flying_skulls`, `forge_elements`, `fx`, `fx_lights`, `glad_rings`, `glad_sights`, `goblin_impacts`, `grenade_impacts`, `group_looks`, `gun_fires`, `hard_rays`, `healings`, `hell_disks`, `hell_forces`, `hell_gates`, `hell_screams`, `hero`, `hit_sparks`, `holding_sights`, `holy_lights`, `homing_fires`, `ice_splinters`, `icebergs`, `iso`, `item_glows`, `killer_plants`, `knockouts`, `laser_fences`, `laser_impacts`, `lava_bursts`, `light_blades`, `light_strikes`, `lightning_strikes`, `lost_souls`, `magic_lights`, `making/order`, `making/styles`, `marks`, `meteors`, `mines`, `models`, `npcs/objects`, `npcs/placing`, `npcs/running`, `pill_fields`, `plant_cages`, `plant_healings`, `poison_rings`, `pong`, `power_auras`, `prisons`, `puffs`, `purgatories`, `reanimations`, `script_particles`, `sera_sights`, `shaddar_slaves`, `shadows`, `shields`, `skins`, `soul_sparks`, `soulcatchers`, `souls`, `speed_sights`, `spells`, `spells/acting`, `spells/auras`, `spells/blasts`, `spells/chains`, `spells/disks`, `spells/kills`, `spells/meteors`, `spells/mines`, `spells/shields`, `spells/skulls`, `spells/spirals`, `spells/teleporting`, `spells/traps`, `spells/zones`, `spikes`, `spits`, `standard.wesl`, `stargates`, `steps`, `stones`, `summon_looks`, `summonings`, `teleports`, `tentacles`, `terrain`, `terror_sprinters`, `torches`, `trap_balls`, `trap_landings`, `twisters`, `underworld_glyphs`, `vamp_casts`, `vamp_sights`, `vertices`, `war_cries`, `war_cry_signs`, `weapon_effects`, `weapon_streaks`, `zhadums`) and `opensacred-rules` (`arrows`, `arts/bolts`, `arts/daemon`, `breath`, `butterflies`, `casts`, `fight/strikes`, `flight`, `particles`, `particles/arrows`, `particles/auras`, `particles/berserk`, `particles/blood`, `particles/bodies`, `particles/bolts`, `particles/bursts`, `particles/casts`, `particles/dark_elf`, `particles/demon`, `particles/dragons`, `particles/dwarf`, `particles/fear`, `particles/fires`, `particles/forge`, `particles/frost`, `particles/gates`, `particles/generic`, `particles/gladiator`, `particles/glitter`, `particles/glyphs`, `particles/grenades`, `particles/guns`, `particles/hellfire`, `particles/hits`, `particles/holy`, `particles/lasers`, `particles/light_strikes`, `particles/lightning`, `particles/marks`, `particles/meteors`, `particles/mines`, `particles/plants`, `particles/prisons`, `particles/rings`, `particles/runes`, `particles/shields`, `particles/skulls`, `particles/souls`, `particles/spits`, `particles/streaks`, `particles/summons`, `particles/teleports`, `particles/tentacles`, `particles/tests/effects`, `particles/tests/spells`, `particles/torches`, `particles/traps`, `particles/vampiress`, `particles/winds`, `particles/wood_elf`, `pong`, `script_traps`, `shaddar`, `spells`, `spells/mage`, `spells/skins`, `undead`, `weapon_effects`, `zhadum`) (generated from the code's citations of this note).

## Summary

- Every effect of the world, the spells, the arts and the items is an object of the `items.pak` category 12 (`cObjectFX`), and every such object draws one particle system (`cParticleSystem_*`), chosen by its type alone.
- An FX event (`cEventFX`) starts the object; its kind says how the object attaches and moves, and a value of it (`+0x38`) picks a variant inside the system.
- The systems share one machinery: 64-byte particles, up to four emitter layers, 256-entry colour ramps over a particle's life, camera-facing quads of pre-lit vertices, and a handful of helpers for glows, flat quads, rings and helices.
- The world's fires are not their own class: `FX_FIRE_L` (884, 885, 886), the fire smokes, the chimney smokes, the lava smokes, the geysers and the magic fires are all `cParticleSystem_smoke`, its 13 variants chosen by the scripts' `CreateObj`.
- The torch's flame is `FX_TORCHSMOKE` (787) on the torch's bone `weapon_fx01`; the butterflies are `FX_BUTTERFLY` (873), swarms of 3 to 6 that wander the ground and turn into fireflies by night.

## The FX objects

### The types

- The items table holds 210 types of the category 12 (`items.pak +0x2E`): 205 of the kind 2 and 5 of the kind 6 (779 `FX_TEMPTEX`, 795 `FX_MAGICMARKER`, 903 `FX_BLOODPUDDLE`, 907 `FX_BLOODPUDDLE_BIG`, 918 `FX_BIG_DEMON_SUMMON`), in the slots 768 to 939, 1004 to 1023 and 1150 to 1181.
  None has a model or a sprite; 24 have the light flag `0x20000` with a radius at `+0x32` (the fires 884 to 886 of 100, 70 and 40, the fire smokes 812, 813 and 876 of 40, 35 and 40, the traps 890 to 901 of 70, 778, 799, 832, 833, 872, 875, 887, 888), which the light table does not use for them ("Lights" below).
- The object factory (`0x451300`) makes a type of the category 12 a `cObjectFX` (constructor `0x5A0A10`, virtual table `0x89199C`, docs/re/arts.md).
  The constructor keeps the type at `+0x10` and the object's id at `+0x0C`, clears its fields, and calls the set-up `0x5A0C50`.

### The set-up: one system per type

- `0x5A0C50` picks the system by the type alone: a byte table at `0x5A3570`, indexed by the type less `0x300` (`0x19E` entries, the types 768 to 1181), gives a case of a switch of 183 (`0` to `0xB6`).
  Each case allocates the system and calls its constructor with a particle count and the object's id; the manager of the systems (`0x7CC0D0`, a singleton of `0xC24` bytes at `0x17EEBCC`, its vector of systems at `+0x18`) registers it (`0x7CB830`) and the object keeps the system's index at `+0x6E`.
- 204 types get a system of 175 distinct classes; the case `0x6E` makes none (the traps' fires 896 to 900, `FX_TRAP04_FIRE1` to `5`) and the case `0xB6` none and fails (770 `FX_CIRCLEOFFEAR`, and every slot that is not an FX type).
  The RTTI names 176 classes `cParticleSystem_*` and the base `cParticleSystem` (virtual table `0x897828`).
  Several types share a class: the smoke class serves 13 types, the element stones 7, the forge elements 5, the underworld glyphs 4, the teleports 2 (the catalogue below).
- The set-up then marks the object (`+0x14`): bit `0x10000000` for every type but a list of persistent ones (768, 771, 787, 795, 802, 810 to 813, 827 to 830, 832, 833, 841, 853, 854, 876, 879, 881, 882, 884 to 886, 889, 890, 894 to 900, 904, 939, 1160, 1161, 1175 to 1181), and bit `4` for the smoke family, the torch smoke, the trap 892 and 893 and the blood puddle 903 (its meaning not read).
  The simulation's tick (`0x5A6210`) is the FX object's virtual `+0x04`, which the timer manager (`0x640B10`) calls only for a listener on its lists (the object's byte `+0x08` bit `0x80`, set by `0x640640` and cleared by `0x640620`).
  As a sector leaves the 3 × 3 about the hero, its leave (`0x6262A0`) first runs its exit handler, which destroys the effects standing there that carry a mark and follow nothing, and those of the fire and smoke types (docs/re/spawning.md, "The sectors' functions").
  Then it takes what is left off the timer (`0x5FE930(sector, 0)`, `0x640620` at `0x5FEA68`, the FX objects logged), and the sector's return puts it back (`0x6261A0`, `0x5FE930(sector, 1)`, `0x640640` at `0x5FEA11`; docs/re/movement.md, "The active sectors").
  So of the spells' and the arts' effects, which no `Enter` makes, one of a type off the list whose system follows nothing ends as its sector leaves, and one that follows something waits off the timer.
  An effect is the sector's of its object's own place, which the placing of its system at what it follows does not move ("Each frame" below).
  The object of a system of the flag `0x200` or `0x400000` is moved to its bearer's place at each of its updates and draws, into its bearer's sector's list (`0x5AA480`, `0x5FDE80`, `0x5FCB70`; "What moves the object" below); one of `0x40` or `0x1000` alone stays where it was made.
  Its update moves the object otherwise only in its flights and its wandering (`0x5AA330`), in the step of the flag `0x20000` (`0x5A90FA`) and for the scripts' Pong (`0x5A87B8` for 1156 and 1158, and the hits' moves of the bats at `0x5B0C12`, `0x5B0E8D` and `0x5B1056`, "The scripts' Pong"); its move at `0x5A9B45` carries the followed creature, not the effect.
  So an effect that follows its bearer goes with it from sector to sector as it walks, and is taken off the timer with it where its bearer's sector leaves the 3 × 3, the exit sparing it where its system holds `0x200` or `0x1000` (docs/re/spawning.md, "The sectors' functions").
  Where its bearer leaps out of the 3 × 3 at once, by a teleport, the old sectors leave before the effect's next update could carry it to its bearer, so that it waits off the timer at the old place and shows and strikes nothing about its bearer until that sector comes back.
  An effect off the timer runs its time on: its first update at the sector's return takes the whole time since its last run ("Each frame" below), so that one whose seconds ran out meanwhile ends there, while its bearer's effects' seconds stand (docs/re/movement.md, "The active sectors").
  That first update moves it to its bearer and gathers and hits before its system's run, which ends it where its seconds ran out (`0x5A8547`, `0x5A85A8`, `0x5A9A0B`), so that it strikes once more about its bearer where its cooldown `+0x11C` had run out as its sector left (docs/re/arts.md, "The objects' hits").
  Where the exit destroyed its bearer (docs/re/spawning.md, "The sectors' functions"), that first update ends it (`0x5AA480`: the bearer's id no longer names it, or names nothing).
  **Seen** (docs/re/evidence/spawning.md, "Effects at their sectors' exits"): the Seraphim's holy light (804) ended as the sector it stood in left; her blades of light (814), cast on her, were taken off the timer as the driver's leap put her three sectors off, showed nothing about her there, and showed about her again once she was back by their place.
  **Seen** (docs/re/evidence/spawning.md, "Effects at their sectors' exits"): those blades ended 45.0 s after their FX event, 20.2 s of it off the timer, as blades that never left ended 45.0 s after theirs.
  **Seen** (docs/re/evidence/spawning.md, "The blades of light walked across two sectors' borders"): as she walked, her blades went into each sector she entered in the frame she did, no leave took them off the timer, and they stood about her two sectors from where she cast them.
  The tick's own test of the sector's bit `0x800` (the sector's record by `0x634840`) takes an FX object that ticks while its sector is idle: one made or put on the timer there after the leave (the scripts' start's, `0x48907C`; any `sdk_CREATE` in an idle sector), or one whose place moved into an idle sector without a leave taking it off.
  The object manager's move (`0x5FCB70`) takes nothing off the timer: it puts the object into its new sector's list, or, for one of `+0x14` bit `0x10000000`, into none where that sector is idle (`0x496060`), so that the object's next tick meets the test.
  So the test takes a flyer or a wanderer whose move crosses out of the 3 × 3 (`0x5AA330`, `0x5FCCB0`), and a following effect whose bearer runs on into an idle sector (docs/re/movement.md, "The active sectors": a player's follower, a creature at its teleport, one still updated there).
  There, in a game of one player, an object of bit `0x10000000` whose system follows nothing (neither of the system flags `0x1200`) is logged and destroyed, and any other is logged and taken off the timer (`0x640620`) until the sector's return.
  In a network game (the byte `0x182EBEC`) the same object is destroyed but for the type 853, and any other stays on the timer, not updated while its sector is idle.
  So there an effect of a persistent type that no `Enter` made waits for the sector's return, and one of an `Enter`, which carries the bit (docs/re/spawning.md, "The sectors' functions"), ends; any sector's next exit ends the fire and smoke types that stand in an idle sector (the same section).
  So a bolt, which carries the mark and follows nothing (its flags `0x50` to `0x53`, "Their flight"), ends as its sector leaves, and at its first tick after its flight took it into an idle sector.
  And in a game of one player a following effect whose bearer runs on into an idle sector is taken off the timer at its next tick where its bearer crossed, and stands there, its bearer going on, until that sector's return.
  **Seen** (docs/re/evidence/spawning.md, "Effects at their sectors' exits"): a weather's butterfly (873) ended so in the sector 54,41, some 7 s after that sector had left the 3 × 3 (**hypothesis**: wandered in from a sector still about the hero, its wandering moving its object, `0x5AA330` at `0x5A8959` and `0x5A8C40`, where the exit would have destroyed it standing in 54,41).
  Its log names the sector "un-entered": the bit `0x800` of the sector's `+0x30`, which a sector's `Enter` marks.
  So an effect that the scripts' start makes at once (`0x48907C`) outside the 3 × 3 sectors about the start, of a type off the list, ends at its first tick.
  **Seen**: none ended so at a new game's start; as the hero was put into the sector 33,49, the start's butterflies (873) of 32,51, outside the 3 × 3 about him, ended at once, logged so (docs/re/evidence/effects.md, "The start's butterflies ended in a sector no Enter marked").
  So their first tick comes not at the start but as the hero nears their sector (**hypothesis**: as the sector is read into memory beside the 3 × 3, its objects are put on the timer; not traced).
  Of every tree's start, the add-on's temple door's spikes (1174) alone are such an effect ("The Underworld's glyphs").
  The FX event handler clears the bit `0x10000000` where its system's flags, after a case's start, hold `0x200` or `0x1000` (`0x5A3C29`–`0x5A3C33`), so that an effect that follows something at its start carries no mark, whatever its type.
  Besides a class's own code, the FX object writes its system's flags through `0x7CBA90` alone: its update clears `0x80000` (`0x5A7655`), its draw clears `0x40` and `0x100` (`0x5A9D5C`, `0x5A9E1B`) and writes them again under the flag `2` alone (`0x5AA23A`), and the FX event's three calls lie in other kinds' cases (`0x5A48A3`, `0x5A4F5D`, `0x5A4F94`).
- These types follow their bearers: their FX events' cases set what they follow (`+0x68`), and their classes store the system flags in their starts, 0 in their constructors, and none in their runs and draws but the fire skin's (every store at `+0x7C` in their functions).
  Each holds `0x200`, and none `0x40` or `0x1000` alone, so that its object is moved into its bearer's place and sector at each of its updates:

  | Type | Class | Its start, and its store of the flags | Flags |
  |---|---|---|---|
  | 769, the stone skin's light strike ("The light strikes") | `cParticleSystem_shielded` | `0x7712E0`, `0x771332` | `0x1200` |
  | 783, the water form's | `cParticleSystem_superfluid` | `0x773EC0`, `0x773EFD` | `0x1200` |
  | 818, the crusader's strength's | `cParticleSystem_crusaderstrength` | `0x785800`, `0x785830` | `0x1200` |
  | 825, the quickening's | `cParticleSystem_speedup` | `0x7887E0`, `0x78881D` | `0x1200` |
  | 819, the holy shield | `cParticleSystem_holyshield` | `0x785DE0`, `0x785EBD` | `0x600` |
  | 834, the shield wall | `cParticleSystem_magicshield` | `0x78B040`, `0x78B12C` | `0x200` |
  | 835, the mana's spring | `cParticleSystem_manaregen` | `0x78B4B0`, `0x78B563` and `0x78B57E` | `0x200` |
  | 836, the regeneration | `cParticleSystem_hpregen` | `0x78B900`, `0x78B9BD` | `0x200` |
  | 814, the blades of light | `cParticleSystem_holywall` | `0x784C90`, `0x784D94` | `0x600` |
  | 817, the light | `cParticleSystem_maglite` | `0x7850D0`, `0x78518F` | `0x600` |
  | 821, the fire skin | `cParticleSystem_fireskin` | `0x78BE10`, `0x78BFB6` | `0x600` |
  | 826, the gust | `cParticleSystem_twister` | `0x788D90`, `0x788E75` | `0x600` |
  | 1011, the choir | `cParticleSystem_songsfromhell` | `0x7B0200`, `0x7B0410` | `0x2200` |
  | 1154, the mines' sign | `cParticleSystem_dwarf_mine_sign` | `0x7BA8D0`, `0x7BAA4F` | `0x2202` |
  | 1167, the terror sprinters' aura: the mage's (its variant 0) | `cParticleSystem_terrorsprinter` | `0x7C1390`, `0x7C14E6` | `0x2200` |
  | 1167, a sprinter's copy (any other variant) | `cParticleSystem_terrorsprinter` | `0x7C1390`, `0x7C1428` | `0x200` |

  So each goes with its bearer as it walks, as the blades of light did (above), and waits off the timer at its old place where its bearer leaps out of the 3 × 3 or runs on into an idle sector.
  The fire skin's run stores 0 as its seconds pass (`0x78BB61`), as its emission ends, so that its object neither follows nor strikes while its last flames die.
- These types, of none of the persistent list, follow nothing at their FX events, whose cases put the system at the event's point (`+0x68` left 0), and their classes store the system flags 0 in their constructors and their starts, and none in their runs and draws (every store at `+0x7C` in their functions):

  | Type | Class | Its FX event's kind (case) | Its flags' stores of 0 (constructor, start) |
  |---|---|---|---|
  | 777, the summoning | `cParticleSystem_bigsummon` | 4 (`0x5A3BE8`) | `0x769C2D`, `0x76A4BB` |
  | 799, a segment of the chain lightning | `cParticleSystem_freeze` | `0x20` (`0x5A5AE2`) | `0x77DA8C`, `0x77E193` |
  | 805, a rune of the banishing circle | `cParticleSystem_groundsymbol` | `0x24` (`0x5A5A29`) | `0x781D2E`, `0x7827A3` |
  | 868, the battle fog | `cParticleSystem_battlefog` | `0x5C` (`0x5A5AE2`) | `0x7706B4`, `0x770C24` |
  | 872, the chain lightning's impact | `cParticleSystem_freeze_impact` | `0x60` (`0x5A5AE2`) | `0x77E206`, `0x77E777` |
  | 918, a part of the big demon's summoning | `cParticleSystem_bigdemonsummon` | `0x7E` (`0x5A48F0`, then `0x5A5A29`) | `0x7A8BE1`, `0x7A9317` |

  So each keeps the bit `0x10000000` through its life and, in a game of one player, ends as the sector of its place leaves the 3 × 3 about the hero, or at its first tick in an idle sector, whoever cast it.
  So a summoning ended so before its phase passes 3.0 makes no creature ("The summoning"), and an impact ended so within 0.2 s of its start leaps no further ("The chain lightning").
  The zones that the runes, the trap 1053's fog and the ring of frost's objects (840, of the flags `0x400`) show are no FX objects: they count down apart and outlast them (docs/re/arts.md, "The spells' lock and their objects' tables").

### The FX event

`cEventFX` (constructor `0x41E1D0`, virtual table `0x8909B4`, 599 call sites) is a record of `0x7C` bytes:

| Offset | What |
|---|---|
| `+0x04` | the kind, which the handler switches on (1 to `0xB4`) |
| `+0x08` | the caster's id (for the world's effects 0; for a weapon's effect the weapon object) |
| `+0x0C` | the target's id |
| `+0x10` … `+0x1C` | four words (a colour or a quaternion by the kind; not traced) |
| `+0x20` … `+0x28` | a point in the models' frame (the position of the world's effects) |
| `+0x2C` … `+0x34` | a direction (the bolts', the fireball's) |
| `+0x38` | an integer: the variant of the system, or a switch (0 stops some systems) |
| `+0x3C` | an integer (an art's id for the hit sparks: 1003 shakes the screen) |
| `+0x40` … `+0x74` | an array of 14 words, copied to the object's `+0xE4` (the level, the damages' multipliers, the factor, the art's record; docs/re/arts.md) |
| `+0x78` | flags, or'ed into the object's `+0x48` (`0x2C0` for the scripts' effects) |

The systems' places, velocities, spreads and offsets lie in the models' frame, as the event's point does: its `x` along the screen's horizontal on the ground, the world's (1, −1), its `y` toward the viewer, the world's (1, 1), its `z` up (docs/re/drawing.md, "The models' turn"; "Their flight" below).

The object's handler (`0x5A3840`, virtual `+0x18`) takes the event when the object is set up (`+0x48` bit 1): it keeps the caster (`+0x54`, its stamp `+0x58`, the object's `+0x38` that `0x5FE8D0` answers, `0x5A39E3`; docs/re/objects.md, "The stamp") and the target (`+0x60`), the array and the kind (`+0x44`), plays the type's sound profile (`0x6770E0` with 6), and switches on the kind (`kind − 1` into the jump table `0x5A5EC4`).
Each case sets what the object follows, `+0x68` an object's id and `+0x70` a bone's index, sometimes `+0x72`, `+0x74` and `+0x76` three more, and other fields (a direction at `+0x78`, a turn rate at `+0x8C`), places the system (`0x7CBB00`, its position `+0x08`), and starts it: `0x7CC040` calls the system's virtual `+0x10` with the event.
Then the handler sets `+0x48` bit 2, the object started, which its draw requires.

**The bones.** A bone's index (`+0x70` and the three after it) names a bone of the followed object's model through a table of 50 names of 32 bytes, 0 to 49, at `0x8E7200` to `0x8E783F` (`0x401000`), which `0x5B6730` and `0x44CA30` find on the model.
Its names: 0 `__Root`, 1 `Bip01 L Hand`, 2 `Bip01 R Hand`, 3 `Bip01 Neck`, 5 and 8 `bip01_particle01`, 11 and 12 `Bone_weapon_01` and `02`, 15 `weapon_fx01`, 16 `weapon_fx02`, 17 `weapon_fx03`, 18 `weapon_gl01`, 19 `weapon_gm01`.
Then 20 and 38 `Bip01 Head`, 21 and 22 the third fingers, 23 and 24 the spine, 26 to 35 `fx_streak01` to `10`, 36 and 37 the feet, 40 `Bip01`, 42 the pelvis, 43 and 44 the upper arms, 45 the head's nub, 46 and 48 `canon_fx01` in two cases, 49 a shield's bone.
The 20 names after it (`0x8E7840`) are another table, read through `0x401010`.
Where the followed model lacks the bone, the draw places a system of the flag `0x40` or `0x200` at the point it starts with, zero (`0x5A9C66`), plus for `0x200` the object's offset, for neither branch heeds `0x5B6730`'s failure (`0x5A9CF2`, `0x5A9F42`).
That point is the frame's origin, the world's (0, 0) (`0x6239C0` and `0x623AD0` hold no translation), some 19,400 units from the nearest sector, (4, 4), whose corner lies at (13,736, 13,736) (**confirmed** by `World/sectors.keyx`).
So nothing of such a system shows, while its object's light shows at the object's place (`0x41B200`, `+0x1C`, `+0x20`).
`0x44CBB0` gives the point of the bone 3 jittered by up to 5 on each axis, or unjittered where its second argument is 1, else the root's, and else answers false and leaves the point as it was, as it does where the creature's `+0x14` bit `0x4000000` is clear (`0x44CA30`'s test).

### Who makes them

- **The scripts' `CreateObj`** (`0x485C10`): for a type of the category 12 it builds the FX event by a switch on the type (`0x48907C` for 768 to 891 with the tables `0x48AC90`/`0x48AC24`, `0x489C3F` for 904 to 1157, `0x48A26F` for 1160 to 1181; 894 and 1158 apart), with the flags `0x2C0`, the point of the record's `0x20` turned into the models' frame (`0x6239C0`), and a kind and a variant by the type:

  | Types | Kind | Variant (`+0x38`) |
  |---|---|---|
  | 771 `FX_HS_SMOKE_S`, 810 `_M`, 811 `_L` | 7 | 1, 2, 3 |
  | 812 `FX_FI_SMOKE_S`, 813 `_M`, 876 `_L` | 7 | 4, 5, 6 |
  | 879 `FX_GEYSIR` | 7 | 7 |
  | 882 `FX_LV_SMOKE_M`, 881 `_L` | 7 | 8, 9 |
  | 886, 885, 884 `FX_FIRE_L` (radius 40, 70, 100) | 7 | 10, 11, 12 |
  | 904 `FX_FIRE_MAGIC` | 7 | 13 |
  | 827 to 830, 841, 939, 768 `FX_ELEMENTSTONE01` to `07` | `0x36` | 1 to 7 |
  | 832, 833 `FX_DWARFMAGIC` | `0x38` | 1, 2 |
  | 911 to 915 `FX_FORGE_*ELEM` | `0x7B` | 0 to 4 |
  | 1175 to 1178 `FX_UW_GLYPH01` to `04` | `0xB1` | 0 to 3 |
  | 802 `FX_STARGATE` `0x22`, 853 `0x4D`, 854 `0x4E`, 873 `FX_BUTTERFLY` `0x61`, 889 `0x6B`, 891 `0x6C`, 894 `0x6F`, 917 `0x7D`, 918 `0x7E`, 920 `0x80`, 921 `0x81`, 1156 and 1158 `0xA2`, 1157 `0xA3`, 1160 `0xA4`, 1161 `0xA5`, 1162 `0xA6`, 1165 `0xAE`, 1174 `0xB0`, 1179 `0xB2`, 1180 `0xB3`, 1181 `0xB4` | as listed | 0 (1158: 1; 918: the record's `0x03`, "The big demon's summoning") |

  The kind 7's case (`0x5A5AE2`) puts the system at the event's point and starts it: the world's effects stand still where the script put them.
  The point's third coordinate is the record's tag `0x7E` (its case at `0x4861BF` writes the slot that `0x489045` loads as the height): the braziers' fires of 50,39 carry 28 and sit on the braziers' bowls (**seen**), others 104 and 105, the height of a wall torch (**hypothesis**).
  The record's point `0x20` goes to the screen and back into the models' frame on its plane of height 0 (`0x6239C0`, `0x623940`), the tag its third coordinate, and the kind 7's case puts the system there (`0x7CBB00`) with no height of the ground under it added, stairs or not; the view raises it by 1.7173 pixels a unit at zoom 1 (docs/re/drawing.md, "Depth").
  **Seen**: docs/re/evidence/effects.md, "The fire 886 over the stairs of the Daemon's first crypt".
- In the Seraphim's tree of the scripts (**confirmed** by the data) the sectors' and quests' functions make 1,453 objects 886, 375 of 885 and 42 of 884 (the fires, 1,870), 750 of 812, 183 of 813 and 66 of 876 (the fire smokes), 248 of 882 and 167 of 881 (the lava smokes), 292 geysers 879, 185 of 832 and 715 of 833 (`FX_DWARFMAGIC`), 35 magic fires 904, 26, 4 and 12 chimney smokes (811, 810, 771), 65 gates 802, and a few dozen of the rest.
  The start's sector 50,39 has four fires 886 about the cell (3239, 2532), 50,40 two and 50,38 one; 54,42 one.
- **The spells and the arts**: the executors make their objects with `sdk_CREATE` and send them the kinds that docs/re/arts.md lists (`0x5B`, `0x63`, `0x21`, …).
- **The weapons and the torches**: `cWeapon3D`'s switch of its effects (`0x5CDB60`, with an argument on or off) makes, when on, an `FX_TORCHSMOKE` (787) for the types `0x1600` and `0x1601` (`TORCH_SMALL_ON`, `TORCH_LARGE_ON`, `0x428150`) with the kind `0x13` (the handler follows the torch object, bone 15 `weapon_fx01`), and the weapons' own effects by their bonuses and records: the kind `0xB` by a bonus's kind (`0x5CEA50`, a style 1 to 5), `0x52` for the record `0x6EB`, `0x33` for `0xC01`, `0x3C` for `0xFAA` and `0xFFC`, and `0x1C` or `0x1D` by the weapon's shares of its damage kinds (`+0x13C` to `+0x142`) on the bones 15 and 16; off, it sends the same kinds to end them (not traced further).
- **The weather**: the event of kind 10 makes ten butterflies per entry of type 5 (docs/re/weather.md), each sent the kind `0x61` from `0x419A70`.

### Each frame

- **The tick** (`0x5A6210`): while the object is started and its system alive, `0x5A6680` with the game's clock (`0xCD7A60`) and 0, but where its position's sector is idle (its record by `0x634840` lacks the bit `0x800` of its `+0x30`, docs/re/movement.md, "The active sectors"), it runs nothing and ends the object or takes it off the timer, as "The set-up" above tells.
  When the system is no longer alive (its virtual `+0x0C`, or the bit `0x1` of its word `+0x74`, which `0x7CBA10(…, 1)` sets to end it at once), the system is destroyed (`0x7CB960`) and the object with it (`sdk_DESTROY`).
  The object is a timer's listener of the period 25 ms whose mode byte (`+0x09`) is 1 (`0x4497F0`, `0x640580`), which puts it onto the timers' list of the world's tick (`0x640640`): its tick runs at each world's tick (`0x640B10` with 0, at `0x60F173`), some every 0.1 s (docs/re/objects.md, "The render thread's frame").
  That tick comes in its frame before the frame's timer moves the game's clock on (`0x641520` at `0x60E72C`), and the draws come after it.
  The word `+0x74` is written whole (`0x7CBA10`); the tick's test of life (`0x7CB9C0`) reads its bit `0x1`, the hard end, which `0x5AA480`, the stamp's check (`0x5A9CCA`), the caster's stamp's check of the gathering (`0x5AB508`, docs/re/arts.md, "The objects' systems") and the arc's end (`0x5A7174`) write.
  Its bit `0x2` is a class's own end, which a class's run reads where it does (`0x775A70`, `0x7762D0`, `0x79CEB0`) and another ignores; the flights' cell tests write it (`0x5A6AE5`, `0x5A6B14`).
  Its bit `0x8` is a signal that some classes' runs read, written by the FX event's handler at the scripts' signal (`0x5A4E17`) and by the shields' flash (`0x5B6620` of 8).
- **The update** (`0x5A6680`): runs the system (`0x7CC080`, virtual `+0x08` with its time, below), counts the hits' cooldown down, sets the system's tint `+0xA0` to the light's colour at the object's place (`0x41B4A0`, which `0x41B510` computes, docs/re/daynight.md) and `+0xA4` to a height above the ground (`0x7CBBE0`, `0x7CBC20`), runs the action the system asks for (`0x7CBD90`, `0x5B2600`), and the flagged behaviours of the system's flags (`+0x7C`): the targets and the hits (`0x400`, docs/re/arts.md), the wandering (`0x8000`, "The butterflies" below), the hop (`0x800`, "The body parts" below), and others that the sections of the classes that set them read: `0x8` the arc ("The lava bursts"), `0x10` the flight ("Their flight"), `0x20` the way to a target ("The purgatory"), `0x4000` and `0x10000` the homing ("The souls", "The dryad ghost") and `0x40000` the hits in flight ("The creatures' spit"); `0x20000` a step of the object from cell to cell along one of four directions by its `+0xA4` (`0x5A8C45`–`0x5A9152`, its classes not read); `0x80000` and `0x200000` are not read.
  Its time is the clock it is given less the clock of its last run (`+0x88`, `0x5A6727`); its second argument, 0 from the tick and 1 from the draw, is read nowhere (a scan of its bytes).
  It reads the system's flags once, as it starts (`0x5A674C`), runs their behaviours, and only then the system (`0x5A9A0B`), which it skips where its time is not above 0 (`0x5A99EE`): a flag that the system's run sets takes effect at the next update, and the update in which the run clears a flag still runs that flag's behaviour.
  So an object drawn at every frame runs its system in the draw's update, at each frame's new clock; the tick's update, at the clock of the last draw, has the time 0 and runs the flags' behaviours alone.
  An object not drawn runs its system at the ticks alone, on their 0.1 s.
  **Seen**: every change of a meteor's phase came in a draw's update, and a tick's update gathered its targets only in the frame after its landing (docs/re/evidence/effects.md, "The meteors' landings with the caster's stamp changed probed").
- **The draw** (`0x5A9C50`, virtual `+0x14`): the object is an entry of the draw lists (below) and draws itself in its place.
  By the system's flags it first places the system: `0x40` once at the followed object's bone (`+0x70`) with the bone's orientation (`0x7CBB50`), `0x100` once keeps the bone's point at the object's `+0xB8` (the followed creature's place where the bone is not found), `0x200` at each frame at the bone plus an offset (`+0x90` … `+0x98`; for 788 `FX_BURNING_BONE` from Granny's bone state), `0x400000` and `0x1000` three bones' points into the system's points (`+0x72` … `+0x76` into `0x7CBB90`), `4` the system's origin at the object's world place on the ground (its `+0x1C`, `+0x20` in the models' frame at the height 0, `0x7CBC60`) and its position and three points made relative to it (`0x5AA134`), so that its particles ride with the object, `2` the origin `+0x5C` at the position.
  A followed object whose id no longer names the object it was (its stamp `+0x6C` against the object's `+0x38`, `0x5A9CCA`) ends the system at once (its word `+0x74` 1), so does one gone.
  Then it runs `0x5A6680` with the game's clock and 1, adds the light ("Lights"), and has the manager draw the system (`0x7CB770`, the system's virtual `+0x04` with the device and the display's matrix at `sdk_DXDISPLAY + 0x250`, which turns the quads to the camera, **hypothesis** on what the matrix is).
  The manager draws a system only while it lives (`0x7CB770`: the bit `0x1` of its word `+0x74` clear and its virtual `+0x0C`), so that a system ended in the draw's own update draws nothing in that frame; the system's run (`0x7CC080`) asks nothing of it, so that an update that ends its system still runs it.
  A system no longer alive as the draw begins (`0x5A9C95`) is destroyed there with its object (`0x5AA2A4`), as the tick destroys it.
- **Through a save** (**seen**: docs/re/evidence/effects.md, "The gold arrows through a save" and "The scripts' traps through a save"; docs/re/saves.md, "What a load gives back of the doings"): the object's record (`0x5B6A50`) keeps its fields from `+0x44`, its system's index `+0x6E` among them, and its stamp of the game's clock `+0xA4`, which the load sets to the load's clock; the particles' part makes each system anew in its slot and reads its record, its start not run, so that its particles, its place and its timers come back and its loop, which only a class's start begins, does not sound again; no FX event is sent, so no start's sound plays.
  The particles' part of the save (`0x96`, `0x61ADC0`) writes every live system of the manager (`0x7CC3B0`): its slot, its type and its particles' count, then its own record, its class's virtual `+0x14`, which writes the class's fields and then the base's (`0x7689D0`: its place, its points, every particle, its word `+0x74`, its flags, its speed and its light).
  The load makes each anew of its type in its slot (`0x7C7CB0`) and reads its record back; the FX object's own record goes with the object manager's objects (the part `0x8E`, docs/re/saves.md).
  The record keeps the ids of its caster, target and followed object but not the stamps it holds beside them (`+0x58`, `+0x64`, `+0x6C`), which the load leaves at the constructor's 0: an object that checks one of them, at each frame's draw for a followed object (the system's flags `0x200`, `0x1000`, `0x400000`) or at its hits for its caster (`0x400`), ends at the load's first frame, so that a creature's bleeds, glows, burning bones and torch's flame and a caster's ground poison are gone after a load (**seen**; docs/re/saves.md, "The effects of a fight").

## The particle systems

### The base class

`cParticleSystem`'s constructor (`0x7616F0`) takes a type's number for its logs (`+0x04`, the FX type: 771 for the smoke class, 873 for the butterflies), the id of the FX object that owns it (`+0xAC`; `0x5A0C50` passes the object's `+0x0C`, at `0x5A0CBA` and on) and the count of particles; the fields that the machinery uses:

| Offset | What |
|---|---|
| `+0x08` … `+0x10` | the position in the models' frame (`0x7CBB00`, `0x7CBF00`) |
| `+0x14` … `+0x34` | an orientation, nine floats (`0x7CBB50`) |
| `+0x38` … `+0x5B` | three points, 12 bytes each (`0x7CBB90`): hands, blade ends |
| `+0x5C` … `+0x64` | an origin added to every particle as it is drawn (`0x7CBC60`) |
| `+0x68` … `+0x70` | the vector of particles, 64 bytes each |
| `+0x74` | a word written whole (`0x7CBA10`): its bit `0x1` ends the system at once, its bit `0x2` is its class's own end, its bit `0x8` a signal ("Each frame") |
| `+0x7C` | the flags the object reads (`0x7CBD30`, `0x7CBA90`) |
| `+0x80`, `+0x84`, `+0x88` | the action asked of the object and its data (`0x7CBD90`, docs/re/arts.md) |
| `+0x8C` … `+0x94` | a vector (`0x7CBE20`) |
| `+0x98` | a value: a speed, a radius by the class (`0x7CBEA0`) |
| `+0x9C` | the light's radius (`0x7CBE70`), 0 none |
| `+0xA0` | the tint, the light's colour at the object (`0x7CBBE0`) |
| `+0xA4` | a height above the ground (`0x7CBC20`; **hypothesis**: the object's height less the ground's, `0x4EB6F0` less `0x636310`) |
| `+0xA8` | the count of emitter layers last emitted with |
| `+0xB0` | a looping sound's handle, stopped by the destructor (`0x761A20`) |
| `+0xBC` | a vertex buffer, `count · 0xC0` bytes: six vertices of 32 bytes a particle |
| `+0xC0` … `+0x13F` | the four vertices of a quad's template |
| `+0x2080` … `+0x209C` | the emission's bookkeeping: the dead particles' count and their indices (`+0x1A40`, up to 400), the last emission's time and point, and the two-point emission's second last point (`+0x2094` … `+0x209C`, "The emission between two points") |
| from `+0x20A0` | the class's own fields (its clock, its alive flag, its layers, emission blocks, ramps and textures) |

The virtual table, the same order in every class: `+0x00` the destructor, `+0x04` the draw (the device and a matrix), `+0x08` the update (the frame's time), `+0x0C` alive, `+0x10` the start (the FX event), `+0x14` and `+0x18` the state written to and read from a file (the saves and the network; `0xD9C` bytes from `+0x20A0` for the smoke class).

### A particle

64 bytes (`0x7640C0`, `0x764760`, `0x761B00`):

| Offset | What |
|---|---|
| `+0x00` … `+0x08` | the position |
| `+0x0C` … `+0x14` | free for the class (the butterflies' offset from the swarm's centre) |
| `+0x18` … `+0x20` | the velocity |
| `+0x24` | the buoyancy `g`: each second the vertical velocity falls by `g`, so a negative `g` rises |
| `+0x28` | the size, the half side of its quad; the particle dies at 0 |
| `+0x2C` | the life, from 255 at its birth down to 0, where it dies |
| `+0x30` | the angle in the screen's plane |
| `+0x34` | its own colour (ARGB) |
| `+0x38` | the angle's speed |
| `+0x3C` | a byte: the frame of the atlas |
| `+0x3D` | a byte: its layer |

### The update

`0x7640C0` (the frame's time `dt`, the class's layers): for each living particle (life and size above 0) the position moves by `dt` · velocity; with `k = dt · g`, the vertical velocity falls by `k` and the velocity gains `k` times the layer's wind (`+0x10` … `+0x18`); the angle turns by `dt` · its speed; with the layer's pull (`+0x1C`) not 0 the velocity is drawn toward the system's position; then `g`, the life, the size and the angle change by `dt` times the layer's rates.
A dead particle's index goes to the free list.
The update (`0x7640C0` and its twin `0x764330`) empties the list and fills it anew at each run, walking the array from its first slot, so that it holds the dead slots in ascending order, at most 400 (`+0x1A40`, its count `+0x2080`); the emission (`0x764760`) takes its slots from the list's head, so that a new particle takes the lowest dead slot, and a particle keeps its slot until it dies.
With its last argument 1 the life wraps from 0 to 255 (a looping particle).

**A layer**, 32 bytes, up to four side by side: `+0x00` the rate of `g`, `+0x04` the life's rate (negative: −200 lives 1.275 s), `+0x08` the size's rate, `+0x0C` the angle's rate, `+0x10` … `+0x18` the wind, `+0x1C` the pull.
The smoke class writes the renderer's vector (`+0x68` … `+0x70` times `+0x74`, docs/re/weather.md) into its layers' wind at each frame, so its smoke drifts with the time of day's vector.

**The renderer's wind** (**confirmed** by code; **seen** in the running original: docs/re/evidence/effects.md, "The braziers of 50,39 in the renderer's wind").
- The vector is `(cos θ, sin θ, 0)` times `k`, in the models' frame (`x` along the screen's horizontal, `y` toward the viewer, `z` up; "The FX event"): `θ = 0.0043641417·m` (a turn in about 1,440 minutes) and `k = 2·|m/1439 − 0.5| + 0.2`, `m` the minutes of the day (the calendar's hour times 60 plus its minute, a whole number), written at each frame by the weather's update alone (`0x41A4F0`: `+0x68`, `+0x6C`, `+0x74`; docs/re/weather.md, "The weather's state").
  Its `+0x70` is never written but by the set-up's 0 (`0x417F00`, which sets the vector to (1, 0, 0) and `k` to 0.2 until the first update); none of the 142 calls of the renderer's getter `0x417E70`, nor of the methods they call on it, stores into `+0x68` … `+0x74` otherwise.
  So the wind lies in the ground's plane and turns once a day: (1.2, 0, 0) at midnight, (0, 0.7, 0) at 6:00, (−0.2, 0, 0) at noon, (0, −0.7, 0) at 18:00.
- It is no shadow's direction: the models' shadows lean by a fixed matrix (docs/re/drawing.md, "The models' shadows"), and no call of the getter lies in the shadows' code.
- By the update a particle's velocity gains `dt·g` times its layer's wind: a rising particle (`g` below 0, the smokes and the flames) drifts against the vector, `|g|·k` units a second faster each second, a falling one (`g` above 0) along it, and one of `g` 0 not at all; its layer's rate of `g` makes the drift grow over its life.
  A smoke of the buoyancy −35 by midnight so gains 42 units a second each second toward the screen's left, at noon 7 toward its right.
- **Seen** at the two braziers of 50,39 with the clock held at 00:00, 6:00, 12:00 and 18:00: each flame lies over toward the screen's left at midnight, stands upright at noon, taller at 6:00 and squat at 18:00, the drift away from the viewer and toward it showing on the screen as a rise and a fall (docs/re/evidence/effects.md, "The braziers of 50,39 in the renderer's wind").
  So the vector shows as read: its `x` in the lean at midnight and noon, its `y` in the flame's height at 6:00 and 18:00.
- The classes that copy the vector, each into its own layers' wind (`+0x10` … `+0x18` of each layer, all three components times `k`):
  - at each frame: the smoke class (`0x76E2D0`, its two layers, every variant, the fires' flames among them), the battle fog (`0x770700`, its one layer, whose buoyancy of 0 ± 3 spreads its puffs both ways), the breath of fire 1006 while it flies (`0x7AE290`, its two layers, "The breath (1006)"), and the homing fires 910 and 1164 (`0x7A6AD0`, `0x7BF720`, both their layers);
  - once, at their start: the dusts of the variants 4 and 5 of `cParticleSystem_puzzleSolved_v` (`0x76D260`, "The undead's effects") and the plants' healing 851 (`0x79C1D0`, "The Wood Elf's sights"), which keep the vector of the minute they start in.
- The rain's slant and the snow's drift take `k·cos θ` alone (docs/re/weather.md); one more reader, `0x4506FD`–`0x450771`, moves an object's `+0xB4` and `+0xB8` by `k·(cos θ, sin θ)` where `k` passes a threshold, for any type but 513 to 515 (not read further).

### The emission

`0x764760` (the class's clock, its emission blocks, its layers, a point, the count of layers `n`): the particles leave the system's position (or one of its three points; the origin 0 with the system flag `2`).

**An emission block**, 100 bytes per layer, side by side as the layers are: `+0x00` `g` and `+0x04` its spread, `+0x08` the size and `+0x0C` its spread, `+0x10` the angle and `+0x14` its spread, `+0x18` the angle's speed and `+0x1C` its spread, `+0x20` … `+0x28` the velocity and `+0x2C` … `+0x34` its spreads, `+0x38` … `+0x40` an offset of the position and `+0x44` … `+0x4C` its spreads, `+0x50` a colour and `+0x54` its spread (a random colour about it where `+0x54` is not 0: each byte, the alpha, red, green and blue in turn, its value less its spread plus twice its spread by a roll, truncated and ORed unclamped into the colour's word shifted a byte on, `0x765209`), `+0x58` the interval between two particles in seconds, `+0x5C` the count of a burst, `+0x60` a byte, the frame: 0 the first, `0xFF` the layer's index, another `m` a frame at random below `m`.
A spread `s` adds a uniform `[−s, s]`.

- With the first block's interval 0 the emission is a burst: up to `+0x5C` particles into dead slots at once (the classes call it at their clock's 0).
  One block is picked for the whole burst (`0x7687F0` once), and its particles go into the slots of a life of 0 or less from the first slot on, not through the free list, each at the point plus that block's own offset `+0x38` and its spreads, of the block's colour `+0x50`.
  A burst sets no moment of the last emission.
- Else, past its first particle, a call emits `n = ⌊(t − t₀)/I⌋` particles (`0x7653B9`–`0x7653C0`), `t` the clock it is given, `t₀` the moment of the last emission (`+0x2084`) and `I` the first block's interval: none while `t − t₀ < I`, a clock below the moment included.
  `n` is held to the count of dead slots in the list (`+0x2080`), and a shortage is logged (`ParticleSystem %s WARNING`, `0x7653D3`).
  The call takes the list's first `n` slots and neither shortens the list nor lowers its count, which the updates alone store (`0x7640C0`, `0x764330`, `0x7645C0`) besides the constructor's 0.
  The interval is the first block's, and so is the offset `+0x38` of every particle's place but the very first's: a particle of another block takes that block's spreads `+0x44` about the first block's offset, never its own block's offset (**seen** by the magic fire, below).
  The particles lie on a way from the last point `L` (`+0x2088` … `+0x2090`) to the present point `P` plus the first block's offset `o`, `P` the point the call takes (the origin with the flag `2`), in steps of `s = (P + o − L)·I/(t − t₀)` (`0x7653F7`–`0x765483`).
  The `i`-th of them (1 to `n`) lies at `L + i·s`, `i·I/(t − t₀)` of the way, plus its own block's spreads (`0x7654E0`–`0x76554D`): a system that moves straight and evenly leaves each particle where it stood at the particle's moment.
  Each is pre-aged by `a = t − t₀ − i·I` (`0x7659CB`–`0x765AA5`): its place moved by `a` times its velocity, its upward velocity less `a·g` and its velocity plus `a·g` times its layer's wind (`+0x10` … `+0x18`), its life `255 + a·r` (`r` the layer's life rate), and its size, `g` and angle changed by `a` times the layer's rates.
  The pre-age turns no angle by the particle's own speed (`+0x38`), and no pull draws it.
  Then `L` becomes `L + n·s` and `t₀` becomes `t₀ + n·I` (`0x765AAE`–`0x765B18`), `n` the count after the hold and `s` of the `t − t₀` before the moment moved: so `L` stays the way's point at the moment `t₀`, the offset included.
  So the particles a shortage held back are owed: a later call emits them, each aged from its own moment, as slots free.
  That call lays them on its own way from `L` to its present point, each at its moment's share of the span since `t₀`, however many frames that span covers.
  A call that the hold leaves with `n` 0 moves neither `L` nor `t₀`.
  So the pre-age is blown by the wind wherever a class writes the wind into its layers ("The renderer's wind" above): the layers keep it between frames, and the emission reads the picked layer as it stands.
- The very first is emitted at once (**seen** too, "The flying skull"): while the moment of the last emission (`+0x2084`) is 0, the call emits one particle into the first dead slot (`+0x1A40` their list, none while `+0x2080`, their count, is 0), of the block that `0x7687F0` picks, at the present point plus that block's own offset `+0x38` and its spreads, of the life 255 and not aged.
  With no dead slot (`+0x2080` 0) the call returns before it sets the moment (`0x764E6A`–`0x764E70`): the moment stays 0, and the next call tries again.
  It then takes the clock as the moment of the last emission and the present point plus that block's offset `+0x38`, without the particle's spreads, as the last point (`+0x2088` … `+0x2090`, from `0x765333`), so that the next particle comes a whole interval after the first call, not after the clock's 0.
  Where that block is not the first, the next call's way so runs from that block's offset to the first block's.
  A first call at the clock 0 leaves the moment 0, and the next call emits at once again (**confirmed** by code; no system seen to do so).
- With the system flag `2` the present point is the origin at every call, so that the way stays put whatever the system does: its moves spread none of its particles.
- The emitters alone store the last points, and the moment only they, the constructor's 0 (`0x7616F0` at `0x7619C1`) and the flamethrower's run (`0x7B378A`, "The Dwarf's guns' fires"): a scan of the code for their offsets finds no other store into a particle system.
  So nothing resets them when a system is set at a new place: the next call lays its particles along the straight way from the last point to the new place.
- Each particle takes the block of a layer that `0x7687F0` picks: with `n` 1 the first; with 2 the first four times in five, the second once; with 3 or 4 by the blocks' rates of emission (the inverse of their intervals), by one roll of `rand() / 32767`.
- A particle of the intervals or the very first takes a colour word (`+0x34`) only where its block's colour spread `+0x54` is not 0, rolled about the first block's colour and spread (`+0x50`, `+0x54`, at the head of `0x764760`); else it keeps the word its slot held.

The intervals are multiplied by the detail (`DETAILLEVEL`, the byte `0x182EE78`): 1.0 at 2, 1.5 at 1, 2.2 at 0, in every class read but two: the dwarves' magic, whose interval is not scaled ("The dwarves' magic"), and the Gladiator's hand of god, whose 0.05 s is 0.0375 s and 0.055 s at the lower details ("The Gladiator's sights").
No function holds the factor: each class's start tests the byte itself and loads 1.0, 1.5 or 2.2 from the floats pooled at `0x89066C`, `0x8909A8` and `0x8978BC` (as at `0x78176B`–`0x78177F` in the holy light's start `0x7816A0`), which over a hundred places read.

### The emission between two points (`0x766200`)

- `0x766200` (the clock, the blocks, the layers, two points `A` and `B`, the count of layers) emits as `0x764760` does, but each particle at a point at random on the segment from `A` to `B`.
  Each point is the system's position for −1, else its point of that index (`+0x38` on, 12 bytes each).
  Its callers pass the points 0 and 1: the runs of the objects 796 (`0x77A650`), 808 (`0x77C150`), 858 (`0x77C590`), 807 (`0x7830A0`, and its start's burst `0x783400`) and 1173 (`0x7C3F80`).
- It reads no flag `2`: the points are taken as they stand.
- A burst (the first block's interval 0) picks its block once and lays each of up to `+0x5C` particles into the slots of a life of 0 or less from the first, at `A + r·(B − A)` plus that block's offset `+0x38` and its spreads, `r = rand()/32767` rolled for each (`0x76645C`–`0x7664DB`).
  It sets no moment and no last point.
- The very first, while the moment `+0x2084` is 0, goes into the list's first dead slot at `A + r·(B − A)` of one roll, plus its picked block's offset and spreads (`0x7669E9`–`0x766A90`); with no dead slot the call returns and the moment stays 0 (`0x7669BC`).
  It then takes the clock as the moment and two last points, `L_A = A + o'` (`+0x2088` … `+0x2090`) and `L_B = B + o'` (`+0x2094` … `+0x209C`), `o'` that block's offset without the spreads (`0x766EFC`–`0x766F7F`).
- Past it, a call emits `n = ⌊(t − t₀)/I⌋`, held to the dead slots and logged as `0x764760`'s (`0x766F92`–`0x766FEB`), in two steps of `s_A = (A + o − L_A)·I/(t − t₀)` and `s_B = (B + o − L_B)·I/(t − t₀)`, `o` the first block's offset (`0x766FEF`–`0x767117`).
  The `i`-th particle takes `a_i = L_A + i·s_A` and `b_i = L_B + i·s_B`, the segment as it stood at its moment on the straight sweep, and lies at `a_i + r·(b_i − a_i)` of a roll of its own, plus its block's spreads (`0x767177`–`0x7672B8`).
  It is pre-aged by `t − t₀ − i·I` as `0x764760`'s are; then `L_A` and `L_B` move `n` steps and `t₀` `n` intervals (`0x767833`–`0x767904`), none of them where the hold leaves `n` 0.
- So a segment that sweeps lays a call's particles over the band it swept since `t₀`, each across the segment of its moment, the owed ones of a shortage among them.

### The emission at a figure (`0x767FB0`)

**Confirmed** by code unless marked otherwise.

- `0x767FB0` lays a system's particles at the vertices of a Granny model as last drawn, taken from its rendering states (`GrannyLockSequenceForRendering`, `GrannyLockNextRenderingState`), three floats a step from a state's posed positions.
- It lays `N` particles, the least of the count asked, the system's slots and the model's vertices `V`, at every `⌊V/N⌋`th vertex of each state from its first in turn, until `N`.
  Where `V` is the least, it lays one at each vertex and no more, so that a model of 300 vertices bursts 300.
- It adds no transform to the points: the states hold the vertices posed in the world, the model's place and turn in them (docs/re/drawing.md, "The models"), so that the particles lie on the figure as drawn, turned with it.
  **Seen**: the Dwarf's level-up sparks lay on his figure as each of three facings showed it (docs/re/evidence/effects.md, "The level-up's sparks in three facings").
- The states come in the order of the model's passes, each mesh's at its first pass, and a state's vertices in its render mesh's order (docs/02 §4.5): a slot for each position in their indices' order, then the further vertices.
  A position that no corner uses keeps its slot, which its bones take to the model's origin.
  **Seen**: the Dwarf's model gave three states of 1,017, 584 and 110 vertices, his body, head and skirt (`DWARF.GRN`'s meshes 2, 0 and 1), each vertex three floats, the stride `+0x34` that the model's draw `0x405C90` reads at `0x405F09` (docs/re/evidence/effects.md, "The level-up's sparks' points on the Dwarf").
  **Seen**: the texture coordinates and the triangles of those states are their render meshes' rule's, vertex for vertex (docs/re/evidence/effects.md, "A Granny rendering state's streams read whole").
- So the Dwarf's 500 level-up sparks (`V` 1,711, the step 3) are 339 of his body's state, every third of its 721 position slots and then of its 296 further vertices; 161 of his head's, every third of its 435 slots and then of its further vertices up to its 483rd; and none of his skirt's.
  **Seen**: their places lay within 28 units across, 39 deep and from 0 to 54 over the ground about him, the body's from his feet to 47 up and the head's from 13 to 54, and the spark of the body's unused slot 720 half a unit under the ground at his feet (docs/re/evidence/effects.md, "The level-up's sparks' points on the Dwarf").

### The colour ramps

`0x763F50` fills a table of 256 ARGB words (`0x400` bytes) from a start colour and keys of five words (red, green, blue and alpha in 0 to 1, then a count of entries), each key reached linearly over its count, from the entry 255 down: the entry 255 is the colour at the birth and the entry 0 at the death, and the counts sum to 256.
By `0x763FB7` to `0x76406E` a key's `s`-th entry, `s` from 0, is `previous + (key − previous)·s/count`, each channel times 255 truncated; so a key's first entry is the colour before it, the key itself is first reached at the next key's first entry, and the last key is never reached, the death one entry short of it.
A class keeps one ramp per layer, side by side; the draw takes the entry of the particle's life, rounded down.

## Drawing and blending

### Where in the frame

- The FX objects are dynamic objects of their cells' chains, and the world pass appends them to the draw lists as entries of kind 0 (docs/re/drawing.md, "The models"; the same at the three call sites of each test, a building's floors and the cell's own chain): after the cell's other objects, a second walk takes the objects of the category 12 alone (`0x4280B0`): a type of the flag `0x800000` (`0x4280F0`) to list 4, a type of the flag `0x4` (`0x4280D0`) to list 0 (on a building's floor only while the object's floor, its `+0x24`, is 0), any other to list 3.
- So the chimney smokes (771, 810, 811, flags `0x801002`) lie over everything, the blood puddles, the magic marker, the temporary texture and the big demon's summoning (the five of kind 6) under everything on the ground, and the rest among the sprites and models of list 3 by their cells, after the cell's other objects.
- **On which level** (**seen** where marked): an FX object lies in the chain of its cell on its own layer, and so, on a building's floor, only while the building's state shows that floor or the building is open (docs/re/drawing.md, "Buildings: masks and layers").
  `sdk_CREATE` (`0x5FBA40`) gives the object the layer of the place it is given: where that place's floor byte (`+0x0C`) is not 0, the floor of that number of the building at the cell (`0x6354D0`, `0x4498F0`), and the building's trigger (`0x449940`); then the object manager's move (`0x5FCCB0`) chains it into the cell on that layer.
  A creature's cast makes its sight 791 at the caster's own place (`sdk_CREATE(0x317, caster + 0x18, …)` at `0x51E2BE`, the place's floor byte the caster's `+0x24`), and the fireball 778 alike (`0x523834`): so a caster on a building's floor makes them on that floor's layer.
  **Seen**: docs/re/evidence/effects.md, "The black mage's sight on the chapel's floor 1".
- **What moves the object**: a system of the flag `0x40` or `0x1000` alone is placed at its bone by the draw (`0x5A9C50`), and its object stays in the chain of the cell and the layer where it was made.
  A system of the flag `0x200` or `0x400000` has its object moved at each update and each draw (`0x5A6680` at `0x5A8547`–`0x5A856C`, `0x5AA480`): out of its cell's chain (`0x5FC8B0`), and into its bearer's cell by `0x5FDE80`.
  `0x5FDE80` gives the object its bearer's place (the sector, `x`, `y` and the floor byte `+0x24`), or the place of the object that carries the bearer (`0x449920`), looks the cell up on the bearer's layer (`0x449930`, the bearer's `+0x2C`), chains the object at that cell's head and gives it the bearer's layer (`0x4498F0` at `0x5FDFBF`, its carried flag `0x400` cleared).
  So such an object changes its floor and its layer with its bearer at each frame, and shows and hides with the floor its bearer stands on.
  `0x5AA480` ends the system instead (`0x7CBA10` of 1) where the bearer's id no longer names it (`+0x6C` against `0x5FE8D0`), where the bearer is gone or marked dead (`+0x14` bit `0x10`), where the flag `0x100000` is set and the bearer's virtual `+0x24(5, 0)` answers 0, or where `0x5FDE80` finds no cell (logged).
  The flights move the object itself to the system's place (`0x5AA330`, on its own floor byte `+0x24`; called from 13 places of `0x5A6680`, of which `0x5A68A8` and `0x5A6C00` are flights turning by a rate and `0x5A8959` and `0x5A8C40` the wandering's (the flag `0x8000`, `0x5A8885`–`0x5A8C45`), the others not read).
  Each of these moves goes through the object manager's (`0x5FCCB0` or `0x5FDE80`, then `0x5FCB70`), which keeps the sectors' lists by the object's place and takes nothing off the timer ("The set-up: one system per type").
  The fireball's burst and the other objects that a hit makes are made at the hitting object's place (**hypothesis**: on its floor byte, as `sdk_CREATE` takes it; not read).
  The move (`0x5FCCB0`) keeps a layer other than the ground's only while the new place's ground cell is a building's (its flags' bit 0, `0x634EC0`), else it puts the object on the ground; its entrances, exits, stairs and teleports move creatures alone (`0x426610`), and its building's mass puts on the floor 1 any type but the FX types `0x300` to `0x39C`.
  So a bolt cast on a floor stays on it while it flies over the building's cells and comes onto the ground past them.
  A sight that follows its caster by the flag `0x200` (the casts' sights 791 of every style but 22, "The casts' sights"; the fire skin at its bearer, "The fire skin") is on its caster's floor and layer at each frame, wherever the caster goes.
  A sight placed once (the flag `0x40`: the style 22, the 856's at a figure) stays on the floor where it was made, and one made on the ground (the layer 0, drawn on every cell whatever the state) shows while its caster walks onto a floor that the state hides (**hypothesis** that none lives long enough for it to show).

### The billboards (`0x761B00`)

The common draw of particles, called with the device, the matrix, a flags word, the ramps, the atlas's grid `G`, a layer for trails (0 for none), a size factor, a byte `b` and a byte `c`:

- States first (`0x643430`, docs/re/drawing.md): the depth test on (`1`), the depth write off (`0x100` called with 0; with 1 it is on, "The stargates"), the lighting off (`0x20`), the blending on (`4`), the linear filter (`0x800`: the texture stages 0 and 1's magnifying and minifying filters linear and no mip filter set, `0x643470`), the source factor `ONE` with the flag `0x10` else `SRCALPHA` (`8`), the destination `ONE` with the flag `0x01` else `INVSRCALPHA` (`0x10`).
- Each living particle becomes a quad of its size times the factor about its position plus the origin, in the plane of the matrix (camera-facing), as two triangles of pre-lit vertices (FVF `0x1E2`, `D3DFVF_LVERTEX`: a position, a diffuse and a specular colour, one pair of coordinates) transformed on the CPU (`0x6545E0`), the world transform the identity, batched into the buffer `+0xBC` and drawn as a triangle list (`DrawPrimitive`, the device's `+0x64`).
  The quad's corners are `(±s, ±s, 0)` for the half side `s`; with the flag `0x04` they turn about `z` by the particle's angle (`0x653790`, a rotation about `z`, times the matrix, `0x653B30`); the matrix's first three rows then take them into the frame and the particle's place plus the origin moves them (`0x6545E0`, a row vector times the matrix).
  So the matrix that a draw is given faces the quads to the camera, and the identity (`0x653710`, which the blood splashes' draw passes instead) lays them in the frame's horizontal plane, flat on the ground.
  The camera's matrix (`sdk_DXDISPLAY + 0x250`), which the billboards take whole on the stack after the device, is the view's rotation in its first three rows: (1, 0, 0), (0, −0.447, 0.894) and (0, −0.894, −0.447), unit rows, the screen's right, its up and the line of sight away from the viewer (**seen**, at the zoom 1: docs/re/evidence/effects.md, "The camera's matrix read at the billboards").
  Its fourth row is the hero's place in the frame moved 1,200 along the frame's `y` and 600 up, following him cell by cell (**seen**, the same entry; **hypothesis**: the eye, which stands so from the point it looks at, docs/re/drawing.md, "The models' shadows").
  In a fight of the Seraphim's 1071 some nine in ten of the billboards' calls took the identity instead (**seen**, the same entry).
  So a quad's half side is its particle's size times the factor in the models' units, unscaled, some 1.92 pixels a unit at the zoom 1 (docs/re/drawing.md): a spark of the size 3 is some 11.5 pixels across.
  **Seen**: docs/re/evidence/effects.md, "The billboards' light measured on a grid of the level-up's sparks".
  So the blend adds the product of the texel's and the colour's values as they are, the linear filter of a texture of one level keeps the texture's mean on the smallest quads, and a quad's side is twice its size at 1.92 pixels a unit: a lone spark's light grows with its area alone, the size 0.5's quads of 1.9 pixels a side alone showing less, 0.72 to 0.81 of it.
- **The quad's texture**: for the grid 1 the draw writes the template at `+0xC0` … `+0x13F` (`0x761C6F` to `0x761D6C`), which gives the corner `(−s, −s)` the texture's `(u, v)` `(0, 1)`, `(−s, +s)` `(0, 0)`, `(+s, −s)` `(1, 1)` and `(+s, +s)` `(1, 0)`, drawn as the triangles of the corners 0, 1, 2 and 2, 1, 3; a grid's frame takes the same corners of its square, its column's left at `−s` along `x` and its row's bottom at `−s` along `y`.
  So the texture's `u` runs along the quad's `x` and its `v` against its `y`.
  In the camera's matrix the quad's `y` is the screen's up, and the texture stands upright, its top row up.
  In the identity the quad's `y` is the frame's toward the viewer, and the texture lies with its top row toward the viewer: the screen shows it upside down, its mirror image across the screen's horizontal, which no turn of the quad undoes.
- **The quad's turn** (the flag `0x04`; **confirmed** by code): `0x653790` of the angle `a` is the matrix of the rows `(cos a, −sin a, 0)` and `(sin a, cos a, 0)`, which takes the row vector `(x, y)` to `(x·cos a + y·sin a, −x·sin a + y·cos a)`, and `0x653B30(out, A, B)` is the product `A·B`, so that each corner is turned by it before the draw's matrix takes it: the quad's `x` toward its `−y` as `a` grows.
  In the camera's matrix a growing angle so turns the quad clockwise on the screen, its `x` from the screen's right toward its foot; in the identity its `x` turns from the screen's right toward the far side, anticlockwise as seen from above.
- The flags word:
  - `0x01` the destination `ONE`, `0x10` the source `ONE`;
  - `0x02` the four corners' colours (the ramp's first four words) with the alpha of the life;
  - `0x08` the colour of the ramp, the particle's layer's at its life;
  - `0x20` the particle's own colour with the alpha of the life;
  - none of the three: the four corners' colours as they are;
  - the life's alpha of `0x02` and `0x20` is ORed into the colour's own alpha, not put in its place (**confirmed** by code and **seen**, "The plants' healing (851)" below): each path truncates the life (`0x84A1F4`), shifts it into the top byte and ORs it with the colour's word (`0x7622DF`–`0x76231A` with the four corners' words, `0x76232A`–`0x76234C` with the particle's `+0x34`);
    so a colour whose alpha byte is `0xFF` is drawn opaque at every life, one whose alpha byte is 0 takes the life as its alpha, and any other the OR of the two bytes;
    which classes' colours hold which alpha is read class by class in "The classes' alphas" below.
  - `0x04` the quad turned by the particle's angle;
  - `0x40` the corners' colours (`0x02`, or none of the three) and the ramp's (`0x08`) multiplied by the tint `+0xA0` (the light at the object, so the effect darkens by night), unless the tint is white;
    never the particle's own colour of `0x20`, which `0x76232A`–`0x76234C` write into the quad's four vertices as it is, the tint not read on that path (**seen** too, below): the flags `0x64` and `0x164` are drawn untinted whatever their `0x40`;
    the corners' words that the tint multiplies (`0x761D78`–`0x761EB5`) keep no alpha byte, so that under `0x02` with a tint other than white the life alone is their alpha (**confirmed** by code; no class of `0x02` with `0x40` read below has a corners' alpha other than 0, so it changes nothing that is drawn);
  - `0x80` the quad standing on its foot, from 0 to twice the size up, instead of centred;
  - `0x100` the atlas's frame from the particle's byte `+0x3C`, else from its age, `⌊(255 − life) · G²/256⌋`, so that a particle plays the atlas's `G × G` frames once over its life.
- With `G` above 1 the texture is a grid of `G × G` frames and each quad takes its frame's square.
- When the system last emitted with two layers (`+0xA8` 2, or the byte `c`), the batch is drawn and the destination factor switched at each change of layer: the layer 0 additive (`ONE`) where the byte `b` is 0, the others by the alpha (`INVSRCALPHA`); where `b` is 1 the other way about, the layer 0 by the alpha and the others added (`0x761FD9`…`0x762005`, the Dwarf's guns' fires).
  So a fire's flames add to the frame and its smoke covers it.
  The last layer drawn (`0x761F87`–`0x76200C`) starts at −1, so that the first living particle sets its layer's factor too, nothing being batched yet; at each living particle whose layer differs from the one before it the vertices batched so far are drawn (`DrawPrimitive`, the device's `+0x64`) and the factor set anew, and the rest is drawn after the last particle.
  So the two layers are never drawn one after the other: each run of consecutive slots of one layer is a draw of its own blend, in the array's order, and a system of `n` particles whose layers fall at random makes about `2·p·(1 − p)·n` draws, `p` the share of one layer.
- The particles are drawn in their slots' order, not sorted; the depth test against the models and the depth buffer's other contents is their only order inside the system.
- A trail's layer, when given (the fourth argument, tested at `0x7623D8`), draws each particle again as shrinking copies back along its velocity (0 in the classes read here).

**The classes' alphas** (**confirmed** by code: each class's start, the words it gives its corners or its emission block, and its flags to `0x761B00`; **seen** where marked).
The block's colour (`+0x50`) and its spread (`+0x54`) are rolled byte by byte, the alpha too, and ORed back unclamped ("The emission"), so that a block's alpha of `0xFF` with a spread's alpha of 0 stays `0xFF` in every particle.

| Class | FX type | Flags | Its colour's words | Drawn |
|---|---|---|---|---|
| The choir's wisps ("The choir") | 1011 | `0x02` | the corners `0xFF000000` | opaque black at every life, laid over by their alpha (**seen**) |
| The thrown balls' glows ("The thrown balls") | 867 | `0x03` | the corners `0xFF80F0FF` (1049, 1050), `0xFFA0A0A0` (1051), `0xFF20FF20` (1052), `0xFFC0C0C0` (1053), `0xFFFFFFFF` (the spell 53) | their whole colour at every life, added by their alpha (**seen** for 1052) |
| The creatures' spit's blobs ("The creatures' spit") | 880 | `0x164` | the block `0xFF2E8500` ± `0x302000`, the crab queen's `0xFFE07070` ± `0x1E2020` (`0x77B7F7`, `0x77B875`) | opaque at every life, laid over by their alpha, untinted (**seen** by night) |
| The eiterblume's blobs (the catalogue) | 1170 | `0x164` | the block `0xFF2E8500` ± `0x302000` (`0x7C2635`) | opaque at every life, untinted |
| The butterflies' swarms ("The butterflies: `cParticleSystem_butterfly`") | 873 | `0x20` | the block `0xFF808080` ± `0x7F7F7F` (`0x79B7F5`, `0x79B7FF`) | opaque at every life, laid over by their alpha |
| The plants' healing's butterflies ("The Wood Elf's sights") | 851 | `0x20` | the block `0xFF808080` ± `0x7F7F7F` (`0x79C2EE`, `0x79C2F8`) | opaque at every life, laid over by their alpha (**seen**) |
| The whirlwind's dust ("The whirlwind and the fire bolt") | 831 | `0x64` | the ground's colour with its alpha cleared (`0x78A17F`), the spread `0x101010` | the life its alpha, laid over by it, untinted (**seen** by night) |
| The bleed's droplets ("The bleed and the parade") | 772 | `0x06` | the corners the blood colour, its alpha 0 | the life its alpha, untinted |
| The body parts' trail ("The body parts") | 800 | `0x46` | the corners the set's colour, its alpha 0 | the life its alpha, tinted |
| The smokes 1 to 3 ("The fires and smokes") | 771, 810, 811 | `0x146` | the corners `0x00E0E0E0` | the life its alpha, tinted |
| The geyser (the same) | 879 | `0x46` | the corners `0x00D0D4E4` | the life its alpha, tinted |
| The cloud (the catalogue) | 809 | `0x46` | the corners of an alpha 0 | the life its alpha, tinted |
| The undead's smoke, the variant 1 ("The undead's effects") | 781 | `0x106` | the corners 0 | the life its alpha, black |
| The blast's flames ("The Dwarf's mines") | 794 | `0x07` | the corners white of an alpha 0 | the life its alpha, added by it |
| The arrows' fire and poison ("The arrows' elements") | 796, 808 | `0x03` | the corners `0x00FF8844`, `0x0044FF44` | the life its alpha, added by it |
| The sword's worms ("The unique weapons' effects") | 858 | `0x03` | the ramp's first words (255, 68, 68) of an alpha 0 | the life its alpha, added by it |
| The force of hell ("The force of hell") | 1173 | `0x03` | the corners (255, 170, 101) of an alpha 0 | the life its alpha, added by it |
| The souls ("The souls") | 780 | `0x13` | the corners `0x00A0FFB0` | added whole: no alpha is read |
| The casts' sights of the styles 5 to 9, 12 and 24 ("The casts' sights") | 791 | `0x31`, `0x13` | their own colours or their corners | added whole: no alpha is read |
| The Wood Elf's arrows' trail ("The Wood Elf's arrows' sights") | 807 | `0x31` | each glow's own colour | added whole: no alpha is read |

So the six classes of an alpha byte `0xFF` (the choir, the thrown balls, the spit, the eiterblume and the two kinds of butterflies) never fade by their life: their particles thin by their size alone.
**Seen**: docs/re/evidence/effects.md, "The billboards' colours probed at their join".

### The other primitives

- **A glow** (`0x762E10`): one camera-facing quad of a half side `s` at the system's position or one of its points plus an offset, of one colour, the depth test as asked, the destination always `ONE`; its texture by a style, the source `ONE` but for the style 3: 0 `PARTICLE_FLARE02`, 1 `GLOW04`, 2 `GLOW05`, 3 `GLOW01` (the source `SRCALPHA`), 4 `SPARK07`, 5 `GLOW03`, 6 `GLOW06`, 7 `GLOW07`, 8 `FLARE04`, 9 `GLOW08`, `0xFE` and `0xFF` the texture already set with `SRCALPHA` or `ONE`.
  41 classes use it.
- **A flat quad** (`0x7631E0`): a square of half side `s` in the horizontal plane at the system's position, turned by an angle, of a texture and a colour, a frame of a grid, the source `ONE` or `SRCALPHA` and the destination `ONE` or `INVSRCALPHA` as asked: the magic circles, the ground symbols, the puddles, the decals (50 classes).
  Its corners and its turn (**confirmed** by code): for the grid 1, `(−s, −s)` takes the texture's `(u, v)` `(0, 0)`, `(+s, −s)` `(1, 0)`, `(−s, +s)` `(0, 1)` and `(+s, +s)` `(1, 1)`, so that the texture lies as the screen shows it, its top row on the far side, where the billboards in the identity lay it mirrored ("The billboards" above).
  Its angle, where it is not 0, is `0x653790`'s matrix with the system's position as its last row, set as the world's transform (the device's `+0x2C` with 1) before the strip is drawn, so that it turns the square as the billboards' flag `0x04` turns theirs: its `x` toward its `−y` as the angle grows, anticlockwise as seen from above.
  For a grid of more than one frame the corner `(+s, −s)` takes its frame's `(u, v)` of the left column and the bottom row and `(−s, +s)` of the right column and the top row (`0x7633D7` to `0x763442`), the frame turned a half turn against the grid 1's texture (**confirmed** by code).
  Its arguments, `this` the system and eleven on the stack that it takes off as it returns (`ret 0x2C`): the device, the texture, the half side, the colour, the angle (0 for none), a pointer to an offset, the depth test, a byte for the source (`ONE` where it is not 0, else `SRCALPHA`), a flag for the destination, the frame and the grid `G` (**confirmed** by code).
  **The grids passed** (**confirmed** by code: the eleven arguments of each of the 85 calls of `0x7631E0`, in some 50 draws): two calls pass a grid of more than one frame, both 4, and every other the grid 1.
  - The small fire's burnt ground (878, `cParticleSystem_smallfire`, its draw `0x79F7D0`, the call `0x79F893`, the grid pushed at `0x79F86A`): `FX_GROUNDSTEP`'s 4 × 4 frames (512 × 512), the frame its number's low four bits, the angle π (`0x79F883`), the half side 50, white, the source `SRCALPHA` of an opaque texture, the destination `ONE`, the depth tested ("The steps' small fire (878, `cParticleSystem_smallfire`)" below).
    The angle's half turn and the grid's undo each other, so that each frame lies as the grid 1's texture does: its `u` along the frame's `x`, its top row on the far side.
  - The rune trap's runes (890, `cParticleSystem_trap01`, its virtual table `0x8986EC`, its draw `0x7A19F0`, the call `0x7A1A90`, the grid pushed at `0x7A1A56`): `FX_RUNES01` in a grid of 4.
    No script makes the type 890 ("The scripts' traps").
- **A mark's square** (`0x763CB0`; its one caller the draw of 779, `0x76DB40`, at `0x76DB91`): a square of the half side `h` flat in the horizontal plane at the system's position, one colour on its four corners, of a texture on the stage 0 where one is given, drawn as a strip of four pre-lit vertices (FVF `0x1E2`, `DrawPrimitive` of a strip, the device's `+0x64`).
  Its corners are `(h, −h)`, `(h, h)`, `(−h, −h)` and `(−h, h)` at the texture's `(0, 1)`, `(0, 0)`, `(1, 1)` and `(1, 0)`: the texture's `u` runs against the square's `x` and its `v` against its `y`.
  Its world transform is `0x653790`'s turn by its angle, or the identity (`0x653710`) at the angle 0, with the system's position as its last row (the device's `+0x2C` with 1).
  Its states (`0x643430`): the depth test on, the depth write off, the lighting off, the blending on, laid over by its alpha (`SRCALPHA`, `INVSRCALPHA`), the linear filter.
  The draw of 779 hands it the texture `+0x20B8` (none drawn where the name finds none, `0x65ED90`), the half side `+0x20AC`, the angle `+0x20B0` and the colour `⌊255·α⌋ << 24 | c`, `α` the mark's `+0x20A8` and `c` the system's tint `+0xA0`, the light's colour at the object ("Each frame").
  So a mark is the light's colour at its alpha, laid over by it ("A soul's mark (779)").
- **A ring** (`0x763530`): a band of `n` segments between two radii, flat or stood up (turned a quarter about x), of a texture, additive or blended (7 classes: the explosions, the shock waves of the Gladiator's hits, the rings of poison).
- **A helix** (`0x762C30`): two strips of 50 segments turning about the axis, additive (3 classes).
- Others draw their own geometry (`DrawPrimitive` directly, 50 classes), Granny models (`cGranny::render`, 16 uses: the bubble trap's bushes, the demons' illusions; the killer plants' class draws none, "The thorns' plants"), and a few further helpers (`0x768600` and `0x768790` a beat of a second, `0x7638E0` the rings of runes ("The tentacles"); `0x762650` the streaks' ribbon, "The arts' streaks").

### The effects' models' shadows

**Confirmed** by code; not seen.
- Six classes draw a model's shadow (`cGranny::renderShadow`, `0x406FF0`) right before the model: the demon fire's inner sphere (`0x7B2DF0`, `0x7B2F7D`), the hell disk (`0x7ADBC0`, `0x7ADC84`), the bubble's bush (`0x798030`, `0x79817A`), the rings' and fan's spikes (`0x7C02B0`, `0x7C03E3`; `0x7C0AC0`, `0x7C0BF3`) and the temple door's six spikes (`0x7C45C0`, `0x7C46FD`).
  The demon fire's inner sphere, the hell disk and the bubble's bush never test `DETAILLEVEL` (`0x182EE78`) — neither in their draws, nor in `cObjectFX::render` (`0x5A9C50`), `0x7CB770`, or `0x406FF0` — so they draw their shadows at every detail (0, 1 and 2) with no shadow dots.
  The three spike classes test `DETAILLEVEL == 2` (`0x7C03A3`, `0x7C0BB3`, `0x7C46C8`) and draw their shadows at detail 2 alone.
  Each call sets the model's own matrix first (`0x4021D0`) and turns the bounds' test on (the last argument 1).
- Each passes as the shadow's height `s` its system's height (`+0x10`) less its height over the ground (`+0xA4`), which the update sets just before the draw to that same height less the ground's under the object's place (`0x5A9A6D`–`0x5A9A9B`: `0x4EB6F0` of the system's position less `0x636310` of the object's `+0x18`): so `s` is the ground's height under the object, whatever the height its model flies at.
- The shadow's matrix (docs/re/drawing.md, "The models' shadows") flattens every vertex onto the plane of that height and moves it by half its height over the plane along the models' `x` and against their `y`: the demon fire's sphere, 45 over its point, casts 22.5 units right and 22.5 away from the viewer, some 43 pixels right of the point under it and 19 up at zoom 1; the hell disk and the bubble cast on the ground under them as they fly, shifted by half their height; a spike, standing on the ground, from its foot.
- One more call of `0x406FF0` (`0x41F889`) is the weather's fliers', at every detail (docs/re/drawing.md, "A flyer's shadow").

### What the textures are

The particles' textures are `texture.pak`'s `PARTICLE_*.TGA` and `FX_*.TGA` (63 `PARTICLE_*`, its records 14865 to 14927).
Two kinds, by their pixels: white with an alpha mask, tinted by the vertices' colour and blended by alpha (`PARTICLE_FIRE03` 128², `SMOKE03` 256² of 2 × 2 frames, `WATER01`, `GLOW01` 16² of alpha up to 153, `BUTTERFLY01` 128² of 8 × 8 frames of 16², grey wings), and colour on black, opaque, drawn additively (`PARTICLE_FIRE01` 256², a 4 × 4 flip-book of a burst of flame, `GLOW03` 64², `MULTI02` 256², `SPARK06`).

## Lights

- An FX object gives light through its system: its draw (`0x5A9C50`) adds to the frame's table of lights (`0x41B200`, docs/re/daynight.md) the object's world place with the system's radius `+0x9C`, at each frame it is drawn, where the radius is above 0.
  The place is the object's `+0x1C`, `+0x20` on the ground at the height 0 (`0x5AA26E`, `0x41B200` into `0x622620`), whatever the height its system draws at; the table takes it by night or in a dungeon alone, of a radius above 10.
  The draw (`0x5A9C50`, the virtual `+0x14` of `cObjectFX`'s table `0x89199C`) is reached from the draw lists alone, and adds the light at `0x5AA27E`.
  So an object on a storey that its building's state hides gives no light: the lists take a building's floor objects only for the state's layer, an open building's every floor (docs/re/drawing.md, "Buildings: masks and layers"), and the table is filled anew each frame as they draw (docs/re/daynight.md, "The light").
  The radii the classes' starts set: the fires 280, 370 and 530 (variants 10, 11, 12) and the fire smokes alike (4, 5, 6), the magic fire 230, a weapon's glow (776) 250, the fireball (778) 200, the burning bone 150, the dwarf's magic 350 or 400, the gates and the spells others (the catalogue).
- The draw lists' path for an object of the type flag `2` (`0x631358`) adds a light only for a creature (a cast to `cCreature`, then `0x54A7B0`), so the items table's radius of an FX type (`+0x32` with the flag `0x20000`) gives no light.
  The 31 FX-type records placed in `Static.PAK` cell chains (types 778, 799 and 897 to 899) all carry bit `0x10` of `0x290` and are skipped by `0x62AE90`, so none reaches `0x41B170` (**confirmed** on code and `Static.PAK`).
- The torch's flame gives none of its own: the torch's light is the hero's rule (docs/re/daynight.md: 300 in a dungeon, half as much again outside, from the types `0x1600` and `0x1601` in the creature's objects).

### The systems' Direct3D lights

**Confirmed** by code unless marked otherwise.

- The light manager `cDX7LightMgr` is one object at `0xCD7A78`, which `0x642880` returns, making it at its first call; its set-up `0x642910` runs at the start.
  `0x642B90` (a place or a direction, a colour, a kind, a priority) makes a light in its first free slot, else in the slot of the lowest priority where the new one's is at least as high, else none (the handle 0); it sets it on the device (`SetLight`) and turns it on (`LightEnable`).
  It returns the light's handle: the manager's running number (`+0x0C`, from 1), kept in the slot's `+0x68`.
  The light whose slot it so takes stays out: `0x642B90` turns it off, and that light's system's later moves by its old handle find no slot.
- The kind 2, which every system passes, is a point light: its diffuse and specular the colour, its ambient black, its range 200 and its attenuations (1, 0, 0.000125) set by the manager, so every system's light falls as `1 / (1 + 0.000125 d²)` within 200 of it, a sixth at its edge.
  The kind 1 is the world view's directional light (`0x624825`): white, its ambient 0.3 of its colour, the priority 4, recoloured before the models' draws (`0x642FD0`, the light at the model, docs/re/drawing.md, "The models' light"); a system's light, of the priority 1 or 2, never takes its slot.
- The device's lights are as many as its count with hardware transform and lighting (`D3DDEVCAPS_HWTRANSFORMANDLIGHT`, the display's `+0x358`), else 4; the default material diffuse 1, ambient 0.7, specular 1 of the power 30.
  **Seen**: the device had 8 lights (the manager's `+0x04`, at `0x642B90` while the thorns made theirs), the world view's among them, so that at most seven systems' lights shine at once (docs/re/evidence/effects.md, "The light manager's slots probed").
  The default material is the manager's `+0x10`, which its set-up hands the device (`SetMaterial`, the device's `+0x40`).
  The set-up fills four more: `+0x54` red, `+0x98` blue and `+0xDC` yellow (each the diffuse 1 and the ambient 0.7 of its colour), and `+0x120` of the diffuse and the ambient (0.6, 0.6, 0.3), which the overlay's state 11 sets for its model ("The light strikes"); each of the specular 1 and the power 30.
- A system makes its light in its constructor at the world's origin, moves it at its draw (`0x642EF0`, or `0x642DF0` with a new colour), and takes it off in the base's destructor (`0x642D90`, `0x761A67`); it never fades with the system.
  So, once on, it lights every model within 200 of it in its colour in the fixed function's sum, the sprites and the ground, which the game draws unlit, untouched.

| Class | FX type | Colour | Priority | Where, and what changes |
|---|---|---|---|---|
| firestrike, the fireball | 778 | (1, 0.8, 0.4) | 2 | at its place |
| torchsmoke, the torches' flames | 787 | (1, 1, 0) | 2 | at its place |
| groundPoison | 792 | (0.3, 1, 0.3) | 2 | at its place |
| lightningStrike | 798 | (0.8, 0.8, 1.0) | 2 | at its place |
| freeze, the chain lightning | 799 | (0.7, 0.7, 1.0) | 2 | made only for its event's `+0x3C` 0, the first bolt (`0x77DE80`) |
| holylight | 804 | (0.8, 0.8, 1.0) | 2 | at its place |
| sera_sm_cast | 844 | (0.7, 0.7, 1.0) | 1 | made for 1018 alone, once its delay is over (`0x790680`) |
| highspeed | 846 | (0.2, 1, 0.2) | 1 | at its place |
| killerplants, the thorns' plants | 848 | (0.25, 1, 0.25) a hero's, (0.25, 0.25, 1) another's | 1 | at its place (`0x799640`) |
| plantcage | 849 | as 848's | 1 | at its event's point ± 50 along x and y at random |
| lostsouls | 850 | (0.2, 1, 0.2) | 1 | at its place |
| beherrschung | 857 | (1, 0.28, 0.28) | 2 | at its orbiting glow |
| vamp_sm_cast | 863 | (0.8, 0.8, 1.0) | 1 | moved for 1022 and 1023 alone, to its glow's point; else at the origin |
| freeze_impact | 872 | (0.7, 0.7, 1.0) | 2 | at its place |
| trap03_laser | 895 | (0.7, 0.7, 1.0) | 2 | only for its event's `+0x3C` 0 |
| flyingskull | 905 | (1, 0.8, 0.1) | 1 | at its place while it flies, then where it stopped |
| laserbeam_impact | 909 | (1, 0.8, 0.2) | 2 | at its place |
| bigdemondeath | 919 | (0.8, 0.8, 1.0) | 2 | at its place |
| shaddar_slave | 921 | (1, 0.8, 0.7) | 1 | at its place |
| shaddar_magic, the fire bolt | 922 | (1, 0.8, 0.4) | 1 | at its place |
| helldisk | 1005 | (1, 0.4, 0.2) | 1 | at its place |
| demonform | 1014 | by its variant: (0.5, 0.7, 1), (0.4, 1, 0.5), (1, 0.7, 0.4), (1, 1, 1) | 1 | at the first of its orbiting points |
| demonfire | 1015 | (1, 0.4, 0.2) | 1 | 45 + 3 sin(1.17 t) over its place |
| dwarf_flamethrower, dwarf_shoot, dwarf_grenade | 1016, 1017, 1018 | (1, 0.8, 0.4) | 2 | at the muzzle each frame, the flamethrower's off as its last flame dies, the shots' as their emission ends (their delay `+0x20A4` is always 0; no world light) |
| panzer | 1021 | (0.15 + 0.35(1 + c), 0.15 + 0.35(1 − c), 0.137), c = cos(0.5425 t) | 2 | at its place |
| stahl | 1022 | (0.25 + 0.2 c, 0.25 − 0.2 c, 1), c alike | 2 | at its place |
| dwarf_gier | 1155 | 2 sin(5π τ) times (1, 0.5, 0.1), τ a timer of 0.2 s | 1 | each 0.2 s at a new point within (18, 18, 20) of its place less 15 |
| dryad_ghost | 1162 | (0.2, 1, 0.2) | 1 | at its place |
| terrorsprinter | 1167 | (1, 0.1, 1) | 1 | for its event's `+0x38` 0 alone |
| gunfire | 1172 | (1, 1, 1) | 1 | 5 along its shot's way from its place (**hypothesis**) |

**Seen**: a goblin standing in the Wood Elf's thorns has its legs and an arm lit green by the plant's light, about the vine before it (docs/re/evidence/effects.md, "The thorns' light on a goblin").

**The world view's light on the effects' models** (**confirmed** by code; docs/re/drawing.md, "The models' light"): the light of the kind 1 lights every model of the world, from the left, the viewer's side and above, coloured before each object's draw by the world's colour at its place on the ground, its ambient 0.8 of it for an FX object.
The gold arrow (the 856's variant 3, `0x7967B0`) and the ring of frost's iceberg (840, `0x78DD00`) are drawn through `0x405C90` in that light and the light manager's default material, the diffuse 1, the ambient 0.7 and the specular 1 of the power 30: each draw sets its model's matrix (`0x4021D0`) and its texture (`0x401BD0`) and turns the specular on (`0x80`) around it, and nothing else of its own, no material, no light of a system (neither type has one, the table above) and no stage but `MODULATE`.
So by noon each face shows its texel times `min(1, 0.56 + max(N·L, 0))` and the highlight `(N·H)³⁰` over it: the arrow's gold whole on its faces toward the left and the viewer, the icebergs' near white.

## The world's effects

### The fires and smokes: `cParticleSystem_smoke`

One class of 200 particles (constructor `0x76E200`, virtual table `0x8979D0`, start `0x76E980`, update `0x76E2D0`, draw `0x76E600`), its textures `PARTICLE_SMOKE03`, `FIRE03`, `WATER01` and `MULTI02` (fields `+0x2E40`, `+0x2E3C`, `+0x2E44`, `+0x2E48`).
The start keeps the event's variant (`+0x20A8`), sets the clock (`+0x20A0`) to 0 and alive (`+0x20A4`); the update advances the clock, writes the wind, updates the particles over the variant's layers and emits continuously from them; the draw binds the variant's texture and draws the billboards once.
The layers are at `+0x2CAC` (32 bytes each), the emission blocks at `+0x2D0C` (100 bytes each), the ramps at `+0x20AC`, `+0x24AC` and `+0x28AC`.
Distances in the models' units, the intervals at the detail 2 (multiply by 1.5 or 2.2 below), "±" a spread:

| Variant | Types | Texture, flags, grid | Layers (life, size per second) | Emission (buoyancy, size, place, velocity, interval) | Colours | Light |
|---|---|---|---|---|---|---|
| 1 | 771 `FX_HS_SMOKE_S` | `SMOKE03`, `0x146`, 2 × 2 | −300 (0.85 s), +10 | −50, 6 ± 2, ± 2, (0, 0, 1) ± 0.3, spin ± 3, a frame of 4, 0.04 s | `0xE0E0E0`, its alpha the life | 0 |
| 2 | 810 `_M` | `SMOKE03`, `0x146`, 2 × 2 | −120 (2.1 s), +10 | +1.5, 5 ± 2, ± 2, (0, 0, 23) ± 2, spin ± 3, a frame of 4, 0.1 s | as 1 | 0 |
| 3 | 811 `_L` | `SMOKE03`, `0x146`, 2 × 2 | −75 (3.4 s), +8 | +2, 5 ± 2, ± 2, (0, 0, 30) ± 2, spin ± 3, a frame of 4, 0.1 s | as 1 | 0 |
| 4 | 812 `FX_FI_SMOKE_S` | `FIRE03`, `0x0C`, whole | flame −200 (1.275 s), +15; smoke −180 (1.4 s), +10 | flame −35 ± 34, 0.5 ± 0.2, x ± 4, ± 0.2; smoke −35 ± 5, 1.0 ± 0.5, x ± 4, ± 0.3; 0.02 s | flame ramp A; smoke ramp B at 0.5 | 280 |
| 5 | 813 `_M` | as 4 | flame −150 (1.7 s), +17.5; smoke −130 (2 s), +10 | flame −35 ± 34, 0.75 ± 0.35, x ± 9, ± 0.35; smoke −35 ± 5, 2 ± 0.75, x ± 9, ± 0.4; 0.02 s | ramp A; ramp B at 0.77 | 370 |
| 6 | 876 `_L` | as 4 | flame −100 (2.55 s), +20; smoke −80 (3.2 s), +10 | flame −35 ± 34, 1 ± 0.5, x ± 9, ± 0.5; smoke −35 ± 5, 3 ± 1, x ± 9, ± 0.5; 0.02 s | ramp A; ramp B at 1.0 | 530 |
| 7 | 879 `FX_GEYSIR` | `WATER01`, `0x46`, whole | −350 (0.73 s), +15 | +100 (falls), 5 ± 1, ± 1, (0, 0, 40) ± (0, 0, 5), 0.1 s; in a burst (0, 0, 200), life −75, 0.035 s | `0xD0D4E4`, the alpha the life | 0 |
| 8 | 882 `FX_LV_SMOKE_M` | `SMOKE03`, `0x10C`, 2 × 2 | −200, +12 | −35 ± 5, 1 ± 0.75, x ± 5, ± 0.4, spin ± 1, a frame of 4, 0.03 s | ramp B at 0.77 (start at alpha 1) | 0 |
| 9 | 881 `_L` | as 8 | −150, +14 | −35 ± 5, 1.5 ± 1, x ± 20, ± 0.5, spin ± 2, a frame of 4, 0.03 s | ramp B at 1.0 (start at alpha 1) | 0 |
| 10 | 886 `FX_FIRE_L` (radius 40) | `FIRE03`, `0x0C`, whole | flame −200 (1.275 s), +8; smoke −200, +10 | flame −35 ± 34, 0.5 ± 0.2, (x ± 3.5, y ± 1), ± 0.2; smoke −35 ± 5, 1 ± 0.5, same, ± 0.3; 0.02 s | ramp A; ramp C | 280 |
| 11 | 885 (70) | as 10 | flame −160 (1.6 s), +10; smoke −150 (1.7 s), +10 | flame −35 ± 34, 0.75 ± 0.35, x ± 7, ± 0.35; smoke −35 ± 5, 2 ± 0.75, x ± 7, ± 0.4; 0.02 s | ramp A; ramp C | 370 |
| 12 | 884 (100) | as 10 | flame −100 (2.55 s), +12; smoke −100, +12 | flame −35 ± 34, 1 ± 0.5, x ± 9, ± 0.5; smoke −35 ± 5, 3 ± 1, x ± 9, ± 0.5; 0.02 s | ramp A; ramp C | 530 |
| 13 | 904 `FX_FIRE_MAGIC` | `MULTI02`, `0x11D`, 2 × 2, a frame per layer (`0xFF`): the specks, the cloud, the star | specks −180 (1.42 s), +11; cloud −256 (1 s), +1; star −768 (0.33 s), 0 | specks −35 ± 5, 5, spin ± 1.5, the velocity ± (4, 4, 0), 0.0265 s; cloud −70, 5, the velocity ± (4, 4, 0), 0.06545 s; star 0, 8 ± 0.5, the velocity ± (2, 2, 2), 0.02222 s; every one turned π ± π, no spread of the place; the second and third blocks' offset (0, 0, 20) read by a first particle of theirs alone | specks from (255, 255, 255) over 20 entries to (255, 205, 248), over 82 to (254, 12, 223), over 65 to (39, 137, 162), over 89 to black; cloud from (255, 184, 97) over 166 to (90, 52, 253), over 90 to black; star from (247, 167, 245) over 110 to (172, 9, 142), over 146 to black (out of 256) | 230 |

- Ramp A, the flame: from (254, 243, 131) at an alpha of 90 to (254, 80, 40) opaque over 22 entries, to (232, 67, 20) at 229 over 29, to black at 139 over 85, to transparent black over 120.
- Ramp B, the fire smoke: from a grey of 60 at an alpha of 0 to a grey of 33 at the variant's alpha over 110 entries, to transparent black over 146.
- Ramp C, the fire's smoke: from a grey of 159 at an alpha of 0 to a grey of 133 at 80 over 110, to a grey of 100 at 0 over 146.
- The flags `0x0C` with two layers draw the flames additively by their alpha (`SRCALPHA`, `ONE`) and the smoke by its alpha (`SRCALPHA`, `INVSRCALPHA`), turned, coloured by the ramps, not tinted: a fire keeps its colour by night.
  The flags `0x146` (the chimney smokes) tint by the light at the object; `0x10C` (the lava smokes) lay their ramp's colour over by its alpha, untinted (neither `0x01` nor `0x10`, "The billboards"); `0x11D` adds all.
  The chimney smokes' corners (`0x00E0E0E0`) and the geyser's (`0x00D0D4E4`) hold the alpha byte 0, so the life alone is their alpha (**confirmed** by code; "The classes' alphas").
- Every flame and smoke particle rises by its own buoyancy (−35 ± 34 for a flame, a rise of up to 69 units a second gained each second) and drifts with the wind; its quad grows over its life by its layer's rate, the variant 6's flame from about one unit to some 52 of half side (`1 + 20·2.55`) and the variant 12's smoke to some 34 (`3 + 12·2.55`).
- The variants 5 and 6 set the system flag `0x400`, so that the fire smokes of those sizes burn the creatures in them (`FX_FI_SMOKE_M` 10 and `_L` 20 of the first two kinds, docs/re/arts.md); the fires 884 to 886 and the small fire smoke do not.
  **Confirmed** by code unless marked otherwise: the flag is set at `0x76F208` and `0x76F4F0` (the start's jump table `0x770638`), and the geyser 879 sets it only for its burst's second (`0x76E4AD`).
  Each frame the object's update gathers its targets (`0x5A6680`, `0x5AB490`) and calls its hits (`0x5ABD80`, its cases `0x32D` for 813, `0x36C` for 876 and `0x36F` for 879) only where it found one; with no caster (`+0x54` 0) it tests no hostility (the jump at `0x5AB80F` skips `0x548F30`), so that the hero, the peaceful creatures, the followers and the hostile ones are all struck: the living creatures that take the event 5 on its floor (`0x5FF7C0`), `dx² + dy² < (s + 50)²` from the object's own point (its `+0x1C`, `+0x20`, the record's `0x20`), `s` the target's size (`items.pak +0x14`, 50 where 0, `0x428CE0`), so 100 for a hero.
  Where its cooldown (`+0x11C`) is 0 it sets it to 1 and sends each the event 5 (`0x51CB00`) from the attacker's id 0: 10 and 10 physical and fire for 813, 20 and 20 for 876, 100 and 100 for 879; the cooldown runs down by the frames to 0 (`0x5A9A10`–`0x5A9A40`), one for all it strikes, so that one who steps into it is struck at once and then once a second while anything stays in reach; no effect and no object, the blood and the red numbers alone.
  The resolution takes it, a strike of fixed damages from no creature, by its branch of the fixed damages (`0x56B93B` to `0x56C156`, before its test of an attacker at `0x56B941`; docs/re/fight.md, "A strike's resolution").
  The hero and a creature alike are struck by the words as they are, unweighed by the difficulty's `ProzAW`, `ProzDmg` and `ProzRes`, against the struck one's resistances as its record gives them: the exponent 1, no factor of the levels and no cap, each kind `d²/(d + r)`, the sum rounded half up.
  **Seen** on silver: a goblin warrior of level 10 in the smoke 813 of 3554,2481 took 9 a second, the words 10 and 10 against its resistances 13.11 and 12.71, not times `ProzRes` 2.5 (docs/re/evidence/fight.md, "A fixed strike on silver and a caster's on bronze").
  **Seen**: docs/re/evidence/effects.md, "The fires at the Daemon's cemetery gate".
- The geyser's update (`0x76E3E8`) keeps a timer (`+0x2E38`) of 3 to 20 s at its start (**estimate** for the roll), which below 0 takes `rand()/32767·70 + 30`, 30 to 100 s, anew.
  While it is between 0 and 1 s, the last second of each rest, the jet bursts upward at 200 with the flag `0x400` (its hit of 100), its particles living longer (the life's rate −75), every 0.035 s at the detail 2.
  The first geyser to burst while the latch that every geyser shares (`0x17EEBC8`) is open plays once the sample 211 or 212 (one in two) at it, at a rate's factor of 0.4 to 0.6, so 0.9 to 1.1 times the sample's rate (`0x76E521`, `0x76E570`; `playSFX`'s third argument, **confirmed** by code), and closes the latch until a geyser's rest starts again.
- The variant 13 emits through `0x764760` with its three blocks (`0x76E2D0`), the system every 0.0265 s, each particle of a block by its share of their rates (0.38, 0.16, 0.46); all are added whole (`ONE`, `ONE`), the three layers in one batch.
  **Seen**: docs/re/evidence/effects.md, "The braziers about the altar of 97,60".
- **Seen** at the four braziers about the cell (3239, 2532) of 50,39 by noon: on each bowl a small flame of about 20 pixels at the zoom 1, a yellow core and an orange top under a faint grey smoke, 239 of its pixels of red above 200 and green above 150, its brightest (255, 255, 157) (docs/re/evidence/effects.md, "The braziers of 50,39 by noon and by night").
  **Seen** by night: the flame keeps its yellow and orange while the scene darkens, its smoke lighter than the ground about it (docs/re/evidence/effects.md, "The braziers of 50,39 by noon and by night").

### The torches' flames: `cParticleSystem_torchsmoke`

787 `FX_TORCHSMOKE`, 200 particles (constructor `0x774F00`, start `0x7752B0`, update `0x774FE0`, draw `0x775050`), made and ended by the torch's `cWeapon3D` (above), following the torch's bone 15 `weapon_fx01` at each frame (system flags `0x204`).
Its frame's origin is the holder's place on the ground (the flag `4`), so that its flames ride with the holder and trail only the bone's swing about it.

- One layer: the life −800 a second (0.32 s), no growth.
- One block: a size of 7, a random angle, the velocity (0, 0, 50) ± 10 on each axis, the place ± 1.5 on each axis, every 0.03 s.
- The draw: `PARTICLE_FIRE01` as a 4 × 4 flip-book, the flags `0x15` (additive `ONE`, `ONE`, turned), white: each flame plays the sixteen frames of a burst over its 0.32 s while it rises 16 units; then a glow of style 3 (`GLOW01`, `SRCALPHA`, `ONE`) of a half side of 20, the colour (255, 234, 59) at an alpha of 128, at the bone.
- The start plays the sample 219, `TORCHFIRE_LOOP`, at the torch, looping, its handle kept at `+0xB0` and stopped with the system, at the place's factor 0.4 (`0x7753CB`): as loud as any sample at the torch, and silent from 360 pixels at the zoom 1 (docs/re/sound.md, "A sound's place"; **confirmed** by code).
- An end sent by the off switch (`+0x20A8` 1) stops the emission; the system dies when its last flame does.
- Its Direct3D light on the models is the table's ("The systems' Direct3D lights": (1, 1, 0)); the light about its holder by night is the hero's and the guards' rule (docs/re/daynight.md).
- **Seen**: docs/re/evidence/effects.md, "The Seraphim's torches by night".

**Seen**: docs/re/evidence/effects.md, "The garrison guard's torch at 52,39 by night".

The world's wall torches and fire pits are statics (`DUN_torch1` to `4`, `TORCH001`, `Firepit 1`, `firepit002` to `5`, `FIREPIT06`, `3S_FIRE`, `UW_FIRE_01`, `02`: type 9 sprites); their flames are the scripts' FX objects placed with them (`FX_FIRE_L`, `FX_FI_SMOKE_S`, at their heights `0x7E`; **hypothesis** for which goes with which).

### The butterflies: `cParticleSystem_butterfly`

873 `FX_BUTTERFLY`, eight particles (constructor `0x79AF80`, virtual table `0x8984DC`, start `0x79B730`, update `0x79B020`, draw `0x79B3E0`), its textures `PARTICLE_BUTTERFLY01` (`+0x2144`) and `PARTICLE_GLOW03` (`+0x2148`).

- **The event** (kind `0x61`, `0x5A3B0E`): the object takes a random direction in the plane (`+0x78`, `+0x7C`; each part uniform in −1 to 1, normalised) and a turn rate of 0 to 0.3 radians a second (`+0x8C`); the event's `+0x38` of 1 (one swarm in 31, docs/re/weather.md) sets the object's `+0x48` bit 4 and the system's glow (`+0x2140`).
- **The start**: a swarm of `3 + rand % 4` butterflies (3 to 6, `+0x213C`), the system flag `0x8000`, a speed `+0x98` of `⌊20 · (1 + U)⌋` (20 to 40) units a second, no light; one block: a size of 4, the place 20 units up ± (5, 5, 12), the colour grey 128 with a spread of 127 on each channel (a random colour each), a burst of all of them.
- **The swarm wanders** (the update's flag `0x8000`, `0x5A8885` …): at each tick the system's position moves by the speed along the direction in the effects' frame ("Their flight"), and the direction turns by the turn rate times the frame's time.
  Where the new cell is of a low nibble that stops it (3 and 5 to 10, `0x636D70`) or may not be walked on unless an arrow flies over it (`0x636D20`), the swarm goes back to where it was, the direction turns back (by π) and the turn rate takes a new 0 to 0.2.
  `0x636D20` passes a cell that `0x636C10` passes (docs/re/movement.md, "Which cells may be walked on"), else one whose ground nibble is 2.
  So a trigger's open cell lets a flight through whatever its nibble, and a closed one's, a chest's, a barrel's or a closed door's, stops it unless its nibble is 2.
  **Seen**: four swarms drawn in 54,42 at once, of 3, 5, 6 and 6, each moving some 0.3 units a frame, about 20 a second (docs/re/evidence/effects.md, "The butterflies of 54,42 by noon and by night").
- **Each butterfly** (the system's update): its life falls by 100 a second and wraps (a loop of 2.55 s); a timer (`+0x30`) of 0.5 to 1.2 s, at whose end it takes a new velocity: a random direction in three dimensions times 13 plus 8 toward the point 50 units above the swarm's centre; its offset from the centre moves by its velocity, its position is the centre plus the offset.
- **The draw**:
  - while the night's level `N` (the renderer's `+0x12E54`) is below 240: the butterflies as billboards of `BUTTERFLY01` with the flags `0x20` and an 8 × 8 grid, so each plays its 64 frames (a wing's beat) over the 2.55 s loop and takes its own colour, laid over by its alpha, which stays whole ("The billboards": the block's colour is `0xFF808080` with the spread `0x7F7F7F`, `0x79B7F5` and `0x79B7FF`, its alpha byte `0xFF` and not rolled, so that the life ORed into it changes nothing; **confirmed** by code, not seen for this class); then, for a swarm of the glow, a glow of style 5 (`GLOW03`, additive) of a half side of 7.5 at the first butterfly in its colour;
  - while `N` is above 16: for each butterfly a glow of style 5 of a half side of 5 in the colour (`N`, `N`, `N/2`), additive: fireflies, faint at dusk, yellow by night.
  - So by day the swarms are tinted butterflies, by night only fireflies, and both at dusk and dawn.
  - **Seen**: by noon small coloured specks in 54,42, by night clusters of three to six yellow-green glowing dots (docs/re/evidence/effects.md, "The butterflies of 54,42 by noon and by night").
- The swarm's butterflies are born together, so their frames run in step; they do not fade, their alpha staying whole at every life (above).
- **Where its numbers stand**:
  - the event's turn rate: `rand()/32767` times 0.3 (`0x8907E4`), stored at `0x5A3BDC`;
  - the start (`0x79B730`): the count `3 + rand % 4` at `0x79B749`–`0x79B763`; the place's 20 up and its spreads 5 and 12 at `0x79B7B4`–`0x79B7E5`; the size 4 at `0x79B7CF`; the speed `⌊20·(1 + U)⌋` at `0x79B81C`–`0x79B843`, its 20 the float at `0x890798`;
  - a bounce's new turn rate: `rand()/32767` times 0.2 (`0x8907D8`) at `0x5A8C1F`–`0x5A8C3A`, after the turn by the double π at `0x8919D8`;
  - the update (`0x79B020`): the life's fall 100 (`0x890998`, at `0x79B074`) and its wrap by 255 (`0x890908`, at `0x79B0A6`); the timer `0.5 + 0.7·U` (`0x890670`, `0x8984F8`, at `0x79B0DD`–`0x79B0E9`);
  - the update's new velocity: the point 50 over the centre (`0x8907D0`, at `0x79B1AB`), the pull 8 (`0x890918`, at `0x79B26B`–`0x79B287`) and the flutter 13 (`0x897814`, at `0x79B2A2`–`0x79B2BE`);
  - the draw (`0x79B3E0`): the night's 240 at `0x79B420`; the grid 8 and the flags `0x20` at `0x79B440`–`0x79B443`; the swarm's glow 7.5 at `0x79B4A7`; the night's 16 at `0x79B4C3`; the fireflies' 5 at `0x79B53E`.

### The undead's effects: `cParticleSystem_puzzleSolved_v`

**Confirmed** by code: the class of 781 (`TYPE_FX_PUZZLE_SOLVED_V`), its virtual table `0x897964` (the draw `0x76CF60`, the update `0x76CF20`, the start `0x76D260`), makes its particles once as it starts and only ages them by its one layer (`0x7640C0` with `+0x24A8`), alive while one lives.
Its layer is at `+0x24A8` and its one emission block at `+0x24C8`, the ramp at `+0x20A8`; the start clears both and keeps the event's variant (`+0x38`) at `+0x252C`, by which the draw chooses the texture and the flags: the variants 0 and 2 `+0x2530` (`PARTICLE_SPARK06`) with `0x19`, 1 `+0x2534` (`SMOKE03`) with `0x106` in a 2 × 2 grid, 3 `+0x2538` (`GLOW03`) with `0x19`, 4 and 5 `+0x2534` with `0x10C` in a 2 × 2 grid.

- **The variant 2**, the ring of the end of the Vampiress's night form (docs/re/arts.md, "Her change's event"; its event's sender the effects' taker as the effect 22's seconds run out, `0x587ED0`): 50 particles on a ring of 17.5 about her, 40 over her place, at the angles of a 50th of a turn, the even ones falling at 70 and the odd rising at 70, all of the buoyancy −10; a size of 25, the life's rate −512 (half a second) and the size's −30; the ramp from (1, 0.5, 0.5) opaque to black over 256 entries, added whole (`PARTICLE_SPARK06`, the flags `0x19`); the system flags `0x202`, riding with her; the sound 2085 once (`0x76D545`).
  So a pink ring flares about her waist and splits in two, one rising over her head and one sinking to her feet, gone in half a second.
  The original makes no ring at her change by 1022 or 1023, only as her night form ends by its time (**confirmed** by code and **seen**: docs/re/evidence/arts.md, "Her night form's ring probed").
- **The variant 3** (its case `0x76D5A3` in the start), the ring of an undead that rises again (docs/re/fight.md, "The undead that rise again"): 75 particles on a ring of 17.5 about the system's place, at the angles of a 75th of a turn, each rising at 70, the even ones with a buoyancy of +100 that brings them back down from about 24.5 at 0.7 s; a size of 10, the life's rate −200 (1.275 s) and the size's −8; the ramp from (0.898, 0.0195, 0.996) opaque, magenta, to (0.0117, 0.422, 0.996) over 126 entries, to (0.0664, 0.621, 0.9375) at 0.949 over 45, to transparent black over 85; the system flags `0x204`, no light.
  Its case writes no buoyancy for the odd ones (`0x76D5E6`–`0x76D5F2`), which keep their particles' 0 (**hypothesis**: a new system's particles zeroed).
- **The variant 4**, the dust of a corpse that vanishes (docs/re/fight.md, "The other deaths of class 5"): a burst (the block's interval 0) of 150 particles at the corpse model's skinned vertices (`0x44FC30`, `0x767FB0`), the buoyancy −20 ± 8, the size 10, the angle π ± π, the angle's speed 0.5 ± 0.2, the velocity 0 ± 3 along each axis and a frame of 4; the layer's rates of the buoyancy −10 (they rise ever faster), the life −100 (2.55 s), the size +8 and the angle +1, its wind the renderer's vector as the smoke class's, taken once at its start ("The update"); the ramp of (0.898, 0.836, 0.664), a pale bone colour, from an alpha of 0.5 to 0 over 256 entries.
- The variant 5 is the variant 4's of (0.625, 0.684, 0.625), a pale green, the buoyancy −16 and the size 7: a body under the flesh to stone's effect (docs/re/fight.md, "The bodies' end"); 0 is a burst of 500 at the skinned vertices (the buoyancy −5 ± 5, the size 2 growing by 1 a second, the life's rate −150, from (0.8, 0.9, 1.0) to opaque black, which adds nothing; the flags `0x19`, added whole), the end of a body that goes at once (docs/re/fight.md, "The bodies' end", "At once": a ghost, one that `SetNPCState`'s `0xA1` marked, the crow 513, a type without a clip in the slot 173, a body on lava or water); 1 a burst of 250 there (the size 10, the angle π ± π, the velocity ± 1 along each axis, a frame of the grid, the life's rate −150, the buoyancy's −1 and the angle's 1; drawn by the flags `0x106`, the ramp's first four words, which the start clears to black and an alpha of 0, at the alpha of the life, turned and laid over the frame by its alpha), the Vampiress's raised dead's black smoke; 2 the Vampiress's change's ring above.
  Each burst takes every `⌊V/N⌋`th of the model's `V` vertices from each mesh's first in turn, up to its `N` (`0x767FB0`); the system's flags 0, standing where it was made.

### The hit sparks: `cParticleSystem_*_sm_hit`

**Confirmed** by code unless marked.

- Five types alone, no others: 842 `FX_GLAD_SM_HIT`, 843 `FX_SERA_SM_HIT`, 860 `FX_ELVE_SM_HIT`, 862 `FX_VAMP_SM_HIT`, 864 `FX_DARK_SM_HIT`, of the FX events' kinds `0x42`, `0x44`, `0x55`, `0x57` and `0x59`.
  Their handler's cases (`0x5A522D`, `0x5A527D`, `0x5A52A3`) follow the event's `+0x08`, the struck creature, at the bone of its `+0x38`, and the system flag `0x40` places the system there once, at its first draw.
- The heroes' executors make one right after each strike they send (`0x4EA3F0`), with no test of whether it lands, so a miss sparks too; the event's `+0x3C` is the art's id.
  The bone is 3 (`Bip01 Neck`), or 0 (`__Root`) where the struck model has no neck (`0x44CB80`); the kicks' sparks burst at the kicker's own foot (36 `Bip01 R Foot` for the Gladiator's 1060 and the Vampiress's 1041 and 1076, 37 `Bip01 L Foot` for the Seraphim's 1072), the Dark Elf's kick's at its target's neck, its object made at the target's place, so that its light lies there (`0x507C53` to `0x507D09`, **confirmed** by code; docs/re/arts.md, "The kicks").
  Where the model lacks a bone pushed whole (the Dark Elf's kick's neck or the hurled weapon's, at a model with none), no spark shows and the light shows at the object's place (`0x5A9CF2`; "The bones").
- By the art: 842 for the Gladiator's `Attacke`, `Hardhit`, `Rundum`, 1012 and his roar 1014 at each creature roared at, the Dwarf's `Attacke`, `Hardhit`, `Rundum` and 1084, the Daemon's `Attacke` and her charge's landing 1091, and the Vampiress's kick; 843 for the Seraphim's `Attacke`, `Hardhit`, `Rundum`, 1020, 1054 and her jump 1017 (at the struck's root), and the Mage's `Hardhit` and `Rundum` (1001, 1000); 860 for the Wood Elf's `Attacke`, `Hardhit` and `Rundum` and the Mage's `Attacke` (1002); 862 for the Vampiress's, by day and by night; 864 for the Dark Elf's and his kick.
  864 of the `+0x3C` 1066 bursts too at a hero's flight that a cell stops, at the flier's own neck, whatever his class (`0x44E662`; docs/re/arts.md, "The Seraphim's").
  The Dwarf's `Attacke`, `Hardhit` and `Rundum` with a gun make none, but the gun's 1172 and 1151 (`0x514DC4` to `0x515011`, `0x515C21`; docs/re/arts.md, "The Dwarf's"); the other arts make none.
- **The creatures' specials** (**confirmed** by code): the melee state (`0x4E0300`) makes an 842 right after the strike of three of its sub-states, each with no clip (`0x4EA3F0`): the swoop's pass, 7 (`0x4E28A4`–`0x4E2948`, docs/re/ai.md, "The flyers"), the black rider's charge, 11 (`0x4E2FE6`–`0x4E308D`, docs/re/horses.md, "The black riders"), and the dash of the mark 9, the type 56, 13 (`0x4E166B`–`0x4E1716`, docs/re/ai.md, "The other marks"); no other code pushes the type's number to make an 842 but the heroes' executors, a horse's trample (`0x596ECF`, `0x5975E2`, `0x597857`) and the floops' effect (`0x584687`).
  The effects' adder's case 40 makes one too, its number moved into a register rather than pushed (`0x5835B1`): set 43's rings (below, 1015).
  Each object is made at the target's place (its `+0x18`), and its FX event `0x42` carries the target at `+0x08`, 0 at `+0x0C`, the bone of `0x44CB80` at `+0x38`, 3 (`Bip01 Neck`) where the target's model has it, else 0, and 1002 at `+0x3C`, which the start does not name and so takes into its default: the hits' burst of 600 green sparks below, at the target's neck, with its light 200 at the target's place.
  In a network game the client that runs the creature then tells the others (`0x4E1719` on, `0x4E294B` on, `0x4E3090` on; not read further).
- The heroes' strikes' object is made at the striker's place, which it keeps: its light, 200, lies there while the sparks fly at the struck creature.
- Three are made at the struck creature's place instead, so that their light lies under it: the Dark Elf's kick's (`0x507CD7`), the hurled weapon's 864 (`0x44E56A`, its `+0x3C` 1066, the bone 3 whole) and the trample's 842 at the creature it knocks down (`0x5975E2`; docs/re/horses.md, "Fighting from horseback").
- Its burst, the same in the five classes' starts' default (`0x78F180`, `0x790340`, `0x791410`, `0x7938D0`, `0x794CE0`): every particle at once at its first update, a buoyancy of 180 ± 40 (they fall), a size of 6 ± 1 shrinking by 4 a second, the velocity (0, 0, 60) ± 40 and the place ± 10 on each axis, living 1.275 s (the life's rate −200); drawn as billboards with the flags `0x19`, `ONE`, `ONE` (`0x761BA2`: the bit 1 makes the destination `ONE`, the bit `0x10` the source, `0x643430`), not turned, not tinted, in a ramp from its colour at the birth to black, so that the ramp's alpha of 0 adds nothing.
  The counts and the colours: 842 600 green (127, 255, 127), 843 151 blue (127, 127, 255), 860 152 green, 862 250 red (255, 127, 127) of `PARTICLE_GLOW07` rather than `SPARK06`, 864 153 yellow (255, 255, 127).
- The other values of `+0x3C` are no hits: 842's 1015 and 1016, the Gladiator's rings under him, and 1077, a horse's floops; 843's 1003, a burst of its own that no hero reaches (below); 860's 1007, a ring at the club arrow's hit ("The Wood Elf's arrows' sights" below); 862's 1030, 1031 and 1033, the Vampiress's bites and her skull's curse; 864's 1042, 1046 to 1048 and 16, the Dark Elf's symbols and his hands' sparks.
  843's 1003 (**confirmed** by code: the start `0x790340`, its case `0x790452`; the run `0x790060` and the draw `0x790110` test it too, to the same ends as any other value).
  Its maker is the Seraphim's executor's case of the jumps 1003 and 1017 together (`0x504570`): at its landing, once less than 0.4 of the clip is left (the double at `0x891060`), where its target may be struck it strikes it and makes an 843 at her place, its event at the target's root (the bone 0) and its `+0x3C` the art in play (`0x504781`), 1017's the plain burst above.
  Its burst: the system's 151 blue sparks at once, of a buoyancy of 140 ± 20, a size of 10 ± 2 shrinking by 2 a second, the velocity (0, 0, 150) ± (30, 30, 20) and the place ± (10, 10, 0), living 1.7 s (the life's rate −150), drawn as the plain burst's, its light 200.
  At its start it sends once the weather's event of the kind 7 and the value 30, the screen's quake (docs/re/weather.md).
  No hero reaches it: her executor runs for the types 1 and 141 alone, and the ice druid 141 orders other arts (docs/re/ai.md, "The other marks"); 1003 is the Gladiator's art alone (its classes 2), whose rune she may not learn (`0x5CD100`; docs/re/arts.md, "The runes").
  864's sights (**confirmed** by code unless marked: the start `0x794CE0`, the run `0x7946A0`, the draw `0x794820`), each with the light 200 of the class: 1042, the viper's, the flags `0x200`, `FX_MAGICCIRCLE04` flat at the struck creature (`0x7631E0`) of the half side 40, white and added whole (`ONE`, `ONE`), turned by its clock a radian a second, for its time, the event's `+0x2C`, the viper's hold; 1046, the spellproof's, the flags `0x40`, placed once, a symbol of the ground flat of the half side 40, laid over by its alpha (`SRCALPHA`, `INVSRCALPHA`), white at the alpha `255·f` of a fade `f` from 1 down by 0.75 a second, turned a radian a second, ending as `f` falls below 0 (1.33 s), the symbol by the event's `+0x44` of 0 to 3, `FXGROUND_PHYSISCH`, `_MAGISCH`, `_FEUER` and `_GIFT` in turn; 16, the flags `0x200`, `FXGROUND_FEAR` so, turned four radians a second.
  1047 and 1048, the boons', the flags `0x204`: for their time, the event's `+0x2C`, a block of a bolt every 0.02 s (at the detail 2), of the size 4 ± 3 and any angle, living 0.32 s (the life's rate −800), in `PARTICLE_LIGHTNING01`'s grid of 2 by 2 by age, standing on their feet, turned, added by the ramp of their life `i`, (i, i/2, i/2) red for 1047 and (i, i, i/2) yellow for 1048 (the flags `0x8D`); then, each frame, a glow of the style 5 (`PARTICLE_GLOW03`, `0x762E10`) at the system's point of the half side `7 + 2·r` of a roll `r` of 0 to 1, (255, 64, 64) for 1047 and (255, 255, 64) for 1048; once their time is over they end with their last bolt.
  The bone of the flat ones is the struck creature's root (**hypothesis**); the boons' are the hero's hands, `Bip01 L Finger3` and `Bip01 R Finger3` (`0x5080F0`, `0x508396`).
  The banishing circle makes 16 (**confirmed** by code and **seen**): at each creature hostile to the local hero that its zone takes at its cast (`0x59F960` at `0x59FD33`), whether it runs or not, and at each change of cell of a creature within its zone (the step `0x5941A0` at `0x597D87`), each at the creature's place (docs/re/arts.md, "The Mage's other spells", the banishing circle); in the original's frames a grey symbol turns at the running goblin's feet and fades as it goes, a new one at each cell.
  1046's `+0x44` naming the kind by the symbols' order (the physical, the magic, the fire, the poison) is a **hypothesis**.
  The thrown weapon's hit makes 864's plain burst (its `+0x3C` 1066) at the struck creature's neck, its object made at that creature's place (`0x44E56A`, the type pushed at `0x44E570`, inside the flight's step `0x44DFE0`).
  842's 1077, a trampling horse's floops (**confirmed** by code: the start `0x78F180`, the run `0x78EA70`, the draw `0x78ED70`): the flags `0x202`, the system standing at its object at each frame; while its time (the event's `+0x2C`) runs, 400 tongues a second (the count due set to 0 where a frame brings it past 100, so that a frame of about 0.25 s or more makes none), each on the circle of 45 about the object at an angle at random and turned to point out from it at ±0.1 (`π/2 − a`), of a size of 6 ± 3 growing by 8 a second and living 1.7 s (−150), of the ramp from (228, 7, 7) of 256 at the alpha 1 to (203, 126, 1) at 0.79 over 96 entries, (141, 141, 0) at 0.55 over 49 and (64, 64, 64) at 0.25 over 111; drawn flat on the ground by the identity matrix in `PARTICLE_FLOOP01`, added by their alpha (the flags `0x8D`), as the Dwarf's mines' sign; its light 200.
  842's 1015 and 1016, the Gladiator's rings (**confirmed** by code unless marked: the constructor `0x78E910`, the start `0x78F180`, the run `0x78EA70`, the draw `0x78ED70`, the virtual table `0x898278`).
  The constructor of every 842 loads `PARTICLE_SPARK06` (`+0x2560`, the hits' sparks), `FX_RINGXGLOW` (`+0x2564`), `PARTICLE_GLOW03` (`+0x2568`), `FX_RINGX1` to `FX_RINGX5` (`+0x256C` to `+0x257C`), `FX_GRADIENT3` (`+0x2580`) and `PARTICLE_FLOOP01` (`+0x2584`).
  Their makers are the Gladiator's executor's cases of 1015 (`0x500030`–`0x50011D`) and 1016 (`0x5002B5`–`0x50038C`), once less than 0.3 of the clip is left, right after the art's effects and its regeneration: an object 842 at the bearer's place, the target where `0x5490B0` admits it (a follower of his), else himself (docs/re/arts.md, "The Gladiator's"), its event `0x42` of the bearer at `+0x08`, the direction `(s, 0, 0)` with `s` the effects' seconds `[+0x58] + [+0x5C]·L`, 39.5 + 0.5·L, its `+0x30` 0, the bone 0 (`__Root`) and the art at `+0x3C`.
  Set 43's six pieces make an 842 of 1015 as well, by the effects' adder's case 40 at the Gladiator's place, its event's direction (2.5, 0, 0), its `+0x30` 0, the bone 0 and the art at `+0x3C` (`0x58353B` to `0x5836F7`; docs/re/sets.md, "Set 43's 1015").
  **Seen**: the set's 842 shows the cast's pale blue and white disc pulsing under the Gladiator, and goes with him as he walks (docs/re/evidence/sets.md, "Set 43's rings on a Gladiator").
  The start: an 842 already of the value 1015 that takes an event whose `+0x30` is 1.0 adds the event's `+0x2C` to its seconds, a renewal that the executors never ask and the effects' taker asks of set 43's 842 every second, its `+0x2C` 2.5 (`0x5871A1` to `0x5872A0`); otherwise it keeps the value (`+0x20A0`), clears its clock (`+0x20A4`), takes the event's `+0x2C` for its seconds (`+0x20A8`) and the flags `0x200`, the system at the bearer's root at each frame; its light 200 is every 842's (**hypothesis**: lying at the object's place, where the bearer stood at the making, as the hits' light lies at the striker's).
  The run adds the frame's time to the clock and ends the system once the clock passes its seconds, so that the rings lie for the effect's whole time.
  **1015**: the start fills the ramp's 256 entries with (32, 32, 128) at the alpha 0, then the entries 64 to 191 with `(32 + 144·c, 32 + 144·c, 128 + 80·c)` at the alpha 255, `c = cos((i − 128)·π/128)` for the entry `i` (the floats 176 at `0x898298`, 208 at `0x898294` and π/128 at `0x892130`): a pulse from a dim blue up to (176, 176, 208), a pale blue-white, at the entry 128 and back.
  Its draw lays six squares flat on the ground at the system's place (`0x7631E0`), each of the half side 75, unturned, depth tested and added whole (`ONE`, `ONE`): `FX_RINGX1` to `FX_RINGX5`, the ring `k` of 0 to 4, in the ramp's entry `(⌊100·t⌋ − 40·k) mod 256`, `t` the clock in seconds (the floats −100 at `0x892120` and 100 at `0x890998`), then `FX_RINGXGLOW` in the entry `⌊100·t⌋ mod 256`.
  The five textures are grey rings on black of the radii 0.31, 0.45, 0.6, 0.75 and 0.88 of the half side, 23 to 66, and `FX_RINGXGLOW` a soft grey disc brightest at 0.33 of it and faint by 0.9 (**confirmed** by the data).
  So a dim blue disc of rings some 130 across lies under the bearer for the effect's seconds, and a pale blue-white pulse runs out across it: the inner ring and the glow at their brightest 1.28 s after the making, each ring 0.4 s after the one within it, the whole again every 2.56 s.
  **Seen**: docs/re/evidence/effects.md, "The Gladiator's 1015 probed and framed".
  **1016**: the start sets the three rings' values `v` to 0, −5 and −10 (and two more, −15 and −20, that nothing reads) and fills the ramp as for the hits, which its draw does not use.
  Its run moves each `v` by 40 a second and puts it back to 0 once it passes 40, and gives each ring the colour `(⌊128·s⌋, ⌊96·s⌋, ⌊32·s⌋)`, `s = sin(π·(1 − v/40)²)` (the floats 40 at `0x890974`, 0.025 at `0x8912A0`, 96 at `0x892118` and 32 at `0x896770`).
  Its draw, for each ring whose `v` is 0 or more: a flat ring about the system's place (`0x763530`) between the radii `v + 10` and `v + 50` (the floats at `0x89076C` and `0x8907D0`), of 15 segments in `FX_GRADIENT3`, at the system's height, not turned (−1) and not spinning, added whole.
  `FX_GRADIENT3`, 64 by 128, is brightest along its middle rows, which lie half way between the two radii, and streaked along each segment, so that a ring shows as a burst of rays.
  So every second, for the effect's seconds, three orange-yellow rings of rays swell out from the bearer to the radius 90, each brightest 0.29 s after it starts (`s` is 1 at `v` 11.7) and gone by the end of its second, the second ring 0.125 s and the third 0.25 s behind the first; the pulse runs by its own clock, not with the effect 18's strikes, which come every 1.07 to 1.12 s (docs/re/arts.md, "The Gladiator's").
  **Seen**: docs/re/evidence/effects.md, "The Gladiator's 1016 probed and framed".
  862's sights (**confirmed** by code unless marked, **seen** as told under each: the constructor `0x792890`, the start `0x7938D0`, the run `0x792F60`, the draw `0x793230`, the virtual table `0x898354`).
  The constructor, of every 862, loads `PARTICLE_GLOW07` (`+0x2F40`, the hits' sparks), `PARTICLE_DOTS03` (`+0x2F44`, 128 by 128, a spatter of white dots in its middle third, by its alpha), `PARTICLE_MULTI02` (`+0x2F48`, which nothing of it draws) and `FX_GHOST` (`+0x2F4C`, 32 by 128, a violet ghost on black, its face at the top and its trail below), and the model `cast02.grn` (`+0x2F00`) with its clip of the slot 1 as a controlled animation (`+0x2F10`), looping for ever at the speed `0.7 + 0.6·U` (Granny's parameters 3, the loops, the largest float, and 2, the speed, as "The big demon's illusion" reads them in `granny.dll`); it finds the model's nine points `particle_source_01` to `09` (`+0x2F1C`), lays nine pairs of white vertices, their `u` 0 and 1 and their `v` `k/8` (`+0x2F50`), and makes no Direct3D light.
  `cast02.grn` is the Dwarf's berserk's model under another name: the same nodes and, sample for sample, the same clip of 3.18 s, here `FX_E_IDLE_BH` (**confirmed** by the data; "The Dwarf's berserk").
  The handler's case of the kind `0x57` (`0x5A527D`) follows the event's `+0x08` at the bone of its `+0x38` and keeps the bone 20 (`Bip01 Head`) as the first of the object's three more (`+0x72`).
  The start keeps the event's `+0x3C` as its mode (`+0x20A0`) and clears its clock (`+0x20A4`); the three modes that are no hits read nothing else of the event but what is told below, and none bursts the hits' sparks.
  **1033, the skull's curse.**
  Its maker is the skull's hit (`0x5AF08A` to `0x5AF1CC`, docs/re/arts.md, "The objects' hits"): for each creature it curses an object 862 made at that creature's place (`0x5FBA40`), its event's `+0x08` the creature and `+0x0C` the skull's object, `+0x38` 3 (`Bip01 Neck`, with no second try at the root as the heroes' strikes have), `+0x3C` 1033, and its direction `(s, 5.0, 0)`: `s` the creature's type's size (`0x428CE0`, `items.pak +0x14`, 50 for 0; 25 for a goblin warrior) and 5.0 the curse's seconds, the constant its three effects take beside it.
  Its start (`0x793AA4`): one layer of the life −150 a second (1.7 s) whose size grows by `0.9·s` a second; one block of the buoyancy `1.7·s ± 0.2·s` (the drops fall), the size `0.4·s ± 0.1·s`, the angle π ± π, never turning, the velocity 0 ± `(0.3·s, 0.3·s, 3)`, born `0.8·s` over the system's place ± `0.1·s` on each axis, one every 0.008 s at the detail 2 (1.5 and 2.2 times that at 1 and 0: 125, 83 and 57 a second of the class's 250 particles, some 212 alive at once at the detail 2); its ramp from (0.996, 0.047, 0) opaque to (0.645, 0.012, 0) at the alpha 0.645 over 124 entries, to (0.539, 0, 0) at 0.547 over 61 and to nothing over 71; its seconds the event's `+0x30` (`+0x20A8`); the flags `0x204`, the system at the creature's neck at each frame and its drops left where they were born; the loop 2077 (docs/re/sound.md); no world light.
  Its run: the drops age (`0x7640C0`); while its clock is below its seconds it emits (`0x764760`), and past them it ends with its last drop, 6.7 s after its start.
  A timer beside it (`+0x20AC`), 1.5 s at the start, runs down through its whole life, and at 0 asks the object the action 1 for the type 903 with the colour (239, 16, 16) and the offset `(20 cos φ, 20 sin φ)`, `φ` at random, then takes `1 + U` seconds anew: the blood splashes of "The blood splashes", 20 from the place where the creature was cursed, the first at 1.5 s and one every 1 to 2 s after, some four in its life, which only the setting `VIOLENCE` makes (`0x5B34A8`).
  The timer's first 1.5 s is the start's for every mode of the class (`0x79390A`); the run's case of 1033 (`0x792F60`) writes the request (the type 903, the colour `0xEF1010`, the offset's 20, `0x79305A`–`0x79306E`) and the next `1 + U` (`0x7930ED`–`0x793106`).
  Its draw: with `VIOLENCE` 1 (`0x819FD0`), the drops as billboards (`0x761B00`) of `PARTICLE_DOTS03`, the flags `0x4C`: the ramp's colour, turned by their angles, tinted by the light at the object so that they darken by night, laid over by their alpha (`SRCALPHA`, `INVSRCALPHA`), the grid 1.
  Without it no drop is drawn, though they run all the same, and a glow stands in their place at each frame of its life (`0x762E10`): the style 5 (`PARTICLE_GLOW03`), the half side 30, (255, 51, 51), at the system's place, the neck, depth tested and added, never fading.
  Where the creature's model has no `Bip01 Neck` the object's draw finds no point and leaves the system at the frame's origin (`0x5B6730`, `0x5A9C50`), so that nothing shows ("The bones").
  **Seen**: docs/re/evidence/effects.md, "The skull's curse's drops probed on a soldier and a goblin".
  The size is the quad's half side, as the draw's factor of 1.0 reads (`0x7932E1`): the drops read in one frame, drawn from their own places, sizes, lives and angles with `PARTICLE_DOTS03`'s alpha, cover 0.93 of that frame's red pixels over the creature's feet, and 0.57 of them with the size taken for the whole side.
  **Seen**: docs/re/evidence/effects.md, "The skull's curse's drops in the frames".
  **1030, the blood bite.**
  Its maker is the Vampiress's executor's case of 1030 (`0x50E6C0`): once `left` is below 0.9 and its target is a creature, an object 862 at her own place whose event's `+0x08` and `+0x0C` are both she (`0x50FFAC` to `0x51004A`); then, where her bone 24 (`Bip01 Spine2`) and the target's, else the target's root, are found (`0x44CA30`) and the line from the one point to the other reaches (`0x604030`), a second, at her place too, whose `+0x08` is the target and `+0x0C` she (`0x51014D` to `0x5101EE`), right before the effect 15; both with `+0x38` 24, `+0x3C` the art and no direction.
  Its start (`0x793A61`): the flags `0x40` alone, the system placed once at the bone as it is first drawn and left there; no light and no sound.
  Its run ends it once its clock passes 4.4 s, the hold's seconds.
  Its draw: one glow (`0x762E10`) of the style 7 (`PARTICLE_GLOW07`), the half side 40, (255, 176, 144), at its place, depth tested and added whole (`ONE`, `ONE`), the same at every frame.
  So a pale orange star stands at her `Bip01 Spine2` for 4.4 s from the bite, and a second at the bitten creature's while the bite reaches it.
  **Seen**: docs/re/evidence/effects.md, "The blood bite's stars on a soldier".
  So the half side of 40 is the quad's: a whole side of 40 would end the star some 20 pixels from its middle.
  The bite's beam ("The laser beams") runs between the two stars' places for the same hold, and her hands glow the while.
  **1031, the master's bite.**
  Its maker is her executor's case of 1031 (`0x50FC88` to `0x50FF05`): once the target's level passes its test, three objects 862 at her own place, alike, right before the effect 14: the event's `+0x08` the target and `+0x0C` she, `+0x38` 0 (`__Root`), `+0x3C` the art, and the direction `(s, v, 0)`: `s` the target's type's size (the type by `0x5FE870`, the size by `0x428CE0`) and `v` the effect 14's seconds, `12 + 3·L`.
  Its start (`0x793C98`): a matrix of the scale `s/(55 + 10·U)` (`0x6539D0`), a turn `2π·U` (`+0x2EF8`) and a tilt `U − 0.5` (`+0x2EFC`), rolled in that order after the constructor's speed; its seconds `v` (`+0x20A8`); the flags `0x1200`, the system at the target's root at each frame with the target's head's point as the first of its three; the world light 150, which lies at the object's place, hers at the bite; the loop 2075 (docs/re/sound.md).
  Its run: the nine points from the clip's bone states (`GrannyGetBoneState`); a fade (`+0x2EF0`) up by 1 a second to 1, held until its clock reaches its seconds, then down by 1 a second, and at 0 it ends: `max(v, 1) + 1` seconds.
  Its draw is the berserk's with one ribbon of the width 1: depth tested and not written, unlit, linear, unculled, added whole (`ONE`, `ONE`) in `FX_GHOST`; each point turned about the upright by the turn, then in the plane of `x` and `z` by the tilt; its way to the next point turned alike (the ninth keeping the eighth's), its side the unit of that way crossed with `(0, −2, −1)`, its pair the point and `10·fade` either side along it; a strip of the nine pairs, white, in the scale's matrix moved to the system's `x` and `y` at its first point's height, the head's.
  So three violet ghosts, each of its own size, turn, tilt and speed, sweep about the bitten creature's head for as long as it is hers and a second more, widening over their first second and thinning away over their last; their faces lead at the point `particle_source_01`, where `v` is 0 (**hypothesis**: by the texture's top).
  Where the target's model has no `Bip01 Head`, the draw's branch of the flag `0x1000` leaves the first point as it was (`0x5AA103`), and nothing before it writes it (the constructor `0x792890`, its base `0x7616F0`, the start `0x7938D0`) on memory that `operator new` (`0x849842`) does not clear.
  So the ghosts stand at the root's `x` and `y` at a height of whatever that memory held (**hypothesis**: 0 in a fresh block).
  **Seen**: docs/re/evidence/effects.md, "The master's bite's ghosts on a soldier and a goblin".
  A fourth maker of 862 is no art's sight: `0x54E350`, which the strike's handler calls for the struck creature (`0x532727`; **hypothesis**: with the damage done), makes one with `+0x3C` 1074 and the bone 0, the hits' plain burst, at each creature of the struck one's list (`+0x39C`) that has `+0x1F4` bit `0x100` and `+0x260` bit 2, as it moves that creature's health to the struck one's (**confirmed** by code): it is called on the struck creature's own client with the damage that the strike's resolution answered, the list is the struck one's own, and its creatures are the Vampiress's guarding bats 596, which take her damage on themselves (docs/re/arts.md, "The Vampiress's", the bats' guard).
- **Seen**: docs/re/evidence/effects.md, "The Seraphim's Attacke at her start".

**The Gladiator's 842 measured** (**seen**: docs/re/evidence/effects.md, "The Gladiator's 842 measured beside the game's"):
- At 0.3 s the white core lies over the goblin's head and chest, and at 0.7 s the green sparks lie over its figure as well as about it: the sparks are depth tested at their own depths, as the 856's of 1019 ("The bursts over her figure, measured") and the level-up's (**confirmed** by code).
- The object stands at the striker's place (above): whether a struck creature drawn after the striker in the order may hide its sparks whole is not seen (**hypothesis**).
- A plain strike makes no 842: a left click struck the immortal goblin for 35 with no start at `0x78F180`, the executors alone making it (above).

**Seen**: docs/re/evidence/effects.md, "The Vampiress's bats' strikes framed by night".
  The 595's is the swoop's 842 (its mark `0x80`, docs/re/ai.md, "The flyers"), white where its 600 sparks crowd as they are born, as the Seraphim's 843 bursts white at her strike (above; **hypothesis** for the white).
  The 594's is the swoop's 842 as well: her art 1035 gives it the mark `0x100` (docs/re/arts.md, "The Vampiress's"), which reaches the swoop.
  **Seen**: docs/re/evidence/effects.md, "The blood bat's 842 probed".

### Not among the effects

The birds over the camera (`0x637060`, docs/re/weather.md) are models, not effects.
The lamps' glows are the miniatures' (docs/re/daynight.md), not FX objects.

## The catalogue

Each class by the constructor `0x5A0C50` calls, its particle count, the FX types of `0x5A3570`'s table, the textures its constructor loads, the billboards its draw makes (the texture last bound and the flags word and grid pushed to `0x761B00`; `ebp` or `g?` where they come from a register), its other primitives, the light radii its start stores at `+0x9C` as constants, and the words it stores at `+0x7C`.
An **estimate**, read by a linear scan of the code, which misses values computed at run time and may take a store of another field for `+0x7C` (`0x3E800000` for `glad_sm_hit`); the classes above were read by hand.
A row whose flags read `0`, **confirmed**, was read whole for them: none of its class's functions stores another ("The set-up: one system per type").

| System | Particles | FX types | Textures | Billboards (texture `flags/grid`) | Other draws | Light | System flags |
|---|---|---|---|---|---|---|---|
| anducar_demon | 1 | 1163, 1169 | Andukar_demon_512, Andukar_demon_glow |  | model |  |  |
| anducar_garde | 300 | 1164 | PARTICLE_FIRE03 | PARTICLE_FIRE03 `0xd/g1` |  | 250 | 0x200 |
| aracattack | 10 | 855 | PARTICLE_SMOKE01 | PARTICLE_SMOKE01 `0xd/g1` |  |  | 0x40 |
| arrowtrail | 200 | 807 | PARTICLE_FIRE03, PARTICLE_GLOW03 | PARTICLE_FIRE03 `0xc/g1`; PARTICLE_GLOW03 `0x31/g1` |  |  |  |
| ball | 100 | 867 | PARTICLE_GLOW03 | PARTICLE_GLOW03 `3/g1` | model |  | 0x108,0x80108 |
| batsignal | 100 | 902 | PARTICLE_GLOW03 | PARTICLE_GLOW03 `0x19/g1` |  |  | 0x204 |
| battlefog | 100 | 868 | PARTICLE_SMOKE03 | PARTICLE_SMOKE03 `0x14c/g2` |  |  | `0`, **confirmed** |
| beherrschung | 200 | 857 | FX_TRIBALS_VAMP, FX_TRIBALS_VAMP_G, PARTICLE_GLOW03 |  | chain, glow, own geometry |  | 0x204 |
| bfg | 1 | 875 | FX_BFG_1, FX_BFG_2, FX_BFG_3, PARTICLE_GLOW03 |  | flat quad, glow | 120 | 0x50 |
| big_demon_illusion | 1 | 917 | BIG_DEMON_TEX_FX |  | model | 200 |  |
| bigdemondeath | 1 | 919 | FX_GHOST2 |  | glow, own geometry |  | 0x40 |
| bigdemonsummon | 400 | 918 | PARTICLE_GLOW03 | PARTICLE_GLOW03 `0x19/g1` |  | 600 | `0`, **confirmed** |
| bigsummon | 20 | 777 | FX_TRIBALS3_ELVE, FX_TRIBALS3_ELVE_G, FX_TRIBALS3_VAMP, FX_TRIBALS3_VAMP_G |  | flat quad, glow, own geometry |  | `0`, **confirmed** |
| bleed | 50 | 772 | PARTICLE_DOTS03 | PARTICLE_DOTS03 `6/g1` |  |  | 0x200 |
| bloodfontain | 400 | 908 | particle_dots03 | particle_dots03 `0x4c/g1` |  |  | 0x200 |
| bloodpuddle | 100 | 903 | FX_BLOB_ALL | FX_BLOB_ALL `ebp/g?` |  |  |  |
| bloodpuddle_big | 1 | 907 |  |  | flat quad |  |  |
| bodyparts | 100 | 800 | PARTICLE_CLOUD01 | PARTICLE_CLOUD01 `0x46/g1` | model |  | 0x800 |
| bossdeath | 1 | 789 | FX_HELIX01 |  | glow, own geometry |  | 0x40 |
| bubbleprison | 1 | 853 | FX_RINGXGLOW, PARTICLE_BLOB01 |  | flat quad, own geometry |  |  |
| bubbletrap | 75 | 847 | ElveStrauch, ElveStrauch2, particle_glow03 | particle_glow03 `0x19/g1` | model |  | 0x50 |
| bubbletrap_explo | 100 | 906 | FX_SONAREFFECT |  | ring | 200 | 0x400 |
| burningBone | 300 | 788 | PARTICLE_FIRE01 | PARTICLE_FIRE01 `0x15/g4` |  | 150 | 0x1200 |
| burninglight | 200 | 816 | PARTICLE_SPARK06 | PARTICLE_SPARK06 `0xd/g1` |  |  | 0x200 |
| butterfly | 8 | 873 | PARTICLE_BUTTERFLY01, PARTICLE_GLOW03 | PARTICLE_BUTTERFLY01 `0x20/g8` | glow |  | 0x8000 |
| callofdeath | 150 | 1010 | Fx_transdim_sign |  | flat quad |  |  |
| castSpell | 300 | 791 | Fx_twirl_rays, PARTICLE_GLOW01, PARTICLE_GLOW03, PARTICLE_LINE01, PARTICLE_SPARK06, PARTICLE_SPARK08 | PARTICLE_SPARK06 `0x19/g1`; PARTICLE_GLOW01 `8/g1`; PARTICLE_GLOW03 `0x31/g1`; PARTICLE_GLOW03 `0x13/g1`; PARTICLE_SPARK08 `0x1d/g1` | flat quad, glow |  | 0x200,0x40 |
| changeling | 500 | 845 | PARTICLE_SPARK06 | PARTICLE_SPARK06 `0x11/g1` |  |  | 0x40 |
| changeling_cast | 100 | 888 | PARTICLE_GLOW03 | PARTICLE_GLOW03 `0x19/g1` | flat quad |  |  |
| circleofice | 50 | 840 | FX_LIGHTSTRIKE01, FX_LIGHTSTRIKE02, FX_LIGHTSTRIKE03, FX_LIGHTSTRIKE04, ICEBERG, ICEBERG2, PARTICLE_GLOW03, PARTICLE_SPARK02 | PARTICLE_SPARK02 `0x19/g1` | flat quad, model, own geometry | 150 | 0x400 |
| cloud | 100 | 809 | PARTICLE_CLOUD01 | PARTICLE_CLOUD01 `0x46/g1` |  |  |  |
| confusion | 1 | 871 | FX_HELIX01, FX_MAGICCIRCLE01, FX_MAGICCIRCLE02 |  | flat quad, helix |  | 0x400 |
| crusaderstrength | 200 | 818 | FX_LIGHTSTRIKE01, FX_LIGHTSTRIKE02, FX_LIGHTSTRIKE03, FX_LIGHTSTRIKE04 |  | glow, own geometry | 200 | 0x1200 |
| daemonenfuerst | 1 | 1166 | Andukar_demon_512, andukar_demon_glow2 |  | model |  |  |
| daemonfire | 300 | 910 | PARTICLE_FIRE03 | PARTICLE_FIRE03 `0xd/g1` |  | 250 | 0x204,0x3f0c0000 |
| dark_sm_cast | 200 | 865 | FX_HELIX01, FX_MAGICCIRCLE05, PARTICLE_SPARK06, PARTICLE_SPARK07 | PARTICLE_SPARK07 `0x19/g1` | flat quad, helix |  | 0x200,0x40 |
| dark_sm_hit | 153 | 864 | FXGROUND_FEAR, FXGROUND_FEUER, FXGROUND_GIFT, FXGROUND_MAGISCH, FXGROUND_PHYSISCH, FX_MAGICCIRCLE04, PARTICLE_LIGHTNING01, PARTICLE_SPARK06 | PARTICLE_SPARK06 `0x19/g1`; PARTICLE_LIGHTNING01 `0x8d/g2`; PARTICLE_LIGHTNING01 `0x8d/g2` | flat quad, glow | 200 | 0x200,0x204,0x40 |
| dayofthetentacle | 150 | 1013 | fx_tentacle_rune%d, particle_glow01 |  | custom, own geometry |  | 0x200,0x400 |
| demonfire | 500 | 1015 | A_LAVA%.2d, PARTICLE_LINE01 | PARTICLE_LINE01 `0x8d/g1` | model | 250 |  |
| demonform | 1 | 1014 | fx_demonform_demon |  | glow, own geometry |  | 0x200 |
| doorspikes | 1 | 1174 | door_spike |  | model |  |  |
| dragon_groundfire | 100 | 923 | PARTICLE_FIRE02, PARTICLE_FIRE05, PARTICLE_FIRE08 | PARTICLE_FIRE02 `0x99/g4` |  | 200 | 0x400 |
| dragonfire | 500 | 852 | PARTICLE_FIRE01, PARTICLE_FIRE06, PARTICLE_FIRE07 | PARTICLE_FIRE01 `0x15/g4` |  | 400 | 0x200 |
| dryad_ghost | 200 | 1162 | PARTICLE_DOTS01 | PARTICLE_DOTS01 `0xd/g1` | chain, glow |  | 0x10000 |
| dustcloud | 100 | 1171 | particle_smoke04 | particle_smoke04 `0x4c/g1` |  |  |  |
| dwarf_flamethrower | 999 | 1016 | particle_flamethrower, particle_smoke04 | particle_smoke04 `0xc/g1`; particle_flamethrower `0x10d/g2` |  |  | 0x1e,0x200,0x27 |
| dwarf_gier | 100 | 1155 | particle_spark07 | particle_spark07 `0x19/g1`; particle_spark07 `0x19/g1` |  |  | 0x202 |
| dwarf_grenade | 500 | 1018 | particle_shoot | particle_shoot `0x10d/g2` |  | 1046216704 | 0x2e |
| dwarf_mine | 100 | 1153 | dwarf_mine, dwarf_mine2, particle_smoke04 | particle_smoke04 `0x4c/g1` | model |  | 0x400 |
| dwarf_mine_sign | 500 | 1154 | PARTICLE_FLOOP01 | PARTICLE_FLOOP01 `ebp/g?` |  |  | 0x2202 |
| dwarf_shield | 1 | 1152 | Fx_dwarf_shield, Fx_dwarf_shield2, particle_glow03 |  | flat quad |  | 0x200 |
| dwarf_shoot | 500 | 1017 | particle_shoot | particle_shoot `0x10d/g2` |  | 1048969216 | 0x3f7f0000 |
| dwarfmagic | 100 | 832, 833 | PARTICLE_SPARK04 | PARTICLE_SPARK04 `0x1d/g1` |  | 350, 400 |  |
| eiterblume | 500 | 1170 | particle_blob01 | particle_blob01 `0x164/g2` |  |  | 0x40108 |
| elementstone | 1 | 768, 827, 828, 829, 830, 841, 939 | FX_LIGHTSTRIKE05 |  | model, glow, own geometry |  |  |
| elve_sm_cast | 200 | 861 | PARTICLE_SPARK06, PARTICLE_SPARK07 | PARTICLE_SPARK06 `0x19/g1` | glow |  | 0x200 |
| elve_sm_hit | 152 | 860 | PARTICLE_SPARK06, RUNESHIELD_GRADIENT | PARTICLE_SPARK06 `0x19/g1` | ring | 200 | 0x40 |
| emperor | 400 | 1159 | PARTICLE_LIGHTNING01, particle_glow03 | PARTICLE_LIGHTNING01 `0x18d/g2` | glow |  | 0x53 |
| explosion | 100 | 794 | FX_STREAKS02, Fx_ExplosionCircle01, PARTICLE_FIRE01, PARTICLE_FIRE04 | PARTICLE_FIRE04 `7/g4` | flat quad, ring |  | 0x400 |
| fernumleitung | 1 | 883 | MAGICSHIELD2 |  | chain | 300 | 0x200 |
| fireCircle | 100 | 790 | PARTICLE_FIRE02, PARTICLE_FIRE09, PARTICLE_GLOW03 | PARTICLE_FIRE09 `0x89/g4` |  | 300 | 0x200000 |
| fireball | 300 | 776 | PARTICLE_GLOW01 | PARTICLE_GLOW01 `9/g1` | glow | 250 | 0x1200 |
| fireskin | 100 | 821 | PARTICLE_FIRE02, PARTICLE_FIRE09, PARTICLE_GLOW03 | PARTICLE_FIRE09 `0x89/g4` | flat quad | 200 | 0x600 |
| firestrike | 50 | 778 | PARTICLE_FIRE01, PARTICLE_FIRE04 | PARTICLE_FIRE01 `0x15/g4` |  | 200 | 0x51 |
| flash | 1 | 838 | FX_FLASH04, FX_FLASH_TOP |  | own geometry |  | 0x400 |
| flyingskull | 200 | 905 | PARTICLE_GLOW03 | PARTICLE_GLOW03 `0x19/g1` |  |  | 0x10000 |
| forceofhell | 500 | 1173 | PARTICLE_GLOW01 | PARTICLE_GLOW01 `3/g1` |  |  | 0x400004 |
| forgebeam | 50 | 916 | FX_HORIZON, LASERBEAMPART2, PARTICLE_GLOW05, PARTICLE_RING01 | PARTICLE_RING01 `0x13/g1` | glow, own geometry |  |  |
| forgeelem | 1 | 911, 912, 913, 914, 915 | FX_FORGE01, FX_FORGE02, FX_FORGE03, HQ_AIRELEMENT, HQ_EARTHELEMENT, HQ_FIREELEMENT, HQ_LOSTELEMENT, HQ_WATERELEMENT |  | flat quad, model, own geometry |  |  |
| freeze | 1 | 799 | FX_LIGHTNING01 |  | glow, own geometry |  | `0`, **confirmed** |
| freeze_impact | 15 | 872 | PARTICLE_SPARK06 | PARTICLE_SPARK06 `0x19/g1` | glow | 200 | `0`, **confirmed** |
| generic | 500 | 856 | ARROW2_GOLD, FX_HELIX01, FX_STREAKS02, PARTICLE_CLOUD01, PARTICLE_GLOW03, PARTICLE_SMOKE04, PARTICLE_SPARK02, PARTICLE_SPARK06 | PARTICLE_SPARK02 `5/g1`; PARTICLE_SPARK06 `0x11/g1`; PARTICLE_GLOW03 `0x19/g1`; PARTICLE_CLOUD01 `0xd/g1`; PARTICLE_CLOUD01 `0xd/g1`; PARTICLE_CLOUD01 `0xc/g1`; PARTICLE_SMOKE04 `0x4c/g1` | flat quad, helix, model | 100, 150 | 0x40 |
| glad_sm_cast | 100 | 803 | FX_AURA, PARTICLE_SPARK06 | PARTICLE_SPARK06 `0x19/g1`; PARTICLE_SPARK06 `0x19/g1`; PARTICLE_SPARK06 `0x19/g1` | flat quad, glow |  | 0x200 |
| glad_sm_hit | 600 | 842 | FX_GRADIENT3, FX_RINGX1, FX_RINGX2, FX_RINGX3, FX_RINGX4, FX_RINGX5, FX_RINGXGLOW, PARTICLE_FLOOP01, PARTICLE_GLOW03, PARTICLE_SPARK06 | PARTICLE_SPARK06 `0x19/g1`; PARTICLE_FLOOP01 `ebp/g?` | flat quad, ring | 200 | 0x200,0x202,0x40 |
| goblinimpact | 200 | 786 | PARTICLE_GLOW03, PARTICLE_LIGHTNING01, PARTICLE_LINE01 | PARTICLE_LINE01 `ebp/g?`; PARTICLE_LIGHTNING01 `ebp/g?` | flat quad | 200 |  |
| grenadeimpact | 300 | 1020 | fx_dwarf_explosion1, fx_dwarf_explosion2, fx_dwarf_explosion3, fx_dwarf_explosion4, fx_krater04 | fx_dwarf_explosion3 `0x10d/g2` | flat quad, own geometry | 1048969216 | 0x3f7f0000,0x400 |
| groundPoison | 200 | 792 | FX_GROUNDPOISON, FX_MAGICCIRCLE03, PARTICLE_SMOKE03 | PARTICLE_SMOKE03 `0x109/g2` | flat quad | 280 | 0x400 |
| groundsymbol | 50 | 805 | particle_glow03, runeshield_gradient | particle_glow03 `0x13/g1` | own geometry | 50 | `0`, **confirmed** |
| gunfire | 1 | 1172 | particle_gunfire01, particle_gunfire02, particle_gunfire03, particle_gunfire04 |  | own geometry | 300 |  |
| hardhitbow | 30 | 887 | PARTICLE_GLOW03 | PARTICLE_GLOW03 `0x19/g1` |  |  |  |
| healing | 400 | 784 | PARTICLE_SPARK02 | PARTICLE_SPARK02 `5/g1` |  |  | 0x200 |
| hellFire | 100 | 820 | PARTICLE_FIRE02, PARTICLE_FIRE09, PARTICLE_GLOW03 | PARTICLE_FIRE09 `0x89/g4` | flat quad, own geometry | 200 | 0x420 |
| helldisk | 300 | 1005 | A_LAVA%.2d, fx_multiTexGlow01, particle_glow03 | particle_glow03 `0xd/g1` | glow, model | 250 | 0x10000 |
| hellgate_down | 999 | 1161 | particle_multi03 | particle_multi03 `0x10d/g2`, flat |  |  |  |
| hellgate_head | 250 | 1181 | PARTICLE_SMOKE03 | PARTICLE_SMOKE03 `0x14c/g2` | glow |  |  |
| hellgate_up | 999 | 1160 | particle_glow03, particle_glow08 |  | flat quad, glow |  |  |
| hellscream | 150 | 1012 | PARTICLE_GLOW01, PARTICLE_GLOW03, laserbeampart |  | flat quad, own geometry, ring | 350 | 0x400 |
| highspeed | 250 | 846 | PARTICLE_DOTS02, PARTICLE_TWIRL02 | PARTICLE_TWIRL02 `ebp/g?` |  | 1064108032 | 0x202,0x3f1b0000 |
| holyconvert | 40 | 806 | PARTICLE_GLOW01, PARTICLE_GLOW03 |  | own geometry |  | 0x200 |
| holylight | 50 | 804 | FX_GROUNDSYMBOL01, FX_HELIX01, PARTICLE_GLOW03 | PARTICLE_GLOW03 `0x31/g1` | flat quad, own geometry | 200 | 0x400 |
| holyshield | 200 | 819 | FX_SHIELD, FX_SHIELDGROUND |  | flat quad, own geometry | 300 | 0x600 |
| holywall | 50 | 814 | PARTICLE_GLOW01, PARTICLE_GLOW03, PARTICLE_SPARK06 |  | flat quad, own geometry |  | 0x600 |
| hpregen | 1 | 836 | FX_HPREGEN, PARTICLE_GLOW03 |  | flat quad |  | 0x200 |
| icebullets | 200 | 839 | FX_CIRCLE02, ICICLE, ICICLE2, PARTICLE_SPARK07 | PARTICLE_SPARK07 `0x19/g1` | model, own geometry |  | 0x50 |
| kamikaze | 150 | 1168 | Fx_twirl_rays, PARTICLE_SPARK06, fx_ringofpoison01 | PARTICLE_SPARK06 `0x19/g1` | flat quad, ring | 200 | 0x1000400 |
| killerplants | 1 | 848 | PARTICLE_GLOW01, PARTICLE_GLOW03 |  | flat quad, own geometry |  | 0x400 |
| knockout | 5 | 874 | PARTICLE_BUTTERFLY01 | PARTICLE_BUTTERFLY01 `0x40/g8` |  |  | 0x200 |
| kriegsrausch | 1 | 1019 | fx_kriegsrausch |  | own geometry | 150 | 0x3200 |
| kriegsschrei | 700 | 1023 | fx_dwarf_ghost, particle_glow03, particle_spark07 | particle_spark07 `0x19/g1` | flat quad |  | 0x200 |
| kriegsschrei_sign | 1 | 1150 | particle_glow03, particle_line02 |  | flat quad, own geometry |  | 0x200 |
| kugelblitz | 500 | 785 |  |  |  |  |  |
| laserbeam | 1 | 901 | FX_LIGHTSTRIKE05, FX_VAMPBLOODLINE, LASERBEAMPART, LASERBEAMPART3, LASERBEAMPART4 |  | own geometry | 80 |  |
| laserbeam_impact | 50 | 909 | PARTICLE_SPARK06 | PARTICLE_SPARK06 `0x19/g1` |  | 200 | 0x40 |
| lavaburst | 100 | 877 | C_LAVA00, PARTICLE_GLOW03 | PARTICLE_GLOW03 `9/g1` | glow, model |  |  |
| lightningStrike | 150 | 798 | FX_LIGHTSTRIKE05, FX_LIGHTSTRIKE06, PARTICLE_SPARK06 | PARTICLE_SPARK06 `0x13/g1` | glow, own geometry | 200 | 0x1200 |
| liveundead | 100 | 866 | FX_PENTA, FX_PENTA_G, FX_TRIBALS3_VAMP, FX_TRIBALS3_VAMP_G |  | flat quad |  | 0x200 |
| lostsouls | 200 | 850 | PARTICLE_DOTS01 | PARTICLE_DOTS01 `0xd/g1` | chain, glow |  | 0x10000 |
| magicfade | 500 | 797 | FADESTREAK, PARTICLE_POINT01 |  | streak |  | 0x1200 |
| magicfire | 500 | 796 | PARTICLE_GLOW01 | PARTICLE_GLOW01 `3/g1` |  |  | 0x1204 |
| magicgift | 500 | 808 | PARTICLE_GLOW01 | PARTICLE_GLOW01 `3/g1` |  |  | 0x1204 |
| magicmarker | 50 | 795 |  |  |  |  |  |
| magicprison | 100 | 854 | PARTICLE_GLOW03 | PARTICLE_GLOW03 `0x19/g1` | flat quad |  |  |
| magicshield | 100 | 834 | PARTICLE_GLOW01, RUNESHIELD_GRADIENT, RUNESHIELD_GRADIENT2 |  | own geometry | 300 | 0x200 |
| magicstreak | 50 | 837 | PARTICLE_GLOW01 |  | own geometry |  | 0x200 |
| magicwhip | 50 | 824 | PARTICLE_GLOW01 |  | own geometry |  | 0x200 |
| magicworms | 100 | 858 | PARTICLE_GLOW01 | PARTICLE_GLOW01 `3/g1` |  |  | 0x1204 |
| magieumleitung | 1 | 870 | MAGICSHIELD |  | chain | 300 | 0x200 |
| maglite | 1 | 817 | PARTICLE_GLOW03 |  | flat quad |  | 0x600 |
| manaregen | 1 | 835 | FX_MANAREGEN, PARTICLE_GLOW03 |  | flat quad |  | 0x200 |
| meteor | 700 | 823 | C_LAVA00, FX_KRATER02, PARTICLE_SMOKE04 | PARTICLE_SMOKE04 `0xc/g1` | flat quad, glow, model |  |  |
| naturehealing | 200 | 851 | PARTICLE_BUTTERFLY01, PARTICLE_GLOW03 | PARTICLE_BUTTERFLY01 `0x20/g8`; PARTICLE_GLOW03 `0x11/g1` |  |  | 0x240 |
| netgate | 500 | 815 | PARTICLE_SPARK02 | PARTICLE_SPARK02 `5/g1` |  | 300 | 0x200 |
| panzer | 100 | 1021 | fx_dwarf_panzer |  | flat quad |  | 0x200 |
| parade | 50 | 773 |  |  | own geometry |  | 0x200 |
| pentagrammKiller | 300 | 782 | PARTICLE_CLOUD01, PARTICLE_GLOW03, PARTICLE_SPARK02 | PARTICLE_CLOUD01 `0xd/g1` | flat quad, own geometry |  |  |
| plantcage | 1 | 849 | PARTICLE_GLOW01, PARTICLE_GLOW03 |  | flat quad, own geometry |  | 0x200 |
| plong | 40 | 793 |  | None `7/g1` |  |  |  |
| pong_ball | 1 | 1157 | fx_twirl_rays, particle_glow03 |  | flat quad, glow |  |  |
| pong_batter | 1 | 1156, 1158 | Fx_dwarf_shield |  | own geometry |  | 0x2000 |
| puzzleSolved | 500 | 780 | PARTICLE_FACE01, PARTICLE_SPARK06 | PARTICLE_SPARK06 `0x13/g1` |  |  |  |
| puzzleSolved_v | 500 | 781 | PARTICLE_GLOW03, PARTICLE_SMOKE03, PARTICLE_SPARK06 | PARTICLE_SMOKE03 `0x106/g2`; PARTICLE_GLOW03 `0x19/g1`; PARTICLE_SMOKE03 `0x10c/g2` |  |  | 0x202,0x204 |
| railgun | 15 | 801 | FX_PLASMA_CENTER |  | own geometry | 100 | 0x50 |
| reanimate | 500 | 924 | PARTICLE_LINE01 | PARTICLE_LINE01 `0x89/g1` |  | 200 |  |
| ringofpoison | 150 | 1008 | Fx_twirl_rays, PARTICLE_SPARK06, fx_ringofpoison01 | PARTICLE_SPARK06 `0x19/g1` | flat quad, ring | 200 | 0x400 |
| sera_sm_cast | 200 | 844 | PARTICLE_SPARK06, PARTICLE_SPARK07 | PARTICLE_SPARK07 `0x19/g1`; PARTICLE_SPARK07 `0x19/g1` | glow |  | 0x200 |
| sera_sm_hit | 151 | 843 | PARTICLE_SPARK06 | PARTICLE_SPARK06 `0x19/g1` |  | 200 | 0x40 |
| shaddar_magic | 200 | 922 | PARTICLE_SMOKE03 | PARTICLE_SMOKE03 `0x10d/g2` |  | 200 | 0x53 |
| shaddar_penta | 400 | 920 | PARTICLE_GLOW03 |  |  |  |  |
| shaddar_slave | 400 | 921 | PARTICLE_LINE01 | PARTICLE_LINE01 `0x8d/g1` |  |  | 0x8002 |
| shielded | 200 | 769 | FX_LIGHTSTRIKE01, FX_LIGHTSTRIKE02, FX_LIGHTSTRIKE03, FX_LIGHTSTRIKE04 |  | glow, own geometry | 200 | 0x1200 |
| shoot_impact | 200 | 1151 | particle_dots03 | particle_dots03 `0x4c/g1` |  |  | 0x40 |
| smallfire | 200 | 878 | FX_GROUNDSTEP, PARTICLE_FIRE02, PARTICLE_FIRE03 | PARTICLE_FIRE03 `0xc/g1`; PARTICLE_FIRE02 `0x81/g4` | flat quad | 100, 150 | 0x400,0x78 |
| smoke | 200 | 771, 810, 811, 812, 813, 876, 879, 881, 882, 884, 885, 886, 904 | PARTICLE_FIRE03, PARTICLE_MULTI02, PARTICLE_SMOKE03, PARTICLE_WATER01 | PARTICLE_SMOKE03 `0x146/g2`; PARTICLE_FIRE03 `0xc/g1`; PARTICLE_WATER01 `0x46/g1`; PARTICLE_SMOKE03 `0x10c/g2`; PARTICLE_MULTI02 `0x11d/g2` |  | 280, 370, 530, 230 | 0x400 |
| songsfromhell | 150 | 1011 | PARTICLE_GLOW01 | PARTICLE_GLOW01 `2/g1` | flat quad |  | 0x2200 |
| soulcatcher | 100 | 869 | PARTICLE_TWIRL01 | PARTICLE_TWIRL01 `0xc/g1` | glow |  | 0x204 |
| sparks | 80 | 1009 | PARTICLE_SPARK06 | PARTICLE_SPARK06 `0x19/g1` |  | 200 |  |
| speedup | 1 | 825 | FX_LIGHTSTRIKE01, FX_LIGHTSTRIKE02, FX_LIGHTSTRIKE03, FX_LIGHTSTRIKE04, FX_SPEEDUP |  | glow, own geometry | 200 | 0x1200 |
| spiderpuke | 500 | 880 | particle_blob01 | particle_blob01 `0x164/g2` | model |  | 0x40108 |
| stahl | 1 | 1022 | fx_dwarf_stahl |  | flat quad |  | 0x200 |
| stargate | 1 | 802 | FX_WHIRL01, FX_WHIRL02, MINIMAP034035, MINIMAP044041, MINIMAP044042, MINIMAP044043, MINIMAP044044, MINIMAP045044, MINIMAP049032, MINIMAP050035, MINIMAP050036, MINIMAP050037, MINIMAP051034, MINIMAP051035, MINIMAP051036, MINIMAP058028, MINIMAP061032, MINIMAP063031 |  | own geometry | 200 |  |
| stargate_uw | 1 | 1180 | FX_WHIRL03, FX_WHIRL04, MINIMAP005005, MINIMAP005026, MINIMAP009015, MINIMAP024018, MINIMAP027022, MINIMAP033009, MINIMAP050070 |  | own geometry | 200 |  |
| stoned | 1 | 822 | FREEZE_STONE01, FX_AURA |  | model |  | 0x200 |
| superfluid | 1 | 783 | FX_LIGHTSTRIKE01, FX_LIGHTSTRIKE02, FX_LIGHTSTRIKE03, FX_LIGHTSTRIKE04 |  | glow, own geometry | 200 | 0x1200 |
| teleport | 500 | 774, 775 | PARTICLE_SPARK02 | PARTICLE_SPARK02 `5/g1` |  | 170 | 0x200 |
| temptex | 1 | 779 |  |  | texture swap |  |  |
| terrorsprinter | 1 | 1167 | Fx_circle03 |  | custom, flat quad |  | 0x200,0x2200 |
| torchsmoke | 200 | 787 | PARTICLE_FIRE01 | PARTICLE_FIRE01 `0x15/g4` | glow |  | 0x204 |
| transdim | 1 | 1004 | FX_NOISE, fx_transdim_sign |  | flat quad |  | 0x2200 |
| trap01 | 1 | 890 | FX_RUNES01 |  | flat quad |  |  |
| trap01_parent | 1 | 889 |  |  |  |  |  |
| trap02_ghost | 1 | 893 | PARTICLE_FACE01 |  | glow |  | 0x20000 |
| trap02_parent | 1 | 891 |  |  | none |  |  |
| trap02_pill | 1 | 892 | PARTICLE_BUBBLE01 |  | glow |  |  |
| trap03_laser | 1 | 895 | FX_LIGHTNING01, PARTICLE_GLOW06 |  | glow, own geometry |  | 0x10 |
| trap03_parent | 1 | 894 |  |  | none |  |  |
| twister | 250 | 826 | PARTICLE_CLOUD01 | PARTICLE_CLOUD01 `0x44/g1` |  |  | 0x600 |
| uw_glyph | 1 | 1175, 1176, 1177, 1178 | FX_MULTITEXBASE06, fx_demonform_demon |  | model, glow, own geometry |  |  |
| uw_glyph_fire | 300 | 1179 | FX_MULTITEXBASE03, FX_MULTITEXBASE06, PARTICLE_GLOW03 | PARTICLE_GLOW03 `0x19/g1` | model |  |  |
| vamp_sm_cast | 200 | 863 | FX_TRIBALS2_VAMP, FX_TRIBALS2_VAMP_G, PARTICLE_GLOW03, PARTICLE_MULTI01, PARTICLE_SPARK06, PARTICLE_SPARK07 | PARTICLE_GLOW03 `0x19/g1`; PARTICLE_MULTI01 `0x119/g2` | flat quad, glow | 35, 250 | 0x200,0x40 |
| vamp_sm_hit | 250 | 862 | FX_GHOST, PARTICLE_DOTS03, PARTICLE_GLOW07, PARTICLE_MULTI02 | PARTICLE_GLOW07 `0x19/g1`; PARTICLE_DOTS03 `0x4c/g1` | glow, own geometry | 150, 200 | 0x1200,0x204,0x40 |
| walloffire | 250 | 1006 | PARTICLE_FIRE03 | PARTICLE_FIRE03 `0xc/g1` | glow | 100 | 0xc00 |
| walloffire_line | 250 | 1007 | PARTICLE_FIRE02 | PARTICLE_FIRE02 `0x99/g4` |  | 200 | 0x400 |
| windstrike | 200 | 831 | PARTICLE_CLOUD01 | PARTICLE_CLOUD01 `0x64/g1` |  |  | 0x50 |
| zeitkontrolle | 250 | 859 | PARTICLE_GLOW03, PARTICLE_SPARK04 | PARTICLE_SPARK04 `0x19/g1` | flat quad |  | 0x200 |
| zhadum | 1 | 1165 | particle_glow01 (never drawn) |  | glow |  | 0x400 |

## The bolts

**Confirmed** by code unless marked otherwise, **seen** where marked.

| Bolt | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The Seraphim's railgun | 801 | `cParticleSystem_railgun` (`0x897E20`) | `0x77E7A0`, `0x77EBC0`, `0x77EB70`, `0x77EF50` |
| Her BFG | 875 | `cParticleSystem_bfg` (`0x897E40`) | `0x77F0F0`, `0x77F290`, `0x77F1C0`, `0x77F520` |
| The Mage's fireball (spell 5) | 778 | `cParticleSystem_firestrike` (`0x897904`) | `0x76BAE0`, `0x76BDD0`, `0x76BBD0`, `0x76BE80` |
| The Daemon's 1103 | 1159 | `cParticleSystem_emperor` (`0x898E9C`) | `0x7BD9B0`, `0x7BDB50`, `0x7BDA50`, `0x7BDC50` |

The fireball is 778 (`sdk_CREATE(0x30A)` at `0x523834`): 776, the catalogue's `fireball`, is a weapon's glow that `cWeapon3D` makes (`0x5CDDAD`, below), not the spell's.
The Daemon's 1103 makes 1159 by the FX event `0x91` (`0x51B0EF`).
801 at `0x4E369E` is the medium spider's shot.
778 at `0x4E3A84` is the fire ghoul's (73) fireball; 801 at `0x4D3FA8` and 778 at `0x4D4315` are the medium spider's and the fire ghoul's again, in a creature's handler of its event 9 (`0x4D3CD0`); 778 at `0x5354AA` and 1159 at `0x5357B6` are sets 61's and 64's, in the struck creature's handler of a blow, their caster the bearer (docs/re/sets.md, "The blows' fireball and bolts").
`0x57865F` makes nothing: it hands the type 778 to `0x672C90` (not read).
Other makers, not read: 1159 at `0x57529B` and `0x6AAEB6`.

### Their flight

- The system flag `0x10` is the flight (`0x5A67D2` in `0x5A6680`): at each run the system's place moves by its whole speed `+0x98` times the time along its direction `+0x78` to `+0x80`, the direction turns by `+0x8C` (for the type 778 alone its height's part shrinks by 0.9 at each run, `0x5A67F8`), and the object goes to the system's place (`0x5AA330`).
  The flight gathers its targets (`0x5AB490`, `0x5ABD80` at `0x5A694E`) and tests its cell (`0x636D70`, `0x636D20`); a cell that stops it writes `+0x74` 2 (`0x7CBA10`, `0x5A6AEA`).
  It gathers at its new place before it tests the cell, so that the move that brings it into a cell that stops it still strikes what it finds there (`0x5A6AB9` before `0x5A6ADD`).
  It gathers under no flag of its own, at each update of the object, the tick's among them (`0x5A6947`), in a game of one player or on the machine that simulates the object (its `+0x39` the local player's, `0x5A68AD`–`0x5A68C9`); on another machine only 831 and 839 test their cells, and nothing gathers.
  The tick's update of a flyer drawn in the frame before has the time 0 ("Each frame") and moves it not, so that its gathering finds only what came within the reach since that draw's update.
  It hands its hits only a gathering that found one (`0x5A6A3C`).
- A flyer's last update: its gathering and hits come before its cell tests and before its system's run (`0x5A9A0B`), which counts the flyer's time on a clock of its own by the update's time ("Each frame").
  So the update whose step brings it into a cell that stops it, and the update whose run finds its time out, gather and strike at its new place.
  What the run then writes, its flags 0 or its life ended, takes effect at the next update, which flies it no more, or destroys it at its test of life (`0x5A671A`) before any flight.
  A class whose run at its time's end clears neither flies on and gathers until it does: the whirlwind (831) and the emperor (1159) until their last particles die, the ice splinters (839) one update more, the bubble (847) as it shrinks ("The whirlwind and the fire bolt", "The emperor (1159)", "The ice splinters", "The bubble").
  **Seen** for the first three: docs/re/evidence/effects.md, "The whirlwind past its 2 s probed", "The emperor past its 1.14 s probed" and "The ice splinters' update past their 3 s probed".
- The system flies in a frame of its own whose axes lie along the screen's horizontal and vertical on the ground, and the object follows it to the ground through the view (`0x5AA330` by `0x623AD0`, its globals `0xAD7788` to `0xAD77A4` not read): the frame's first axis goes to the world's (1, −1) direction scaled by 1.516 (`MODEL_SCALE`), its second to (1, 1) scaled by `2/√5` of that, 1.356, the camera's tilt.
  So a flight of the speed `v` along the world's unit heading `w` goes `v / √((a / 1.516)² + (b / 1.356)²)` world units a second, `a` and `b` the shares of `w` along the screen's horizontal and vertical: 1.43 `v` along a world axis.
  **Seen**: docs/re/evidence/effects.md, "The railgun's flight probed".
- The flag `0x01` ends a flyer under the ground (`0x5AA3CE`, the ground `0x636310` above it: `+0x74` 1 at `0x5AA411`), the object placed there still; 778 (flags `0x51`) and 1159 (`0x53`) have it, 801 and 875 (`0x50`) not.
  The word 1 is written before the gathering, which tests no life (`0x5AB490`), so that the update that goes under the ground still gathers and strikes at its new place, and the next destroys it ("Each frame").
  A hit or a cell that stops it in that update writes 2 over the 1 (`0x7CBA10` writes the word whole), so that it ends as at a hit: the fireball bursts with its sound, the emperor flares.
- A new place outside the loaded sectors (`0x635C40` at `0x5AA42C`) has the move write the word 1 (`0x5AA463`) and leave the object unplaced (`0x5FC8B0` without `0x5FCCB0`, which writes its place `+0x18`), so that that update's gathering and cell tests take its place of the update before.
- The flag `0x40` puts the system once at its followed object's (`+0x68`) bone (`+0x70`), with the bone's turn, in the object's draw (`0x5A9CAF` to `0x5A9D5C`), and clears itself; so a bolt leaves from its bone and keeps its height (**seen**: the railgun flies at her hand's height over the goblin's head).
- `+0x74`, a word written whole (`0x7CBA10`): 1 ends the system at its next update's test of life ("Each frame"), 2 tells its run that it hit or stopped.
- The FX handler's cases (the table `0x5A5EC4`, `0x5A3B02`): the railgun's kind `0x21` follows the event's caster at its bone 2 (`Bip01 R Hand`, the event's `+0x38`); the BFG's `0x63` the event's target, the staff 3809 (`0x556F50(13)`), at its bone 15 (`weapon_fx01`); the fireball's 1 its caster at the bone 1 (`Bip01 L Hand`, the event's `+0x3C`); the emperor's `0x91` its caster at the bone 2; each takes the event's direction, none the event's point.
- `+0xA9`, written by the handler (`0x5A3A4A` to `0x5A3A7B`, through `0x7CBCB0`), by the event's caster (`+0x8`, kept at the system's `+0x54`):
  - 0 for a caster of an id up to 16, a hero;
  - else the id looked up in the object manager's table (`0x5FE000`): 1 where its slot holds no object, 2 where it holds one and the event's `+0x28` is not 1.0, and 0 where it is 1.0.
- The slot of a caster's id holds no object only while it is empty: a dead creature's object stays in it, and a destroyed one (`sdk_DESTROY`, `0x5FBDB0`, its `+0x14` bit `0x10`) too, until a new object takes its id (`0x600AA0` empties the slot and deletes the old object, and the new one goes in).
  So "gone" is an id that finds nothing, not a caster dead or destroyed, whose id still finds its object or the one that took its slot.
- Each creature's bolt of the makers read (801 at `0x4D3FA8` and `0x4E369E`, 778 at `0x4D4315`, `0x4E3A84`, `0x523834` and `0x5354AA`) is made in the caster's own code, which hands the new object its FX event at once by the object's handler (`0x5A3840`, `cObjectFX`'s virtual table's `+0x18`), the caster's id its own (`+0xC`), with no queue between.
  Nothing runs between the making and the handler, so the caster is found, and a creature's bolt of a game of one player takes 2.
  The height 1.0 that gives 0 is written only by the scripts' queued `Partikel` (`0x59CF4B`, `0x59CF53`, and per style `0x59D038` to `0x59DE97`); every creature's maker read leaves its point unset (`0x4B3590`; the fireball 778's at `0x4D4350`) or writes its `x` alone (`0x51E1EC`).
  So only a height left on the maker's stack at exactly 1.0 could give a creature's bolt 0 (**hypothesis**: never).
  **Hypothesis**: the 1 serves a game of the network, where an event's caster may have no object on the machine that makes the bolt (the network's FX events of `0x7DC260`, not read).
- The base's `+0xB4` is the handle of its light of the light manager, as `0x642B90` returns it (0 where none was made): `0x642EF0` moves the light by it at each draw, and the base's destructor (`0x761A67`–`0x761A79`) hands it to `0x642D90`, which finds its slot, turns it off (`LightEnable`) and clears the slot's number ("The systems' Direct3D lights").

#### The frames of the offsets about a point

Of the makings of the spells and of the arts that make objects (`0x522480`'s cases, the Daemon's `0x51A7EC` and `0x51AEAD`, the creatures' casts' cases `0x528024` to `0x52914E`); **confirmed** by code unless marked otherwise, **seen** where marked.
An offset, a turn or a speed about a point is taken in one of three frames:
- the world's: added to a whole place (`+0x1C`, `+0x20`) in world units, or to a cell in cells, and most of them truncated to whole units (`_ftol`, `0x84A1F4`);
- the models' frame brought to the ground: taken on a system's position or direction (`+0x7C` to `+0x84`, the world's place put into it by `0x6239C0`), and the object put on the ground through the view by `0x623AD0` (`0x5AA330`, "Their flight" above), so that a unit of it is 1.516 world units across the screen and 1.356 up or down it, its turns the screen's;
- flat by the identity: a quad drawn with the identity matrix about its system's position, its units 1.516 world units across and up the screen alike, as the Dwarf's mines' sign is ("The Dwarf's mines").
Every moving object takes its system's place through `0x5AA330`, which the object's update `0x5A6680` calls at each of its motions (`0x5A68A8` the flight `0x10`, `0x5A6C00` the spiral, `0x5A7017` the hop `0x800`, `0x5A79D0` the way to a target `0x20`, `0x5A853E` the homing `0x10000`, and `0x5A7140`, `0x5A7CD4`, `0x5A8959`, `0x5A8C40`, `0x5A91FE`, `0x5A92FB`, `0x5A9576`, `0x5A971B`), so that every speed of a moving object and every distance along its way is in the models' frame.
**Seen** (docs/re/evidence/effects.md, "The offsets' frames probed"):
- the purgatory (23) went 60.4 world units a second along the screen's horizontal toward the goblin, its 40 a second times 1.516;
- the ice splinters (34) took their four directions at −1, 0, 1 and 2 times 15/82.09 about their line to the goblin, of the length 82.09 in the frame for 124.5 world units along the screen's horizontal;
- the Daemon's breath 1102 (in 1098's form) laid its wall's lines along the frame's second axis, 31.5 world units along each of the world's x and y for the first 32.8 of it.

| Art or spell | The offset | Its frame |
|---|---|---|
| The teleport (1) | steps of 10 along the line to the point | the world's (`0x522812` to `0x52294B`) |
| The fire spiral (11) | its flames at `r` about the cast's place | the models' (`0x5A6C00`; **seen**, docs/re/arts.md, "The Mage's other spells") |
| The banishing circle (16), its runes | eight at 200 about the caster, at `i·π/4 + π − 0.5`, `x + 200·sin a` and `y + 200·cos a` truncated | the world's (`0x522DE3`) |
| The banishing circle (16), its run | 700 from the creature's place along the cells' difference | the world's, by cells (`0x59FC1D`, `0x597CB4`; **seen**, docs/re/arts.md, "The Mage's other spells") |
| The purgatory (23) | 40 a second toward its target | the models' (`0x5A780B` to `0x5A79D0`; **seen**, docs/re/evidence/effects.md, "The offsets' frames probed") |
| The hail of meteors (26) | `120 − (rand() % 241)` along each of x and y, whole | the world's (`0x524A83` to `0x524B30`) |
| The whirlwind (29) | its fan's turns about the line | the models' |
| The ice splinters (34) | its fan: `d` the line's length held to 50 to 300, the angles `(15/d)·(i + 1 − n/2)` for `i` from 0 to `n − 1` | the models', `d` too (`0x5259F4` to `0x525B62`; `n/2` a real half for every `n`, `0x525B0C` to `0x525B24`; **seen** for `n` 4, docs/re/evidence/effects.md, "The offsets' frames probed") |
| The ring of frost (35) | eight objects at 170 about the caster, truncated | the world's (`0x52555A`) |
| The changeling (36) | its ring about the caster, truncated | the world's |
| The thorns (39) | `U[−75, 75]` along y, then along x | the world's (`0x52615A` to `0x5261CF`) |
| The plant cage (40) | none | |
| The lost souls (41), their start | `(50·sin a, 50·cos a)` about the caster | the world's (`0x52693D` to `0x5269AF`) |
| The lost souls (41), their flight | 150 a second in three dimensions, turning by at most 3 radians a second toward the target's `Bip01 Neck` (else its root), and where they home on nothing toward the caster's neck jittered by ±50 along each of the frame's two axes on the ground | the models', the jitter too (`0x5A7DBF` to `0x5A853E`; **seen**, docs/re/effects.md, "The lost souls") |
| The death's kiss's skull (1033), its flight | 150 a second in three dimensions, turning by at most 3 radians a second toward its target's `Bip01 Neck` while it lives, else the nearest creature's within about 316, else about the caster's neck jittered by ±50 | the models', the jitter too, as the souls' (`0x5A6680` with the flag `0x10000`, `0x5A7DBF` to `0x5A853E`; **seen**, docs/re/effects.md, "The flying skull") |
| The homing fires (50 and 70), their flight | 250 a second in three dimensions toward the target's `Bip01 Neck` (else its root), turning by at most 3 radians a second | the models' (`0x5A7DBF` to `0x5A853E`; **seen** for 70, docs/re/effects.md, "The homing fires") |
| The Dwarf's mines (56) | the mines at whole places about him; the sign's tongues | the world's; flat by the identity ("The Dwarf's mines") |
| The hell disk (60) | 250 a second in three dimensions, turning | the models' (`0x5A7F4B`, `0x5AA330`; **seen**, docs/re/effects.md, "The hell disk") |
| The fear (67) | five objects at 160, at `0.733 + k·2π/5`, `(cos, sin)` | the world's (`0x528024` to `0x528116`) |
| The ring of flames (69) | rings of `k·160`, `(cos, sin)` | the world's (`0x528CBE` to `0x528D2B`) |
| The fan of flames (71) | its fan about the line | the world's (`0x5290AF` to `0x52914E`) |
| The Daemon's breath (1102), its flight | `150·(1 − t/10)` a second; its reach the line's length in three dimensions from her position to the point, held to 650, and its end where its way from its start is longer; its hops `(1 − t/10)·(z + 80)` times the absolute `cos 3t` in the frame's height | the models' (`0x51AB17` to `0x51AB59`, `0x5A7017`, `0x7AE290`; **seen**, docs/re/effects.md, "The breath (1006)") |
| The Daemon's breath (1102), its wall | its lines at ± its spread across its way, the spread growing at 200 a second | the models' (`0x5B3DC4` to `0x5B3E39`; **seen**, docs/re/evidence/effects.md, "The offsets' frames probed") |
| The Daemon's 1103 | its fan: `d` the line's length in the frame, the height's part too, held to 50 to 300, `(2n + 1)·25/d` radians about the line | the models' (`0x51AF2B` to `0x51B0BC`; the line **seen**, docs/re/evidence/effects.md, "The offsets' frames probed") |
| A creature's spit | `300 + 100·U` along its facing turned into the frame | the models' (**seen**, docs/re/effects.md, "The creatures' spit") |
| The arrows (3070, and the bows' arts' 3069, 3074, 3075, 3077, 3078 and 3079), their flight and their fans | 600 a second in three dimensions for 1.5 s from the left hand toward the target's neck; the `i`-th after the first turned about the vertical by `⌈i/2⌉` times 0.05, 0.15 or 0.01 radians, or round the circle; the `Hardhit`'s ray's points 40 apart | the models' (`0x4DCB80`, `0x5BD2D0`, `0x5BB010`, `0x5BAA60`; **seen**, docs/re/fight.md, "The archers") |

The whirlwind's and the splinters' casts by creatures take the same fan.
The creatures' homing fire 1164 flies as the hell disk does (**seen**, docs/re/effects.md, "The homing fires"); 910 never flies ("Why 910 never flies").
The arrows (`0x5BB010`) are no particle systems, but they fly in the models' frame all the same: their point, their direction and their speed are the frame's, and each step's point goes to the ground through `0x623AD0` (`0x5BAA60`; **seen**, docs/re/fight.md, "The archers").
**Seen**: every flight above goes its speed in the frame in three dimensions, its world place following by 1.516 world units a frame unit across the screen and 1.356 up or down it (docs/re/evidence/effects.md, "The flights' speeds in the frame probed").

#### The turns about the upright and the quads' sides

**Confirmed** by code unless marked otherwise, **seen** where marked.
- **No mirror between the frames.**
  The models' frame has its `x` along the screen's right, its `y` toward the viewer and its `z` up (the camera's rows, "The billboards" above), a left-handed frame as the screen shows it: `x × y` points down, against `z`.
  The camera's matrix is itself a turn (its determinant 1), and Direct3D's view space is left-handed, so that the frame shows left-handed (**confirmed** by code).
  The models' files are right-handed (docs/02 §4.5); the client mirrors their `y` as it loads them (`0x411F50`, the diagonal `(s, −s, s)`, docs/02 §4.1), and in its left-handed frame the mirrored model shows as its file does (docs/re/drawing.md, "The models' turn").
- **A turn about the upright in the frame.**
  `0x653790` of the angle `a` takes `(x, y)` to `(x·cos a + y·sin a, −x·sin a + y·cos a)` ("The billboards" above): its `x` toward its `−y`, anticlockwise as seen from above.
  **Seen**: the Dwarf's burrow's dome, its clock read at its draw (`0x7B99D0`, `+0x20A0`), shows the outline of the file's model mirrored in `y` and turned by `0x653790` of the clock, its upper edge within 1.9 to 6.4 pixels on the mean of the outline so computed and 6.1 to 9.6 of the outline turned an eighth less or not mirrored (docs/re/evidence/effects.md, "The dome and the skull turned beside the game's").
  **Seen**: the skull flying across the screen to the left (its heading read at its draw, `0x7A6040`, `+0x38`) shows its eye's hollow and its jaw, as its model turned by `0x653790` of its heading's angle shows them (docs/re/evidence/effects.md, "The dome and the skull turned beside the game's").
  These draws turn their models by `0x653790` of an angle of the frame before their matrix takes the system's place:
  - the arrowproof's (883, `0x7A0A60`) and the spellproof's (870, `0x7A0490`): the scale `(s, s, sin rise)` (`0x653A80`) times `0x653790` of the turn `+0x20B0`, which falls by 0.5 a second from 0;
  - the demon fire's spheres (`0x7B2DF0`): the inner sphere by `0x653790` of the clock `t` at `0x7B2ED0`, the outer of `1.2456 t` at `0x7B2FF5`, each after its scale (`0x6539D0`);
  - the element stone (`0x789310`): the stone by `0x653790` of its phase `+0x20AC` at `0x789354`, after the scale 2; its signs turned at `0x7894EF`, `0x78955B` and `0x7895C7`;
  - the forge's element (`0x7A7720`): its model by `0x653790` of `2t` at `0x7A7889`, after the scale `(s f, s f, 1)` (`0x653A80`);
  - the gold arrow (856's variant 3, `0x7967B0`): by `0x653790` of its turn `+0x2558` at `0x796843`, which grows by 2 a second ("The generic system's flashes");
  - the iceberg (`0x78DD00`): by `0x653790` of its turn `+0x20AC` at `0x78DD69`, a turn at random;
  - the Dwarf's mine (`0x7BAF30`): its model by `0x653790` of its turn `+0x20AC` at `0x7BAF48`, then the scale 0.4, a turn at random;
  - the spikes of Anducar's demon's rings (`0x7C02B0`) and of the demon prince's fan (`0x7C0AC0`): by `0x653790` at `0x7C031C` and `0x7C0B2C`, turns at random;
  - the stones (`0x786030`): by `0x653790` of the turn `+0x20B0` at `0x786063`, a turn at random;
  - the Underworld's glyph: by `0x653790` at `0x7C4CFD` after the scale 0.35 (`0x7C4C10`), its fire at `0x7C5749` after the scale 0.16 (`0x7C5680`).
  The Underworld's door spikes (`0x7C45C0`) make the turn of `0x653790` at `0x7C4608` and the tilt by 0.6 of `0x653850` at `0x7C461E`, and multiply them tilt first (`0x653B30` at `0x7C462F`): each spike tilts, then turns ("The Underworld's glyphs").
  **Seen**: icebergs whose turns `+0x20AC` were written to 0, π/4 and π/2 lay as `0x653790` of those turns lays the model in the frame (docs/re/evidence/effects.md, "The icebergs' turns beside the game's").
- **The quads' sides.**
  The billboards drawn in the identity lay their texture's top row toward the viewer, the flat quads of `0x7631E0` on the far side ("The billboards", "The other primitives" above), so that the two primitives show one texture as mirror images of each other on the ground.
  The original's draws of `0x761B00` in the identity are six: the goblin mages' ball's cracks (786, `0x774910`, the flags `0x18C`), the floops of 842 (`0x78ED70`, `0x8D`), the speed's twirls and dots (846, `0x79A8F0`, `0x1D`), a blow's splashes (903, `0x7A59E0`, `0x14C`), the mines' sign (1154, `0x7BA830`, `0x8D`) and the gate down (1161, `0x7BEB50`, `0x10D`).
  The style 22's twirls are flat quads of `0x7631E0` ("The casts' sights"), their texture's top row on the far side.
  **Seen**: 37's twirls swirl as `PARTICLE_TWIRL02` flipped top to bottom does (an **estimate** by a measure, since the grown ring's twirls overlap; docs/re/evidence/effects.md, "The twirls' swirl measured").
- **The turns' sense.**
  The flat quads' corners turn by `0x653790`'s formula ("A flat quad" above): for an angle at random over the whole turn the sense shows nothing, but the twirls that turn by their clock (`−1.7·t` and `−1.3·t`, "The ring of poison") turn clockwise as seen from above.
  A camera-facing billboard turns its corners' `x` from the screen's right toward its foot as the angle grows ("The quad's turn" above), so that a particle whose angle grows (its block's spin or its layer's turn, as the generic system's smoke and dusts and the rings of sparks of 856 turning by 1 or 3 radians a second) spins clockwise on the screen.
  The auras of `0x40A690`, their world matrix a turn about the models' upright times the camera's facing matrix ("The effect 33's auras" below), turn the same way (**confirmed** by code: "The effect 33's auras").
  A model turned by `0x653790` of a growing angle turns anticlockwise as seen from above, its near side from the screen's left to its right: the demon fire's spheres, the forge's element and the gold arrow; one of a falling angle, as the arrowproof's and the spellproof's, turns clockwise.
  **Seen**: the gold arrow, its turn probed as it grew, turns so, its outline the model's turned by `0x653790` of the probed turn and taken through the camera's rows, not that of the turn's negative (docs/re/evidence/effects.md, "The gold arrow's turn probed").
- **Two more turns** (**confirmed** by code):
  - The forge's element's square of `FX_FORGE02`: `0x7631E0` turns it by `0x653790` of `2πp + π − 0.1`, `p` its sweep's share falling by 0.5 a second ("The forge's elements").
    Its column's points lie at `(r·sin a, r·cos a)` (`0x7A72E0`).
  - The emblem of Shaddar's marked hero ("Shaddar's slaves"): `0x40A690` of the style 0 takes for the world's transform `0x653790` of the real clock's `t/512` (`0x40A8BD`) with the head's bone's place as its last row (`0x40AAED` to `0x40AB0F`).
    It draws in it the corners `(−15, 0, 12)`, `(−15, 0, 42)`, `(15, 0, 12)` and `(15, 0, 42)` of the `(u, v)` `(0, 1)`, `(0, 0)`, `(1, 1)` and `(1, 0)` (from `0x40A8E6` on), so that its side runs along `x·cos a − y·sin a`, its `x` toward `−y`.

### The railgun (801)

- No particles drawn: its 15, its block and its layer are filled and never emitted (no call of `0x764760`, `0x7640C0` or `0x761B00` in its class).
- Its body (`0x77E7A0`): twelve white vertices of two crossed quads, one flat and one upright, 40 along it and 30 across (`±20`, `±15`), of `FX_PLASMA_CENTER` (128 × 64, a cyan comet whose head lies a quarter along the texture), its `u` 0 at the front and 1 at the back; turned once at its start so that its length lies along the flight (`0x642690` about the axis `x × d`, `0x77EF50`).
  Drawn laid over by its alpha (`SRCALPHA`, `INVSRCALPHA`), the depth tested and not written, both faces, untinted (`0x77EBC0`).
- Before it, for a hero's bolt (`+0xA9` 0), a line of eight glows of `PARTICLE_GLOW01` facing the camera (`0x40DA80`), each of a half side of 15 and the colour (32, 32, 64), added, the first 20 behind its centre and each 5 on.
- Where `+0xA9` is 1, its caster's id finding no object, the draw (`0x77EBC0`) writes its twelve vertices opaque black (`0xFF000000`) before it draws them, so that the bolt is a black streak; no creature's railgun of a game of one player is so ("Their flight").
- It flies at 400 for 2 s at most and ends at its hit or a cell that stops it, with no burst; its light 100; the shot plays `SERA_PLASMASHOT` (2072) with the first bolt (its id pushed at `0x4DDE02`, `playSFX` at `0x4DDE12`, docs/re/sound.md).
- Its start (`0x77EF50`) writes its flags `0x50`, the flight and the placing at the bone ("Their flight"), its speed 400, its light 100, its clock `+0x20A4` 0 and its life `+0x20A0` 1, which its virtual `+0x0C` answers (`0x7AC750`); nothing of it sets the flag `0x400`.
- Its run (`0x77EB70`), at each update of a time above 0 ("Each frame"), adds the time to its clock; at 2 s or more it ends its life, and else, where its word `+0x74` holds the bit 2 (its hit, or a cell that stops it, "Their flight"), it writes its flags 0, clears the bit and ends its life.
  So its 2 s are its updates' time, to which the ticks' add nothing, and it ends in the update of its hit where that update has a time, else in the next that has one; the update after destroys it (its hits: docs/re/arts.md, "The Seraphim's bolts").
  **Seen**: 546 runs of 146 bolts, each of a time of 14 to 34 ms, none of 0 (docs/re/evidence/arts.md, "The railgun's strikes counted").
- **Seen**: a cyan streak, its head forward, in a pale lavender haze about three times its width, leaving her right hand; a shot's two bolts close together; nothing stays at the hit.

### The BFG (875)

- Three glows (`0x762E10`) at its place of `FX_BFG_1`, `2` and `3` (256 × 256 opaque starbursts), each of a half side of 35, added (`ONE`, `ONE`), the depth tested, in greys that pulse by its clock `t` (`0x77F1C0`, `a = 4.21 t`, `0x897E5C`): `⌊127 (sin a + 1)⌋`, 255 less that, and `⌊127 (cos a + 1)⌋`, a period of about 1.49 s.
- A flat quad (`0x7631E0`) of `PARTICLE_GLOW03` under it, of a half side of 60 and the colour (72, 185, 255), added, at its place less `+0xA4` (**hypothesis**: its height over the ground).
- It flies at 200 for 3 s at most, through what it hits (its hit, `0x5AC485`, writes nothing to `+0x74` and strikes once a second, docs/re/arts.md, "The Seraphim's bolts"), and ends at 3 s or at a cell that stops it; its light 120; its start plays `SERA_PLASMASHOT_BIG` (2073) once at its own object, which it follows as it flies (`0x77F520`, its `+0xAC` the FX object's id).
  **Seen**: a goblin met 1.12 s after its first strike struck at once, one met under its cooldown struck as the cooldown ran out, one that left its reach before then never, and a spider within its reach for 1.25 s struck at its entry and again 1.02 s later (docs/re/evidence/effects.md, "The BFG's strikes once a second probed").
- Its run (`0x77F1C0`) adds its time to its clock `+0x20A4`: at 3 s or more it ends its life (`+0x20A0` 0), and before, where its word holds the bit 2 (a cell that stops it), it writes its flags 0, clears the bit and ends its life.
  The update of either has gathered and struck at its new place first ("Their flight").
- **Seen**: a white starburst leaving the staff's tip, breathing in its size and whiteness, a cyan glow on the ground below it; it passed through the goblin and flew on; by night as by day.
  **Seen**: by day at the zoom 1 its starburst's bright core is some 0.54 of the hero's height wide and its ground glow 1.2 (docs/re/evidence/effects.md, "The BFG and the braziers beside the game's by day").

### The fireball (778)

- `PARTICLE_FIRE01`'s flames, 50 at most, left in the world along its way (no flag 2): one every 0.07 s (times 1.5 and 2.2 at the detail levels 1 and 0), each of a half side of 15 growing by 16 a second, turned at random, drifting by up to 4 a second along each axis, living 0.73 s (its layer's life −350 a second), drawn added and turned (the flags `0x15`), white, its frame of the 4 × 4 its age's (`⌊(255 − life) · 16 / 256⌋`: the flip-book once over its life).
- Its life is `2 + 0.5 L` seconds and its speed `150 + 10 L` (for a hero, `+0xA9` 0; else `130 + 8 L`), at most 500, `L` the event's word `+0x40` (`0x76BE80`: `2·(5 L + 75)` at `0x76BEF0`, `8 L + 130` at `0x76BF05`); its start plays `MAGE_FEUERBALL_CAST` (2000).
  **Seen**: docs/re/evidence/effects.md, "The magic skeletons' fireball probed".
- At its hit (`0x5AC015`) or a cell that stops it: `MAGE_FEUERBALL_HIT` (2001), its flight stopped, one flame more of its burst's block (a half side of 10, a drift of up to 20, within 15 of its place), and no more; at its time's end no more and no burst; the system ends with its last flame.
  Its run (`0x76BBD0`) counts its clock `+0x20A0` against its life `+0x20A4`: at its word's bit 2 it writes its flags 0 and its state 1, bursting at its next run, and past its life its flags 0 and its state 2, its flames burning out.
  So its flight stops after the update that has gathered and struck at its new place ("Their flight"), and its life (`+0x20AC`) ends at the first run of its state 2 that finds no flame alive (`0x7640C0`).
  Under the ground (its flag `0x01`) it still gathers and strikes in that update: a creature struck there, or a cell that stops it, writes the word 2 over the ground's 1, so that it bursts as at a hit, and else it goes at the next update with no burst and no sound.
- Its light is 200, and a Direct3D point light (`0x642B90`) of (1, 0.8, 0.4), a range of 200 and the attenuation (1, 0, 0.000125) follows it.
- `PARTICLE_FIRE04` (a cyan green) takes the place of `FIRE01` where `+0xA9` is 1, its caster's id finding no object, and its variant not 1; no creature's fireball of a game of one player is so ("Their flight").
- **Seen**: a white and yellow head with a broad orange plume back to the Mage's hand; at the goblin it stops and blooms into an orange ball with dark red edges, gone within about a second.

### The emperor (1159)

- Rays of `PARTICLE_LIGHTNING01`'s 2 × 2 frames (forked bolts rooted at their foot), 400 at most, riding with it (the flag 2): one every 0.005 s for its first 1.14 s, each of a half side of 10 ± 7, turned at random about its foot, a frame at random, living 0.21 s (some 42 at once), drawn standing on their foot at its centre (the flags `0x18D`: `0x80` a quad its half side across and twice that up from the particle, `0x04` turned about that foot), added by their alpha, in a ramp whose entry `i` is (`⌊220 i / 256⌋`, `⌊220 i / 256⌋`, `⌊255 i / 256⌋`).
- While it makes them, a glow of the style 5 (`PARTICLE_GLOW03`, `ONE`, `ONE`) of (224, 224, 255) at its centre, of a half side of `(10 + 4 · rand)` times its scale, flickering.
- It flies at 500, slowing by `⌊300 · dt⌋` at each run, its speed `+0x98` a whole number; at its hit (`0x5B097E`: `+0x78` 1, `+0x74` 2) it stops and follows its first target's neck (bone 3, `Bip01 Neck`), and flares 2 s more, its rays' size and spread and its glow 1.75 times as large; a cell that stops it flares where it stops; no light, no sound.
  So at 60 frames a second each run takes 4 or 5 from its speed, `300 · dt` lying about 5 and truncated, some 256 a second in all: 500, 495, 491, 487 and on, 150 at its clock 1.367 s (**seen**: docs/re/evidence/effects.md, "The emperor past its 1.14 s probed").
- Its run (`0x7BDA50`) makes its rays while its clock `+0x20A0` is below its time `+0x20A8` (1.14 s, at its hit or a cell the clock then and 2 more), and ends its life (`+0x20A4` 0) at the first run past that time that finds no ray alive (`0x7640C0`).
  At its word's bit 2 it writes its flags `0x202` where its hit wrote `+0x78` 1 (`0x7CBA50` at `0x5B0987`), else 2, the flight's `0x10` gone either way.
  Until then its flags stay `0x53`, but for the `0x40` that clears itself at its first draw ("Their flight"), so that a bolt that strikes nothing flies on, slowing, past its 1.14 s and gathers until its last ray dies, some 0.21 s more, and may strike its first creature then.
  **Seen**: one that struck nothing flew on 54 world units past its 1.14 s to its clock 1.367 s, and one struck a skeleton warrior at its 1.250 s and flared, its flags `0x202` and its rays' time 3.267 (docs/re/evidence/effects.md, "The emperor past its 1.14 s probed").
- **Seen**: the bolts leave about 2 s after the click, each a small white ball with violet and white rays; two hit the goblin and stayed on its chest as a large crackling ball for about 2 s, the third flew on.
- **Seen**: docs/re/evidence/effects.md, "The emperor's flare's time probed".
  So its clock runs at the real time, and a struck bolt's lightning lasts 2 s and the rays' 0.21 s after its hit, a bolt that strikes nothing 1.14 s and the same; the hits came 1.9 to 2.05 s after the order.
- **Seen**: the flare's rays near white with a faint blue, green or lilac cast over the grass, the near-white pixels about the struck goblin of the mean (239, 243, 231) and the paler ones (166, 177, 145), whole to 4.0 s after the order and gone by 4.3 s (docs/re/evidence/effects.md, "The emperor's flare beside the game's").
- Set 64's bolts (`0x5357B6`) take the direction (0, 0, 0) at a struck creature on the ground, so that they stay at the bearer's right hand, where the event `0x91` starts them, and end unstruck (docs/re/sets.md, "The blows' fireball and bolts").
  **Seen**: three bolts at once, a large white crackling ball of lightning at the bearer's right hand that follows the swing for some 1.3 s and is gone (docs/re/evidence/sets.md, "Set 64's bolts and set 61's fireball at a held goblin").

### 776, a weapon's glow

`cWeapon3D` (`0x5CDD5D` to `0x5CDE3E`) makes it for a weapon of a bonus's style 1 to 5 (`0x5CEA50`) whose model has the bone 18 `weapon_gl01`, by the FX event `0xB` with the weapon its caster, `+0x38` 1 and `+0x3C` the style (**confirmed** by code; **seen** below).
Its start (`0x76B5F0`) fills a ramp of white, a style's colour over 8 entries (1 red (0.5, 0.2, 0.2), 2 green (0.2, 0.5, 0.2), 3 grey (0.3, 0.3, 0.3), 4 blue (0.2, 0.2, 0.5), else violet (0.4, 0.2, 0.5)), a darker one at the alpha 0.8 over 192 ((0.3, 0.1, 0.1), (0.1, 0.3, 0.1), (0.2, 0.2, 0.2), (0.1, 0.1, 0.3), (0.3, 0.2, 0.3)) and to transparent over 56; its layer's life −1000 and size −2.7, a block of the size 3 every 0.005 s times the detail's factor; its flags `0x1200`, its light 250.
Its update (`0x76B4C0`) emits at its point 0 in the state 0; its draw (`0x76B540`) draws `PARTICLE_GLOW01` billboards (the flags 9) and, while it emits, a `PARTICLE_FLARE02` glow at the point 0 of a half side of `17 + 3 p`, `p = (sin 2t + 1) / 2`.

**The bonus's style** (`0x5CEA50`, **confirmed** by code): the weapon's bonus records in turn, its own (`+0x118`) first and then each of the list `+0x100` (records of `0x82` bytes), and in each its eight slots in order; a slot counts where its condition (`+0x3A`) or its effect (`+0x4A`) is not 0, and its effect's low 16 bits of 1 to 51 give a style by a byte table (`0x5CEBA8`), the first that gives one deciding:

| Style | Its colour | The effects |
|---|---|---|
| 1 | red | 5, 11, 23, 24 |
| 2 | green | 2, 16, 25, 26 |
| 3 | grey | 1, 28, 29, 33 |
| 4 | blue | 4, 27, 34, 35 |
| 5 | violet | 3, 7 to 10, 13, 15, 17 to 22, 30 to 32, 36 to 40, 42, 43, 51 |

The effects 6, 12, 14, 41 and 44 to 50, those of 52 to 199, 0, and those from 200 give none (`0x5CEABB` passes over 200 and above, `0x5CEAC2` takes one off and `0x5CEAC3` passes over what is then above 50), and a weapon of none has no glow.
The byte table holds 51 entries, the effect less one its index, each an entry of the jump table `0x5CEB8C`: 0 the style 3 (`0x5CEB45`), 1 the style 2 (`0x5CEB34`), 2 and 5 the style 5 (`0x5CEB78`, `0x5CEB67`), 3 the style 4 (`0x5CEB56`), 4 the style 1 (`0x5CEB23`), 6 none (`0x5CEAD7`).
**Seen**: docs/re/evidence/effects.md, "The staff 1715's glow style probed".
Each style is the element of the spell of the effect's number in the spells' table: the element 4 red, 3 green, 2 grey, 1 blue, 5 and most of 0 violet; so the effects 1 to 51 are the spells' numbers, as the magic bonus's lists write them into a slot (docs/re/items.md, "The magic bonus (`0x5D4CE0`)"; **hypothesis**, strong: the two tables agree).

**The bone, the time and the look** (**confirmed** by code unless marked):

- **The bone.** Before it makes the object, the switch takes the name of the entry 18 of the bones' table (`0x401000` with `0x12` at `0x5CDD82`, `weapon_gl01` at `0x8E7440`) and looks it up in the weapon's own model (`0x44CD00`: false while the model is not loaded, its `+0x14` bit 26 clear; else `GrannyGetBoneIndexFromName` through `0x403600`, which answers 0 for a bone found); without the bone it makes nothing.
  `stdfx_bone01` plays no part in it: that bone is the item's own blue glow's ("The arrows' elements", `0x5BEE90`).
- **Where.** The FX handler's case `0xB` (`0x5A4F30`) follows the weapon (`+0x68` the event's caster) at its root (`+0x70` 0) and lays its point 0 at the bone 18 (`+0x72` `0x12`), which the system's flag `0x1000` moves there at each frame; its event of `+0x38` 0 ends it (`0x7CBA90`).
- **When.** The switch is `cWeapon3D`'s virtual `+0x30` (the table at `0x891DE0`): the equipping's attach of an item's model to its creature's bone (`0x555300`) calls it on as the model is put on (the item's `+0x14` bit `0x1000` set), off where the creature's `+0x14` has the bit `0x2000` (the Vampiress's night form), and the unequipping (`0x556A30`) calls it off.
  So the glow stays while the weapon is in the hand, at rest as in a fight; its system emits all the while and its flare is drawn while it emits.
  **Seen**: docs/re/evidence/effects.md, "The staffs' glows in hand and at the Gladiator's death".
- **At a creature's death and after** (**confirmed** by code and **seen** below).
  The dying action's start loads the creature's model anew (`0x53F338`–`0x53F363`, docs/re/fight.md, "The bodies' end"): its `+0x28` with 0 (`0x5559E0`) runs the equipment's reset (`0x555CB0`), which calls the switch off for each item put on (the item's `+0x14` bit `0x1000`) and so ends its glow, and its `+0x28` with 1 attaches each item again (`0x555300`), which calls the switch on and makes a new glow; neither is the unequipping.
  So the glow is made anew at the death and lies on the corpse with its weapon while the body lies.
  The body's vanishing (`0x54140A`) hides it and takes it out of its cell's chain but touches neither its items nor their glows; its destruction (`sdk_DESTROY`, `0x5FBDB0` with the flag 1, from the sub-mode 3 at `0x542937`) destroys its items and runs the equipment's reset, whose switch off ends each glow (a creature's `sdk_DESTROY` calls its model's `+0x28` at `0x5FC025` and `0x5FC02E` and the unequipping of its slot 18 at `0x5FC036`; which of them runs the reset is not read).
  So a dead creature's glow outlives its body's vanishing, alone where its weapon was, until the destruction: 20 s and 25 s after the death at `DETAILLEVEL` 2, 5 s and 10 s at 1, 2 s and 7 s at 0.
  **Seen**: docs/re/evidence/effects.md, "The weapons' glows at their bearers' deaths".
- **Its look.** The flare is `PARTICLE_FLARE02` drawn in white (`0x762E10` with `0xFFFFFFFF` from `0x76B540`) and added: the texture's own colours, a white core in lilac rings to a dark violet rim, whatever the style, so a staff's head shows a violet sphere of 34 to 40 units across.
  The style colours the sparks alone, white as they are born, its colour after.
  Born at the bone every 0.005 s and left where they are born, the sparks draw a short trail behind the bone as the weapon moves (**hypothesis** for the whitish arc behind the priest's sphere below).
- **The Sakkara High Priest**: the type 312 (`PRIEST.GRN`) that every campaign tree's start script makes at `pos_boss2_209` (3780, 99) for the quest 209, holding the staff 1715 (`STAFF_MAGE.GRN`, the model 1530).
  The staff's model has `weapon_gl01` at its head, about 71 units from its grip's bone, and no `stdfx_bone01`; its type has no second renderer's flag (`items.pak` flags `0x00080502`, docs/re/drawing.md, "The models' effects"), and no FX object, light or cast of his draws the sphere.
  `CreateNPC` makes the staff anew by the item maker (docs/re/items.md, "A creature's items"): the template of 1715 gives its first slot a spell of the magic bonus's list 25 where its first entry's roll passes (the chance 33), else the effect 807 or 806, of no style, and the quality pass of the key `rand() % 4` may add slots; the record of `Weapon.pak` (the effects 813, 807, 34, 33 and 860) never reaches the weapon.
  So whether a priest's staff glows, and in which colour, is rolled as he is made (**confirmed** by code; the share not counted).
  **Seen**, the priest fighting the Daemon: at the staff's head a lilac disc of a sphere's look with a white core, the flare, and a whitish arc behind it.
  **Seen**: docs/re/evidence/effects.md, "The priest's staff in two new games".
- **Which weapons.** Of the weapons' models (the `items.pak` types of the categories 5 and 33), 123 have `weapon_gl01` and 3 `stdfx_bone01` (`SeraLanze01`, `Seraphim_LongSword` and `Sword_long01`, the last two with both); 134 `Weapon.pak` records hold an effect of a style in their own slots on a model with `weapon_gl01`, the fixed items among them.
  Any weapon in hand with that bone and a slot of a style glows, a creature's whose made slot holds a spell as a hero's: the Seraphim's tree alone arms creatures of 20 types through `CreateNPC` with the staffs 1715, 1874, 2170 and 2765, the swords 1714, 1718 and 1750 and the fighting staff 1852 (**estimate**), and the fills' pools more.

### The unique weapons' effects

**Confirmed** by code unless marked; the whip's and the wings' **seen**.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The whip 3073's | 824 `FX_MAGICWHIP` | `cParticleSystem_magicwhip` (`0x89807C`) | `0x787120`, `0x787760`, `0x787330`, `0x7874A0` |
| A streak of the wings 4010 and 4092 | 837 `FX_MAGICSTREAK` | `cParticleSystem_magicstreak` (`0x89809C`) | `0x7877C0`, `0x788120`, `0x787AC0`, `0x787E70` |
| The sword 1771's | 858 `FX_MAGICWORMS` | `cParticleSystem_magicworms` (`0x897D80`) | `0x77C500`, `0x77C870`, `0x77C590`, `0x77C600` |

`cWeapon3D`'s switch (`0x5CDB60`, its argument on) makes them as its model is put on, each by an FX event with the weapon its caster and `+0x38` 1, kept in the weapon (`+0x1A4`, the list `+0x1C4`, `+0x1A8`); its argument off sends the same kinds with `+0x38` 0, which turns each off and ends it (the handlers' `0x7CBA90`, the signal 1).
- The handler's cases start with the bone 15 in hand (`0x5A3B02`).
- The whip (3073, `0x428190`): one 824 by the kind `0x33`, following the weapon at its bone 15, `weapon_fx01` (`0x5A4FE0`).
- The wings (4010 and 4092, `0x4282F0`): one 837 for each of the model's streak bones, by the kind `0x3C`, its `+0x3C` the bone's index from `fx_streak01` (the bone `0x1A` and on, `0x5A5000`).
- The sword (1771, `0x428360`): one 858 by the kind `0x52`, following the weapon at its root, its points 0 and 1 at its bones 15 and 16 (`0x5A5207`).

**The whip (824).**
- Its constructor: fifty points, each a place and a velocity, hanging from the first 1.5 apart (`(0, −1.5 i, 0)`); `PARTICLE_GLOW01`; a quad of the half side 4 whose corners are (0, 0, 128), (64, 64, 128), (0, 64, 128) and (64, 0, 128), opaque.
- Its start: its clock 0, the flag `0x200` (it follows its bone), no speed.
- Its run (`0x787330`), each frame whatever its time: the first point at its place; then each next point 1.5 from the one before it, along its own offset from it plus its velocity, its velocity its move times 0.675 (`13.5 · 0.05`).
- Its draw: the quad facing the camera at each of the fifty points, blended by its alpha onto the frame and added, its depth tested and not written.
- So a whip of fifty blue glows trails from the weapon and swings after it as it moves.

**A streak (837).**
- Its constructor: fifty points at its place; `PARTICLE_GLOW01`; a small quad of the half side 1.5, its corners (0, 0, 192), (128, 128, 192), (0, 128, 192) and (128, 0, 192), opaque, and a large one of the half side 10, its corners (0, 0, 64), (32, 32, 64), (0, 32, 64) and (32, 0, 64) at the alpha 64.
- Its run (`0x787AC0`): its clock; its bone's `x` axis by its turn (`+0x14`); its time held at 0.5 s and cut into `⌊200·t⌋` steps; at each step its first point is moved on along its way from where it stood to its place, and each next point lies 0.75 from the one before, along its offset plus its velocity plus the axis times a weight that falls from 0.7 by 0.014 a point, its velocity its move times 0.675.
- Its draw: as the whip's, both quads at each point.
- So each streak bone of the wings trails a ribbon of fifty small blue glows in a faint blue haze, drawn out along the bone and lagging as the wings move.

**The sword's worms (858).**
- Its start (`0x77C870`): a ramp of (255, 68, 68) at the alpha 0; one layer, the life −500 a second (0.51 s); one block of the size 1 within 40 of its place each way, one every 0.02 s times the detail's factor; the flags `0x1204`.
- Its run: its particles aged and, in the state 0, emitted; in the state 1, gone with its last.
- Its draw: its particles as billboards of `PARTICLE_GLOW01` (the flags 3: the ramp's first words, its corners, at the alpha of its life, their own alpha 0, added by it); then a line of glows (`0x40DA80`, "The arrows' elements") from its point 0 to its point 1, both offset by its origin `+0x5C` (`0x77C67D`, `0x77C68A`), of the density 0.5, each glow's half side from 3 to 4 at random (`rand()`, its last argument 4), in (255, 64, 64).
- So red sparks flicker about the sword, short-lived, within 40 of its root each way, along a line of red glows down its blade from its bone `weapon_fx01` to `weapon_fx02` (on its model `sword_vampire` 52 and 4.8 units from its root: its tip and its foot).
- **Seen**: the Seraphim's whip a violet glowing band hanging from her hand; her wings eight blue-white streaks spread out from her back, each as long as she is tall.

The wings worn make no glow 776 (**confirmed** by code and **seen**): an item worn in the slot 17 is a `cArmor3D`, whose switch (`0x5B9E10`, its argument on) makes the streaks (`0x3C`) of a type that `0x4282F0` admits and nothing else; `cWeapon3D`'s switch, which alone asks the bonus's style (`0x5CEA50`, called at `0x5CDD64` only), serves the weapons in hand.
**Seen**: docs/re/evidence/effects.md, "The wings worn without a glow".

## The breath of fire

**Confirmed** by code unless marked otherwise, **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The Daemon's breath 1102 | 1006 | `cParticleSystem_walloffire` (`0x898AB4`) | `0x7AE200`, `0x7AE4F0`, `0x7AE290`, `0x7AE5A0` |
| A fire of its wall | 1007 | `cParticleSystem_walloffire_line` (`0x898AD8`) | `0x7AEAF0`, `0x7AEBF0`, `0x7AEB80`, `0x7AEC60` |

### The breath (1006)

- Its start keeps its place as its start (`+0x20B8`), its event's `+0x4C` as its reach, held to 650 (`+0x20B4`), its `+0x48` (`+0x20A8`, unused), its speed `+0x98` 150 (`0x7AE630`), its flags `0xC00` and its light 100.
  **Seen**: docs/re/evidence/effects.md, "The breath's event probed".
- Its particles are a fire of the smoke class's make ("The fires and smokes" above), two layers of `PARTICLE_FIRE03` emitted at its place (no flag 2, so they stay in the world as it moves): the flame (the layer's life −100 a second and size +12; the block of buoyancy −35 ± 34, size 5 ± 0.5, angle π ± π, velocity ± 0.5, place ± 9 along x, 0.01 s) in the fires' ramp A, and one in five the smoke (life −130, size +15; buoyancy −35 ± 5, size 3 ± 1, angle π ± π, spin ± 2, the rest alike) in the fire smokes' ramp B at its whole alpha; the intervals times 1.5 and 2.2 at the detail levels 1 and 0; 250 particles at most.
- Its run (`0x7AE290`), in its state `+0x20C4`:
  - 0, flying: the layers' wind from the renderer's vector, as the smoke class takes it; its particles aged, and new ones emitted along its way; farther than its reach from its start it clears its flags (no more hits) and goes to 1.
  - 1, stopped: its particles aged, none emitted; `+0x20AC` grows by 200 a second to 200, and every 0.15 s (`+0x20B0`) it asks for the action 1 of the type 1007 (`+0x84`), its data the spread `⌊+0x20AC⌋` (`+0x88`) and its direction its way turned a quarter (`+0x8C` … `+0x94`), which makes the wall's pair of fires (`0x5B2600` at `0x5B3E39`: at ± the spread along that direction, each on ground that `0x636890` admits, at the ground's height `0x636310`, its FX event a copy of the breath's); at 200 it lives while a particle does.
- Its draw (`0x7AE4F0`): its particles as billboards of the flags `0x0C` (the ramp's colour, turned; neither `0x01` nor `0x10`, so with its two layers the flame added by its alpha and the smoke laid over, "The billboards"), untinted; then a glow (`0x762E10`) at its place, of a half side of 20, the style 5 (`PARTICLE_GLOW03`, `ONE`, `ONE`), white, its depth tested; both while it lives, so that the glow stays where it stopped until its last flame dies.
- **Its hop and the fires it leaves** (**confirmed** by code; not seen).
  The handler's case `0x87` (`0x5A5631`) puts the system at the event's point, keeps the event's direction (`+0x78` … `+0x80`), the hop's height `H` the event's `z` plus 80 (`+0xAC`, `0x89078C`), its time `T` 10 s (`+0x84`, `0x5A566F`), the ground's height under it (`+0xB4`, `0x636520`) and its rate `ω` 3 radians a second (`+0xB0`, `0x5A5689`), whatever the caster or the level.
  So the hop of the system flag `0x800` ("The body parts") carries it at `150·(1 − t/10)` along its way, at `(1 − t/10)·H·|cos 3t|` over the ground, and at each crossing of `cos 3t` through 0 (`0x5A6F46`–`0x5A6FA2`: its sign changes between the frame's start and its end) calls `0x5AA560` with its place: at `t = π/6 + kπ/3`, 0.52, 1.57, 2.62, 3.67, 4.71 and 5.76 s after its start, one every 1.05 s, where it touches the ground, about 77, 217, 341, 449, 540 and 615 units along its way (**estimate**: the way's length by that speed, straight).
  Its run clears its system's flags as it passes its reach (`0x7AE290`, the state 1), which ends the hop with them: none falls after it stops, so a breath of a reach under 77 leaves none and one of the whole 650 six.
  Each bounce makes, at the place it is given, an object 878 started by the FX event `0x65` of the variant 1 (`+0x38`), its caster the breath's (`+0x54`), no target ("The steps' small fire" below), then an object 1009 by the FX event `0x89`, no caster and the variant 0 (`0x5AA665`, `0x5AA6E0`); both kinds take the kind 7's case (`0x5A5AE2`), the system standing at the event's point.
- **The bounce's sparks (1009)**: `cParticleSystem_sparks` (virtual table `0x898AFC`; constructor `0x7AEFC0`, start `0x7AF2E0`, run `0x7AF050`, draw `0x7AF0C0`), 80 particles of `PARTICLE_SPARK06`.
  Its start, for the variant 0 alone: one layer of the life −200 a second (1.275 s) and the size −2; one block of the buoyancy 110 ± 40 (they fall), the size 7 ± 2, the angle π ± π, the velocity (0, 0, 140) ± (30, 30, 60), the place ± (7, 7, 0), the interval 0, a burst of all 80; its ramp from a white of 254 at the birth to (254, 129, 74) over 100 entries and to black over 156, its alpha 0 throughout, which its draw does not take; its light 200, its flags 0, its speed 0.
  Its run: the burst at its clock's 0, then its sparks aged; it lives while one does.
  Its draw: billboards of the flags `0x19` (the ramp's colour, added whole, not turned), the grid 1, no trail, untinted.
  So a fountain of white and orange sparks leaps up where the breath bounces and falls back within a second and a quarter, lighting the night by 200 for as long.
- **Its frame and its reach** (**confirmed** by code and **seen**): the maker (`0x51AA29` to `0x51AB59`) puts the action's point with its ground's height into the models' frame (`0x6239C0`) and takes its distance in three dimensions from the Daemon's position there (`+0x7C` to `+0x84`, her mount's where she rides), as the event's `+0x4C`, which the start holds to 650.
  Where she rides (her `+0x14` bit `0x2` with a mount's id at `+0x1EC`, docs/re/horses.md), a flag of the maker's own (`0x51AA34` to `0x51AA59`) takes 65 (`0x8910D4`, the float 65.0) off the point's height less the mount's (`0x51AB33` to `0x51AB39`), so that the reach is counted from 65 over the mount's position, a rider's seat (**confirmed** by code).
  The event's direction is the unit vector of the same difference (`0x51AB88` to `0x51ABA6`, copied at `0x51ACEB`), so that it too aims from there; on foot both are her own position's (**confirmed** by code).
  Where the mount is no `cObject3D` her own position is taken with the flag still set (`0x51AA94` to `0x51AAF8`).
  The breath forbids horseback, the horse refusing it before the executor runs (docs/re/arts.md, "The blends of the arts' clips"; docs/re/horses.md, "Fighting from horseback"), so that a hero's breath never takes the 65.
  Its run (`0x7AE290`) stops it once its position lies farther than that, in three dimensions of the frame, from its start `+0x20B8`; the hop (`0x5A6DF7` to `0x5A7040`) moves it by its whole speed times the time times `(T − t)/T` along its direction in the frame, and its height, the frame's, is `(T − t)/T · H · |cos ωt|` over the ground's `+0xB4`.
  So its speed, its reach and its hop's height are the models' frame's: 150 at its start, 227 world units a second across the screen and 203 up or down it, and the reach of 650 is 985 world units across the screen and 881 up or down it.
  **Seen**: docs/re/evidence/effects.md, "The breath's reach probed across and down the screen".
- **Its hop's height** (**confirmed** by code): the maker sends the event `0x87` from the Daemon's position in the frame (`0x4B2FF0`, her `+0x7C` … `+0x84`, at `0x51AD15` to `0x51AD3A`), so that `H` is her height in the frame plus 80, over the ground's height under the breath's start, which the handler takes once (`+0xB4`) and the hop keeps for its whole flight (`0x5A6FCA` to `0x5A6FF0`).
  Her height in the frame is her standing height, the ground's under her, and the start's `+0xB4` is the same height (**seen**: docs/re/evidence/effects.md, "The breath's hop on a hill probed").
  So on high ground the hop rises `ground + 80` over the ground at its start, its peak at `2·ground + 80` in the frame's height, and its lows keep the start's ground all along its way, over lower or higher ground alike.
  **Seen** (docs/re/evidence/effects.md, "The breath's hop on a hill probed"): on the ground's height 47.5, `H` 127.5, the first step 174.6 high, the peaks 161.7 at 1.05 s and 148.4 at 2.08 s as `47.5 + (1 − t/10)·127.5`, the lows 47.5 over ground down to some 30.
  Its reach's distance in three dimensions counts the hop's height from its start, so that a reach under `H` stops it after its first step, straight up over its start.
  **Seen** (docs/re/evidence/effects.md, "The breath's hop on a hill probed"): a point 8 cells off gave the reach 338.15, and the breath stopped at 2.60 s, 339 units off in the frame's plane and 5 over its start's height; an order whose reach came to 0 stopped it after its first step, 127 straight up, where its wall of fires rose.

### A fire of its wall (1007)

- Its start: its event's `+0x48` its seconds (`+0x20A4`; **seen** 10 at each fire of the breath, at `0x7AEC67`), its flags `0x400` (its hits) and its light 200.
- One layer of `PARTICLE_FIRE02`'s 4 × 4 frames: the layer's life −100 a second and size −17; the block of size 40 ± 10, place ± (40, 40, 0), nothing else, every 0.08 s (times 1.5 and 2.2 at the detail levels 1 and 0); 250 particles at most.
- Its ramp from a transparent black through a grey of 199 over 10 entries, held over 200, to a transparent black over 46: its alpha 0 throughout, which its draw does not take.
- Its run (`0x7AEB80`): its particles aged, and new ones while its clock is below its seconds; then it lives while a particle does.
- Its draw (`0x7AEBF0`): billboards of the flags `0x99`, `ONE`, `ONE` (the source `0x10` and the destination `0x01`), the ramp's colour (`0x08`), standing on their feet (`0x80`), each its frame by its age, not turned, untinted.
  `PARTICLE_FIRE02`'s texels carry their brightness in their alpha as well (its alpha equals its colour), which the source `ONE` leaves out.

**Seen** by night: the breath an orange plume with a dark smoke where it stops, which drifts and spreads, and its wall a row of tall flames that run together into a white and yellow sheet (docs/re/evidence/effects.md, "The breath of fire beside the game's by night").

## The ring of poison

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The Daemon's ring of poison 1101 | 1008 | `cParticleSystem_ringofpoison` (`0x898B1C`) | `0x7AF490`, `0x7AF650`, `0x7AF550`, `0x7AF840` |

- Its constructor loads `fx_ringofpoison01` (`+0x252C`), `PARTICLE_SPARK06` (`+0x2530`) and `Fx_twirl_rays` (`+0x2534`); 150 particles.
- Its start (`0x7AF840`): one layer (the life −170 a second, the size −6) and one block, a burst of all its particles (the interval 0, the count the particles'): buoyancy 180 ± 40, size 7 ± 2, angle π ± π, velocity (0, 0, 150) ± 40 along each axis, place ± (7, 7, 0); its ramp white (254) for 100 entries and to black over 156, its alpha 0 throughout; its flags `0x400` (its hits), its light 200.
- Its run (`0x7AF550`): at its clock's 0 the burst and a weather event of the kind 7 and the value 30, the screen's quake (docs/re/weather.md); then its particles aged; past 3 s it ends.
- Its draw (`0x7AF650`), by its clock `t`:
  - below 0.75 s a ring (`0x763530`) of 50 segments flat at its place on the ground (its height less `+0xA4`), between the radii `150 t` and 40 more, of `fx_ringofpoison01` (each segment the texture's width along it, its height from the inner radius out), added (`ONE`, `ONE`), of the colour (34, 128, 34) times a share that holds 1 to 0.45 s and falls to 0 at 0.75 s, each byte taken whole;
    its numbers are pooled floats read at `0x7AF65E`–`0x7AF6F5`: the end 0.75 (`0x89090C`), the rate 150 (`0x891024`), the share's hold 0.45 (`0x891A08`) and fall `10/3` a second (`0x898B38`), the red and blue 34 (`0x8910B4`), the green 128 (`0x890D2C`), the width 40 (`0x890974`);
    the blast's draw (`0x7C1890`) reads the same 0.75, 0.45 and `10/3` ("The Daemon's blast");
  - below 3 s two flat quads (`0x7631E0`) at its place of `Fx_twirl_rays`, of the half sides `100 (1 − (t/3)²)` and `90 (1 − (t/3)²)`, turned by `−1.7 t` and `−1.3 t` radians, of the colour (65, 255, 66), added (`ONE`, `ONE`), their depth tested;
  - its particles as billboards of the flags `0x19` (`ONE`, `ONE`, the ramp's colour, not turned) of `PARTICLE_SPARK06`.
- `Fx_twirl_rays`' texels carry their brightness in their alpha as well, which the source `ONE` leaves out.

**Seen** by night: green twirls shrinking at her feet, a white fountain of sparks over her, and a green ring spreading past the twirls (docs/re/evidence/effects.md, "The ring of poison: the Daemon's start by night").
**When it spreads** (**confirmed** by code and the data): the Daemon's 1101 makes its object once less than 0.3 of its clip is left, the slot 155 `DAEM_CAST_MAGIC02` of 2.38 s, 1.90 s at `GameSpeed` 1.25, which by that share alone would start the ring 1.33 s after the order; the clip's start and the act's lag put it later (below).
At 0.07 s of its own clock the ring lies between the radii 10 and 50, under its twirls of the half side 100; its outer edge passes a goblin two cells off, about 100 units away, at 0.40 s, and its inner edge at 0.67 s, as its share falls from 1 at 0.45 s to 0 at 0.75 s.
**Seen**: her clip 155 begins at the blend 0.5 0.07 s after the order, and the ring, the object 1008, is made at her place and starts 1.47 s after the order, 1.40 s into the clip, some 0.07 s past its 0.7 at `GameSpeed` (as 1018's act, docs/re/arts.md, "Her lift and the staff raised"; docs/re/evidence/effects.md, "The ring of poison: its start timed after the order").
**Seen**: a goblin held near her is struck 1.57 s and 2.60 s after the order (docs/re/evidence/effects.md, "The ring of poison: its start timed after the order").
**Seen**: her hands' green sparks alone at 1.3 and 1.4 s after the order, a bright green disk about her some 220 pixels across at 1.5 s, wider and reaching the goblin at 1.6 and 1.7 s, widest and fading from 1.8 to 2.0 s, some 390 pixels across, and none at 2.2 s (docs/re/evidence/effects.md, "The ring of poison: its start timed after the order").
So the original's ring starts at 1.47 s after the order, 0.14 s after the 1.33 s of the share alone, by its clip's start, 0.07 s after the order, and the act's lag (docs/re/arts.md, "Her lift and the staff raised"; **seen**: docs/re/evidence/effects.md, "The ring of poison: its start timed after the order").

## The Daemon's blast

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The blast of her charge 1091 | 1168 `FX_KAMIKAZE` | `cParticleSystem_kamikaze` (`0x898FCC`) | `0x7C16D0`, `0x7C1AB0`, `0x7C1790`, `0x7C1890` |

It is the ring of poison 1008 ("The ring of poison") line for line but for three things: its ring's reach is the event's `+0x44`, the blast's `R = min(150 + 2·L, 400)` (`0x51A2AA`), where the ring of poison's is 150; its colours, the band's (100, 100, 128) and the twirls' (224, 224, 255), its sparks' ramp turning pale blue (0.820, 0.820, 0.996) over its first 100 entries; and its flags `0x1000400`, whose `0x1000000` has its hits search their targets within its `+0x98` radius (`0x5FF2F0`), which its draw sets to `⌊R·t⌋` while its band spreads and to three quarters of itself at each frame after (docs/re/arts.md, "The objects 1168 and 842").
It loads `fx_ringofpoison01`, `PARTICLE_SPARK06` and `Fx_twirl_rays`, makes its 150 sparks at once with the screen's quake of 30 at its start, and ends at 3 s; its light 200.

**Seen**: a white fountain of sparks and pale twirls on the ground about the Daemon where her charge lands (docs/re/evidence/effects.md, "The Daemon's blast beside the game's").

## The holy light

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The Seraphim's holy light 15 | 804 | `cParticleSystem_holylight` | `0x780C70`, `0x781100`, `0x781030`, `0x7816A0` |

- Its constructor loads `PARTICLE_GLOW03` (`+0x258C`), `FX_GROUNDSYMBOL01` (`+0x2590`) and `FX_HELIX01` (`+0x2594`, bound at the draw's end and drawn with nothing), makes a Direct3D point light of (0.8, 0.8, 1.0) (`+0xB4`), its light 200, and its column: 13 pairs of vertices about the upright at the radius 7, every π/6, at the heights 0 (white) and 1,000 ((160, 160, 255) at an alpha of 112), and two bands across it in its frame's x–z plane from 7 out to 17.5, their inner edges white at the foot and (160, 160, 255) at the top at an alpha of 128, their outer edges of an alpha of 0; 50 particles.
- Its start (`0x7816A0`): its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x2148`, the object's), its fade `+0x20B0` 1, its base size 7 (`+0x20A8`); one layer (the life −300 a second) and one block (buoyancy −1,500, the size `3.5 ± 1.75`, the place ± (7, 7, 0), the colour `0x708080F0` ± `0x0F` each byte, every 0.03 s, times 1.5 and 2.2 at the detail levels 1 and 0); its flags `0x400`, its loop 2031 (`SERA_HEILIGES_LICHT_LOOP`).
- Its run (`0x781030`): its pulse `+0x20AC` `0.8 + 0.1 sin 4t`; its block's size and place times its fade; its particles aged and emitted; its fade down by `dt / seconds`, ending it at 0.01.
- Its draw (`0x781100`), its texture stage emptied, added by the vertices' alpha (`SRCALPHA`, `ONE`), the depth tested and not written, its world matrix its fade along x and y at its place: the column, its foot's alpha its pulse times 112, and the bands, their inner foot's its pulse times 128; then flat quads (`0x7631E0`, `ONE`, `ONE`) of `FX_GROUNDSYMBOL01` of a half side of 50 in a grey of 128 turning at 0.5 radians a second, and of `PARTICLE_GLOW03` of a half side of 100 in (75, 233, 247); then its particles as billboards of the flags `0x31` (their own colour, `ONE`, `ONE`) of `PARTICLE_GLOW03`.
- Its frame's x lies along the screen's horizontal, as the bolts' ("Their flight" above): its bands face the camera, so that the column shows 35 across.

**Seen**: a soft white column rising out of the frame with sparks climbing it, over a cyan glow and the turning symbol, narrowing as it fades (docs/re/evidence/effects.md, "The holy light beside the game's").

## The blades of light

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The Seraphim's blades of light 17 | 814 | `cParticleSystem_holywall` | `0x784380`, `0x7846C0`, `0x784630`, `0x784C90` |

- Its constructor loads `PARTICLE_GLOW01` (`+0x21B8`), `PARTICLE_GLOW03` (`+0x21BC`) and `PARTICLE_SPARK06` (`+0x21C0`), and two quads of its own: a dot (`+0x20B8`) of a half side of 4, its corners (0, 0, 128) at the bottom left, (64, 64, 128) at the top left, (0, 64, 128) at the bottom right and (64, 0, 128) at the top right, and a spark (`+0x2138`), white.
- Its start (`0x784C90`): its turn and height 0, its radius `+0x20B0` its caster's size (`0x428CE0`, 50 for the heroes), its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x20B4`), its loop 2036 (`SERA_KLINGENWALL_LOOP`), the effect 35 on its caster for its seconds where it is a creature (`0x582D50`), its flags `0x600` (with its caster, and its hits).
- Its run (`0x784630`): its turn on by 5 radians a second (`+0x20A8`), its height up by 33 a second to 100 (`+0x20AC`); past its seconds it ends.
- Its draw (`0x7846C0`), its world matrix the draw's own (the camera-facing one) with its translation replaced, so that its dots and sparks face the camera:
  - a flat quad (`0x7631E0`) of `PARTICLE_GLOW01` of a half side of its radius and 20, of (175, 175, 255), laid over by its alpha, on the ground under it;
  - added (`ONE`, `ONE`), `PARTICLE_GLOW03`: 100 dots on its ring at its radius at its foot, every 1/50 of a turn (each place twice); then two spirals of 200 dots, from a quarter turn either side of its turn, round twice the one way and the other, rising from its foot to its height;
  - `PARTICLE_SPARK06`: a spark at each spiral's top (a quarter turn either side of its turn, at its height), of a half side of 15 and up to 10 more at random at each draw.
- The dots are drawn as strips of their bottom left, top left, bottom right and top right corners, so that each is split from its top left to its bottom right and its middle, where `PARTICLE_GLOW03` is brightest, takes the mean of those two corners' colours, (32, 64, 128).

**Seen**: the ring and the two spirals rising about her as stacked rings of blue dots, their bright pixels' mean (163, 169, 225) (docs/re/evidence/effects.md, "The blades of light beside the game's").

## The lightning

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The lightning 13 | 798 | `cParticleSystem_lightningStrike` | `0x77CD70`, `0x77D000`, `0x77CF70`, `0x77D5C0` |

- Its constructor loads `FX_LIGHTSTRIKE05` (`+0x21E8`), `FX_LIGHTSTRIKE06` (`+0x21EC`) and `PARTICLE_SPARK06` (`+0x21F0`), makes a Direct3D point light of (0.8, 0.8, 1.0), and a quad of its own (`+0x2168`), white, its top corners at (−10, 0, 250) and (10, 0, 250) and its foot's at (−10, 0, 0) and (10, 0, 0) in its frame.
- Its start (`0x77D5C0`): its bolt and its glow on, three bolts of slants `2 rand()/32767 − 1` (`+0x20BC`), its colour (160, 176, 255) for a hero's (`+0xA9` 0) and (231, 73, 255) else (`+0x20A8`); one layer (the life −250 a second, the size −2) and one block, a burst of all its 150 particles: buoyancy 150 ± 40, size 7 ± 1, angle π ± π, velocity (0, 0, 50) ± (40, 40, 20), place ± 10; its light 200, its action 2 of the spell 13, its flags `0x1200`.
- **Where it stands** (**confirmed** by code): its FX event `0x1F` (the case `0x5A49FD`) follows the event's target (`+0x0C`) and takes for both its bone (`+0x70`) and its first point's (`+0x72`) the target's `Bip01 Neck` (3), else its `__Root` (0) where the model has no neck (`0x44CB80`); its second and third points keep the bone 0.
  Its flags `0x1200` put it there at each frame of the object's draw (`0x5A9C50`): `0x200` its place at the bone, with no offset (the case sets none), `0x1000` its three points at their bones (`0x5AA0F1`–`0x5AA125`).
  So the bolts' foot, the sparks' burst and the glow (its first point less 2 up) all lie at the struck creature's neck, following it while the system lives; for a model without a neck, at its root (`0x5B6730` gives the root of a creature of `+0x14` bit 2 with a `+0x1EC`, or of `+0x1F4` bit `0x200000`, the height that `0x449950` answers, not read).
- Its run (`0x77CF70`): the burst at its clock's 0; its bolt off past 0.25 s, its glow past 0.1 s; it lives while a particle does.
- Its draw (`0x77D000`), while its bolt is on, its depth neither tested nor written, added (`ONE`, `ONE`), of `FX_LIGHTSTRIKE05` (a creature's `06`): for each bolt its quad at its place, its top shifted by 40 times its slant along x, and again 250 up and 40 times its slant on, while the point it climbs from lies on the screen (`0x60D6C0`, `0x6251E0`), so that the bolt rises out of the screen; each segment's `u` from its slant at the top to one more at its foot, and its `v` across the texture's first eighth, turned over and its `u` shifted by a half where `rand() & 1` is 1, at each draw.
  While its glow is on, a glow (`0x762E10`) of a half side of 25, the style 2 (`PARTICLE_GLOW05`, `ONE`, `ONE`), in its colour, at its first point less 2 up, its depth not tested.
  Then its particles as billboards of the flags `0x13` (its corners' colour, `ONE`, `ONE`) of `PARTICLE_SPARK06`.
- `FX_LIGHTSTRIKE05` is a strip of a bolt along the top eighth of its 512 × 512, seamless along its width, its `u` repeated.

**Seen**: three slanting blue zigzags rising out of the frame from the goblin, a white flash at their foot and a shower of blue-white sparks after (docs/re/evidence/effects.md, "The lightning beside the game's").
**When its sparks fall** (**confirmed** by code and the data): the spell 13 acts at 0.5 of its clip, the Seraphim's slot 158 `SERA_CAST_MAGIC05` of 5.5 s, played at `GameSpeed` 1.25 times the cast's rate 1.2 (her stats' `+0x3E` 120 over 100; docs/re/arts.md, "The spells' cast"), 3.67 s, so that its system comes 1.83 s after the clip's start, at the first tick after.
Its 150 sparks burst at its clock's 0 within 10 of the neck, rise at 30 to 70 units a second, fall back under their buoyancy of 150 ± 40 a second each second, and die 1.02 s after their birth (the life −250 a second), so that the shower hangs about the struck creature's neck and sinks below it until about 2.9 s after the order.
**Seen**: in two runs the bolts came 1.82 to 1.92 s after the order and were gone by 2.10 and 2.20 s, the shower on after (docs/re/evidence/effects.md, "The lightning timed again beside the game's").
**Seen**: the bolts at 2.2 s after the order and none at 2.0 s, the action's sub-state 4 at 2.11 s, and the shower about the goblin from 2.4 to 3.0 s, gone by 3.4 s (docs/re/evidence/effects.md, "The lightning timed beside the game's").

## The light

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The light 20 | 817 | `cParticleSystem_maglite` | `0x784DD0`, `0x784E90`, `0x784E60`, `0x7850D0` |

- Its start (`0x7850D0`): its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x20A8`), its light `⌊0x4D26B0(1, L) · [+0x70]⌋` (`+0x20AC`, then `+0x9C`), the effect 35 on its bearer for its seconds, its flags `0x600`; it draws no particle.
- Its FX event's case `0x2C` (`0x5A4AC0`) has it follow the event's object at its bone 20 (`+0x68`, `+0x70`, `Bip01 Head`), which the flag `0x200` keeps it at at each frame.
- Its run (`0x784E60`): past its seconds it ends.
- Its draw (`0x784E90`): 21 flat quads (`0x7631E0`) of `PARTICLE_GLOW03` at the heights `2.5 (k − 10)` about its place, `k` of 0 to 20, each of the half side `√(3025 − h²)` (a ball of the radius 55 in slices), of (175, 175, 255) at an alpha of 24 (`0x18AFAFFF`), added by their alpha (`SRCALPHA`, `ONE`), their depth tested.

**Seen**: a pale blue-white glow about her head and raised arms (docs/re/evidence/effects.md, "The light beside the game's").

## The fire skin

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The fire skin 24 | 821 | `cParticleSystem_fireskin` | `0x78B9D0`, `0x78BBA0`, `0x78BB00`, `0x78BE10` |

- Its constructor makes its ramp (`+0x20C0`): from a transparent white to white over 32 entries, to black over 224; and loads `PARTICLE_FIRE02` (`+0x254C`), `PARTICLE_FIRE09` (`+0x2550`) and `PARTICLE_GLOW03` (`+0x2554`); 100 particles.
- Its start (`0x78BE10`): its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x20A4`); its glow's colour (255, 192, 1) for a hero's (`+0xA9` 0), (64, 64, 255) else (`+0x24C0`); the effect 25 on its bearer for its seconds; one layer (the life −350 a second, the size −50) and one block (the size 20 ± 10, the place ± (15, 15, 0), every 0.01 s, times 1.5 and 2.2 at the detail levels 1 and 0); the action 6 of `A_LAVA00` (`+0x80` 6, `+0x84` 10, `+0x88` the texture); its flags `0x600`, its light 200.
- Its run (`0x78BB00`): its particles aged, and emitted until its seconds are over, when its flags are cleared and it ends with its last particle.
- Its draw (`0x78BBA0`): while it burns, a flat quad (`0x7631E0`) of `PARTICLE_GLOW03` of a half side of 60 in its glow's colour, added (`ONE`, `ONE`), its depth tested; then its particles as billboards of the flags `0x89` (the ramp's colour, standing on their feet, added by their alpha), its 4 × 4 frames by their age, of `PARTICLE_FIRE02` (a creature's `09`).

**Seen**: flames rising about her feet over an orange glow (docs/re/evidence/effects.md, "The fire skin beside the game's").
- **The skin of lava**: the object's action 6 (`0x5B2600`'s case 6) gives its effects and sends its bearer the event `0x109` (`0x5B576F`) of its data (`+0x14`, 10), its seconds (`+0x18`, the record's value 0 at its level, truncated, the effects' own; 1 without a record) and its texture (`+0x1C`); the creature's events' handler (`0x52E590`, the case `0x109` of its switch from `0x101`) keeps them as its overlay's state (`+0x60`), its timer (`+0x68`, a float) and its texture (`+0x6C`).
  The objects' update (`0x44A520`) counts the timer down by the frame's time and ends the state 10 at 0 (the states 1, 4 and 7 go on to 3, 5 and 8 for 2 s; 11 counts up; 13 rises and falls by its `+0x6C`, "The emerging glow").
  Its draw (`0x44B230` through `0x44A9D0`, whose jump table at `0x44B1B8` holds 24 states): the state 10 draws the model as ever (`0x44A8C0`), then again (`0x40D310`) with the texture by the model's own coordinates, its colour a grey of `⌊128 + 64·sin(4·t)⌋` for `t` the seconds left (`0x44AD7B`, the floats at `0x89098C`, `0x890914` and `0x890D2C`), unlit, added (`ONE`, `ONE`), its depth tested and not written, the faces culled as the model's.
  The pass draws the creature's own sequence, onto which its worn items are merged (`GrannyWearSequence`), so that the Mage's hood takes the lava with him.
  His staff, an object of its own, takes it by its own draw, which hands the overlay's draw its holder's state, timer and texture ("The light strikes", "The overlay on what a creature holds").
  `0x40D310` samples the texture at its one level, linearly (its state flag `0x800`, `0x643470`), the grey modulating its texels.
  It draws unlit, in the grey alone, so that no light of the night reaches the skin (docs/re/drawing.md, "The models' effects").

**Seen**: the Mage orange all over under her flames, her hood with her (docs/re/evidence/effects.md, "The skin of lava beside the game's").
**Seen**: her staff orange-red under the lava, as the code draws it (docs/re/evidence/effects.md, "The overlays on the Mage's staff").

## The gust

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The gust 28 | 826 | `cParticleSystem_twister` | `0x788850`, `0x788B80`, `0x7888E0`, `0x788D90` |

- The executor (`0x524D7E`) makes it at its bearer with the colour of the ground under it: the cell's nature (its `+0x1F` high nibble, `0x634C50`) indexes the renderer's table at `+0x9DC8` (`0x41BA00`), else (128, 128, 128).
  The table (`0x418EF3`): 1 (239, 239, 192), 2 (224, 224, 239), 3 and 4 (48, 64, 16), 5 (134, 154, 38), 6 (239, 144, 25), 7, 11 and 12 (128, 128, 128), 8 (192, 192, 192), 9 (25, 193, 239), 10 (25, 74, 239), 13 (181, 179, 179), 14 (227, 117, 43), 15 (236, 203, 48), all opaque; the nature 0's entry is left 0.
  **Seen**: the colour `0xFF304010` at the Mage's start, on grass (docs/re/evidence/effects.md, "The gust at the Mage's start").
- Its start (`0x788D90`): its four corners' colours the event's `+0x38`, its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x20C8`), the effect 25 on its bearer, its flags `0x600`, its loop 2017 (`MAGE_WIRBELWIND_LOOP`); its 250 particles' lives 1.0.
- Its run (`0x7888E0`), at its first each particle rolled: its angle about its bearer a whole turn at random (`+0x0C`), its radius 30 to 35 (`+0x10`), its share of the column's height the cube of a roll of 0 to 1 (`+0x14`), its speed 0.3 to 4 radians a second (`+0x18`), its quad's angle at random (`+0x30`).
  Then at each run each particle stands at its angle at the radius `(0.6 s + 1) r` and the height `H s` about its bearer, of the half side `7 (2 s + 1)`, its angle on by its speed; the column `H` rises at 30 a second to 100 (its phase 0), stands to its seconds (1), then climbs at 50 a second while its particles spin faster by 6 a second, for 2 s (2), when it ends.
  The particles never age (no layer's update).
- Its draw (`0x788B80`): billboards of the flags `0x44` (its corners' colours as they are, turned, tinted by the light at it, laid over by their alpha) of `PARTICLE_CLOUD01`.

**Seen**: a dark green swirl of dust widening and rising about her (docs/re/evidence/effects.md, "The gust at the Mage's start").

## The battle fog

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The battle fog | 868 | `cParticleSystem_battlefog` | `0x770670`, `0x7707D0`, `0x770700`, `0x7709F0` |

- Its makers: the Dark Elf's fog trap 1053, four at (±60, ±60) about where it lands (docs/re/arts.md), the dryad druid's blink at each end, and a minimummy's blink, the variant 1 where it leaves and 2 where it lands (docs/re/ai.md, "The other marks").
  **Seen**: four starts at the trap's landing, each of the variant (`+0x3C`) 0, the level 5 and the factor 1 (docs/re/evidence/effects.md, "The battle fog at the Dark Elf's start").
- Its start (`0x7709F0`): its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x20A4`); its ramp from the variant's colour (1 (193, 183, 173) and 2 (173, 183, 193) at an alpha of 150, else a grey of 120 at none, in 256ths) to a grey of 193 at 150 over 64 entries, to one of 150 at none over 192; one layer (the life −50 a second) and one block: buoyancy 0 ± 3, size 60 ± 20, angle π ± π, spin 0 ± 0.3, place (0, 0, 50) ± (30, 80, 50), a frame below 4, every 0.3 s (times 1.5 and 2.2 at the detail levels 1 and 0); its flags 0, no light; the sound 2055 once.
- Its run (`0x770700`): the renderer's vector in its layer's wind, as the smoke class's; its particles aged, and emitted for its seconds; then it lives while a particle does.
- Its draw (`0x7707D0`): billboards of the flags `0x14C` (its frame of `PARTICLE_SMOKE03`'s 2 × 2 its own, the ramp's colour, turned, tinted by the light at it, laid over by its alpha).

**Seen**: grey fog billowing up over the trap's cells (docs/re/evidence/effects.md, "The battle fog at the Dark Elf's start").
The variant is the FX event's 16th argument (`cEventFX`'s maker `0x41E1D0` keeps it at `+0x3C`): the minimummies' blink makes its fog where it leaves of the variant 1 and the one where it lands of the variant 2 (`0x4D9166`, `0x4D929A`), and so does the dryad druid's blink (`0x4D6533`, `0x4D6663`), a fog trap's sights of none (**confirmed** by code).

## The banishing circle's runes

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| A rune of the banishing circle 16 | 805 | `cParticleSystem_groundsymbol` | `0x781830`, `0x781DC0`, `0x781D60`, `0x7825E0` |

- The executor (`0x522DE3`) makes eight about the caster, the rune `i` at the angle `i·π/4 + π − 0.5`, 200 off along the world's `sin` and `cos`, on the ground where a creature may stand (`0x636890`, `0x449950`), its FX event's `+0x38` the index `i`.
- Its constructor makes its quads: the rune (`+0x2144`), 64 across and 32 high about its place; the bar (`+0x21C4`), 12 across and 0 to 64 up; and three rays (`+0x2244`, `+0x22C4`, `+0x2344`), 16 across from 4 below to 48, 48 and 64 up, the second's texture twice across; and loads `runeshield_gradient` and `particle_glow03`.
- Its start (`0x7825E0`): its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x2140`); the textures `runeshield<i+1>`, its `_glow1` and `_glow2`; one layer (the life −500 a second) and one block (buoyancy −200, the size 1 ± 0.25, the velocity (0, 0, 30) ± (0, 0, 5), the place ± (6, 6, 0), every 0.05 s, times 1.5 and 2.2 at the detail levels 1 and 0, the colour (128, 64, 0)); its light 50, its flags 0.
- Its run (`0x781D60`): its particles aged and emitted; past its seconds it ends.
- Its draw (`0x781DC0`), with the draw's own matrix, so that its quads face the camera, its translation its place, the depth tested and not written:
  - the rune, white, laid over by its alpha;
  - then added (`ONE`, `ONE`): its first glow in the grey `⌊128 (sin t + 1)⌋`, its second white; the bar of the gradient in `(2c, c, 0)` for `c = ⌊16 (sin t + 1) + 32⌋`; the rays in the same of `c = ⌊4 (sin t + 1) sin²(k t) + 8⌋`, `k` 2.1 for the first and 1.5 for the others;
  - its particles as billboards of the flags `0x13` (its corners' colour, `ONE`, `ONE`) of `particle_glow03`.

**Seen**: glowing red runes on the ground about her with an orange bar of light rising from each (docs/re/evidence/effects.md, "The banishing circle's runes beside the game's").

## The fire spiral

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| A flame of the fire spiral 11 | 790 | `cParticleSystem_fireCircle` (`0x897BA8`) | `0x775930`, `0x775BC0`, `0x775A70`, `0x775DF0` |

- Its constructor makes its ramp (`+0x20C4`): from a transparent (255, 178, 127) to the same opaque over 32 entries, held over 224; and loads `PARTICLE_FIRE02` (`+0x25B0`), `PARTICLE_FIRE09` (`+0x25B4`) and `PARTICLE_GLOW03` (`+0x25B8`, unused); 100 particles.
- Its start (`0x775DF0`): its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x20A4`), 3 for a creature's (`+0xA9`); one layer (the life −350 a second, the size −70) and one block (the size 40 ± 20, the place ± (7, 7, 0), every 0.01 s, times 1.5 and 2.2 at the detail levels 1 and 0); the loop 2019 (`0x7E3`) for its event's `+0x38` 0; its flags `0x200000`, its light 300.
- Its run (`0x775A70`): its particles aged and emitted at its place; its value `+0x98` the least of `⌊150 t⌋` and 175, `t` its clock, which the object's run takes for the spiral's growth (`0x5A6B1E`, docs/re/arts.md, the fire spiral); past its seconds, or at its object's end (`+0x74`'s bit `0x2`, its flags cleared), it emits no more and ends with its last particle.
- Its draw (`0x775BC0`): its particles as billboards of the flags `0x89` (the ramp's colour, standing on their feet, added by their alpha), its 4 × 4 frames by their age, of `PARTICLE_FIRE02` (a creature's `09`).
- The object's run (`0x5A6B1E`) moves it about the caster's place at the height of that place (`+0xC0`), along the ground's two axes alone.
  It puts the system in the models' frame, at `r` along the frame's axes from the caster's position there, and the object follows it to the ground as a flight does ("Their flight" below), so that the flames stand 1.36 to 1.52 times `r` world units from the caster (docs/re/arts.md, "The Mage's other spells", the fire spiral).
  **Seen**: at 1.2 and 1.5 s after the order the fire spreads to a goblin held two cells off on her left, which it strikes at 1.06 s (docs/re/evidence/effects.md, "The fire spiral reaching a goblin").

**Seen**: the five flames' fires merged into a white-hot blob about her at first, then a ring of fire about her as they spread (docs/re/evidence/effects.md, "The fire spiral beside the game's").
**Seen**: docs/re/evidence/effects.md, "The fire spiral's flames in columns".

## The purgatory

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The purgatory 23 | 820 | `cParticleSystem_hellFire` (`0x897BC8`) | `0x775F80`, `0x776390`, `0x7762D0`, `0x776860` |

- Its constructor loads `PARTICLE_FIRE02` (`+0x298C`), `PARTICLE_FIRE09` (`+0x2990`) and `PARTICLE_GLOW03` (`+0x2994`) and makes its column's vertices (`D3DFVF_LVERTEX`): a strip of 13 pairs (`+0x254C`), at the angles `k·π/6` on a circle of the radius 7, each at the height 0 and 200; and a strip of 8 (`+0x288C`), across x at −17.5, −7, 7 and 17.5, each at the height 0 and 200; 100 particles.
- Its start (`0x776860`): its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x20A4`); its colour (`+0x24C0`) (255, 192, 1) for a hero's (`+0xA9` 0), (64, 64, 255) else; its ramp (`+0x20C0`) from a transparent (255, 178, 127), a creature's white, to the same opaque over 32 entries, held over 224; one layer (the life −350 a second, the size −70) and one block (the size 40 ± 20, the place ± (25, 25, 0), every 0.01 s, times 1.5 and 2.2 at the detail levels 1 and 0); its speed `+0x98` 40, its flags `0x420`, its loop 2006 (`0x7D6`), its light 200.
- Its run (`0x7762D0`): its particles aged, and emitted until its seconds are over, when its flags are cleared and it ends with its last particle; at its object's end (`+0x74`'s bit `0x2`) it ends at once.
- Its draw (`0x776390`), while it burns: the states of the depth test on, its write off, the lighting off, the blending `SRCALPHA` and `ONE`, the linear filter and no faces culled; its vertices' colours its colour, of the alphas 160 at the cylinder's foot and 128 at the bands' inner feet, 0 elsewhere; no texture, the world transform the identity; the cylinder (26 vertices) and the bands' outer halves (from 7 to 17.5 on either side, 4 vertices each) as triangle strips; then a flat quad (`0x7631E0`) of `PARTICLE_GLOW03` of a half side of 75 in its colour, added (`ONE`, `ONE`).
  Then, burning or not, its particles as billboards of the flags `0x89` (the ramp's colour, standing on their feet, added by their alpha), its 4 × 4 frames by their age, of `PARTICLE_FIRE02` (a creature's `09`).
- The object's run (`0x5A780B`, the flag `0x20`) moves it at its speed toward its target's point along the unit vector between them in three dimensions, that point the target's place with its model's height (`+0x84`) put into the frame.
  Its speed and that vector are the models' frame's, its place brought to the ground by `0x5AA330` at `0x5A79D0` (**confirmed** by code and **seen**, docs/re/effects.md, "The frames of the offsets about a point"): 40 a second is 60.6 world units a second across the screen and 54.2 up or down it.
  Nothing stops it at that point: it passes it by up to a step and trembles about it, the vector left zero only below `1e-7` (`0x890D70`).
  Then, after its strikes, it tests its cell on its level (`0x5A7B7F`, `0x636D20`, one that may be walked on or that an arrow flies over): at one that fails its system's `+0x74` is set to 2 (`0x7CBA10`), by which the system ends at once, its flames with it (**confirmed** by code).

**Seen**: a golden column of light rising out of the frame from a fire as it goes from the goblin to the Mage (docs/re/evidence/effects.md, "The purgatory beside the game's").
**Seen**: the Mage shows inside the fire where it stands on her, as if drawn over its flames (docs/re/evidence/effects.md, "The purgatory beside the game's").
**Seen**: a goblin held in it and then the Mage, to whom it went on after the goblin's death, showed their bodies over its flames, tinted yellow, the flames' white foot over their feet alone (docs/re/evidence/effects.md, "The purgatory on a goblin and on the Mage beside the game's").
**Seen**: on the Mage its flames rose on her left, and over her right and her feet lay a pale grey wash, the grass dim through it (docs/re/evidence/effects.md, "The purgatory on a goblin and on the Mage beside the game's").

## The hail of meteors

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| A meteor of the hail 26 | 823 | `cParticleSystem_meteor` (`0x898050`) | `0x786390`, `0x786AC0`, `0x7866C0`, `0x786EF0` |

- Its constructor makes its two ramps: the fire's (`+0x20AC`) from a grey of 86 opaque to (134, 116, 20) at an alpha of 134 over 14 entries, to (233, 128, 47) at 152 over 13, to (152, 83, 31) at 230 over 60, to nothing over 107 and 62; the smoke's (`+0x24AC`) from a grey of 43 opaque to (120, 128, 128) over 24, to a grey of 60 at 203 over 44, to nothing over 188 (the values out of 256).
  It loads the rock `gibs01.grn` (`+0x29C0`), `PARTICLE_SMOKE04` (`+0x29C8`), `C_LAVA00` (`+0x29D0`), and `FX_KRATER02` where a `rand()` is even, else `FX_KRATER01` (`+0x29CC`); 700 particles.
- Its start (`0x786EF0`): its rock's two angles a whole turn at random each (`+0x29B8`, `+0x29BC`); its wait its event's `+0x38` in milliseconds (`+0x20A4`); two layers (`+0x28AC`): the fire's of the life −400 a second and the size −5, the smoke's of −150 and +8; and two blocks (`+0x28EC`, `+0x2950`) at the head (−100, 0, 500) of its frame, one every 0.0012 s (times 1.5 and 2.2 at the detail levels 1 and 0): the fire of the size 6 ± 1, the velocity 0 ± 3 along each axis, the smoke of the size 5 ± 1, the buoyancy 5 ± 10, the angle's speed 0 ± 3, both turned at random; its flags 0, no light.
- Its run (`0x7866C0`), by its phase (`+0x29B4`):
  - 0: past its wait it plays `MAGE_METEOREINSCHLAG02` where a `rand()` is even, else `01`, at a rate of `0.4 + (rand() % 10) / 45`, the rate rolled first, and falls;
  - 1: its particles aged and emitted, two layers, the second one in five (`0x7687F0`); its blocks' head moves by (160, 0, −800) a second; at the height 0 it sends the weather's event of the kind 7 (a quake of 30), its blocks made anew at its place, the fire within 3 of it and the smoke within 2 (its buoyancy −5 ± 2), both of the size 15 ± 5 flying at (15, 15, 30) ± 5 along each axis, turned at random, a burst of 10 (the interval 0, `+0x5C` 10); its flags `0x400`;
  - 2: its flags 0; once its last particle is gone, 15 s over the detail's factor (`+0x20A4`);
  - 3: then 3 s;
  - 4: then it ends.
- Its draw (`0x786AC0`):
  - falling: its rock (`0x405C90`, lit as the models are) at its head, four times its size, turned about x by its first angle and about y by its second (`0x6539D0`, `0x653910`, `0x653850`); and a glow (`0x762E10`) of the style 5 (`PARTICLE_GLOW03`) of a half side of 30 in (176, 117, 10) at its head;
  - in the phases 2 and 3 its crater (`0x7631E0`) of a half side of 50 in the light at it (`+0xA0`), opaque, laid over by its alpha (`SRCALPHA`, `INVSRCALPHA`); in the phase 4 of the alpha `⌊85 t⌋`, `t` its seconds left;
  - always its particles as billboards of the flags `0xC` (the ramp's colour, turned) of `PARTICLE_SMOKE04`, the fire added (`ONE`) and the smoke laid over by its alpha.

**Seen**: streaks of fire falling from the upper left onto the goblin, and dark craters left on the ground (docs/re/evidence/effects.md, "The hail of meteors beside the game's").
**Seen**: by day at the levels 1 and 5 its smoke stands as dark grey columns along the fire's streaks, darkening the stone under their thickest part to about 0.7 to 0.9 of its own light 1 to 2 s after each meteor falls, and is gone some 4.5 s after the order; no light haze (docs/re/evidence/effects.md, "The hail of meteors' smoke probed").
**Seen**: its smoke's vertices carry the smoke's ramp at their lives, the grey and the alpha falling together past the ramp's light grey: (68, 71, 71) at the alpha 254 just after a particle's birth, (107, 113, 113) at 243, (62, 62, 62) at 204, (49, 49, 49) at 168 (docs/re/evidence/effects.md, "The hail of meteors' smoke probed").
**Seen**: at its billboards the device adds the fire (`SRCALPHA`, `ONE`) and lays the smoke over (`SRCALPHA`, `INVSRCALPHA`), its stage 0 modulating the texture by the diffuse for the colour and the alpha, its stage 1 off (docs/re/evidence/effects.md, "The hail of meteors' smoke probed").
**Seen**: at those billboards no specular, fog, alpha test or lighting, the depth tested and not written, filtered linearly with no mip level, the vertices' specular 0 (docs/re/evidence/effects.md, "The hail of meteors' smoke probed").
**Seen**: a system's fire and smoke go to the device mixed, in its particles' slots' order, its draws alternating between the two blends a run at a time (docs/re/evidence/effects.md, "The hail of meteors' smoke probed").
**Seen**: as each meteor falls some 400 fire and 100 smoke particles live; its landing's burst adds fire of half sides up to about 19; its smoke lives some 1.7 s after the landing, its half sides growing from about 10 to 19 (docs/re/evidence/effects.md, "The hail of meteors' smoke probed").
**Seen**: the rock's red head at the foot of the fire's streak as a meteor falls, at 1.90 to 2.20 s after the order, the meteors' waits of up to 0.8 s rolled (docs/re/evidence/effects.md, "The meteors' heads timed beside the game's").
**Seen**: the falling streaks show in the driver's frames as strings of separate puffs (docs/re/evidence/effects.md, "The meteors' heads timed beside the game's"; **hypothesis**: the screenshots stall the frames, as for the fire spiral's columns above, since the emitter spreads a frame's particles along its line too, "The emission" above).

**Its landing's frames** (**confirmed** by code, **seen** where marked; "Each frame" above, docs/re/arts.md, "The objects' systems"):
- Its FX event, of the kind `0x32` (the executor at `0x524C44`), puts the system at the event's point and starts it, and gives it nothing to follow (`0x5A3BE8`).
- The run that lands sets the flag `0x400` as its update's last step, so that the gathering first reads it at the object's next update.
- So its landing's frame draws the phase 2, its crater and its particles with the burst made in that run, the rock drawn last in the frame before; its strike comes at the next update.
- On the screen the landing's run is a draw's update's, and the next update the next frame's draw's, whose run clears the flag after its gathering.
  Where a world's tick falls between the two frames, its update, of the time 0, gathers first, and the next draw's update gathers again.
  So a meteor gathers once, or twice where a world's tick falls between its landing's frame and the next, and strikes at each gathering (docs/re/arts.md, "The objects' hits", the row of 823): twice in some one landing of six or seven at 60 frames a second (**estimate**, from the world's tick of some 0.1 s).
  **Seen**: 4 of 27 landings gathered twice, and the 2 of them with the goblin in their reach struck it twice, 36 each time (docs/re/evidence/effects.md, "The meteors' landings with the caster's stamp changed probed").
  One off the screen lands at a tick and gathers once, at the next tick, whose run clears the flag.
  The gathering runs on the caster's machine alone, so that in a game of the network another machine's meteor neither strikes nor ends by its caster's stamp.
- Nothing of the meteor heeds its caster while its flags are 0, and its flags are 0 until its landing (docs/re/arts.md, "The objects' systems").
  So with its caster gone before the landing, its id freed or another object's (docs/re/objects.md, "The stamp"), it waits, plays its sound, falls with its rock and its trail, sends its quake and makes its burst as with its caster there, and its landing's frame draws its crater and its particles once.
  Its first gathering, at the next update, ends the system (`0x5AB508`) and strikes nothing, and from the frame after its landing's on nothing of it draws: its particles, the burst's among them, and its crater go at once, with no fade, and the object is destroyed with its system at its next tick or draw.
  A caster gone after its meteor's last gathering leaves the crater to lie its time, its flags 0 again from the phase 2.
- A caster's object goes where it is destroyed: a body at its end, some 25, 10 or 7 s after the death by the detail, or at a sudden death (docs/re/fight.md, "The bodies' end"); a `Morph` keeps the object and its stamp (docs/re/netscript.md, "The other kinds, the waits and the cinema"), so that its meteors land as any.
- Its sound, started as it falls, plays on past the end: the class keeps no channel (its constructor, start, run and draw, `0x786390` to `0x7870FF`, hold no displacement `+0xB0`), and the sound manager's record of an object gone stays (docs/re/sound.md, "A sound's place").
- **Seen** with the stamp kept of the caster made another as each gathering began, as where the caster is gone (docs/re/evidence/effects.md, "The meteors' landings with the caster's stamp changed probed"):
  each of 18 meteors drew its fall's 38 frames, sent its quake of 30 and drew the phase 2 in its landing's frame alone;
  its next update gathered nothing and ended it, the object destroyed in the frame after; nothing struck, and 3 s after the order no crater lay.

## The ring of frost

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| An object of the ring of frost 35 | 840 | `cParticleSystem_circleofice` (`0x898238`) | `0x78D870`, `0x78DD00`, `0x78DC10`, `0x78E070` |

- Its constructor makes its strike's quad (`+0x2144`, `D3DFVF_LVERTEX`): from −60 to 60 along x and from −40 to 400 up, the texture's `u` from 0 at its foot to 1 at its top and its `v` across; and loads `FX_LIGHTSTRIKE01` to `04` (`+0x21D4`, each twice, the frames 0 to 7), `PARTICLE_GLOW03` (`+0x21F4`), `PARTICLE_SPARK02` (`+0x21F8`), `Iceberg01` to `04.grn` by `rand() % 4` (`+0x21C4`), `ICEBERG` and `ICEBERG2` (`+0x21CC`, `+0x21D0`); its sparks' ramp (`+0x21FC`) the grey `k` at the entry `k`; 50 particles.
- Its start (`0x78E070`): its iceberg's angle a whole turn at random (`+0x20AC`); its colour (`+0x20B8`) white for a hero's (`+0xA9` 0), `0xFFFF4040` else; one layer (the life −150 a second) and one block: the buoyancy 140 ± 20, the size 10, the velocity 0 ± 10 along each axis, the place (0, 0, 30) ± 30 along each, all its particles in a burst; its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x2140`), its flags `0x400`, its light 150.
  No creature casts the spell 35: the mark 8's chooser makes it 11 (`0x4D31C0`; docs/re/ai.md, "The creatures' spells"), and nothing else stores 35 into a cast's order (`+0x120`), so that the creature's colour and `ICEBERG2` show at no creature's cast.
- Its run (`0x78DC10`): striking (`+0x20B0` 0), past 1.5 s its burst, and it stands; every 0.07 s its strike's frame `rand() % 8` (`+0x20B4`); standing, its particles aged, bouncing on the ground (`0x7645C0`), until its seconds are over.
- Its draw (`0x78DD00`):
  - striking: a flat quad (`0x7631E0`) of `PARTICLE_GLOW03` of a half side of 25 in its colour, added by its alpha (`SRCALPHA`, `ONE`); then, the depth test off, the lighting off, the same blending and no faces culled, its world transform its place, its strike in its colour, opaque: the texture of its frame's half (the frames 0 and 1 `FX_LIGHTSTRIKE01`, …), an even frame's `v` from a half at its left edge to 0 at its right, an odd one's from 1 to a half;
  - standing: the glow of a half side of 50; its iceberg (`0x405C90`, lit as the models are, its specular highlights on) at its place turned about the upright by its angle, in `ICEBERG` (a creature's `ICEBERG2`); its particles as billboards of the flags `0x19` (the ramp's colour, `ONE`, `ONE`) of `PARTICLE_SPARK02`.

**Seen**: white strikes of light flickering down at the objects' places, then white icebergs standing there over a glow (docs/re/evidence/effects.md, "The ring of frost beside the game's").
**Seen**: icebergs about her, tall white spires lit near white on their faces toward the upper left and pale blue-grey in their folds, with white sparks about their feet (docs/re/evidence/effects.md, "The ring of frost's icebergs lit").

## The chain lightning

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| A segment of the chain lightning 33 | 799 | `cParticleSystem_freeze` | `0x77D770`, `0x77DB20`, `0x77DAC0`, `0x77DE80` |
| The impact at its end | 872 | `cParticleSystem_freeze_impact` (`0x897E00`) | `0x77E1C0`, `0x77E3A0`, `0x77E2A0`, `0x77E630` |

- The executor (`0x526CAA`) takes the line from the caster's `Bip01 L Hand` (`0x44CA30` with the bone's name `0x401000(1)`, at `0x526D26`) to the target's neck, else its root (`0x44CBB0` with 1, no jitter, at `0x526D0A`), its length `T` and its unit vector, and lays segments along it from the hand: at most 19, each 30 long, the last its rest rounded down, while any of it is left.
  A line longer than 19 segments (570) keeps the 19 laid and makes no impact, no strike and no leap (`0x527143`, the cast's end `0x5293E0`).
  Each segment's cell must pass `0x636A60`, one that may be walked on (`0x636C10`) or failing that one of the low nibble 2, which arrows fly over; else the spell ends there, with no strike.
  The leap (`0x5B46CA`) lays its bolt from its impact's place (`0x7CBF00`) at the last target to the next one's neck, else its root (`0x44CBB0` with 1, at `0x5B490F`), and tests each segment's start before it makes it (`0x5B4B60`): at the first that fails it lays none more and sets a mark (`[esp+0xE2D]`), by which it makes no impact 872 (`0x5B4DC5`), so that the next target is not struck and the chain leaps no further, the segments laid before it staying (**confirmed** by code).
  It makes the impact only where its segments reached the target's neck, else its root, none of the line left over (`0x5B4DD2`).
  The leap lays at most 20 segments (`0x5B4AEC`), more than its reach of about 316 needs.
  Each end of a segment is offset across it by a vector `(0, y, z)` of its own frame, each of `y` and `z` `16 · rand() / 32767 − 8` (the `z` rolled first, `0x63FDE0`), times `sin(π l / T)`: `l` for its near end the line left at its start, for its far end that less 30 (`0x526F72`, `0x5B4BD9`).
  A segment's far offset is rolled anew, its near one its predecessor's far one, so that the bolt bulges at its middle; the last segment's far end, its rest under 30, takes a sine below 0 and is pushed aside against its roll.
  Each is an object 799 kept in the caster's array (`+0x263`), given the FX event `0x20` of its index, its length and its two offsets; then an object 872 at the target.
- A segment's constructor makes its 12 vertices (`+0x20F0`, `D3DFVF_LVERTEX`, a triangle list): two quads from 0 to 30 along its `x`, one from −50 to 50 along its `y` and one along its `z`, grey (128, 128, 128); and loads `FX_LIGHTNING01` (`+0x2270`).
- Its start (`0x77DE80`): its world matrix (`+0x20A8`) turns its `x` onto the line (`0x642690`); its far vertices at its length; the texture's `u` from `30 k / 300` to `(30 k + L) / 300` on the first quad and from `0.02·30k` to `0.02·(30k + L)` on the second, `k` its index, `L` its length; its offsets added to its ends' `y` and `z`; its fade (`+0x20EC`) 1; the first segment a Direct3D light of (0.7, 0.7, 1.0); its flags 0.
- Its run (`0x77DAC0`): after 0.4 s its fade falls by 20 a second; at 0 it ends.
- Its draw (`0x77DB20`): its vertices' colour the grey of half of `⌊255 f⌋`, `f` its fade; the first segment a glow (`0x762E10`) of the style 6 (`PARTICLE_GLOW06`) of a half side of 20 at its place in the grey `⌊255 f⌋`; its light `150 f` for the first, `100 f` for the others; the depth tested and not written, the lighting off, added (`ONE`, `ONE`), no faces culled; the quads in its world matrix at its place.
- The impact's start (`0x77E630`): a burst of all its 15 particles (`PARTICLE_SPARK06`): the buoyancy 50 ± 40, the size 4 ± 1, the velocity 0 ± 150 along each axis, the place ± 3; one layer, the life −400 a second and the pull 150 (`+0x1C`, by which `0x7640C0` turns each particle's velocity toward the system's place); its ramp (`+0x2130`) of `(k/2, k/2, k)` at the entry `k`; its action 2 (`+0x80`, `+0x84` `0x21`), by which its object strikes its target; its leaps left, the event's `+0x38` less 1 (`+0x2531`); and its flags 0.
- Its run (`0x77E2A0`): its burst at its clock's 0; its particles aged; past 0.2 s, with leaps left, its action 4 with them, by which the chain leaps on (`0x5B46CA`); past 0.4 s its fade (`+0x20A8`) falls by 20 a second; it ends with its last particle.
- Its draw (`0x77E3A0`): its Direct3D light; its light `200 f`; its particles as billboards of the flags `0x19` (the ramp's colour, `ONE`, `ONE`); a glow of the style 6 of a half side of 30 in the grey `⌊255 f⌋`, its depth tested (the argument 1 pushed at `0x77E44D`).

**Seen**: a thin bright bolt from her hand to the goblin between a glow at her hand and a bright glow and sparks at the goblin (docs/re/evidence/effects.md, "The chain lightning beside the game's").

## The lost souls

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| A soul of the lost souls 41 | 850 | `cParticleSystem_lostsouls` (`0x898580`) | `0x79CDD0`, `0x79CFB0`, `0x79CEB0`, `0x79D310` |

- Its constructor loads `PARTICLE_DOTS01` (`+0x2534`) and makes a Direct3D light of (0.2, 1, 0.2); 200 particles.
- Its start (`0x79D310`): its seconds `0x4D26B0(1, L) · [+0x70]` (`+0x20A8`, the record's value 1); its loop 2058 (`0x80A`); one layer (the life −400 a second, the size −4) and one block (the size 7, the angle's speed 6, every 0.01 s, times 1.5 and 2.2 at the detail levels 1 and 0); its ramp (`+0x20B0`) from (60, 255, 60) opaque to nothing over 256 entries (out of 256); its flags `0x10000`, its speed `+0x98` 150; no light of the table's.
- Its run (`0x79CEB0`): its block's place (`+0x2508`) `5 sin` of 6.58, 6.87 and 7.49 times its clock along each axis, its particles emitted there and aged; past its seconds or at its object's end (`+0x74`'s bit `0x2`) it emits no more and ends with its last particle.
- Its draw (`0x79CFB0`): its Direct3D light; its particles as billboards of the flags `0xD` (the ramp's colour, turned, added by their alpha); then a glow (`0x762E10`) of the style 5 (`PARTICLE_GLOW03`) at its block's place, its half side `20 + 8 b` (`0x768790`) and its colour (128, 239, 128) plus `b` times (64, 16, 64) (`0x768600`), `b` a beat of its clock: from 0 up to 1 over the first 0.3 s of each second, down to 0 over the rest.

**Seen**: green balls of light trailing green dots, rising from her in a fan and curving about as their headings turn (docs/re/evidence/effects.md, "The lost souls beside the game's").

**The souls' flight** (**confirmed** by code, **seen** where marked): each soul flies by the homing flight of its system's flag `0x10000` (`0x5A7DBF` to `0x5A853E`; docs/re/arts.md, "The creatures' own spells"), all of it in the models' frame ("The frames of the offsets about a point" above): its position moves by its speed `+0x98`, 150, times the time along its heading in three dimensions, and its world place follows through `0x5AA330`.
- Its aim is `0x44CBB0` of its target with the second argument 1, which asks for no jitter of its own: the target's bone of the kind 3, `Bip01 Neck`, else its root (the table at `0x8E7200`; docs/re/fight.md, "The archers").
- With no target it is the caster's neck moved by `100·U − 50` along the frame's first axis (`+0xB8`) and by another such roll along its second (`+0xBC`), its height kept, rolled anew at each run.
- Its heading turns toward the aim by at most `+0xE0`, 3 radians a second, where its angle off the aim exceeds the slack `+0xDC`, 0.001 radians (the object's default, `0x5A0B26`, which the souls' case `0x4A`, `0x5A4D2D`, leaves), the angles the frame's.
**Seen** (docs/re/evidence/effects.md, "The lost souls' flight probed"):
- each soul's position went 148.4 to 149.9 frame units a second in three dimensions, and a soul near the ground about 143 a second in the frame's plane, 205 to 218 world units a second;
- with none to home on, the aims of a soul's runs spread over 98.8 along the frame's first axis and 100.7 along its second, their height fixed at 58.82, her neck's.

## The choir

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The choir 66 on a creature | 1011 | `cParticleSystem_songsfromhell` (`0x898B60`) | `0x7AFFB0`, `0x7B0110`, `0x7B0040`, `0x7B0200` |

- The executor (`0x527DA9`) makes one at each creature it holds, its FX event's `+0x38` the creature's size (`0x428CE0`, `items.pak +0x14`, 50 for 0).
- Its constructor loads `PARTICLE_GLOW01` (`+0x2148`); 150 particles.
- Its start (`0x7B0200`): its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x20A4`); its base (`+0x20AC`) the size over 6; its fade (`+0x20B0`) 0; the action 9 (the effect 15 of its factor, docs/re/arts.md); one layer (the life −100 a second, the size −2) and one block (the buoyancy −20 ± 15, the size 6 ± 3, the place ± (base, base, 0), every 0.07 s, times 1.5 and 2.2 at the detail levels 1 and 0); its corners' colours black (`0xFF000000`); its flags `0x2200`.
- Its run (`0x7B0040`): its fade rises by its time to 1, and only then its particles age and, while its seconds last, are emitted; with the event's `+0x3C` set, past 2 s the action 10, the burst of its target, and its clock started anew; its maker sets `+0x3C` 0 (docs/re/fight.md, "The senders of the event 9").
- Its draw (`0x7B0110`): five flat quads (`0x7631E0`) of `PARTICLE_GLOW01`, the `k`-th `3 k` over its place, of the half side `(10 − k)(sin t + b) f`, `t` its clock, `b` its base and `f` its fade, black, laid over by their alpha (`SRCALPHA`, `INVSRCALPHA`), their depth tested; then its particles as billboards of the flags 2 (its corners' colour ORed with their life in its alpha, laid over by their alpha) of `PARTICLE_GLOW01`.
  Their corners' alpha byte is `0xFF`, so each wisp is opaque black at every life, the texture's own alpha alone shaping it, and thins by its size alone (6 ± 3 less 2 a second over its 2.55 s) (**confirmed** by code; "The classes' alphas").
  **Seen**: every quad of the type 1011 drawn `0xFF000000` (docs/re/evidence/effects.md, "The billboards' colours probed at their join").

**Seen**: its strikes on the goblins, 37 a second, its dark look hard to tell among the lilac lights behind them at the Daemon's start (docs/re/evidence/effects.md, "The choir at the Daemon's start").
**Seen**: the dark disc under a goblin shows in part by 1.4 s after the order and whole by 2.0 s (docs/re/evidence/effects.md, "The choir's disc beside the game's").

## The magic prison

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| A magic bar or barrier of the scripts | 854 `FX_MAGICPRISON` | `cParticleSystem_magicprison` (`0x898560`) | `0x79C960`, `0x79CA40`, `0x79C9F0`, `0x79CC80` |

- **Seen**: the row of lilac lights along the south-west edge of the Daemon's starting platform is eleven objects 854, one a cell from 344,1727 to 354,1727, the scripts' `CreateObj` of their magic bars and barriers (docs/re/evidence/effects.md, "The magic bars at the Daemon's start").
- Its constructor loads `PARTICLE_GLOW03` (`+0x252C`); 100 particles.
- Its start (`0x79CC80`): one layer (`+0x24A8`: the life −200 a second, the size +10) and one block (`+0x24C8`: the buoyancy 0 ± 20, the size 5 ± 2, the place (0, 0, 50) ± (2, 2, 50), every 0.05 s, times 1.5 and 2.2 at the detail levels 1 and 0); its ramp (`+0x20A8`) the entry `k` of `⌊64 k / 256⌋` red and green and `⌊128 k / 256⌋` blue; `SPELL_BANNKREIS` (2029) once at a rate's factor of 0.5; its flags 0, no light.
- Its run (`0x79C9F0`): its particles aged and emitted, with no end of its own: it stands until its object goes (`DelNPC`).
- Its draw (`0x79CA40`): a flat quad (`0x7631E0`) of `PARTICLE_GLOW03` of a half side of 40 in (128, 128, 255), added by its alpha (`SRCALPHA`, `ONE`); then its particles as billboards of the flags `0x19` (the ramp's colour, `ONE`, `ONE`).

## The bubble prison

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A captive's bubble of the scripts | 853 `FX_BUBBLEPRISON` | `cParticleSystem_bubbleprison` (`0x898540`) | `0x79C380`, `0x79C860`, `0x79C490`, `0x79C570` |

- **Seen**: the Daemon's tree makes one at its start about the captive Seraphim of quest 209 (`CreateObj` of `buble1`, 853, at `pos_ziel209`, about 3782,99 in sector 58,1), and the death of her guard `res:17435` removes it (`tot209`; docs/re/evidence/effects.md, "The bubble prison at the Daemon's captive").
- It holds nothing itself: its run and its draw are all it does, and the cells keep off no creature for it (`0x4F7E10` stops the walking NPCs at containers alone, docs/re/movement.md, "The objects in the way"); where a script's captive or monster stands held in one, a closed trigger's cells about it and its flags word hold it (**seen** at the Mage's test, docs/re/netscript.md, "The Mage's test in the stone circle (quests 1 and 10)"), and the bubble stands until its `DelNPC`, which the Mage's test runs at its troll's death, after the troll has left it.
- Its constructor loads `PARTICLE_BLOB01` (`+0x28E0`, white, its pattern in its alpha) and `FX_RINGXGLOW` (`+0x28E4`), and lays at `+0x2120` a strip of 26 points, the vertex format `0x1E2` (a place, a reserved word, a diffuse and a specular colour, one texture's point): for `j` from 0 to 12, the foot at `(35 sin(jπ/6), 35 cos(jπ/6), 0)` and the top 40 over it, each of the colour `0xFFA060FF`, the texture's `u` `j/12` and its `v` 1 at the foot and 0 at the top: an open cylinder of radius 35 and height 40, twelve sides, the texture once around.
- Its start (`0x79C860`): its clock 0; for each of its ten cylinders `k` a turn about the upright at random over a whole turn (`+0x20A8 + 4k`), a speed of 3 to 10 radians a second (`+0x20D0 + 4k`) and a height of `3k` times a roll of 0 to 1 (`+0x20F8 + 4k`); then the last's turn rolled anew, its height 0.02 and its speed 1 to 11; its flags 0, no light.
- Its run (`0x79C490`): each turn grows by its speed times the frame's time; the last's height is times `1 + 4 dt` and its speed grows by 3 a second, and past 150 its height is rolled anew at 0.01 to 0.03, its turn at random and its speed at 4 to 5. So nine cylinders turn within the first 64 over the ground and the last rises out of them in some 2.2 s, above them for its last 0.2 s.
- Its draw (`0x79C570`): a flat quad (`0x7631E0`) of `FX_RINGXGLOW` of a half side of 85 in `0xFFD080FF`, added whole (`ONE`, `ONE`), depth tested; then, the depth tested and not written, unlit, no faces culled, added by their alpha (`SRCALPHA`, `ONE`), in `PARTICLE_BLOB01`, the strip once for each cylinder, its world matrix its turn about the upright and its place raised by its height.

**Seen**: the violet column about her, its glow on the ground, and its last ring rising out of it and starting again (docs/re/evidence/effects.md, "The bubble prison at the Daemon's captive").

## The fear

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| An object of the fear 67 | 1012 | `cParticleSystem_hellscream` (`0x898B84`) | `0x7B05F0`, `0x7B0870`, `0x7B07B0`, `0x7B0AF0` |

- The executor (`0x528024`) puts its five objects 160 off along the world's `cos` and `sin` of `0.733 + k·2π/5` (a vector turned by `0x529720`), at the ground's height there (`0x636310`), with no test of the cell.
- Its constructor loads `PARTICLE_GLOW01` (`+0x2134`), `PARTICLE_GLOW03` (`+0x2138`) and `laserbeampart` (`+0x213C`), and makes its column's quad (`+0x20B4`); no particles.
- Its start (`0x7B0AF0`): its seconds `0x4D26B0(0, L) · [+0x70]` (`+0x20A4`), its fade (`+0x20AC`) 0, its ring's radius (`+0x20B0`) 10, its flags `0x400`, its light 350.
- Its run (`0x7B07B0`): while its seconds last, its fade rises by its time to 1; after, it falls by 0.3 a second and at 0 it ends; its ring's radius grows by 70 a second, back to 10 past 100.
- Its object strikes while its system lives, its fade too: `0x5ABD80`'s case of 1012 (`0x5AFD26`) under its flags `0x400` tests its cooldown alone, so that each object strikes for its seconds and some 3.3 s more.
- Its draw (`0x7B0870`):
  - a flat quad (`0x7631E0`) of `PARTICLE_GLOW03` of a half side of 60 in (255, 130, 70), added (`ONE`, `ONE`);
  - a ring (`0x763530`) of 50 segments flat at its place between its radius and 20 more, of `laserbeampart`, added, of (255, 162, 102) times a share that holds 1 to the radius 75 and falls by 0.04 a unit to 0 at 100, each byte taken whole;
  - with the draw's own matrix, so that they face the camera, its translation its place raised by `4 i f`, 32 quads of `PARTICLE_GLOW01` in (255, 162, 102), added by their alpha (`SRCALPHA`, `ONE`), the `i`-th of the half side `1.7 sin(0.3 i + t) + 1.6 (sin(i − 3t) + 1) + 6 + f`, `t` its clock and `f` its fade: a column of light that rises to 124 as it fades in.

**Seen**: five tall golden columns of light about her, each over an orange glow, with golden rings spreading from their feet over and over (docs/re/evidence/effects.md, "The fear beside the game's").

## The scripts' Pong

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, draw, update, start |
|---|---|---|---|
| The hero's bat | 1156 `FX_PONG_BATTER` | `cParticleSystem_pong_batter` (`0x898E54`) | `0x7BBD90`, `0x7BCC60`, `0x7BCBC0`, `0x7BD2C0` |
| The other bat | 1158 `FX_PONG_BATTER_AI` | the same | the same |
| The ball | 1157 `FX_PONG_BALL` | `cParticleSystem_pong_ball` (`0x898E7C`) | `0x7BD4C0`, `0x7BD630`, `0x7BD560`, `0x7BD7A0` |

- Every tree's `Sector84080Enter` makes the three on a court of stone in a town's yard: the other bat at the cell (5407, 5133), the ball at (5401, 5147) and the hero's bat at (5406, 5161), the court's rows from 5133 to 5161 and its columns from 5398 to 5419 (the bats' bounds below).
  So the campaign reaches it, with no quest: a hero that walks into the court plays.
- Their objects' tick (`0x5A6680`) runs, for the system flag `0x2000`, a step of each type (`0x5ABD80`, the cases `0x484` to `0x486`):
  - the hero's bat gathers the objects of its floor nearer its place than its type's size, 150 (`items.pak +0x14` of 1156), and theirs, 50 for a hero's 0: 200 world units for a hero (`0x5FF7C0` at `0x5B0B0D`).
    Of them it takes the last in the gathering's order whose id is at most 16 and whose type is a hero's (`0x426650`, `0x5B0B5E`–`0x5B0BAD`); with none it holds no hero (`+0x68` 0 at `0x5B0B06`) and stands.
    While that hero's cell lies in the columns 5398 to 5419, it puts its x at the hero's, and keeps the hero as its holder (`+0x68`);
  - the other bat puts its x at the ball's within the same columns, so that it never misses (the second hero's in a game of the network);
  - the ball, nearing a bat (its y within 30 world units of the bat's on the court's side, its x within 80 of the bat's) and going toward it, turns its direction back along y (the hero's bat `+1`, the other `−1`), signals the bat (its action 8) and gives the bat's holder experience of twice its speed less 400 (`0x5B1400`, `0x549520`, `addExperience` `0x57E160`); so the hero earns 100 experience at each ball he returns at its start's speed of 250, up to 1,600 at 1,000, and the other bat, of no holder, earns nothing.
- The ball flies under its flag `0x800000` (`0x5A9152` in `0x5A6680`): its place moves at its speed (`+0x98`) along its direction (`+0x78`) in the models' frame.
  Where the cell it comes into stops it (`0x636D70`, or not `0x636D20`) and its own does not, it goes back to its place and turns back along the axis of the stopping neighbour, off the court's walls (`0x5A9403`).
  Where the cell it comes into does not stop it and lies in a row of 5132 or less or 5162 or more, past a bat (`0x5A9273`, `0x5A9289`), or where both cells stop it (`0x5A967E`), it is lost.
  A lost ball signals itself (its action 8), goes back to its start (`+0xB8`) and takes for its direction the frame's +y turned by `rand() / 32767 − 0.5` radians (`0x5A92B4`, `0x529720`), whatever its heading was.
  So it plays in the rows 5133 to 5161, both bats' rows included.
- The ball's start (`0x7BD7A0`): its speed 250, its flags 0 (it stands), a wait (`+0x20AC`) of 1 and its rise's timer (`+0x20A8`) of 5 s.
- Its run (`0x7BD560`): the wait falls by 0.5 a second, and at 0 the flags `0x802000` set it flying.
  Its rise's timer falls whether it flies or waits; each time it passes below 0 the speed rises by 20, to 1,000 at most, and the timer is 5 s again.
  Its action 8 stops it again: the wait 1, the speed 250 and the timer 10 s, so that the first rise after a loss comes 10 s after it.
- The ball's FX event `0xA3` (`0x5A5863`) keeps the event's point as its start (`+0xB8`) and sets its direction to the frame's +y, `(0, 1, 0)`, turned about the upright by `rand() / 32767 − 0.5` radians (`0x5A5892`–`0x5A58F2`), as a loss turns it.
- The bat's start (`0x7BD2C0`): the flags `0x2000`; its run (`0x7BCBC0`): its action 8 plays `PONG` (16303) at the bat, at a rate's factor of 0.5, and brightens it for 1 s (`+0x20A8`, falling by 1 a second).
- The bat's draw (`0x7BCC60`): a box of twelve lines of `0xFFA0A0FF` (a lilac) about its place (`0x40DA80`) and its faces, 36 vertices of `Fx_dwarf_shield` added whole, of the grey `(sin t + f) · 20 + 100` out of 255 (`t` its clock, `f` the brightening); the box is 140 by 60 by 30 in the models' units (`0x7BBD90`), turned 45° in the frame so that its length lies along the cells' x, across the court.
- The ball's draw (`0x7BD630`): while it waits, two flat quads (`0x7631E0`) of `fx_twirl_rays` turning at −1.7 and −1.3 radians a second, of the half sides `100 w²` and `90 w²` (`w` its wait) in `0xFFA0A0FF`; always a flat quad of `PARTICLE_GLOW03` of the half side `2 r` in `0xFF4040FF` (a blue), `r = (1 − w)(7 cos 4t + 35)`, and a glow of the style 6 (`GLOW06`) of the half side `r` 15 up.
- **Seen**: the two bats as lilac boxes about four cells long across the court's ends and the ball a blue-white glow between them, the court's walls about it; with the hero standing still behind his bat, it returned five balls in 150 s, each of 100 experience, the others passing it (docs/re/evidence/effects.md, "The scripts' Pong at its court").

## The big demon's summoning

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class | Its start, run, draw |
|---|---|---|---|
| A part of the pentagram of a big demon's summoning | 918 `FX_BIG_DEMON_SUMMON` | `cParticleSystem_bigdemonsummon` | `0x7A92E0`, `0x7A8C10`, `0x7A9060` |

- The scripts make six objects at once at one world position and no cell (docs/02 §7.3), their `0x03` their variants: `HornTot74` and `HornTot2_74` of the quest 74 the variants 0 to 5 at (325413, 134903), the middle of the big demon's lair about the cell (6063, 2513), and the add-on's `hq15_close_gate` 10 to 15.
- `CreateObj`'s FX switch passes the record's `0x03` as the event's variant (its case 7 at `0x489FBA`), of the kind `0x7E`.
- The event's case (`0x5A48F0`) plays `BOSS_SAKKARA_DEMON_GROWL01` (11426) or `_02` (11427) at even odds (`rand() & 1`) at the object, at a rate's factor of 0.5, as each object is set up: six growls at once.
- Its start: one layer (the life −150 a second, the size −2) and one block at its emitter (the size 10, every 0.01 s for the variants 0 and 10 and 0.02 s for the others, at the detail 2); its ramp from black over 5 entries to (150, 150, 196), over 50 to (196, 105, 30) and over 201 to black, the variants from 10 to (150, 100, 100) and (196, 38, 30) instead, out of 256; the variants 0 and 10 a light of 600, the others none; its flags 0.
- Its run (`0x7A8C10`): its emitter's share of a turn rises by 0.25 a second and wraps.
  The variants 0 and 10 put the emitter on a circle of the radius 285 about the object, at `(285 cos 2πp, 285 sin 2πp)`.
  The others put it on a side of the pentagram, from its point `v − 1` to its point `v` over the first half of the turn and back over the second, `v` the variant's last digit; the points (`0x7A8A60`) lie on the circle at `(285 sin a, 285 cos a)` for `a` of 0, 4π/5, 8π/5, 2π/5, 6π/5 and 0 in turn.
  It leaves glows along the emitter's way while its clock is below 8 s; they then age out, in about 1.7 s.
- Its draw (`0x7A9060`): its glows as billboards of `PARTICLE_GLOW03` of the flags `0x19`, the ramp's colour added whole.
- **Seen**: a circle and a five-pointed star of orange glows on the ground about the lair's middle, each moving end white-hot, the circle drawn clockwise on the screen, all gone about 10 s after the script; the star's point toward the viewer and a side across the screen below its middle (docs/re/evidence/effects.md, "The big demon's summoning at its lair").

## The emerging glow

**Confirmed** by code unless marked otherwise, the texture by the data; **seen** where marked.

- **Who asks it**: `CreateNPC`'s tag `0x8D` alone (docs/re/fight.md, "Sides").
  Once the creature is made the record sends it the event `0x109` of the state 13, every other word of it 0 (`0x483311`–`0x4833A7`), and the creature's events' handler keeps the state 13 at `+0x60`, the event's seconds, 0, as the float at `+0x68`, and the event's third word, 0, at `+0x6C` (`0x5305E7`).
  For this state the float is a level from 0 to 1 and `+0x6C`, another state's texture, a phase, 0 or 1.
  Of the stores of the event's id in the code, this one alone stores a 13 as its state; the objects' action 6 (`0x5B576F`) sends its system's own data, and no system read asks 13.
- **Its clock** (`0x44A520`'s case 13): in the phase 0 the level rises by 0.3 a second, and once above 1.0 it is held at 1.0 and the phase becomes 1; in the phase 1 it falls by 0.2 a second, and once below 0 the state becomes 0.
  So it rises for 10/3 s and falls for 5 s, 8.33 s in all.
  `cObject3D`'s update (`0x44B9D0`) calls it with the update's time, and not at all while the first byte of the game's clock (`0x6413E0`) is set: the level stands under the pause.
- **Its draw** (`0x44A9D0`'s case 13 at `0x44ADA7`, of the table `0x44B1B8`):
  - in the phase 0 the model's own pass is not drawn; the one draw is `0x40D310` with the texture `DUMMYA_16.TGA`, the level's colour and the flags 1 and 0 (`0x44AE27`–`0x44AE68`);
  - in the phase 1 the model first, by `cGranny::renderComplex` (`0x406510`) called directly, its last argument 0 (`0x44ADB6`–`0x44ADD7`), then the same draw of `0x40D310` (`0x44ADDC`–`0x44AE1D`);
  - with any other phase nothing.
- **The colour**: `⌊255·level⌋` (the float 255.0 at `0x890908`, `_ftol`) as the red, the green and the blue of one diffuse colour for every vertex, its alpha 0: a grey from 0 up to 255 and down again.
- **The texture**: `texture.pak`'s record 7, 16 by 16 texels, each of them white and opaque (every texel (255, 255, 255, 255)).
  `0x40D310` takes it by the model's own coordinates, which so choose nothing: no projection, no pattern, and every pixel of the model takes the grey itself.
- **The states**, those of `0x40D310` with the flags 1 and 0, the skin of lava's and the big demon's illusion's ("The fire skin"; the device's own answers at this function **seen**, docs/re/effects.md, "The big demon's illusion"): the depth tested (`LESSEQUAL`) and not written, the faces of counter-clockwise corners culled, the lighting and the alpha test off, the filter linear, the blending on with its source and its destination `ONE`; one stage, the texture times the diffuse; a list of triangles of the format `0x142` for each of Granny's rendering states of the creature's own sequence, the items it wears merged onto it.
  Unlit and added, the grey is as bright by night.
- **So**, by code: the creature just made is not to be seen, a grey of 0 adding nothing; over 3.33 s its figure brightens as a flat silhouette of one grey added to what lies behind it, with no shading and nothing of its own texture, up to a full white that covers whatever it is added to; at that moment its model comes in under the white, and over the next 5 s the white fades off it.
  In the phase 0 nothing has written the model's depth, so that every face turned to the viewer adds its grey, twice where a limb lies before the body (**seen**: such places twice and three times as bright, docs/re/evidence/effects.md, "The emerging glow of quest 74's demon").
  In the phase 1 the model's pass has written its depth, and the glow adds once a pixel.
- **What is drawn as ever**: the object's draw (`0x44B230`) draws the creature's shadow, or its dots at `DETAILLEVEL` 0, before it calls `0x44A9D0` and whatever the state (`0x44B6FF`–`0x44B7B3`), so the shadow lies on the ground through the phase 0 under a figure not yet there (**seen**, docs/re/evidence/effects.md, "The emerging glow of quest 74's demon").
  The passes that the object's `+0xB0` asks follow the state's draw (`0x44AF0F`).
- **What it holds**: an item fastened to the creature, one held in a hand or put on by `sdk_EQUIP`, is an object of its own, whose draw hands the overlay's draw its holder's state, level and phase (`0x44B87C`–`0x44B8A7`, "The overlay on what a creature holds"), so that it is drawn as the glow alone while its holder's level rises and fades with it after.
- **The phase 1's renderer**: the plain pass of the other states (`0x44A8C0`) chooses `cGranny::render` or `renderComplex` by the type's flag and by `DETAILLEVEL`; the phase 1 calls `renderComplex` whatever they are, with no second texture.
  Its texture stage 0 takes `cGranny +0x34`, the type's texture (docs/re/drawing.md, "The models' effects"); for the stage 1 it hands on, as the renderer's last argument, the texture of the object's type that the object's `+0xB0` bits 20 to 23 name, `0x426320` of the type and that number less 1, none where it is 0.
  `0x426320` takes the type record's word `+0x18` for an entry of 0x102 bytes of the items' manager (`0xAAB5E4`), and the texture handle of its table `+0x56326C` at that entry's byte `+0x22` plus `4·(n − 1)`.
  `render` and `renderComplex` bind a handle not 0 to the texture stage 1 (the switch's `0x20000`), and its bit 31 turns `render`'s depth write (`0x100`) off.
  No object of the scenes of docs/re/evidence/effects.md, "The models' second texture's call never reached", has those bits (**seen**: `0x44A8E5` never reached).
  At `DETAILLEVEL` below 2 the pass draws an object of the type `0x47` by `0x40E4E0` as `FX_BLOB1` in `0xFF3A3A3A` (`0x426CB0`, `0x4262F0`).
  For the big demon 53, of the kind 5, that is its `render` and its pulse as ever, at `DETAILLEVEL` 0 too.
  For a type of no kind, the add-on's 185, `renderComplex` takes its default path: before the main pass an effect pass in the type's effect texture, of which it has none (its word `+0x66` is 0), white, unlit and not writing the depth, and the main pass without the alpha test (**hypothesis** for the look: its textures' translucent texels, 1 in 100 of them, show white under them while the glow fades).
- **Against the clip**: the tag starts the clip of the slot 154 in the same record, and quest 74's demon turns hostile at its end, 7.17 s after its making (docs/re/fight.md, "Sides"), where the level is still 0.23, a grey of 59; the glow ends 1.2 s after.
- **Who wears it**: the creatures of the three records that carry the tag, main quest 74's big demon 53 (two records, one creature), amid its summoning's pentagram ("The big demon's summoning"), and the add-on's type 185 of `demon_erscheint`.
- **Seen**: docs/re/evidence/effects.md, "The emerging glow's steps and looks".

## The forge's elements

**Confirmed** by code unless marked otherwise; the scripts' side read in the Seraphim's tree (quests 72 and 73).

| Object | FX type | Class | Its start, run, draw |
|---|---|---|---|
| An element of the forge's ritual | 911 to 915 `FX_FORGE_AIRELEM`, `_EARTHELEM`, `_WATERELEM`, `_FIREELEM`, `_LOSTELEM` (the kind `0x7B`, the variants 0 to 4) | `cParticleSystem_forgeelem` (`0x7A72E0`, 1 particle) | `0x7A7C30`, `0x7A7500`, `0x7A7720` |
| The forge's beam | 916 `FX_FORGE_BEAM` (the kind `0x7C`) | `cParticleSystem_forgebeam` (`0x7A7C80`, 50 particles) | `0x7A8430`, `0x7A7F50`, `0x7A8030` |

- Quest 72's `ScriptAnimShareef` makes the five by `CreateObj`s of a world position and no cell (docs/02 §7.3), each named (`Res:18301` the air's, `Res:18302`, `Res:18303`, `Res:18304`, `Res:18309`) about the forge's middle in the sector 97,60, their `0x7E` 0: one after each of Shareef's walks under the anim mode, else all at once; then `AnimEnd72` calls `init73`.
- Quest 73's `Init73` sends each of the five a `SetObjState` of the tag `0x3C`, plays Shareef's clip 154 and calls `MergeEnd73`, which makes the quest's symbol at the forge's middle at once.
  `SetObjState` (`0x48AE90`) of a named FX object sends the object's own kind's event with its `+0x3C` 1 to its handler (`0x48B8C4` to `0x48B95E`); the kind `0x7B`'s case (`0x5A48E0`) takes that for the signal, writing 8 into the system's word `+0x74` (`0x5A4E17`), where an event of `+0x3C` 0 places and starts the system.
  `CallFunktion` (`0x4813D0`) finds its function by its name case aside (`0x859690`, `_stricmp`), so `init73` runs `Init73`, and the ritual follows the elements' making at once.
- **An element's start**: its clock, its sweep's share and its fade 0, its scale 1, its state 0; no light, no Direct3D light, no sound of its own; it never moves from its point, the models' height of its record's `0x7E`.
- **Its run** (`0x7A7500`): its clock rises by the frame's time and its sweep's share falls by 0.5 a second, wrapped into a turn of 2 s.
  The state 0 fades it in by 0.5 a second to 1 and goes to 1, where it waits; the state 2 shrinks its scale by 0.4 a second to 0.05 (2.375 s) and goes to 3; the state 3 fades it out by 0.8 a second to 0 (1.25 s) and goes to 4.
  In the state 4 the variants 1 to 4 end at once; the air's counts a timer, and from 2 s on sends at every run the weather's event of the kind 7 of the value `⌊6(t − 2)⌋`, the screen's quake growing to 48 with the earthquake's rumble (docs/re/weather.md), and past 10 s (`0x7A7689`) asks its object's action 1 of the type 916 and ends.
  At the end of every run the signal, whatever the state, puts it into the state 2 and is cleared.
- **Its draw** (`0x7A7720`), while its state is below 4, `s` its scale and `f` its fade:
  - a column of its own (`+0x20B8`): 31 pairs of points about a circle of the radius `20 s` at the angles `i · 12°`, from 35 to `35 + 60 f` over its place, `FX_FORGE01` (yellow at the foot fading to black at the top) wrapped three times about it (`u` 0.1 a pair, `v` from 1 at the foot to 0.1 at the top), a strip of 62 points; each pair's grey `255 − 6j` for the `j`-th pair from the pair `⌊31 p⌋` of its sweep's share `p` on, a bright edge with a fading tail that goes about the column once in 2 s;
  - a flat square of `FX_FORGE02` (a yellow ring thinning to a gap), the half side `23 s`, turned by `2πp + π − 0.1`, and one of `FX_FORGE03` (a soft yellow ball), the half side `23 f`, both 35 over its place;
  - the variant's model (`HQ_AirElement.grn`, `HQ_EarthElement_01.grn`, `HQ_WaterElement.grn`, `HQ_FireElement.grn`, `HQ_LostElement.grn`, each in its texture `HQ_<ELEMENT>`) at `55 + 5 sin(1.4 t)` over its place, turned by `2t` about the upright, scaled by `s f` across and not up, in white and unlit (`0x40D310` of `0xFFFFFFFF`), so the same by day and by night, its depth tested and written; its textures are opaque;
  - the column, the squares added whole (`ONE`, `ONE`), their depth tested and not written.
- **The beam**: the air's action 1 (`0x5B2600`, its case at `0x5B38A0`) makes it at the world position (335920, 207822), a constant, the five elements' middle, on the ground's height at the air element.
  It fades in by 5 a second, holds while its clock is within 6 s and fades out by 5 a second (`0x7A7F50`): about 6.2 s.
  Its draw (`0x7A8030`), `p` its pulse (`0x768790` of 0.95 and 0.1: up to 1.05 over 0.3 s of each second and back) and `f` its fade, 70 over its place: a quad of `LASERBEAMPART2` 25 `p f` to each side and `1000 f` up, white, the texture's `u` along its height; a quad of `FX_HORIZON` 500 `p f` to each side and `50 f` up and down, in (240, 240, 255); both upright in the plane of the screen's horizontal and the upright, facing the viewer's way; a glow of `PARTICLE_GLOW05` of the half side `60 p f`; and its rings, billboards of `PARTICLE_RING01` (the flags `0x13`), one every 0.5 s at the detail 2, born 70 over its place at the size 20, rising ever faster (their buoyancy −1000), living 0.85 s; all added whole.
  Its start plays `SPELL_BIGSUMMON` (2089) at it, at the rate's factor 0.5 (`playSFX` at `0x7A8538`, the factor pushed at `0x7A8526`); its light is 500 while it lasts; no Direct3D light.
- So, from the signal: the five narrow for 2.375 s and fade for 1.25 s; 2 s later the screen shakes ever harder for 8 s; then the beam stands at the forge's middle for about 6 s.
- Not read: whether the types 911 to 916 have a sound profile that the handler's common play (`0x6770E0` with 6) sounds at their events; the classes' saves and loads.

## The blood fountain

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class | Its start, run, draw |
|---|---|---|---|
| The blood that a creature spurts from a bone | 908 `FX_BLOODFONTAIN` | `cParticleSystem_bloodfontain` | `0x77BD60`, `0x77BA90`, `0x77BB40` |

- **Who makes it.** The death's action (`0x53ECA0`) as the dying clip starts (`0x53F37C`): a creature that bleeds (`0x4281F0`, below), in a roll of `rand() % 101` below 10 (30 with `+0x2B8` bit 1, below), without `+0x2B7` bit 8 (a follower that rises, docs/re/ai.md), with no dialogue (`+0x245` below 1) and whose master (`+0x251`) is not the local player, calls the maker `0x4E87E0` with its part `+0x574` and 1.
  The part is rolled as the creature is made, `rand() % 6` (`0x52DFA1`).
  The maker makes nothing unless `VIOLENCE` is 1 (`0x819FD0`, docs/re/fight.md, "The burst"), the options' "Display of violence", which the GOG installation's `Settings.cfg` holds at 0, and, called with 1, nothing once the creature's `+0xB0` has bit `0x20`.
  The parts 0 to 4 make the 908 at the bones 20 (`Bip01 Head`), 43 (`Bip01 L UpperArm`), 44 (`Bip01 R UpperArm`), 6 (`Bip01 L Thigh`) and 7 (`Bip01 R Thigh`), setting the bits `0x20`, `0x40`, `0x80`, `0x100` and `0x200` of `+0xB0`, the part 5 none; the part 100, which the sets' bleeding sends at a hit (docs/re/sets.md, M15), one at a bone it rolls.
  Each sends the FX event `0x78` (its case `0x5A5555` keeps the system at the creature's bone, `+0x38`), its `+0x3C` the creature's gib set (`0x427630`, `items.pak +0x6F`).
- **The part 100** (**confirmed** by code; not seen): the maker's case (`0x4E8C54`–`0x4E8CFA`) makes the 908 at the creature's place and sends it the FX event `0x78` of the bone `rand() % 45` (`0x4E8C80`–`0x4E8C8D`), any of the first 45 names of the bones' table (`0x8E7200`: `__Root` to `Bip01 R UpperArm`, the weapons' `weapon_fx01` and `fx_streak01` to `10`, the horse's `horse_saddle` and the doubled `Bip01 Head` and `bip01_particle01` among them), its `+0x3C` the gib set, and sets no bit of `+0xB0`.
  Called with 1 (`0x4E8823`), it makes nothing once the creature's head has spurted (`+0xB0` bit `0x20`), as for the other parts; it calls no test of who bleeds: `0x4281F0` has one caller, the death (`0x53F386`), so a hit spurts from an undead, a dragon or a hero of the types 1 to 7 as from any creature, in its gib set's colour.
  The event's case (`0x5A5555`) follows the creature at that bone and the system's flags `0x200` put it there each frame.
  Where the model lacks the bone, `0x5B6730` finds no point and the draw leaves the system at the zero it starts with plus the object's offset (`0x5A9C66`, `0x5A9F42`), so that the roll shows nothing on such a bone ("The bones").
  Its sound plays all the same: the start plays it at the object (`0x77C04E`) and asks no bone, the event's case only keeping the followed object and the bone for it (`0x5A5555`, `0x5A3BFE`, `0x7CC040`), and the bone is looked up by the draw alone (`0x5B6730`, `0x5A9C50`).
  Which of the 45 names a creature's model carries is not counted here; a biped of the `Bip01` skeleton has some twenty of them.
- **The colour's gib set**: the start's ramp takes the set 1 green and the set 2 near black, and any other, the sets 0, 3 and 4 among them, red (`0x77BE54`–`0x77BE67`).
- **The hits that make it** (`0x52E590`, the struck creature's handler, on a strike it lives through, **confirmed** by code): the items' open wounds before the sets' (`0x5350D8`–`0x53514A`: a roll `R(0, 100)` below the sum of the struck creature's own 857, docs/re/items.md, "The chance of open wounds that works only as a set bonus"), which calls the maker with the part 100 only where the struck creature lacks the effect 23, then gives it; and the sets' two blocks (`0x5351FA`–`0x535200`, `0x5352D8`–`0x5352DE`), which call it first and give the effect 23 where it lacks it (docs/re/sets.md §4, M15).
  The 857 roll runs only on a strike from the local player's hero, on a creature wearing 857, which no NPC is known to wear (docs/re/items.md).
- **The bit 1 of `+0x2B8`** is the stats' `+0x2B7` bit `0x100` (**confirmed** by code and **seen**, docs/re/fight.md, "The strikes' kinds").
  Two writers set it: a player's second knock-down (`0x56E861`; docs/re/fight.md, "A knock-down"), and the strike's handler at a death by a strike whose record's kind (`+0x14`) is not 0, on any struck creature, a hero or not, before the dying action rolls the fountain (`0x532AF5`), so that such a death rolls 30 itself.
  One clears it: the knock-downs' clearing (`0x54808A`, the mask `0xFE7F`), where its bearer's health is whole and it stands in a settlement; the rise (`0x53E460`) writes none of the word, and the creature's stream (`0x54B856`, the saves) and a sector's kept records (`0x493C91`, `0x493F07`) copy it whole; every other mask and `or` of the word leaves the bit.
  The kind is not 0 for the combat arts' strikes, the heroes' and the creatures' alike: the executors' (1), the bow arts' arrows (1 at their hits; 2 for a plain arrow of an art's shot), a thrown item (3), the blows of a creature that the Dwarf's 1083 throws (2), the Daemon's blast 1168 (1), the horse's strike at a big creature (1), and for set 58's kill (`0xFF`); it is 0 for a plain strike, a plain arrow, every spell's and trap's object, the effects' ticks (the bleeding, the poison, the burns), the trample, the cannon and the driver's `kill`.
  So a creature that bleeds rolls 30 where an art's strike or set 58's kill takes its life, and 10 otherwise; a hero of the Dwarf's or the Daemon's type, the two that bleed, rolls 30 at such a death and at every death while the bit stands from its second knock-down or such a death before.
  **Seen** (docs/re/evidence/fight.md, "The strikes' kinds: the heroes' strikes, arts and arrows probed"): the threshold was 30 at the deaths of goblin warriors 76 by the Seraphim's 1071, the Gladiator's 1059 and 1013 and the Wood Elf's 1062, 1061 and 1008, and 10 at their deaths by plain strikes, a plain arrow, the fireball, the lightning and the driver's `kill`.
- **Who bleeds** (`0x4281F0`): no creature of the `Creature.pak` class 5 (the undead), none of the gib sets 3 or 4, and none of the types 1 to 7, 46, 52, 53, 55, 63, 74, 88, 100 to 103, 125, 126, 130, 700 and 706, the dragons among them.
- **Its start** (`0x77BD60`): its strength 1; one layer (the life −180 a second, the size +12) and one block (the buoyancy 45 ± 10, the size 5 ± 3, the angle π ± π, the velocity (0, 0, 35) ± 3 on each axis, the place ± 1 on each axis, every 0.005 s at the detail 2, 1.5 and 2.2 times that below); its ramp by the gib set from (255, 12, 0) at the whole alpha over 124 entries to (165, 3, 0) at 165, over 61 to (138, 0, 0) at 140 and over 71 to nothing, out of 256, the set 1 green ((12, 255, 0), (3, 165, 0), (0, 138, 0)) and the set 2 near black ((12, 12, 0), (3, 3, 0), black); the system's flags `0x200`, no light.
  It plays `BLEEDING01` (710) or `BLEEDING02` (711), by the truncation of `rand()` / 32767 times just below 2, at the object, at a rate's factor of `0.4 + 0.2·U`.
  The pick is at `0x77BFAA`–`0x77BFC3` (1.999 at `0x897D58`); each sample's factor at `0x77BFCC`–`0x77BFF7` and `0x77C00D`–`0x77C038`, its 0.4 the float at `0x890E94` and its 0.2 at `0x8907D8`; `playSFX` at `0x77C04E`.
- **Its run** (`0x77BA90`): its clock runs, and past 5 s its strength falls by 0.5 a second; at 0 the system ends (its alive flag `+0x20A8`, `0x7C7A40`), its drops with it.
  The block's velocity is `(35·strength, 0, 0)` turned by the system's orientation (`0x653EA0`), the bone's: the drops leave along the bone's own axis `x`.
  The particles' update (`0x7645C0`) takes its mode 2: a drop at or below the system's place less its height over the ground dies (its life set to 0), where the mode 0 bounces it; then the steady emission (`0x764760`), up to 400 drops.
- **Its draw** (`0x77BB40`): its drops as billboards of `particle_dots03` of the flags `0x4C`, of their ramp's colour, turned and tinted by the light at them, laid over the frame by their alpha.
- **Seen**: the wolves 588 killed by the driver with the violence on made the 908 at a few of their deaths (docs/re/evidence/effects.md, "The blood fountain at the wolves' deaths").
  **Seen**: the same option also leaves blood on the ground under the dead and the struck, the dead's puddle 907 ("The blood puddle" below) and scattered drops (**hypothesis**: the 903, `FX_BLOODPUDDLE`, "The blood splashes" below; docs/re/evidence/effects.md, "The blood fountain at the wolves' deaths").

## The big demons' death

**Confirmed** by code unless marked.

| Object | FX type | Class | Its constructor, start, run, draw |
|---|---|---|---|
| A big demon's death | 919 `FX_BIG_DEMON_DEATH` | `cParticleSystem_bigdemondeath` (virtual table `0x898974`) | `0x7A94F0`, `0x7A9D30`, `0x7A9610`, `0x7A97F0` |

- **Who makes it**: the dying action's lying sub-mode, once, at the body of a type 53 or 94 (the big demons), in place of the blood puddle and before the violence's test, so with the violence on or off (`0x53FC5C`, `0x53FE31`), at the body's place by the FX event `0x7F` with its id.
- **Where it stands** (**confirmed** by code): the event's case (`0x5A55A1`) follows the event's `+0x08`, the dead demon, at its bone 20 (`Bip01 Head`), and the start's flags `0x40` place the system there once, at its first draw, with the bone's turn (`0x7CBB50`), which its draw never reads: the ball and the rays stand at the lying demon's head as it lies at that frame, upright in the models' frame, and stay there.
  Its draw reads no tint (`+0xA0`): the ball's glows of (40, 40, 56) and the white rays are drawn alike by day and by night.
- **Its constructor**: `FX_GHOST2` for its rays, and nine vertex pairs for a ray's ribbon, white, their `u` 0 and 1 and their `v` `j/8`.
- **Its start** (`0x7A9D30`): its clock, its state and its growth `g` 0; ten rays, each a direction from the upright `(0, 0, 1)` turned by `U − 0.5` radians about `x` and then by another about `y`, and a length `L` of `−2 − 48·U` (the first's 0), so that they start in turn; its rays' scale `1 + U`; its flags `0x40`.
- **Its run** (`0x7A9610`): in the state 0 `g` grows by 0.5 a second to 1, then the state 1; past 15 s from its start the state 2, where `g` falls by 0.3 a second, and at 0 it ends; its light `⌊200·g⌋`.
  From the state 1 on, each ray's `L` grows by 15 a second, and its points are `10·(L − 1.3 j)` along its direction, `j` of 0 to 8 while that is not below 0, each moved `cos((L − 1.3 j)/2)·L/2` along the models' `x`, so that the ray writhes; in the state 1 a ray whose `L` passes `30 + 20·U` starts again from 0.
- **Its draw** (`0x7A97F0`):
  - its ball: 15 glows of style 5 (`PARTICLE_GLOW03`, added whole) of (40, 40, 56), depth tested, at `(0, h, 0)` from its place, `h` `(k − 7)/7` of its radius `R = (100 + 10 sin t)·g`, each of a half side `√(R² − h²)`, its slices;
  - then, past its growth, its rays: the depth tested and not written, no light, linear filtering, added whole (`ONE`, `ONE`), `FX_GHOST2`, its world matrix its rays' scale at its place; each ray of two points or more as a triangle strip of its points' edges 7 to either side, the normal `(0, 2, 1) × d` toward the next point, so that the ribbon faces the viewer.
- So a dim ball swells to a white glow at the body over 2 s, rays of orange ghost faces writhe out from it one after another for some 13 s, and it all fades over 3.3 s.
- **Seen**: a big demon 53 killed at 3250,2500, a white glow at its body and orange writhing rays rising from it one after another (docs/re/evidence/effects.md, "The big demon's death at 3250,2500").

## The butterflies over a head

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class | Its start, run, draw |
|---|---|---|---|
| Butterflies circling a head | 874 `FX_KNOCKOUT` | `cParticleSystem_knockout` (virtual table `0x898500`) | `0x79BDC0`, `0x79B920`, `0x79BBB0` |

- **Who makes it**: the adder's case of the effect 31 (`0x582D50` at `0x58437C`), at each adding and each renewal, by the FX event `0x62` whose `+0x38` is 150 times the effect's art (the renewal's: the art it holds after it, `0x584528`) and whose `+0x3C` is `0xFF6060FF`, a blue (`0x584455`, `0x584564`); and a knock-down (`0x56E7D2`, docs/re/fight.md, "A knock-down"), its `+0x38` 6,000 and its `+0x3C` white, `0xFFFFFFFF`.
  The handler's case `0x62` (`0x5A5393`) has the object follow the event's caster at its bone 20, `Bip01 Head`.
  A third maker: the AI's dying state, for a player's follower that the scripts keep to rise again (`0x53EA1E`–`0x53EAB3`; docs/re/sound.md, "The line of one that falls unconscious"), its `+0x38` 20,000 and its `+0x3C` white.
  A fourth: the scripts' `SetNPCState` of the tag `0x7F` with `n` above 0 (`0x462180`), at the creature, its `+0x38` `1000·n` and its `+0x3C` white, with no effect 31 (docs/re/netscript.md, "`SetNPCState`").
- **Its start** (`0x79BDC0`): its seconds the event's `+0x38` times 0.001, its four ramps the event's `+0x3C`, its age 0, the flag `0x200` (its bearer followed) and its five particles cleared (the class table's count).
- **Its run** (`0x79B920`): at its first, each particle's half side `3 + 2r`, a direction along the ground `(2r − 1, 2r − 1)` made of unit length, times `7 + 5r`, a height `10 + 2r` and a turn of `4 + 2r` radians a second, `r` a roll of `rand()/32767` each; once its age passes its seconds it ends (`+0x20A8`); at each run each particle's life falls by 100 a second, round from 0 to 255, it stands at the system's place plus its offset, and its offset turns about the upright by its turn times the frame's time; its age grows.
- **Its draw** (`0x79BBB0`): the billboards (`0x761B00`) of `PARTICLE_BUTTERFLY01`'s 8 × 8 frames with the flags `0x40` alone: the four corners in the ramps' colour as they are, tinted by the light at the object, laid over by their alpha, each its frame of its life, the 64 over a cycle of 2.55 s; the size factor 1.
- So the effect 31 of a barrel's `SetNPCState` (`0x8C` of 500) shows its butterflies for 75 s, 0.15 s times its art (**seen**: `Fass_gesoffen2203`'s blue butterflies by the Seraphim's head, gone between 74.6 and 75.7 s after the call, docs/re/evidence/effects.md, "The butterflies of a barrel"), and a potion's for 60 to 150 s.
- The effect itself ends at the stats' update's second pass after its adding, whatever its seconds, and a strike by its bearer meanwhile reads the effect's bit `0x20` of its `+0x2B8` and the struck one's whole value (`0x56C3F4`; docs/re/fight.md, "A strike's resolution").

## The blood puddle

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class | Its start, run, draw |
|---|---|---|---|
| The blood under a lying body | 907 `FX_BLOODPUDDLE_BIG` | `cParticleSystem_bloodpuddle_big` (virtual table `0x8979B0`, constructor `0x76DE00`) | `0x76E150`, `0x76DE50`, `0x76DF00` |

- **Who makes it**: the dying action's lying sub-mode, once, with `VIOLENCE` on, by the FX event `0x77` whose `+0x38` is the creature's type (docs/re/fight.md, "The bodies' end").
- **Its start** (`0x76E150`): its clock 0, its growth `g` 0.05, its fade 1, its state 0, the type's size (`0x428CE0`, read by nothing), and its texture one of the type's gib set's eight at random (`0x4273C0`, `rand() & 7`): `FX_BLOOD2_1_R` to `FX_BLOOD2_8_R` for the set 0, `_G` for 1 and `_B` for 2, none for the sets 3 and 4.
- **Its run** (`0x76DE50`): its clock runs; in the state 0 `g` grows by 0.3 a second up to 1 (3.17 s), then the state 1; once its clock passes 20 s, the state 2; there its fade falls by 1 a second, and at 0 it ends (`+0x20B4`).
  So it ends 21 s after its start whatever the detail, not with its body.
- **Its draw** (`0x76DF00`, the flat quad `0x7631E0`): with a texture, a square of the half side `32·√g`, flat at the system's place, unturned, its `u` and `v` from 0 at `(−s, −s)` to 1 at `(s, s)`, in the light's colour at it (`+0xA0`) at the alpha `⌊255·fade⌋`, laid over by its alpha (`SRCALPHA`, `INVSRCALPHA`), the depth tested; as a type of the kind 6 it is drawn under everything on the ground ("Where in the frame" above).

## The blood splashes

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class | Its start, run, draw |
|---|---|---|---|
| The blood a blow leaves on the ground | 903 `FX_BLOODPUDDLE` | `cParticleSystem_bloodpuddle` (virtual table `0x898858`, constructor `0x7A58E0`) | `0x7A5C30`, `0x7A5970`, `0x7A59E0` |

- **Who makes it**: a bleed (772, "The bleed and the parade") whose last droplet is gone, but for the gib sets 3 and 4 (`0x76AEF0`), asks the action 1 for the type 903 with its blood's colour as the data and two offsets of `U·30 − 15`, the one along `y` rolled first; the action (`0x5B34A8`), with `VIOLENCE` on (`0x819FD0`), takes the bleed's object's own place (`+0x18`, whole units of the world), adds the offsets to its `x` and `y`, each truncated to a whole unit (`0x5B34E3` to `0x5B350A`), takes the ground's height there (`0x636310`), makes the object at that place (through the cells' projection, `0x6239C0`) and starts it with the FX event `0x74`, its `+0x38` 25 and its `+0x3C` the colour.
  So the splashes' place lies −14 to 14 world units from the bleed's along each of the cells' axes, a diamond of ± 25 by ± 13 pixels on the screen at zoom 1.
- **Its start** (`0x7A5C30`): its clock 0; one layer of the life −20 a second (12.75 s); one block of the size 3 ± 2, the angle π ± π, the place ± the event's `+0x38` (25) along x and y, a frame at random below 4, every 0.04 s at the detail 2 (1.5 and 2.2 times that below); its ramp the colour, opaque over 220 entries and to an alpha of 0 over the last 36.
- **Its run** (`0x7A5970`): its blobs age (`0x7640C0`); while its clock is below 1.1 s new ones fall (`0x764760`, up to its 100), about 27; past it, it ends with its last blob, about 14 s after its start.
- **Its draw** (`0x7A59E0`): `FX_BLOB_ALL`, no faces culled, its particles as billboards (`0x761B00`) of the flags `0x14C` (the ramp's colour, turned by their angles, tinted by the light at the object, the frame from the particle's byte) and the grid 2, laid over by their alpha, in the identity matrix (`0x653710`) instead of the one its draw is given: each blob a square in the frame's horizontal plane, flat on the ground, turned about the upright by its angle ("The billboards"); a type of the kind 6, drawn under everything on the ground.
- **Seen**: small red blobs scattered on the floor about a wounded soldier (docs/re/evidence/effects.md, "The blood splashes about the struck").
- **Seen**: each blow that bleeds starts its splashes 0.43 s after it, a miss none; they fall about the struck one's feet, the hero's own too (docs/re/evidence/effects.md, "The blood splashes about the struck").
  **Seen**: flat red blobs, their pixels' mean colour (157, 8, 6) on the grey floor, a blob 7 pixels wide and 3 high at the median, about twice as wide as high, a system's blobs within about ± 45 by ± 20 pixels (docs/re/evidence/effects.md, "The blood splashes about the struck").

## The dragons' fire

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class | Its start, run, draw |
|---|---|---|---|
| A dragon's breath of fire | 852 `FX_DRAGONFIRE` | `cParticleSystem_dragonfire` | `0x77AE90`, `0x77AAE0`, `0x77AC20` |
| A fire that the breath lays on the ground | 923 `FX_DRAGON_GROUNDFIRE` | `cParticleSystem_dragon_groundfire` | `0x7AB1A0`, `0x7AB070`, `0x7AB0E0` |

- **Who makes it.** A creature whose mark word `+0x25F` is 4 that comes on to its target on its level from 371 to 2,000 away (its melee ends beyond 2,000 before any test, `0x4E1B5E`) takes, by a roll of `rand() % 101` below 5 at a tick, its melee's state 9 (`0x4E1F5C`), but the big demons 53 and 94, which cast (docs/re/ai.md, "The creatures' spells").
  `0x43C540` gives that mark to the types 52, 53, 55, 73 to 75, 88, 94, 100 to 103 and 348.
  The state plays the clip 0x4F (0x50 for the fire ghoul 73, 0x91 for the types 186 and 333) and turns the creature to its target, and by the type: the medium spider's shot (75, docs/re/ai.md), the fire ghoul's own, the spit 880 for 55 and 348 ("The creatures' spit"), and for the others, the dragons 52, 74, 88 and 100 to 103, the 852 at the dragon's place (`0x4E3B40`) with the FX event `0x4C` (its case `0x5A55A1` keeps the system at the caster's bone 20, `Bip01 Head`), its variant 1 for 74 and 100, 2 for 88 and 0 for the others, its array's first word the dragon's level; then `FIREGHUL_FLAMEBREATH` (11122) at the object, at a rate's factor of 0.5 (`0x4E3DB9`).
- **The breath's start** (`0x77AE90`): its clock 0, a timer of the fires on the ground of `0.3·U`; one layer (the life −1,300 a second, the size +80) and one block (the size 7 ± 3, the angle π ± π, the velocity ± 50 on each axis, the place ± 5 on each axis, every 0.001 s at the detail 2); the system's flags `0x200`, no light; and `FIREGHUL_FLAMEBREATH` once more, at the same rate.
- **Its run** (`0x77AAE0`): its clock runs, and nothing happens until it passes 1.5 s; then its light is 400, the block's velocity `(0, −1000, 0)` turned by the system's orientation (`0x653EA0`), the head's, its particles age (`0x7640C0`) and new ones leave (`0x764760`, up to 500); past 4 s it ends (`+0x20B4` 0); else its timer counts down, and below 0 is set to 0.3 and asks the action 1 (`0x5B2600`) of the type 923, of its variant, at its place: a fire on the ground there.
  The engine's frame mirrors the model's `y` (the FX frame is left-handed), so the flames leave along the head's own `+y`, out of the mouth.
- **Its draw** (`0x77AC20`): its flames as billboards of `PARTICLE_FIRE01`, `PARTICLE_FIRE06` or `PARTICLE_FIRE07` by its variant, of the flags `0x15` and the grid 4: added whole, turned, of the four corners' white, their 16 frames played once over their lives.
- **A fire on the ground** (923): its start (`0x7AB1A0`) one layer (the life −100, the size −17 a second) and one block (the size 40 ± 10, the place ± 50 along the ground's two axes, every 0.04 s at the detail 2), its ramp from nothing over 10 entries to a grey of 200/256, held over 200 and to nothing over 46, at an alpha of 0; its light 200; its system's flags `0x400`, the targets and the hits ("The FX objects" above).
  Its hits (`0x5AF75D`): at its first update with targets (`+0x11C` 0, then 1), each kind's damage is `⌊k·(1 + v/100)·(L + 9)⌋`, held to 65,534, `k` the balance's `dragonfire_dmg_ph`, `_fi`, `_ma` and `_po` (2, 2.5, 0 and 0), `v` the damage multipliers' curve at the level of the dragon's skill 2 (`0x582450(2)`, `0x565D70` with `WKoff` to `WK_w`) and `L` the object's array's first word, the dragon's level; each target then takes the event 5 of `0x51CB00` from the dragon with those damages, once.
  Its run (`0x7AB070`): its flames age, new ones rise while its clock is below 2 s, and then it lives while one does.
  Its draw (`0x7AB0E0`): billboards of `PARTICLE_FIRE02`, `PARTICLE_FIRE05` or `PARTICLE_FIRE08` by its variant, of the flags `0x99` and the grid 4: standing on their feet, added whole, of their ramp's colour, their 16 frames played once over their lives.

**Seen**: at the sector 12,74 its lava dragon breathed at the Daemon beside its mouth, a white-hot jet from the mouth along its heading and white flames standing under it (docs/re/evidence/effects.md, "The lava dragon's fire at 12,74").

## The creatures' spit

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class | Its start, run, draw |
|---|---|---|---|
| A creature's spit | 880 `FX_SPIDERPUKE` | `cParticleSystem_spiderpuke` (`0x77B040`, 500 particles) | `0x77B700`, `0x77B180`, `0x77B3C0` |

- **Who spits.** The giant spider (55) and the killer crab queen (348), of the mark 4, take their melee's state 9 as they come on, as the dragons do ("The dragons' fire": from 371 away, by a roll `rand() % 101` below 5 at a tick, within 2,000), and at their melee's decisions by the fight's specials (`0x4D5BB6`: a roll `rand() % 3` of 2, else the dragons' entrance; docs/re/ai.md, "The giant spider's and the crab queen's spit at their decisions"), play the clip 0x4F and enter the attack action's sub-state 5 (`0x4E3464`); the eiterblume (186) and its spinneling (333) take the state by the fight's specials (`0x4D4E50`, their mark `0x211`, at `0x4D9674`) and play 0x91.
  The flowers' specials run at every decision of their melee, about every 0.108 s: nearer their target than one and a half reaches, truncated, they answer nothing, and the flower fights in melee; nearer than 400 a roll `rand() % 7` (`0x443B20(0, 6)`) of 1 takes the state 9, and else the flower stands and rolls again at the next; from 400 to 800 the same roll orders the art 1043 (the Dark Elf's panther's leap) at the local hero, and else it stops (`0x54E6D0(1, 0)`); farther it stops; beyond its melee a flower never walks to its target.
  In the sub-state 5 (`0x4E4CF0`), once an attack (`+0x168`), as the clip's share left falls below 0.6 (55, 348; the double `0x890F48`) or 0.475 (186, 333; `0x890F40`), the creature spits; under 0.05 the attack ends.
- **The rolls, in order** (`0x4E5A2A`): `rand() % 3` for every spitter; a 2 of the giant spider in a game of one player makes its young in place of the spit: a count from −1 rises at each young, which stops once it is above a roll `rand() % 3`, so 2 young (1 in 3), 3 (4 in 9) or 4 (2 in 9), each of the type 75 (`TYPE_NPC_MED_SPIDER`), of the level `⌊L/2⌋ + 1`, hostile to the heroes (`+0x1F4 |= 1`) and woken, at the spider's place moved by `⌊(rand() % 251)/125⌋` along each axis, 0 to 2 world units (**hypothesis**: a lost `− 125`, so that they stand on the spider's own spot).
  Else the crab queen, by an odd `rand()` and with a target, drops ten `FX_PLANTCAGE` (849) on it (`0x4E58EF`), and spits as well: no test of its hostility, distance, level or of a hold already, no cast and no clip.
  The ten stand at the target's place on the ground, each sent the FX event `0x49` from the queen with the plant cage's record (40, `ECS_PLANTCAGE`, no damage) at the level `⌊L/3⌋`, at least 1; `HELF_PFLANZENKONTROLLE` (2061) plays at the first and the sixth (`i % 5` 0).
  The event's case (`0x5A4CC5`) makes each the plant cage that a creature casts ("The plant cage"): blue, its foot within 50 of the target's place, following the target's neck, rising in 0.667 s, holding the target 3 s (the effect 15 keyed by 40, `0x5B5CC8`) and sinking in 0.667 s; it strikes nothing (849 has no case in the objects' strikes `0x5ABD80`).
- **The spit**: `sdk_CREATE(880)` at the spitter's place (its constructor rolls the part, below), then a unit roll `U` for its reach; it lands at the spitter's facing turned 45° into the models' frame, normalised, times `300 + 100·U`, from the spitter's place, level with it: ahead of the spitter, not at its target.
  The FX event `0x66` (`0x5A53AA`) has it follow the spitter's bone 41 of the table at `0x8E7200`, `Head_02`, for its start (the giant spider's model has it; the crab queen's and the flowers' have none, and they spit from their place), the arc's height `60 + 20·U` and its rate `0.9 + 0.3·U`.
  Its frame (**confirmed** by code, **seen** where marked): the facing `+0x70`, `+0x74` is a world vector, the spitter's toward its target, not a unit; `(x − y, x + y)` times 0.707 (the double `0x890EF8`) turns it into the frame's axes, where it is made a unit, times `300 + 100·U` (`U` a roll over 32,767) and added to the spitter's position in the frame (`+0x7C` to `+0x84`) at its own height (`0x4E5B3B` to `0x4E5C20`); the arc of the flag 8 then carries it there in the frame (`0x5A7108`, "The frames of the offsets about a point" above).
  So it lands `300 + 100·U` frame units off: 455 to 606 world units along the screen's horizontal and 407 to 542 up or down it, bent toward the horizontal by up to 3.2° between.
  **Seen**: six spits of a giant spider, their facings world vectors toward the hero such as (−269, 268) and (−262, 17), their ends 302.8 to 398.1 frame units off, each landing within 1 to 2 % of its end put on the ground through the frame and within 0.1° of its angle, the arc's share ending at 1.007 to 1.016 (docs/re/evidence/effects.md, "The spit's landings probed").
- **Its damages** (`0x4E5C7A`): each kind's `spiderpuke_dmg_*` (1, 0, 0 and 5) times the spitter's level `L`, times `1 + h/K` (`h` its dexterity `+0x3BC`, `K` `BalanceGeschick`, 200), times `1 + v/100` (`v` the damage multipliers' curve at its skill 2's level); the eiterblume's times 0.8 (`0x890820`), its spinneling's times 0.5 (`0x890670`).
  `demonspiderpuke_dmg_*` (1, 5, 0 and 0) is for the type 237, which never reaches the branch: no code reads it.
- **The flight** (the object's flags `0x40108`): the arc of the flag 8 (`0x5A7108`), from its start to its end by its share, raised by `(1 − 4(s − ½)²)` of its height, its share rising by its rate a second, 0.83 to 1.11 s; over a cell that may not be walked on and is not of the kind 2 it ends at once, with no mark and no sound.
  Its hits in flight (the flag `0x40000`, `0x5AB490`): every creature on its level, nearer than its size (40, `items.pak +0x14`) and the creature's (50 for none), alive and hostile to the spitter (`0x548F30`), the hero among them; at a first contact with its cooldown out (`+0x11C`) it sets the cooldown to 1 s and strikes each of them (`0x5AE93E`): the event 5 from the object, the spitter the attacker, the four damages truncated and held to 65,534, which take the path of the fixed damages (`0x56C156`: no hit chance, through the resistances); it flies on.
- **Its constructor** (`0x77B040`) rolls the part (`0x427650(55, rand() & 3)`, the giant spider's gib set whoever spits): the ribcage 999, the lung 998, `994 + rand() % 5` (the skulls 994 to 997, the lung) or `991 + (rand() & 3)` (the hearts 991 to 993, a skull), each its own skin (`items.pak +0x08`).
- **Its start** (`0x77B700`): its tumble's two rates `1 + 2·U`; one layer (the life −500 a second, the size −25) and one block (the size 15 ± 5, the angle π ± π, the place ± 2 on each axis, a frame of the 2 × 2 at random, every 0.005 s at the detail 2), of `particle_blob01` in `0xFF2E8500` ± `0x302000`, the crab queen's of `FX_BLOB_ALL` in `0xFFE07070` ± `0x1E2020`.
  Each blob's colour takes each byte less its spread plus twice its spread by a roll, truncated and put back unclamped (`0x765209`): a spider's red below 0, about one blob in a hundred, sets the whole red byte, a yellow blob.
  It plays `SOUND_FX_SPIDER_PUKE01` to `04` (11227 to 11230) by `rand() % 5`, none for 4, at the rate's factor `0.4 + 0.2·U`, full volume, at the object.
- **Its run** (`0x77B180`): its blobs age, it leaves new ones along its way while it flies, its tumble turns; landed (its word's bit 2), it asks the action 1 for the type 779 (`0x5B33AB`): a mark at its place on the ground, of `FX_BLOOD01_G` to `06_G` (the green blood of the giant spider's set) by `rand() % 6`, the crab queen's `FX_BLOOD01` to `06`, of the half side 50 and held 30 s (the packed `0x1E0032`), then fading by 0.25 a second ("The Wood Elf's sights"); it plays `SOUND_FX_SPIDER_PUKEIMPACT01` to `04` (11231 to 11234) as it spat, and ends with its last blob.
  The action 1 lays the mark only where the spitter's id still names the object it named at the spit's FX event: the object in its slot of the stamp that the spit kept then (`0x5FE8D0` against `+0x58`, `0x5B2738`–`0x5B2747`), the test of every type's action 1.
  Where another object holds the slot, it ends the spit's system at once (`0x7CBA10` with 1, `0x5B274D`): no mark, the blobs gone with the spit, its impact's sound already played by the run.
  The test reads no sector, neither the spitter's life nor its timer, nor a destroyed object's bit `0x10` (docs/re/objects.md, "The stamp"): it passes for a spitter that walked away, died, stands off the timer in an idle sector, or was destroyed by its sector's exit while its slot holds it still.
  So in a game of one player the mark is refused only where the spitter was destroyed and at least 127 other objects were made after it within the spit's flight of at most 1.11 s (**hypothesis** for the play: only where its sector's exit and the new sectors' `Enter`s make so many at once).
- **Its draw** (`0x77B3C0`): while it flies, the part at twice its size, turned about the models' x and then y by its two angles; its blobs as billboards of the flags `0x164` and the grid 2, each in its own colour ORed with its life in its alpha, turned, laid over by their alpha; the flag `0x40` does not tint a particle's own colour (`0x20`, "The billboards").
  Their colours' alpha byte is `0xFF` (the block's `0xFF2E8500` and `0xFFE07070`, their spreads' alpha 0), so each blob is opaque at every life and untinted by the night (**confirmed** by code; "The classes' alphas").
  **Seen** by night: every quad of the type 880 drawn in its own colour of the alpha `0xFF` from the life 255 down to 0.58, the tint `0x68686A` to `0x9393A4` left out (docs/re/evidence/effects.md, "The billboards' colours probed at their join").
- Not read: whether the strike's path applies `ProzDmg` and the attacker's level factor, and how the part is lit.

The executor plays the flowers' clip at the rate it plays the hero's 182 by (`0x509FF5`): past the rate's reckoning by the reach, the types 186 and 333 take the clip 144 and the others 182, each at that rate (`0x50A02D`; **confirmed** by code), 1.45 below the level 5, 0.95 from 5 to 9 and 1 from 10.

## The lava bursts

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class | Its start, run, draw |
|---|---|---|---|
| A rock of lava thrown out of deep lava | 877 `FX_LAVABURST` | `cParticleSystem_lavaburst` | `0x79F160`, `0x79EEE0`, `0x79EFB0` |
| The small fire where it leaves and where it lands | 878 `FX_SMALLFIRE`, the variant 0 | `cParticleSystem_smallfire` | `0x79F970`, `0x79F6D0`, `0x79F7D0` |

- **Who makes it.** The view, as it draws a liquid cell (`cWorldView_renderTileRow`, `0x62B680`): a cell of the liquid materials 4 to 6 (`a_lava`, `b_lava`, `c_lava`, docs/re/liquids.md) whose four corners' beds lie 2 or more below the surface (`+0x10` to `+0x13` at most −2) and whose eight neighbours are liquid (the natures `0x90` and `0xA0`) calls `0x41AF60` with its middle.
  While the renderer's cooldown `+0x9E08` is not above 0, by a roll of `rand()` whose share of 100 is below 0.3, that makes an 877 (the FX event 100) and an 878 (the event `0x65`, its variant 0) there and sets the cooldown to 1.0; the renderer's update counts it down by its frame's time (`0x41A614`; **hypothesis** that the time is in seconds).
  So while deep lava is in view a burst comes about once a second, the draw's rolls among its cells.
- **The event 100** (its case `0x5A3C88`), of the variant 0: the object's flag 8 throws the system in an arc from the event's point, its share of the way rising by `0.4 + 0.2·U` a second, its height `80 + 100·U`, toward a heading `2π·U` along the ground, `150 + 100·U` away; the arc's place is the way's point at its share raised by `(1 − 4(s − ½)²)` of its height (`0x5A7108`), and at a share of 1 the object lands (`+0x74` bit 2).
  Its object follows the arc's place on the ground through `0x5AA330` (`0x5A7139`, `0x5A7140`, the height dropped), so that the cell it tests (below) and its landing lie on the arc's way turned by the flights' frame ("Their flight"), not by the models'.
  Its landing's 878 is made at that place, the object's, at the ground's height there (`0x5B2600`, the case `0x36E`).
  Its variant 1 throws the fire skin's stopped arrows (`0x5A3DD7`–`0x5A3E4B`): from the event's point toward the event's direction taken as a point, its share of the way rising by `0.5 + 0.2·U` a second (1.4 to 2 s), its height `50 + 10·U`.
- **The fire skin's arrow** (`0x561751`, docs/re/fight.md, "The archers"): one stopped arrow in five, where the arrow's attacker (its record's `+0x21C`) is a creature that its id finds, makes an 877 at the bearer's place by the event 100 of the variant 1, with no caster and no target.
  Its point (the event's `+0x20`) is the bearer's place (`+0x1C`, `+0x20`) with the third coordinate 50 put into the models' frame (`0x56169F`–`0x5616C2`, `0x6239C0`, which keeps that coordinate as it is): 50 above the frame's zero, not above the bearer's ground.
  Its end (the event's `+0x2C`) is the shooter's model's position (`+0x7C` to `+0x84`, `0x56172A`–`0x56175A`), not the bearer's: its place with its height on its level in the models' frame (docs/re/drawing.md, "A flyer's shadow").
  The model's placement (`0x44D520`) writes that position as the creature moves (its update `0x5941A0`) and as its draw finds its `+0x14` bit `0x200` (`0x44B2EC`–`0x44B2FB`), so it is the shooter's feet as it stands at the stop, standing or walking alike.
  Where the shooter rides, the code reads its horse's position too (`0x5616C7`–`0x561725`, `0x4B2FF0`) into a vector that the event does not take, so the end stays the rider's own position (**hypothesis** for what a rider's own position holds: not read).
  The arc's place is `B + s·(E − B)`, with `(1 − 4(s − ½)²)·h` added to its third coordinate (`0x5A7077`–`0x5A7139`), `B` and `E` the start's and the end's whole points (`+0xB8`, `+0xC4`): the variant 1 copies the event's `+0x2C` into `E` as it is, so the arrow falls at the shooter's position itself, not at the start plus it.
  The arc of the flag 8, the burst's as the arrow's, ends at once at a cell on its way that may neither be walked on nor be flown over by an arrow (`0x636D20`; `0x5A7162`–`0x5A7174`, `+0x74` 1), with no small fire.
  Its start (`0x79F160`, the variant 1) loads `arrow_long.grn` at 0.6 of its size, turned by two angles of `2π·U` each and not turning; the layer, the block, the system's flags 8 and the sound `LAVABURST` (206) are the burst's below.
  Its run is the burst's: its trail of glows while it flies, and landed, a small fire 878 at its place and its end; the flags 8 alone give it no hits, so neither it nor the fire strikes anything.
  Its draw is the rock's (`0x79EFB0`, which tests only that the variant is below 2): the arrow's model textured with `C_LAVA00`, its trail and its glow.
- **The burst's start** (`0x79F160`), of the variant 0: its rock `gibs01.grn` at 4 times its size, turned by two angles at `2 + 2·U` radians a second each; its ramp at the entry `k` the colour `⌊128·k/256⌋`, `⌊50·k/256⌋`, `⌊10·k/256⌋` of 255, opaque; one layer (the life −200 a second, the size −10) and one block (the size 5 ± 2, the place ± 1 on each axis, every 0.02 s at the detail 2); the system's flags 8; and `LAVABURST` (206) at the object at a rate's factor of `0.4 + 0.2·U`.
- **Its run** (`0x79EEE0`): its trail ages and, until it lands, leaves new glows at its place; its rock turns; landed, it asks the action 1 of the type 878 at its place (`0x5B2600`, on the ground) and ends with its trail.
- **Its draw** (`0x79EFB0`): while it flies, its rock textured with `C_LAVA00` at its place (the world's models' lighting), its trail as billboards of `PARTICLE_GLOW03` of the flags 9 (their ramp's colour, added by their alpha), and a glow of the style 5 (`PARTICLE_GLOW03`) of a half side of 30 in (128, 53, 10), added whole.
- **The small fire's variant 0** (`0x79F970`): no ramp but its four corners' orange `0xFFFF701A`; one layer (the life −100, the size −12 a second) and one block of no interval and a burst of 5 (the size 20 ± 3, the place ± 5 along the ground's axes), made at its clock's 0; its light 100; its system's flags 0, so that it strikes nothing.
  Its draw (`0x79F7D0`): billboards of `PARTICLE_FIRE02` of the flags `0x81` and the grid 4: standing on their feet, added by their alpha, of the corners' orange, their 16 frames played once over their lives.
- **Seen**: at the sector 12,74 bursts every few seconds and small flames standing on the lava and on the rock about it (docs/re/evidence/effects.md, "The lava bursts at 12,74").

## The dryad ghost

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class | Its constructor, start, run, draw |
|---|---|---|---|
| The dryad ghost | 1162 `FX_DRYAD_GHOST` | `cParticleSystem_dryad_ghost` (`0x898F18`) | `0x7BF100`, `0x7BF3A0`, `0x7BF1E0`, `0x7BF2C0` |

- **Its maker.** `FillSector`'s reader turns the type 1249 (`TYPE_NPC_DUMMY`) into 1162 in both its entry tags (`0x47C893`, `0x47C909`), its weight and third word kept; 60 entries of the Seraphim's tree name it, all hostile, in the dryads' sectors (16,79, 17,79, 19,72 and others).
  The fill's creature maker (`0x480D40`) makes the object at the middle of the cell and, the object no creature and of the type 1162 (`0x4811F5`), sends it the FX event `0xA6` at its place on the ground (`0x636520`, 28 a floor) with no caster, no target and no array, and returns the object's followed creature with the fill's level, before its own course of the flags (`+0x1F4`), the stance and the hostility (`0x4812FD`).
- **The event `0xA6`** (`0x5A593F`): the object's `+0x48` takes the bits `0x20` (turned back rather than ended) and `0x100`, `+0xA8` 1.5 (not read), no target (`+0x60` 0), its heading straight up; it makes a creature 1249 at its place (`sdk_CREATE`), keeps it at `+0x68` with its stamp at `+0x6C` (docs/re/objects.md, "The stamp"), sends it the event `0x4B` of the side 2 (3 for a caster of a player's id) and, without a caster, takes it for its caster, its stamp at `+0x58` (**confirmed** by code).
- **The bit `0x100`** (`0x5A9AE0`–`0x5A9B95`, **confirmed** by code): at the end of each of the object's runs its followed creature, the dummy, is taken out of its cell's list and put into the list of the object's cell at the object's place (`0x5FC8B0`, `0x5FCCB0`), its model at the system's place (`0x44D4F0`), and sent the event `0x49` with the object's id; a dummy that no longer lives (`0x549080`: its AI's state 9, its action 6 or its health 0) ends the system at once (its word `+0x74` 1); none found, nothing happens there.
  So the dummy rides with the ghost wherever it flies, into the cells and the sectors it crosses, and stands at its glow.
  The move writes the dummy's sector's word (`+0x18`) for the ghost's place, so that a sector's exit takes the dummy for the sector it stands in, not for the one that filled it (docs/re/spawning.md, "The sectors' functions").
  **Seen**: the dummies 1537 and 1547 left their cells 1076,5093 and 1076,5098 and went round the hero's cell 1071,5095 within 2 s, cell by cell as their ghosts circled her (docs/re/evidence/effects.md, "The dryad ghosts' dummies at 16,79").
  **Seen**: the dummy 1515, its ghost hunting the hero, went from 1081,5126 in the sector 16,80 to 1081,5114 in 16,79 as she was put across that border, and circled her there (docs/re/evidence/effects.md, "The dryad ghosts' dummies at 16,79").
  A ghost whose way to the hero ran over cells it may not walk on stayed at their edge (1542 at 1031,5117, the hero at 1031,5126), as its flight's turn back gives.
- **The dummy 1249** draws nothing (`0x44B230` returns for it before its shadow and its model, `0x44B6F4`); returned past the maker's flags, it is hostile without the flag 1 and does not wake by the hero's coming (the dummies stood at the AI's state 0 with the hero beside them, **seen**, docs/re/evidence/effects.md, "The dryad ghosts' dummies at 16,79"; struck, it wakes, below).
  It is a creature as any other, of its type's record (the class 11, the flags `0x72`, the experience of the pair (11, 22) and its attributes) and of the fill's level, so that what strikes the hostile creatures at the ghost's place may strike it; its pick's rectangle is made whatever its `+0xB0` bit 2, as the cursor's code names it (`0x44CF20`, docs/re/cursor.md), about its model's place, the ghost's.
  **Seen**: the pointer some 30 to 60 pixels above a ghost's dummy's place showed the attack's sword, at its place and 90 above the arrow; clicks there sent the hero's strikes at the dummies, one at 1537 of no damage and one at 1547 of 18, whose health then came back by its regeneration (docs/re/evidence/effects.md, "The dryad ghosts' dummies at 16,79").
  Struck, the dummies took the flags word's bit 1 and the AI's state 4 with the hero their target (`0x9000001`, where `0x9000000` before), which their riding with the ghost made nothing of; so a dummy wakes when struck (**seen**, docs/re/evidence/effects.md, "The dryad ghosts' dummies at 16,79"; its cause not read).
  Its death: its body is hidden at its first tick of lying without an effect (`0x540799`, docs/re/fight.md, "The bodies' end"), so it leaves no corpse, and the ghost ends at once at its next run (the bit `0x100` above).
- **The flight** is the lost souls' homing (`0x5A6680` under the flag `0x10000`): at the system's speed 120 (`+0x98`), its heading turned toward its aim by at most 3 radians a second; its target the nearest creature hostile to its dummy within a squared 100,000 (`0x600570`: of the 3 × 3 sectors about its place, on its own floor, the positions' byte `+0x24`, a creature that answers the query 5 and is hostile to the dummy by the query 6), aimed at its bone 3 (`Bip01 Neck`) else 0; without one it hovers, aiming 10 over its place at the speed 0 (`0x5A7F28`).
  It keeps its target (`0x5A7DFA`–`0x5A7E7C`, **confirmed** by code) while the target's id still names the object it took (its stamp `+0x64`), the target lives (`0x549080`) and its bone 3 or root is found, the floor not tested again; a target that dies or loses its point is let go and the nearest sought at once, and one whose id names no longer the same object (destroyed: a summoned creature ended, a creature taken away with its sector, a player gone) ends the system at once.
  The byte `+0x38` is the target's stamp (docs/re/objects.md, "The stamp").
  A cell it may not walk on turns its heading's horizontal part about and puts it back where it was; the ground at or over its height turns its vertical part (`0x5A851D`).
- **Its strikes** (`0x5AB490`, `0x5ABD80`'s case at `0x5B17AB`): every creature hostile to its dummy within its size and theirs (`0x5FF7C0`, 50 each by default) takes, once a second (`+0x11C`), the strike's event from the object of `⌊dryadghost_dmg_k · (1 + v/100) · 9⌋` of each kind, held to 65,534, `v` the damage multipliers' curve at its dummy's skill 2 and 9 its first array word 0 plus 9: the formula of the dragons' fire on the ground ("The dragons' fire"), 18 physical and 22 fire at `v` 0.
  The event is built by the objects' strikes (`0x5ABD80`, its record at `0x5ABE3F`–`0x5ABE7D`): the object's type and id for the weapon, the caster (its dummy) for the attacker, the damages, the kind and the word 0 and the factor 1; and the strikes first test the caster's stamp (`0x5ABDF0`), a dummy whose id no longer names it ending the system at once, at a run with a creature in its reach.
  The magic defence (858) is not asked (docs/re/fight.md, "The rare effects").
  **Seen**: the dummies' strikes reached the Seraphim about once a second each, one of 63 against her at the level 12 from a dummy of the level 42, the formula's figures not set against it (docs/re/evidence/effects.md, "The dryad ghosts' dummies at 16,79").
  **Its resolution** (`0x56B130`, **confirmed** by code): a record whose four fixed damages sum to more than 0 takes no hit chance; only one of a sum of 0 takes its attacker's attack record and the roll of `A/(A + D)` (`0x56B939`–`0x56C130`, docs/re/fight.md, "A strike's resolution"); so the ghost's strikes never miss, and go through the resistances, the balance's factors, the damping, the factor of the dummy's level against a player and the player's cap as any strike.
- **Its look** is the lost souls' ("The lost souls", the draw `0x79CFB0` word for word): 200 dots of `PARTICLE_DOTS01` from a point wobbling by 5 about its place, one every 0.01 s, of a size of 7 shrinking by 4 a second, turning at 6 radians a second, living 0.64 s, their ramp (60, 60, 255) of 256 fading out, added by their alpha; and the green glow beating once a second at that point; its green Direct3D light; and `HELF_AHNEN_LOOP` (2058) looping from its start, as the souls' (docs/re/sound.md).
- **Its end** (**confirmed** by code): at once (its system's word `+0x74` 1) where its target's id no longer names the object it took (`0x5A7E1B`), where at a run with a creature in its reach its dummy's id no longer names its dummy (`0x5ABDF5`), and at the run after its dummy dies (`0x5A9B87`); fading, its dots living out (the word 2, `0x5A8037`), where it has no target and its dummy is gone.
  **Seen**: killed, the dummies 1537 and 1547 reached `0x5A9B87` in the frame after their deaths, their ghosts' glows were gone within 0.5 s, and the dummies were hidden (the sub-mode 3) without a body, each giving the hero experience as a kill, some 420 to 500 at the level 12 (docs/re/evidence/effects.md, "The dryad ghosts' dummies at 16,79").
- **Its sector's exit.** The ghost carries `+0x14` bit `0x10000000` (the set-up's, its type being off the persistent list; the fill's maker gives it too during an `Enter`, docs/re/spawning.md, "The sectors' functions"), and its system's flags are `0x10000` alone (`0x7BF3A0`; its run `0x7BF1E0` clears them as it fades), never `0x200` or `0x1000`.
  So, in a game of one player, the exit of the sector it stands in destroys it (`0x495C25`–`0x495E7B`), and so does its tick at a place in a sector no longer about the hero (`0x5A6210`, "Each frame"): a ghost runs on across sectors only while the one it stands in is among the hero's nine.
  No end of the ghost destroys its dummy: `sdk_DESTROY` sends the ghost the query `0x1B`, which ends its system (`0x5A61A0`), and an event that its handler passes over (`0x5A3861`–`0x5A388D`).
  The dummy carries none of the marks of an `Enter` (docs/re/spawning.md, "The sectors' functions"), so the exit of the sector it stands in neither keeps nor destroys it while it lives.
  So a dummy whose ghost ended while it lived stays in the world where the ghost last put it, a hostile creature that draws nothing, with no ghost to carry it or to strike for it, until it is killed; where its sector fills again at a later `Enter`, a new ghost and a new dummy come beside it (not seen).

**Seen**: at the sector 16,79 the dummies neither showing nor stirring, and a green glow trailing blue dots that rose and flew at the Seraphim within some six cells and circled about her head, striking her (docs/re/evidence/effects.md, "The dryad ghosts beside the game's").

## The raised creature's ring

**Confirmed** by code.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The ring of a raised creature | 924 `FX_REANIMATE` | `cParticleSystem_reanimate` (`0x898A1C`) | `0x7AB500`, `0x7AB6F0`, `0x7AB590`, `0x7AB680` |

- Its maker: the black magicians' raising 43 (docs/re/arts.md, "The creatures' own spells"), an object 924 at the raised creature's place (the FX event `0x84`), standing there (its system's flags 0).
- Its constructor loads `PARTICLE_LINE01` (`+0x2530`).
- Its start: one layer of the life −100 a second (2.55 s) and the size −10; one block of the size 40 ± 10, one every 0.004 s at the detail 2 (1.5 and 2.2 times at 1 and 0); its ramp (100, 100, 256) of 256, from the alpha 0 to 1 over its first 10 entries, 1 over 200, to 0 over the last 46; its light 200.
- Its run: while its angle (`+0x20A8`) is under 2π, the block's offset is (25, 0, 0) turned by it about the vertical, and it emits there; the angle grows by 10 a second, so the point goes round once in some 0.63 s; then it ends with its last particle.
- Its draw: billboards of the flags `0x89` (the ramp's colour, standing on their feet, added by their alpha), the grid 1, the size factor 0.125: pale blue lines standing on a ring of 25 that fade where they were born.

## The Dwarf's mines

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A mine | 1153 `FX_DWARF_MINE` | `cParticleSystem_dwarf_mine` (`0x898E0C`) | `0x7BAC30`, `0x7BB0B0`, `0x7BAD70`, `0x7BAF30` |
| The mines' sign | 1154 `FX_DWARF_MINE_SIGN` | `cParticleSystem_dwarf_mine_sign` (`0x898DEC`) | `0x7BA580`, `0x7BA8D0`, `0x7BA610`, `0x7BA830` |
| A blast | 794 `FX_EXPLOSION` | `cParticleSystem_explosion` (`0x897C7C`) | `0x779960`, `0x779F60`, `0x779A50`, `0x779B60` |

- **A mine** (1153), laid by the sign object's hits (`0x5B0719`) at its place on the ground with the FX event `0xA0`, standing there: its constructor loads `dwarf_mine.tga`, `dwarf_mine2.tga`, `particle_smoke04.tga` and the model `dwarf_mine.grn` (a squat dome); its start keeps its 30 s, a turn of `2π·U` and a flash's clock from 0; one layer of the life −200 a second (1.275 s) and the size +8; one block, a burst of 20 at its first run, of the buoyancy −35 ± 5 (rising ever faster), the size 6 ± 2, the angle π ± π, the velocity (0, 0, 15) ± (20, 20, 0), at 0 ± 5 on each axis; its ramp a grey (50, 50, 50) of 256 at the alpha 0.996, to 0.39 over 60 entries, then to (74, 56, 71) at 0 over 196; its flags `0x400`, no light.
  Its run: the flash's clock, past 1.5 (`0x8909A8`), goes back to −0.2, so the flash shows for 0.2 s in every 1.7 s, the first 1.5 s after it is laid.
  Its draw (`0x7BAF30`): the model turned by its turn about the vertical and scaled by 0.4 (`0x653790`, `0x6539D0`), in `dwarf_mine.tga` (a dark casing, a red button), lit as the world's models are (`0x405C90`); while the flash shows, the model again (`0x40D310`) in `dwarf_mine2.tga` (black but the button), white, unlit, added whole, the depth not written; then its puffs, billboards of the flags `0x4C` (the ramp's colour, turned, the light at the object), laid over by their alpha.
- **The sign** (1154), made by the spell (`0x528995`) at the Dwarf with the FX event `0x9F` (`0x5A57E6`: it follows him at his bone 0, `__Root`, its particles riding with him, its flags `0x2202`): its ramp from (17, 7, 228) of 256 at the alpha 1, to (51, 126, 203) at 0.79 over 96 entries, to (60, 141, 141) at 0.55 over 49, to (64, 64, 64) at 0.25 over 111; one layer of the life −200 a second and the size +8; its mines left and their all `0x4D26E0(0, 1, L)`.
  Its run (`0x7BA610`): an accumulator grows by `left · dt · 200 / all`, set back to 0 above 100, and while it is 1 or more a tongue of the size 4 ± 2 stands at a point at random along the arc `2π·(left/all)·U` of the circle of 25, at the turn `π/2 − a ± 0.1` so that it points out; each mine laid plays 2110 (`0.45 + 0.1·U`), and at the last the sign goes at once.
  Its draw (`0x7BA830`): billboards of `PARTICLE_FLOOP01` by the identity matrix, so that they lie flat on the ground, of the flags `0x8D` (the ramp's colour, turned, standing on their feet, added by their alpha), the culling off: blue tongues spread about his feet, their wide part at the circle and their tip out.
- **A mine goes off** (its run `0x7BAD70`) past its 30 s, or as the hits' case (`0x5B096B`) marks it, a hostile creature touching it while the Dwarf is 100 or more off: it asks for the action 1 for the type 794 with the data `0x80000064`, shakes the screen by 21 (`cEventWeather` of the kind 7) and plays 2111, and goes.
  The action (`0x5B2600`'s case `0x31A`, `0x5B2895`) makes the 794 at its place on the ground, of the variant 100 (`+0x38`) and the event's `+0x3C` 0, the data's top bit set; the Dark Elf's bomb trap's ball makes it of the data 100 (`0x79E730`), `+0x3C` 1, with the same quake.
- **The blast** (794), of the scale `s` 1 for both (the variant over 100):
  - its constructor loads `PARTICLE_FIRE01`, `PARTICLE_FIRE04`, `Fx_ExplosionCircle01` and, by the low bit of a `rand()`, `FX_STREAKS02` (even) or `FX_STREAKS01`;
  - its start: the scorch's turn `2π·U` and its alpha 1, the ring's radius 10; one layer of the life −300 a second (0.85 s) and the size +20; one block of the size 10 ± 5, the angle π ± π, at (0, 0, 10) ± 20 on each axis, one every 0.02 s at the detail 2; its flags `0x400` while it burns, no light;
  - its run (`0x779A50`): while its age is `0.8·s` or less it makes flames and keeps its flags `0x400`, under which the update gathers its targets at each frame; past it its flags are 0; past 10 s its scorch fades by 0.2 a second, and it ends at 0, some 15 s in all; its ring grows by 50 a second;
  - its hits (docs/re/arts.md, "The objects' hits"): once, in the first frame of those 0.8 s whose gathering finds a creature, to every creature gathered then, the mine's and the trap's alike; a creature that comes within reach after that frame is not struck, nor is any where none came within the 0.8 s;
  - its draw: the scorch, a flat quad of a half side 50 turned by its turn on the ground, white at its alpha, laid over by its alpha (black with an alpha mask: a dark star of streaks); the trap's alone, while its ring is under 50, a flat ring from its radius to 20 beyond of `Fx_ExplosionCircle01`, 15 segments, added whole; then the flames, billboards of the flags 7 (white at the alpha of their life, turned, added; the corners' alpha byte 0, **confirmed** by code) and the grid 4, of `FIRE01` for the mine's and `FIRE04` for the trap's, their frames played once over their life.
  It plays no sound of its own.

**Seen**: the Dwarf's mines going off after their 30 s, a white and orange fireball over each mine, and a dark round scorch left on the ground where it lay (docs/re/evidence/effects.md, "The Dwarf's mines beside the game's").
**Seen**: the Dwarf laying his mines as he walks, a small dark dome with a red button lying where each was laid (docs/re/evidence/effects.md, "The Dwarf's mines beside the game's").

**The sign measured** (**seen**, docs/re/evidence/effects.md, "The mines' sign measured beside the game's"):
- Its tongues: 205 to 206 living, one mine laid at once and none after, as he stood within 50 of it, so that the share of the mines left is 4/5; on the circle of 25 about the origin at the height 0, along the arc from 0 to 288° from the screen's right toward the viewer, their tips pointing out within ±0.1; their sizes from 2 to 16, some 9 on the mean, and their lives across the ramp's 256.
- Their offsets lie in the models' frame (x to the screen's right, y toward the viewer) about the sign's origin, his place.
  Unlike the fire spiral's, neither the tongues nor the mines pass through the flight's 2/√5: the sign is drawn flat by the identity matrix at its origin, and a mine is laid at the sign object's world place, the 50 between mines measured between the objects' world places (`0x5B0719`; **confirmed** by code).
- The light it adds, the three channels summed: about the hero 165 to 206 thousand; with the sign moved off him by (−40, 110) of the models' frame, some 411 thousand.
- The part of its ring behind and beside him is the part that his own model covers.
  By sectors of 30° from the screen's right toward the viewer, the light about him in thousands: 18.2, 25.4, 19.9, 19.0, 20.0, 30.2, 33.3, 17.8, 0.8, 0, 0 and 0.7.
  From 240° on, behind him up the screen, it is near dark: his body covers the arc to 288°, and from 288° to 360° no tongue stands, the share of the mines left.

## The flying skull

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The death's kiss's skull | 905 `FX_FLYINGSKULL` | `cParticleSystem_flyingskull` (`0x898884`) | `0x7A5DE0`, `0x7A6370`, `0x7A5F40`, `0x7A6040` |

- Its constructor loads `PARTICLE_GLOW03` (`+0x2534`) and the model `skull.grn` (`+0x2538`, `+0x253C`), and makes a Direct3D light of the colour (1.0, 0.8, 0.1).
- Its start: its seconds the event's `+0x4C` (`+0x20A8`); the loop 2058 as the souls' (docs/re/sound.md); one layer of the life −300 a second (0.85 s) and the size −15; one block of the size 18 ± 2, one every 0.05 s at the detail 2; its ramp from nothing to (0.996, 0.852, 0.051) over 10 entries, to (0.879, 0.383, 0.160) at the alpha 0.781 over 126, to nothing over 120; its flags `0x10000` (the homing flight, "The lost souls") and its speed 150.
- Its run: while it flies, the block's offset wobbles as a soul's (`5 sin(6.58 t)`, `5 sin(6.87 t)`, `5 sin(7.49 t)`) and it emits along its way; past its seconds, or its object's word `+0x74` bit 2, it stops (`+0x20AC` 1, its flags 0) and ends with its last glow.
- Its draw: while it flies, its light at its place, then its model at twice its size, turned about the vertical by `atan2(−y, x) + π/2` of its heading, at its place and the wobble, drawn by `0x406510` as the world's models; then its glows, billboards of the flags `0x19` (the ramp's colour added whole), the grid 1.
- Its turn (**confirmed** by code): the model's matrix is its scale 2 times `0x653790` of `atan2(−y, x) + π/2`, the rows `(cos a, −sin a, 0)` and `(sin a, cos a, 0)`, with its place as the last row, `x` and `y` the heading's parts in the models' frame (the system's `+0x38` and `+0x3C`, a unit vector with its rise at `+0x40`, which the homing flight writes, "The lost souls"); the rise is left out, so the skull neither pitches nor rolls.
  The turn takes the model's loaded `+y`, its file's `−y` (docs/02 §4.1), along the heading on the ground: the skull's face leads its flight, seen from its side as it flies across the screen.
  Its heading's ground part rules it from its start: the skull leaves her rising nearly straight up, its heading's rise 0.998 and its ground part 0.06 long, already turned to that part's direction.
  **Seen**: the heading from (−0.06, 0.00, 1.00) to (−0.99, 0.00, 0.12) over its first 0.4 s and on down to (−0.95, 0.00, −0.32), so that the skull flies to the screen's left, its face to the left showing its eye's hollow and its jaw (docs/re/evidence/effects.md, "The dome and the skull turned beside the game's").

**Seen**: a small red skull at the head of a trail of orange glows flying from the Vampiress at the goblin (docs/re/evidence/effects.md, "The flying skull beside the game's").

**Seen** (docs/re/evidence/effects.md, "The flying skull's first glow probed"):
- at the start, the detail 2 (`0x182EE78`), the interval 0.05 s, the layer's life −300 and size −15 a second, the moment 0, as read above;
- at the first run, its clock 0.0144 s, one glow of the life 255 at the skull, and the moment set to 0.0144;
- no other until the run of the clock 0.0952, which emitted one glow and set the moment to 0.0644 ("The emission").
**Seen**: the skull has a glow at its head from its first frame (docs/re/evidence/effects.md, "The flying skull's trail beside the game's").
**Seen**: the skull shows its face as it rises from her (docs/re/evidence/effects.md, "The flying skull's trail beside the game's").

## The thorns' plants

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A thorn of the spell 39, the hero's or a creature's | 848 `FX_KILLERPLANTS` | `cParticleSystem_killerplants` (`0x898474`) | `0x798820`, `0x799640`, `0x798E50`, `0x798F10` |

The class makes no particle and no model: its plant is drawn of its own geometry.
- Its constructor loads `PARTICLE_GLOW01` (`+0x3560`) and `PARTICLE_GLOW03` (`+0x3564`), makes a Direct3D point light of the colour (0.2, 1, 0.2), the range 200 and the attenuations 1, 0 and 0.000125, and rolls the plant's shape, `U` a share `rand() / 32767`:
  - first its seven spurs' points (`+0x34C4`), the `m`-th (0 to 6) `⌊128 m / 7⌋ + rand() % 7`, at least 1;
  - then its stem of 128 points (`+0x20C4`) of five rolls `U0` to `U4`: the point `k` at `sin(0.1 k (U2 + 0.5))·(k/128)·(2 U1 + 4.5)` along x, `sin(0.1 k (U4 + 0.7))·(k/128)·(2 U3 + 6.5)` along y and `0.5 k` up, turned by `2π U0` about the vertical;
  - its widths (`+0x32C4`), `1 + (128 − k)/64`, 3 at its foot to about 1 at its tip;
  - and its two sways of five rolls each, `V` (`+0x26C4`) `sin(0.1 k (0.8 V2 + 0.2))·(3 V1 + 3.5)` and `sin(0.1 k (0.4 V4 + 0.1))·(3 V3 + 6)` turned by `2π V0`, and `W` (`+0x2CC4`) `sin(0.1 k (W2 + 0.5))·(3 W1 + 2.5)` and `sin(0.1 k (W4 + 1))·(2 W3 + 7)` turned by `2π W0`, each rolled for `k` 0 to 63 and mirrored for 64 to 127 (the entry `64 + i` the entry `63 − i`), a loop.
- Its start: its clock 0, its rise (`+0x20A8`) −3; a player's plant (the system's `+0xA9` 0, which the FX handler `0x5A3A7B` sets to 1 or 2 for an owner of an id above 16) green, `0xFF40FF40`, its light (0.25, 1, 0.25), standing the record's value 1 at the level in seconds; another's blue, `0xFF4040FF`, its light (0.25, 0.25, 1), standing 3 s.
- Its run: its rise grows by 3 a second to 0, it stands its seconds, and its rise falls by 3 a second until it ends below −3, striking all the while (docs/re/arts.md).
- Its draw, its clock `t`, `a = ⌊30 t⌋` and `b = ⌊27 t⌋`:
  - its light at its place;
  - a glow of `PARTICLE_GLOW03` flat on the ground at its place (`0x7631E0`), of the half side `5·(rise + 3)`, 15 risen, in its colour, added by its alpha (`SRCALPHA`, `ONE`);
  - its vine: for each `k` the point `stem[k] + (k/128)·(V[(k − a) mod 128] + W[(k − b) mod 128])` from its place, a square of `PARTICLE_GLOW01` facing the camera (**hypothesis**: the display matrix with the point's translation), of the half side `width[k] + rise` where that is above 0, in its colour, added by its alpha, unlit, no depth written;
  - at each spur's point so drawn while its rise is above −1, squares along the vine's way from the point before, `0.75 n` on from it for `n` 1, 2, …, of the half side `1.5 + rise − 0.075 (n − 1)` while above 0.5, 14 risen.
- So a twisting vine of soft dots stands 64 high, thick at its foot, as two waves climb it at 15 and 13.5 units a second, seven straight spurs out along its bends; it grows from its foot up over a second and sinks from its tip down.

**Seen**: a green vine of white-hot dots with its spurs over a green glow on the ground (docs/re/evidence/effects.md, "The thorns' plants beside the game's").

## The tentacles

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The spell 65's aura about the Daemon (the variant 0) and a tentacle at a corpse (the variant 1) | 1013 `FX_DAYOFTHETENTACLE` | `cParticleSystem_dayofthetentacle` (`0x898BB0`) | `0x7B0DF0`, `0x7B1990`, `0x7B1480`, `0x7B14F0` |

- The spell's executor (`0x52829F`) makes the aura at the Daemon, the FX event `0x8E` of the variant 0, which follows her bone 0 (`__Root`, the system's flags `0x200`); her kill under the effect 41 (`0x53382F`) bursts the corpse and makes a tentacle at its place, the variant 1 (docs/re/arts.md).
- Its constructor makes no particle of use (its 150 never emit), loads `particle_glow01` (`+0x7DB4`) and 50 runes (`+0x7CEC`), each `fx_tentacle_rune<n>` of `n = rand() % 15 + 1`, and rolls five tendrils: each a stem and two sways of the thorns' plant's forms and order ("The thorns' plants"), and a foot's offset `o` (`+0x7CB0`) of `80 U − 40` along y, then along x; the widths (`+0x20B0`) `1 + (128 − k)/51.2`, 3.5 at the foot to about 1.
- Its start: the variant the event's `+0x38`; the aura for the record's value 0 at the level in seconds, giving a creature that casts it the effect 41 for as long, and silent; the tentacle for its value 1, 10 s, striking (the flags `0x400`) and looping `DEMON_TENTAKEL_LOOP` (docs/re/sound.md).
- Its run: past its seconds its sink (`+0x20AC`) falls from 0 by 3 a second, and it ends below −3.
- Its rings (`0x7638E0`, read here): flat on the ground at its place, turned about the vertical by its turn, each segment `i` of `n` a quad between the angles `(i − 1)·2π/n` and `i·2π/n` at `(sin θ, cos θ)` times its inner and outer radii, of the object's `i`-th rune, its `u` along it and its `v` from the outer edge in, in its colour, blended by its alpha (`SRCALPHA`, `INVSRCALPHA`) unless added, no depth written.
- Its draw of the variant 0: four rings, black and opaque, whole until it ends:

| Ring | Its radii | Its segments | Its turn, radians a second |
|---|---|---|---|
| 1 | 25 to 32 | 17 | −0.87388 |
| 2 | 30 to 39 | 22 | 0.78345 |
| 3 | 37 to 46 | 27 | −0.54321 |
| 4 | 44 to 53 | 32 | 0.37646 |

- Its draw of the variant 1, `g = (sink + 3)/3`: two black rings, 25 g to 32 g of 17 segments turning at 0.58463 radians a second and 30 g to 39 g of 17 turning at −0.75235; then for each tendril and each `k` the point `(k/128)·(stem[k] + V[(k − ⌊30 t⌋) mod 128] + W[(k − ⌊27 t⌋) mod 128]) + (k/128 + 0.2)·o` from its place, a black square of `particle_glow01` facing the camera, of the half side `width[k] + sink` where that is above 0, blended by its alpha.
- So a tentacle is five dark tendrils writhing up to 63 high from within 8 of the corpse, leaning out to within 48, over two rings of black runes turning against each other, all shrinking away over its last second; the aura is four such rings about the Daemon's feet (**hypothesis**: her root bone at her feet).

**Seen**: a ring of black runes about the Daemon's feet, and at the burst goblin's place five black tendrils over their runes (docs/re/evidence/effects.md, "The tentacles beside the game's").

## The thrown balls

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The ball of the Dark Elf's traps 1049 to 1053 and of the goblin mages' spell 53 | 867 `FX_BALL` | `cParticleSystem_ball` (`0x89860C`) | `0x79E630`, `0x79EA50`, `0x79E730`, `0x79E900` |

- Its constructor (100 particles, the FX handler's `0x5A1F07`) loads the model `bottle01.grn` (`+0x2150`) and `PARTICLE_GLOW03` (`+0x2158`).
- Its start: its variant the event's `+0x3C`, the art or the spell that throws it, which gives its glows' colour (`+0x20AC` … `+0x20B8`, its four corners'): 1049 and 1050 (128, 240, 255), 1051 (160, 160, 160), 1052 (32, 255, 32), 1053 (192, 192, 192), and 53 white (its flags `0x80108`, the others' `0x108`); `DELF_WURFCAST` (2057) at its object; two turns' rates (`+0x2148`, `+0x214C`) of `2·(1 + U)` radians a second each; one layer of the life −350 a second (0.73 s) and the size −30; one block of the size 7 ± 2, the buoyancy 0 ± 5 and the place ± 3 along each axis, one every 0.005 s at the detail 2 (0.0075 at 1, 0.011 at 0).
- Its run: its glows age (`0x7640C0`, a glow dying at a size or a life of 0), and while it flies it leaves new ones along its way (`0x764760`); its turns grow by their rates; its object's word `+0x74` bit 2, as it lands, ends its emission and makes its trap (its action, `+0x80` 1, of the type `+0x84`: 1049 the explosion 794 with its `DELF_SPRENGSATZ` (2056) and a quake of 21, 1050 the pentagram 782, 1051 the confusion 871, 1052 the ground's poison 792, 1053 the battle fog 868; docs/re/arts.md), and it ends with its last glow.
- Its draw: its model at its place, turned about the models' x (`0x653910`) and then y (`0x653850`) by its two turns, drawn as the world's models; then its glows, billboards of the flags 3 (`0x761B00`: added by their alpha, `ONE` the destination, their corners' colour ORed with their life in its alpha), the grid 1, the factor 1.
  Their corners' words carry the alpha byte `0xFF` (`0xFF80F0FF`, `0xFFA0A0A0`, `0xFF20FF20`, `0xFFC0C0C0`, the spell 53's `0xFFFFFFFF`), so each glow adds its whole colour at every life (**confirmed** by code; "The classes' alphas").
  **Seen** for 1052: every quad of the type 867 drawn `0xFF20FF20` (docs/re/evidence/effects.md, "The billboards' colours probed at their join").
- So a small bottle tumbles along the ball's arc (docs/re/arts.md, "The Dark Elf's") trailing a streak of glows in its trap's colour, its head brightest and its tail thinning to dots: the glows thin by their size alone, 7 ± 2 less 30 a second, gone at 0.23 s or so where their life would last 0.73 s.

**Seen**: a green streak thick at its head and dotted at its tail arcing from the Dark Elf's hand over her head to the goblin (docs/re/evidence/effects.md, "The thrown balls beside the game's").

## The demon fire

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The hellfire of the spell 64 | 1015 `FX_DEMONFIRE` | `cParticleSystem_demonfire` (`0x898C14`) | `0x7B2B00`, `0x7B3110`, `0x7B2CA0`, `0x7B2DF0` |

- The executor (`0x528566`) makes it at the action's point, at the ground's height there (`0x636310`); the FX event `0x90` places it there, and it follows nothing.
- Its constructor (500 particles) loads `PARTICLE_LINE01` (`+0x2538`), the lava's 50 frames `A_LAVA00` to `A_LAVA49` (`+0x253C`), the model `sphere.grn` (`+0x2604`, a sphere of the radius 20, no motion) and a Direct3D point light of (1.0, 0.4, 0.2), the range 200 and the attenuations 1, 0 and 0.000125.
- Its start: its seconds (`+0x24B0`) the record's value 0 at the level times the event's factor; its growth `g` (`+0x20A8`) 0; one layer of the life −200 a second (1.275 s) and the size −25; one block of the size 30 ± 7, the angle π ± π, the place ± 1 along each axis, one every 0.004 s at the detail 2; its ramp from nothing in (0.922, 0.363, 0.035) to its full alpha 0.996 over 76 entries, to (0.996, 0.617, 0.25) over 66, to nothing in (0.566, 0.371, 0.184) over 114; its flags 2 (its particles kept about its place); its light 250; `DEMON_HOELLENFEUER` looping (docs/re/sound.md).
- Its run: it grows `g` by 0.5 a second to 1 over 2 s, then sets its flag `0x2000`, which lets it strike; it stays until its clock passes its seconds, making rays all the while; then it clears the flag and shrinks `g` by 0.5 a second to 0, making no rays, and ends.
- Its draw, its clock `t`:
  - its block's place and its ball's centre `(0, 0, 45 + 3 sin(1.17 t))` over its place, its light there (`0x7B2DF0`'s head, `0x7B2E02`–`0x7B2E1E`: 1.17 at `0x898C38`, 3 at `0x890768`, 45 at `0x890EA8`);
  - an inner sphere of the size `(0.3 + 0.05 sin t)·g`, turned about the vertical by `t` radians, in the lava's frame `⌊fmod(70 t, 49.5)⌋`, lit and its depth written, its shadow under it (`0x406FF0`);
  - an outer sphere of the size `(0.35 + 0.05 sin t)·g`, turned by `1.2456 t`, in the same frame, white, unlit, added (`ONE`, `ONE`) and its depth not written (`0x40D310`);
  - its rays, billboards of `PARTICLE_LINE01` of the flags `0x8D` (`0x761B00`: standing on their feet, turned, the ramp's colour, added by their alpha), the grid 1, the factor 0.125: each `0.125·size` to each side and `2·size` long from its foot at the ball's centre, at its angle in the screen's plane, so that thin rays up to about 74 long stand out about the ball, their feet hidden within the inner sphere, whose depth they test.
- So a ball of flowing lava bobs about 45 over the point in a starburst of thin orange rays, growing in over two seconds and shrinking away over its last two; its strikes' beam is not its own ("The laser beams").

**Seen**: an orange lava ball in a starburst of thin rays over the point (docs/re/evidence/effects.md, "The demon fire beside the game's").

## The hell disk

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The hell disk of the spell 60 | 1005 `FX_HELLDISK` | `cParticleSystem_helldisk` (`0x898A8C`) | `0x7AD8C0`, `0x7AE040`, `0x7ADB10`, `0x7ADBC0` |

- Its constructor (300 particles) loads `fx_multiTexGlow01` (`+0x2534`, which nothing of it draws), `particle_glow03` (`+0x2538`), the lava's 50 frames `A_LAVA00` to `A_LAVA49` (`+0x253C`), the model `hell_disk.grn` (`+0x2604`: three rings, a flat one and two tilted against each other) and its motion of the slot 1 as a controlled animation from the time 0 (`+0x260C`, `+0x2614`; looping for ever by its parameter 3, its loops, of the largest float, as "The big demon's illusion" reads Granny's parameters; **hypothesis**: the model's clip `FX_F_IDLE_BH`, 1.32 s long), and a Direct3D point light of (1.0, 0.4, 0.2), the range 200 and the attenuations 1, 0 and 0.000125.
- Its start: its seconds (`+0x20A8`) the record's value 0 at the level times the event's factor; one layer of the life −200 a second (1.275 s) and the size −4; one block of the size 10, one every 0.015 s at the detail 2; its ramp of (0.996, 0.391, 0.234) throughout, its alpha 0 for 20 entries, up to 0.781 over 30 and down to 0 over 206, so that a glow shows from 0.1 s after its birth, brightest at 0.25 s; its flags `0x10000` (its flight, docs/re/arts.md), its speed 250, its light 250; `DEMON_HOELLENDISK_LOOP` looping (docs/re/sound.md).
- Its run: while it flies it leaves glows at its place, so that its trail lies along its way; past its seconds, or its object's word `+0x74` bit 2, it stops (`+0x20AC` 1, its flags 0) where it is, still drawn, and ends with its last glow.
- Its draw, its clock `t`:
  - its light at its place;
  - its model at 0.08 of its size, not turned, at its place, in the lava's frame `⌊fmod(100 t, 49.5)⌋`, lit, blended by its alpha and its depth written (`0x405C90`), its shadow under it (`0x406FF0`);
  - its model again in the frame `⌊fmod(100 t + 50, 49.5)⌋`, half a frame on, white, unlit, added (`ONE`, `ONE`) and its depth not written (`0x40D310`);
  - a glow of the style 5 (`0x762E10`: `PARTICLE_GLOW03` added whole) at its place, of the half side `30 + 10·(1 + sin t)`, in (176, 113, 81);
  - its trail, billboards of the flags `0x0D` (`0x761B00`: the ramp's colour, added by their alpha), the grid 1, the factor 1.
- So a small gyroscope of flowing lava whirls along its flight in a pulsing dull orange glow, trailing orange glows that light up a little behind it and fade within 1.3 s.
  **Seen**: a whirling ring of lava at a goblin's neck in a bright orange glow, a curving trail of orange glows behind it (docs/re/evidence/effects.md, "The hell disk at a goblin's neck").

**The disk's flight** (**seen**, docs/re/evidence/effects.md, "The hell disk's flight timed"):
- The casts' three objects 791 come at the Daemon's place 0.03 to 0.05 s after the order, and the disk, the object 1005, at her place at 1.35 to 1.40 s.
- It flies to a goblin 124 units off in some 0.4 s; the goblin is struck at 1.54 to 1.59 s after the order and again at 2.53 to 2.59 s.
- Between the strikes it circles within some 20 units of the goblin, 21 to 40 units up.
- Its goblin dead, it flies back over her, and from 3.07 to 3.27 s on stays there, some 111 units up.

**What lies on the ground under it** (**seen**, docs/re/evidence/effects.md, "The hell disk's shadow in #4090's frames", "The hell disk's flight timed" and "The hell disk's ground beside the game's"):
- The disk itself, flat at her shins as it is made and rising from there: at 1.4 s a ring of lava in an orange glow over a faint dark-brown star on the ground.
- Its shadow (`0x406FF0`), its three rings and the star dark and sharp to the pixel under the disk's place shifted by half its height: beside the goblin, toward her, while the disk circles the goblin's head, and under the disk on its way back.
- The style 22's twirls, a dim brown added that the day's frames do not show ("The casts' sights", "The style 22's twirls").

**Its speed's frame** (**confirmed** by code): the disk flies by the homing flight (its flag `0x10000`, `0x5A7DBF` to `0x5A853E`, the type 1005's own aim at `0x5A7F4B`; docs/re/arts.md, "The Daemon's spells"), its 250 a second along its heading in three dimensions of the models' frame, its world place following through `0x5AA330` ("The frames of the offsets about a point" above).
**Seen**: from its start its position goes 247 to 250 frame units a second in three dimensions, and its world place 355 to 369 world units a second toward the goblin across the screen, part of its motion upward; then it circles the goblin's neck (docs/re/evidence/effects.md, "The hell disk's speed probed").

## The `Hardhit`'s ray

**Confirmed** by code unless marked otherwise, **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A step of the ray | 887 `FX_HARDHIT_BOW` | `cParticleSystem_hardhitbow` (`0x8986AC`) | `0x7A0D60`, `0x7A1320`, `0x7A0DF0`, `0x7A1080` |

- **Who makes it.** The shot of a class's `Hardhit` with a bow (`0x4DCB80` at its case `0x3E`, docs/re/fight.md, "The archers"): one at each step of the ray, 40 apart along the ground from the left hand at its height, with the FX event `0x68` of the ray's direction; the event's case (`0x5A4F90`) sets the system's two points to the step's point less and plus 20 along the ray, so each object spans its step.
- **Its start** (`0x7A1320`): its clock 0; its one layer the life −180 a second (1.42 s) and the size 0.5; its ramp of 256 entries `(⌊32k/256⌋, ⌊64k/256⌋, ⌊32k/256⌋)` at the entry `k`, of no alpha, a faint green; its texture `PARTICLE_GLOW03`.
- **Its first run** (`0x7A0DF0`): its 30 particles set along the segment, the `i`-th at `i/30` of it and 3 off it, the offset starting straight up and turned about the segment by `2π/30` from one to the next (`0x642690`), so a helix of one turn over the step; each flying off at 0.7 times its offset a second, of the size 3 and the life 255; then at each frame its clock runs and its particles age by the layer (`0x7640C0`), and it ends with the last.
- **Its draw** (`0x7A1080`): while `1 − 3t` is above 0, a line of glows over its segment (`0x40DA80`, the items' line, its density 0.7 and half side 1.5) in `0xD0D0FF` at the alpha `⌊255·(1 − 3t)⌋`, gone after a third of a second; then its particles as billboards of the style `0x19`, their colour the ramp's at their life, added whole.
- **Seen**: docs/re/evidence/effects.md, "The Hardhit's ray on a goblin".

**Seen**: the green helix is gone by about 2.2 s after the order (docs/re/evidence/effects.md, "The Wood Elf's hard ray beside the game's").

## The traps' landings

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The pentagram of the trap 1050 | 782 `FX_PENTAGRAMMKILLER` | `cParticleSystem_pentagrammKiller` (`0x897AA4`) | `0x7727E0`, `0x773790`, `0x772C40`, `0x773020` |
| The confusion of the trap 1051 | 871 `FX_CONFUSION` | `cParticleSystem_confusion` (`0x897C3C`) | `0x778E80`, `0x7792C0`, `0x778F40`, `0x779020` |
| The ground's poison of the trap 1052 | 792 `FX_GROUND_POISON` | `cParticleSystem_groundPoison` (`0x897C1C`) | `0x778760`, `0x778D10`, `0x7788F0`, `0x778980` |

The trap's ball makes them where it lands ("The thrown balls"); their strikes are docs/re/arts.md's.
The spells' executor still makes 782 for the spell 6 and 792 for the spell 12 (`0x5238EF`, `0x523B19`), which no hero holds (their class masks 0, their runes missing) and a creature casts only as a script's spell; only the trap makes 871.

**The pentagram.**
- Its constructor (300 particles) loads `PARTICLE_GLOW03`, `PARTICLE_SPARK02` and `PARTICLE_CLOUD01`, a spark's quad of the half side 4 in (128, 240, 255) at the alpha 96, and its puffs' ramp from white to (1, 0.5, 0.2) over 60 entries and to nothing in (1, 0.2, 0) over 196.
- Its start: its seconds the record's value 0 at the level; `MAGE_PENTAGRAMM_CAST` (docs/re/sound.md).
- Its run (`0x772C40`): its turn grows by a radian a second; its star's five points lie at the turn and `4π/5`, `8π/5`, `2π/5` and `6π/5` on, on the radius 40, at every run whatever its stage (`+0x2544` … `+0x2584`).
  Its stages (`+0x20B0`): 0 arming, 1 armed, 2 burst, 6 ended, 7 fading out.
  Arming, its fade grows by 0.5 a second, and at 1, 2 s on, it is armed: it strikes (its flags `0x400`) and loops `MAGE_PENTAGRAMM_LOOP`.
  Burst (its object's word `+0x74` bit 2), it plays `MAGE_PENTAGRAMM_HIT`, and for a second it makes puffs, one every 0.003 s at the detail 2, of the size 30, at random angles, the velocity (0 ± 15, 0 ± 15, 350 ± 150) and the place ± 10 across, their life falling by 650 a second; it ends with its last.
  Its measure `r` (`+0x20B4`), 40 from its start (`0x773790`), changes only as it bursts: `(1 − b)·40` at the burst's clock `b` (`+0x20B8`), so it falls from 40 to 0 over a second and below 0 after.
  Past its seconds unburst its fade falls by 0.5 a second and it ends at 0.
- Its draw (`0x773020`), in the stages 0 to 3 and 7: a glow of `PARTICLE_GLOW03` flat on the ground at its place (`0x7631E0`), of the half side 70 in (96, 192, 207), added whole; its puffs, billboards of the flags `0x0D` (the ramp's colour, turned, added by their alpha).
  Its sparks of `PARTICLE_SPARK02` face the camera (**hypothesis**: the display matrix), added by their alpha, each laid anew at random each frame.
  Its ring: `⌊4·f·r⌋` sparks (the float 4 at `0x89098C`) at random angles within the share `f` of its turn that its fade draws, `f·2π`, each on the circle of the radius 40 about its place (the double at `0x897AD0`).
  Its comets, in the stage 1 alone (`0x7731B7`): two of `⌊r⌋` sparks each, so 40 each, from `1 − turn` and π on, spreading over `i/30` radians, on the same circle; none as it bursts or fades.
  Its star: `⌊2·f·r⌋` sparks along each of its five sides, between its points on the radius 40 (`0x773351`–`0x773411`).
  So as it bursts its ring and its star thin out to nothing over a second where they lie, and never shrink.

**The confusion.**
- Its constructor loads `FX_MAGICCIRCLE01`, `FX_MAGICCIRCLE02` and `FX_HELIX01`; its start its seconds, its flags `0x400`, `DELF_VERWIRRUNG_LOOP`, its helix's turn `θ₀` at random.
- Its run: past its seconds it ends at once; its helix's phase grows by 0.15 a second, at 1 back to 0 on a turn rolled anew, its alpha else `⌊255·sin(π·phase)⌋`; its small circle's height grows by itself times the frame's time (so faster at higher rates of frames), back to 1 past 100.
- Its draw: a circle of `FX_MAGICCIRCLE01` flat on the ground, of the half side 70, white, turned by its clock; one of `FX_MAGICCIRCLE02` of the half side 17, turned by `−5` times its clock, at its height over it, both added whole; its helix (`0x762C30`) of `FX_HELIX01` in (13, 253, 228) at its alpha, added by its alpha: 50 points at `θ₀ − 0.3·(k + j)` and `0.5·(k + j)` high on the radius 30, `k = 100·phase`, a band 4 across flat and one 4 high upright.

**The ground's poison.**
- Its constructor (200 particles) loads `FX_GROUNDPOISON`, `PARTICLE_SMOKE03` and `FX_MAGICCIRCLE03`, its ramp from (0.5, 1, 0.5) to (0.2, 1, 0.2) over 128 entries and to black over 128, opaque, and a Direct3D point light of (0.3, 1, 0.3), the range 200 and the attenuations 1, 0 and 0.000125; its start its seconds, its flags `0x400`, its light 280, `DELF_GIFTHAUCH_LOOP`; one layer of the buoyancy's rate −5, the life −200 a second and the size −2; one block of the buoyancy −100, the size 18, the place ± 15 across and a frame below 4, one every 0.04 s at the detail 2.
- Its run: past its seconds it ends at once; its puffs rise and age, and it makes new ones.
- Its draw: its light; for a player's trap (the system's `+0xA9` 0) a circle of `FX_MAGICCIRCLE03` flat on the ground, of the half side 65, in (160, 160, 160), turned by 0.2 times its clock, added whole; a stain of `FX_GROUNDPOISON` flat over it, of the half side 70, laid by its alpha; its puffs, billboards of `PARTICLE_SMOKE03` of the flags `0x109` (the ramp's colour, added, the frame of the grid of 2 by their byte).
  **Seen**: the trap that a creature of the type 34 throws at the hero shows its green stain and smoke with no circle under them (docs/re/evidence/effects.md, "A creature's poison trap without its circle").

**Their sizes** (**confirmed** by code unless marked otherwise):
- The half sides that the draws hand to the flat quads' helper (`0x7631E0`) are constants pushed in the code, the same at every level and for any strike's radius: the pentagram's glow 70 (`0x773054`), the poison's circle 65 (`0x7789F8`) and its stain 70 (`0x778A3E`), the confusion's circle 70 (`0x779067`) and its small circle 17 (`0x7790C3`).
- The helper lays its corners at the half side about the system's place in the effects' frame, the models' ("A flat quad" above), so that in world units each is 1.52 times its number: 106.4 for the glows, the stain and the confusion's circle, 98.8 for the poison's circle, 25.8 for the small circle.
  So the confusion's circle is some 4 cells across (212.8 units, a cell being 53.67) and the poison's some 3.7, neither following the trap's radius of strikes (docs/re/arts.md, "The Dark Elf's").
- **Seen**: at 1024 × 768 and the zoom 1 the pentagram's star (its radius 40 in the same frame) is 152 px across, the confusion's circle 232 × 114 px and the poison's 188 × 100 px (docs/re/evidence/effects.md, "The traps' landings' sizes measured").

**Seen**: the poison's green stain over its turning circle in green smoke, the confusion's turquoise rune circle with its small purple one, and the pentagram's bluish ring and star of sparks drawing themselves (docs/re/evidence/effects.md, "The traps' landings beside the game's").

## The laser beams

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A segment of a laser beam | 901 `FX_LASERBEAM` | `cParticleSystem_laserbeam` (`0x8987CC`) | `0x7A3790`, `0x7A50B0`, `0x7A3DF0`, `0x7A4D50` |

- `createLaserbeam` (`0x604030`, on the objects' manager) lays a beam from a point to another: `n = ⌊d / 53.66563⌋` segments, at least 1, `d` the ground distance of the ends' whole places; for `k` below `n` it tests the cell at the start's place and `k·(Δ/n)` on (a whole division) with `0x636A60`, which passes a cell that may be walked on (`0x636C10`) or failing that one of the low nibble 2, and at the first that fails it stops, returning false unless the flags' bit `0x80` goes on past it; else it makes an object 901 at that cell and starts it by the FX event `0x72`, its point `from + k·(to − from)/n`, its direction `(to − from)/n`, its variant (`+0x38`, the flags' low seven bits) and `k | n << 16` (`+0x3C`); the event's case puts it at its point, and it follows nothing.
- Its callers: the magic skeleton's drain (`0x533029`, the variant 2, from its killer's `Bip01 Spine2` to its own); the hellfire's strike (`0x5B0259`, 1, from the demon fire's ball to its target's `Bip01 Neck`, else its root), which a false skips; the big demons' eye lasers (`0x527392`, `0x52741C`, 1, from `Left_EyeBone_FX` and `Right_EyeBone_FX` to the target's neck), which strike where either reaches; the Vampiress's bite 1030 (`0x510140`, 0, from her spine to its target's), which a false skips; the `Gehirnfüßler` 203, 351 and 352 (`0x4D4E50`, 10 to 12 with `0x80`, from its spine to a bone of its target's at random); the strike handler's three health's transfers (`0x56B130`, 2: the drain of a strike of the kind 8 at `0x56FDB3`, the sets' leech at `0x5705E1`, which its heal's skip passes over whenever it is reached, and the items' 841 at `0x570B97`; docs/re/fight.md, "The rare effects") and the network's copies; the zhadum 1165 (`0x5B2263`, 5).
- Its constructor makes two sets of two crossed quads along its `x` from 0 to 1, one across of ±5 in `y` and one upright of ±5 in `z`, half grey, the texture's `u` along it, and loads `FX_VAMPBLOODLINE`, `LASERBEAMPART`, `FX_LIGHTSTRIKE05`, `LASERBEAMPART3` and `LASERBEAMPART4`; no particle, no Direct3D light.
- Its start: its fade 1; its world matrix turned about `(0, −n.z, n.y)` by `acos(n.x)`, so that its `x` lies along its direction `n`; its quads' far ends at its length; its light 80; by its variant, its hold and the fall of its fade a second, and a sound at each segment as it starts:

| Variant | Its hold | Its fade's fall | Its life | Its sound |
|---|---|---|---|---|
| 0, the bite's | 4.4 s | 20 | 4.45 s | `VAMP_BLUTBISS` (2076) |
| 1, the lasers' | 0 | 2 | 0.5 s | `SPELL_LASER` (2074) |
| 3 | 2 s | 1 | 3 s | none |
| 4 | 0 | 2 | 0.5 s | none |
| 5, the zhadum's | 1 s | 1.5 | 1.67 s | none |
| 2, the drains', and the others | 0 | 1 | 1 s | none |

- Its light (`0x7A5327`) is the start's alone: neither its run (`0x7A3DF0`) nor its draw writes `+0x9C` (**confirmed** by code), so each segment lights the world by 80 at its cell, by night or in a dungeon ("Lights"), whole through its hold and its fade until it ends, with no fall.
- Its run: past its hold its fade falls by its rate, and below 0 it ends; by its variant:
  - 0, 2 and the others: its quads 20 wide (±10), a quarter of the texture's height, stepping 0, ¼, ½ and ¾ every 0.1 s, all segments in step; each joint `j` of the chain (`k` at its start, `k + 1` at its end) swayed across by `(4 cos(1.45634 j + 3t + 1.78356) + 3 cos(2.85261 j + 5.895635 t))·sin(jπ/n)` and up by `(4 cos(0.96452 j + 3t + 0.74372) + 3 cos(2.57838 j + 5.83623 t))·sin(jπ/n)`, so that the chain sways most at its middle and keeps its ends; its colour `⌊255 f⌋` halved, grey, else (127, 50, 50) for 10, (50, 50, 127) for 11 and (127, 127, 50) for 12, times its fade;
  - 1 and 4: straight, 30 wide (±15), the whole texture, (255, 146, 39) and (255, 235, 235) times its fade;
  - 3: the top eighth of `FX_LIGHTSTRIKE05`, 20 wide, half grey, jittering each frame; 5: straight, both sets 70 wide (±35), `LASERBEAMPART3` and `LASERBEAMPART4`, their `u` falling by 0.44 and 0.78 a second (`0x7A46CA`), so that each texture flows from the segment's start to its end, white times its fade (`⌊255 f⌋`).
- Its draw: depth tested, its depth not written, unlit, added whole (`ONE`, `ONE`), its two crossed quads in its world matrix at its place, not facing the camera, not tinted by the night: `FX_VAMPBLOODLINE` for 0, 2 and the others, `LASERBEAMPART` for 1 and 4, `FX_LIGHTSTRIKE05` for 3, `LASERBEAMPART3` and `LASERBEAMPART4` for 5.
- So the hellfire's and the lasers' are straight yellow-orange streaks gone in half a second, the drains' swaying chains of red strands fading over a second, the bite's the same whole for 4.4 s.
- **Seen**: as a Daemon of the level 1 felled a magic skeleton of the level 3, `createLaserbeam` ran and a beam lay between them, its light a glow about it (docs/re/evidence/effects.md, "The magic skeleton's drain beam").
- **The eye lasers' impact (909)** (**confirmed** by code; not seen): `cParticleSystem_laserbeam_impact` (virtual table `0x8988A4`; constructor `0x7A6510`, start `0x7A68A0`, run `0x7A65F0`, draw `0x7A6660`), 50 particles of `PARTICLE_SPARK06` (the set-up's call `0x5A24A4`), made where a beam reaches its target (docs/re/arts.md, "The creatures' own spells", 49).
  Its FX event `0x79` (`0x5A4DB9`) follows the target at its `Bip01 Neck`, else its root (`0x44CB80`), and its flags `0x40` place it there once, at its first draw.
  Its constructor makes its Direct3D light of (1, 0.8, 0.2), the kind 2 and the priority 2, which its draw moves to its place ("The systems' Direct3D lights").
  Its start: one layer of the life −350 a second and the size −7; one block of the buoyancy 100 ± 40 (they fall), the size 4, the angle π ± π, the velocity (0, 0, 50) ± (80, 80, 40), the place ± 5 on each axis, a burst of all 50; its ramp from (199, 199, 39) at the birth to (159, 99, 19) over 200 entries and to black over 56, its alpha 0, which its draw does not take; its light 200 (`+0x9C`), its action 2 of the data 49 (the strike, docs/re/arts.md), its flags `0x40`.
  Its run: the burst at its clock's 0, then its sparks aged; it lives while one does, each dying by its size within 0.57 s (its life would last 0.73 s).
  Its draw: billboards of the flags `0x19` (the ramp's colour, added whole, not turned), the grid 1, untinted, with its own layer as the trail's (the fourth argument, "The billboards"): each spark drawn again as shrinking copies back along its way, as the bats' sparks are ("The Vampiress's casts").
  So a spray of yellow sparks with short tails bursts from the struck creature's neck and falls within half a second, lighting the night by 200 at its object's place, the target's where the beam reached it.

## The homing fires

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The big demons' fire, the creatures' spell 50 | 910 `FX_DAEMONFIRE` | `cParticleSystem_daemonfire` (`0x8988C4`) | `0x7A6A40`, `0x7A6F50`, `0x7A6AD0`, `0x7A6D30` |
| Anducar's guards' fire, the spell 70 | 1164 `FX_ANDUCAR_GARDE` | `cParticleSystem_anducar_garde` (`0x898F38`) | `0x7BF690`, `0x7BFA90`, `0x7BF720`, `0x7BFA20` |

The two run one code; their FX events (`0x7A`, `0xA8`) follow the caster at its bone 14 (`Bip01 R Finger31`), the flag `0x200` putting the system there at each frame while it charges.
- Its constructor (300 particles) loads `PARTICLE_FIRE03`; no Direct3D light.
- Its start: its charge 2.5 s (910) or 0.9 s (1164); one layer of the life −300 a second (0.85 s) and the size +15 (910) or +10 (1164); one block of the buoyancy −35 ± 34 (rising), the angle π ± π, the velocity ± 0.5, the size 12 ± 1.5 within 15 (910) or 6 ± 0.5 within 5 (1164), one every 0.006 s at the detail 2; its ramp from nothing to a pale yellow (0.996, 0.953, 0.516) at the alpha 0.352 over 5 entries, to (0.996, 0.313, 0.156) at 0.996 over 40, to (0.910, 0.262, 0.078) at 0.898 over 29, to black at 0.547 over 85, to nothing over 97 (a second ramp, layer and block filled and never used); its light 250; 1164 plays `TORCH_HIT01` (708).
- Its run: the renderer's wind in its layer; charging, it makes flames; at its charge's end the homing flight (its flags `0x10001`, its speed 250, docs/re/arts.md), and 1164 plays `SPELL_FIRESTRIKE` (2091); 5 s on it stops and burns out.
  At its contact or a cell that stops it (its word `+0x74` bit 2), it stops (its speed 0, its flags 0), its layer cleared and set to the life −200 and the size −15 a second, and 1164 plays `MAGE_FEUERBALL_HIT` (2001).
  Its block is then cleared and set anew: the size 12 ± 1.5 (`+0x2D14`, `+0x2D18`), the angle π ± π, the velocity ± 25 along each axis, the place ± 15 along each axis, and no buoyancy, so that its flames do not rise.
  Its count is the whole array's 300 (`+0x2D68`, `(+0x6C − +0x68) >> 6`), so that every dead flame bursts in that frame (`0x7A6AD0` for 910, `0x7BF720` for 1164, the same values in both).
  So 1164, whose flames charge at the size 6 ± 0.5, bursts in flames of 910's size.
- Its draw: billboards of the flags `0x0D` (the ramp's colour, turned, added by their alpha), the grid 1, untinted; the additive blend leaves the ramp's black part unseen.
- So a flickering fire burns in the caster's right hand as it charges, trails its flames behind it as it homes, and bursts in a ball of up to 300 flames gone within a second.

**Their flight's frame** (**confirmed** by code): at its charge's end each update of 910 and 1164 writes its system's speed `+0x98` as the whole 250 and its flags `0x10001`, and the homing flight (`0x5A7DBF` to `0x5A853E`; docs/re/arts.md, "The creatures' own spells") flies it at 250 a second along its heading in three dimensions of the models' frame, toward `0x44CBB0` of its target with the second argument 1: the target's `Bip01 Neck`, else its root, with no jitter; its world place follows through `0x5AA330` ("The frames of the offsets about a point" above).
**Seen**: after its charge 1164's position goes 250 frame units a second in three dimensions, and its world place about 375 world units a second across the screen, its height falling from 65 to 47.7 toward the goblin's neck (docs/re/evidence/effects.md, "The guard's fire's flight probed").
**Seen**: 910, made by the Daemon taught its spell 50, charges at her hand, then stays at the bone's place and never flies, its world place her own (docs/re/evidence/effects.md, "The guard's fire's flight probed").

**Why 910 never flies** (**confirmed** by code, and **seen** where marked).
- 910's start writes its flags `0x204` (`0x7A72AC`), the flag `4` measuring its position from its object's place on the ground ("Each frame"), where 1164's writes `0x200` (`0x7BFDD6`), its position the frame's own.
- Its charge's end writes the flags `0x10001` (`0x7A6C38`), so that the flight takes the position held from its caster's place, some (−30, −15, 41), for a place of the frame near the frame's origin.
- The flight's first step tests the cell of that place (`0x636D20` at `0x5A8486`), which stops it, and with the object's `+0x48` lacking `0x20` sets the word's bit 2 (`0x7CBA10` at `0x5A849E`).
- The run then stops it in that frame (`0x7A6C49`): its speed 0, its flags 0 and its dead flames burst, where it stood at its caster's hand; with its flags 0 it strikes nothing.
- So 910 charges in its caster's hand and bursts there at its charge's end, a big demon's as the Daemon's taught one (the same act and system; the big demon's own cast not seen).
- **Seen**: the Daemon taught the spell 50 cast it at a held goblin four times; at the charge's end its origin was her place in the frame and its position (−30.1, −14.9, 41.0), its first step tested the place (−52, 28), and the stop came in that frame, the flight's branch never again (docs/re/evidence/effects.md, "The Daemon's fire stopped at its charge's end").

## The whirlwind and the fire bolt

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The Mage's whirlwind, the spell 29 | 831 `FX_WINDSTRIKE` | `cParticleSystem_windstrike` (`0x898134`) | `0x789E10`, `0x78A170`, `0x789EA0`, `0x789F50` |
| The fire bolt, the creatures' spell 52 | 922 `FX_SHADDAR_MAGIC` | `cParticleSystem_shaddar_magic` (`0x8989DC`) | `0x7AA980`, `0x7AAC20`, `0x7AAA60`, `0x7AAB90` |

Their FX events take the event's direction and the flag `0x40`, so each flies level at its caster's bone: the whirlwind's (`0x37`) the root `__Root` (bone 0), the fire bolt's (`0x82`) the left hand (bone 1).
- The whirlwind's constructor (200 particles) loads `PARTICLE_CLOUD01`; no model and no light.
  Its event's `+0x38` holds the colour of the ground under its caster (`0x52507C`, the cell's nature by `0x634C50` into the renderer's table that the gust takes too, `0x41BA00`), else `0xFF808080`.
- Its start: that colour on its block, spread by ± 16 in each channel; one layer of the life −400 a second (0.64 s) and the size +30; one block of the buoyancy 700 (falling), the size 10 ± 5, the angle π ± π, the velocity (0, 0, 350) ± (0, 0, 50), the place ± 15 along x and y, one every 0.01 s at the detail 2; its speed 200, its flags `0x50`.
- Its run: it makes its puffs, left in the world along its way, for 2 s, then makes no more and ends with its last; a cell that stops it (its word `+0x74` bit 2) ends it at once, its puffs gone with it.
  Its run (`0x789EA0`) counts its clock `+0x20A8`, and past 2 s stops its puffs (`+0x20A0` 1) and clears no flag, so that it flies on and gathers, striking once a second, until its last puff dies and its life (`+0x20A4`) ends.
  So it flies about 2.64 s in all, its 2 s and a puff's 0.64 s, some 130 of its frame's units beyond its 2 s, unseen there, its puffs left behind along its way.
  **Seen**: two of seven flew to their clocks 2.63 s, one of them 175 world units beyond its place at 2 s, and it struck a goblin at its 2.20 s (docs/re/evidence/effects.md, "The whirlwind past its 2 s probed").
  A cell that stops it writes its flags 0 and ends its life in the run of the update that has gathered and struck at its new place ("Their flight").
- Its draw: billboards of the flags `0x64` (each puff's own colour at the alpha of its life, turned), laid over by their alpha (`SRCALPHA`, `INVSRCALPHA`), the grid 1.
  Its start clears the ground colour's alpha (`0x78A17F`) and spreads none into it (`0x101010`), so the life is its puffs' alpha; and its flag `0x40` tints nothing, a particle's own colour (`0x20`) taking no tint ("The billboards"), so its dust keeps its colour by night (**confirmed** by code; "The classes' alphas").
  **Seen** at 23:00: every quad of the type 831 drawn as its life truncated in the top byte over its own colour, the tint `0x9F9FB5` and `0x68686A` left out (docs/re/evidence/effects.md, "The billboards' colours probed at their join").
- So about 64 puffs of the ground's colour live along its last 0.64 s of way, each shooting up to 87.5 at 0.5 s and grown to about 29: a column of dust about 90 high trailing behind it.
- The fire bolt's constructor (200 particles) loads `PARTICLE_SMOKE03` and a Direct3D light of (1.0, 0.8, 0.4), its range 200.
- Its start: its seconds 2; one layer of the life −450 a second (0.57 s) and the size +13; one block of the size 12 ± 6, the angle π ± π, the spin 0 ± 10, the velocity ± 18 along each axis, the first frame of its 2 × 2, one every 0.05 s at the detail 2; its ramp at the alpha 0.781 from (0.332, 0.980, 0.758) to (0.555, 0.984, 0.645) over 76 entries, to (0.129, 0.996, 0.641) over 66, to nothing over 114; its speed 150, its flags `0x53` (the flag 2 its puffs about its place, riding with it), its light 200.
  Its start (`0x7AAC20`) writes the seconds 2 (`+0x20A4`) at `0x7AAD06` and the speed 150 (`+0x98`) at `0x7AADBA`.
- Its run: it makes its puffs while it flies; at its hit or a cell that stops it (bit 2), or past its 2 s, it makes no more, its flags cleared (`+0x7C` 0, so that its flight stops), and ends with its last.
  Its run (`0x7AAA60`) counts its clock `+0x20A0` against its seconds and comes after the update's gathering, so that the update of its time's end or of a cell that stops it gathers and strikes at its new place first ("Their flight").
  At the hit or the cell alone, not past its 2 s, it first bursts one puff more (`0x7AAAC0`–`0x7AAB46`): its block cleared whole and given the size 10, the angle π ± π, the velocity 0 ± 20 and the place 0 ± 15 along each axis, the interval 0 and the count 0, so that the burst (`0x764760` of the interval 0) makes one particle and stops; it is born as the trail's are, about the place 0 under the flag 2 still standing, before the flags are cleared, of the first frame of the 2 × 2, its colour the ramp's and its life the layer's (0.57 s, growing by 13 a second).
  So it shows where the bolt stops, among its last puffs and of their size (10 against their 12 ± 6), spreading a little faster: the burst's walk of the slots (`0x764760` of the interval 0) returns once the particles it made reach the block's count `+0x5C`, so that the count 0 stops it after one.
  **Seen**: at the bolt's hit on a goblin its end's path ran once and its burst returned, in the frame of the hit (docs/re/evidence/effects.md, "The fire bolt's end probed").
- Its draw: its light at its place; billboards of the flags `0x10D` (the ramp's colour, turned, the frame of the particle's byte), added by their alpha (`SRCALPHA`, `ONE`), the grid 2.
- So about 11 green smoke puffs travel with it, a pale green glow from its caster's left hand to its target, fading where it ends.

**Seen**: the whirlwinds' dark green dust about the Mage and along their way, gone where a tree stops them; the fire bolt's teal and white glow at the caster's hand and at its target (docs/re/evidence/effects.md, "The whirlwind and the fire bolt beside the game's").
**Seen**: the fire bolt of the spell 52 taught to the Mage, made on a goblin with firs between them, flies toward the firs, and the goblin is struck by nothing (**hypothesis**: the firs' cells stop it); in the open the bolts strike (docs/re/evidence/effects.md, "The fire bolt taught to the Mage, not sent" and "The fire bolt stopped by the firs").

## The ice splinters

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The Mage's ice splinters, the spell 34 | 839 `FX_ICEBULLETS` | `cParticleSystem_icebullets` (`0x898218`) | `0x78CA30`, `0x78D640`, `0x78CD10`, `0x78CF50` |

Its FX event (`0x3F`) takes the event's direction and the flag `0x40`, so each bolt flies level at its caster's left hand (bone 1).
- Its constructor (200 particles) loads the models `Icicle01.grn`, `Icicle02.grn` and `Icicle03.grn`, of which it draws the first alone, and the textures `ICICLE`, `ICICLE2`, `FX_CIRCLE02` and `PARTICLE_SPARK07`; no light.
- Its start: its heading along its direction, its point the first of the ten places it keeps (`+0x25E4`), its timer 1; five icicles (`+0x2540`), each at an offset within 20 of its place along each axis (`+0x2544`); its sparks' ramp (`+0x20A8`) of each entry `i` a hero's `(⌊i/2⌋, ⌊i/2⌋, i)` blue white, another's grey `⌊i/4⌋`, its alpha 0; its speed 150, its flags `0x50`.
- Its run: flying, its timer falls by 10 a second, and at 0 its places shift back by one, its place the first, its timer 1 again: a place every 0.1 s; past 3 s, or at a cell that stops it (its word `+0x74` bit 2), it bursts, once: one layer of the life −150 a second (1.7 s), one block of the buoyancy 140 ± 20, the size 2, the velocity 70 along its direction within 10 along each axis, the place ± 2, and 40 sparks at each icicle's offset; then its sparks alone, their upward velocity turned back where they reach the ground under it (`0x7645C0` of the mode 0); it ends with its last.
  Its run (`0x78CD10`) counts its clock `+0x20A0`: past 3 s it marks its burst (`+0x24B8` 1) and keeps its flags, so that it flies one update more, gathering and striking as its cooldown allows, before its next run bursts it and writes its flags 0.
  **Seen**: four splinters flew one update past their 3 s, 3 to 4 world units, and gathered a spider there under their cooldown; that update's run burst them (docs/re/evidence/effects.md, "The ice splinters' update past their 3 s probed").
  A cell that stops it has its run write its flags 0 at once, in the update that has gathered and struck at its new place, and its next run bursts it ("Their flight"); the burst strikes nothing, the flight's hits gone with the flight.
- Its draw, flying: each icicle `Icicle01` in its world matrix, laid along its heading and turned about it by its clock (a radian a second), at its place and its offset, in `ICICLE` for a hero's (`+0xA9` 0) or `ICICLE2` for another's, lit, its depth written; then, unlit, depth tested and not written, both faces, a square of `FX_CIRCLE02` at each of its first four places and each icicle's offset, in the plane across its flight and turned with its icicles, its half side `2·((2 − t) + j)` for the `j`-th place back and the timer `t`, a hero's added (`ONE`, `ONE`) in a grey of 128, another's laid over (`SRCALPHA`, `INVSRCALPHA`) in black at the alpha 128, the fourth's 128 taken times the timer; burst, its sparks as billboards of the flags `0x19` (the ramp's colour, added whole), the grid 1.
- So five icicles fly in a loose cluster rolling slowly about their way, each trailing four pale rings growing from 2 to 10 about 15 apart, and at 3 s or a wall they burst into 200 blue-white sparks that fall and bounce for 1.7 s; `MAGE_ICEBULLETS` (2026) sounds once as the spell is cast (docs/re/sound.md).

**Seen**: the splinters of the level 5, a cluster of white icicles and pale rings flying to a goblin, and their sparks at their end (docs/re/evidence/effects.md, "The ice splinters beside the game's").
Its thin point leads: the start keeps the heading's angle `atan2(−dy, dx) + π/2` (`0x78D647`–`0x78D6E4`, the double π/2 at `0x890D80`), and the draw turns the model about its `y` by its clock (`0x653850`) and then about the upright by that angle (`0x653790`, `0x78CFDD`–`0x78D01D`), which lays the model's `+y` along the heading.
`Icicle01`'s long axis is its loaded `y`: its thin point 21.4 units out along `+y`, its base 10.6 back (**confirmed** by the model's data).

## The bubble

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The Wood Elf's bubble, the spell 38 | 847 `FX_BUBBLETRAP` | `cParticleSystem_bubbletrap` (`0x898430`) | `0x797B30`, `0x798380`, `0x797D80`, `0x798030` |
| Its burst | 906 | `cParticleSystem_bubbletrap_explo` (`0x898450`) | `0x798460`, `0x7985D0`, `0x7984F0`, `0x798530` |

Its FX event (`0x47`) takes the event's direction and the flag `0x40`, so the bubble flies level at its caster's right hand (bone 2).
- Its constructor (75 particles) loads the model `ElveStrauch.grn`, its motion slot 1 and its bone `Bone01`, its controlled animation (`0x4040D0`), and the textures `ElveStrauch.tga`, `ElveStrauch2.tga` and `particle_glow03`.
  The slot is `getMotion`'s third argument (`0x4118B0`), which indexes the model's slot table `ModelDesc +0x70`; the constructor (`0x797B30`) passes 1.
  `ElveStrauch.grn`'s model record fills its motion slot 1 alone, with `FX_C_IDLE_BH` (7.35 s), and the file holds no tracks of its own (**confirmed** by the data).
- Its start: its heading along its direction; its size's share 0; its seconds its record's value at the level, then its animation's length (its slot 1's clip `FX_C_IDLE_BH`, 7.35 s); its speed 100, its flags `0x50`, its light 100.
- Its run: its share grows by 3 a second to 1; half a second before its seconds' end it shrinks by 2 a second and ends below 0, without a burst; a cell that stops it (its word `+0x74` bit 2) stops it, shrinking where it is; an arrow that finds it on its way (bit 8, docs/re/arts.md) bursts it: one layer of the life −150 a second, one block of the size 10 ± 3, the buoyancy 0 ± 10, the velocity ± 10, the place its `Bone01` ± 10, 75 glows at once, its ramp of each entry `i` green `(⌊i/2⌋, i, ⌊i/2⌋)`, its light 150, and the object 906 made; burst, its glows alone, and it ends with its last.
  Its run and its draw (`0x798030`) write no flags, so that its flight's `0x10` stands to its end, and it gathers at every update and strikes every 0.5 s ("Their flight"; its hit, docs/re/arts.md, "The objects' hits"):
  - flying on as it shrinks before its seconds' end;
  - at the speed 0 where a cell stopped it, as it shrinks there, half a second at most;
  - at the speed 0 where an arrow burst it, while its glows live, about 1.7 s.
- Its stage `+0x20B1` is 0 growing, 1 flying, 2 shrinking and 3 burst; its run takes the arrow's signal after its stage's step, clearing the bit 8 (`0x797E78`) and bursting only where the stage is not 3 (`0x797E89`, the burst from `0x797E8F`).
  So an arrow bursts it growing, flying, shrinking at its seconds' end or stopped by a cell, and a burst one not again.
  Every arrow that finds it ends there, whoever shot it and whatever its stage (docs/re/fight.md, "The archers"), so that a burst bubble, standing about 1.7 s, takes each arrow that finds it, unburst again.
  The signal is the word `+0x74` written whole (`0x7CBA10`), so that of a cell's stop (2) and an arrow's signal (8) written before the same run, the later alone counts.
  The burst 906 strikes for the bubble's caster, whoever shot the arrow (**seen**: docs/re/evidence/effects.md, "The arrows at a burst bubble probed").
- Its draw, not burst: its bush at twice its share, turned to its heading, at its place, in `ElveStrauch` for a hero's or `ElveStrauch2` for another's, its shadow on the ground under it (`0x406FF0`) and its model lit, its depth written; burst, its glows as billboards of the flags `0x19` (the ramp's colour, added whole), the grid 1.
- 906's start: its corners' colour `0x0080FF80`, its radius 10, its flags `0x400` (it strikes, docs/re/arts.md), its light 200; its run: its radius grows by 250 a second, and it ends past 0.5 s; its draw: one flat ring of `FX_SONAREFFECT` on the ground under it (`0x763530`), from its radius to 30 more, of 50 segments, added whole, depth tested and not written, unlit, both faces, its colour `(⌊128 f⌋, ⌊255 f⌋, ⌊128 f⌋)` for `f = 2·(0.5 − t)`.
- So a thorny bush of orange vines and green leaves, about 38 across, grows in a third of a second at the Elf's hand, flies whirling for 7.35 s and shrinks away; burst, a puff of 75 green glows drifts and fades for 1.7 s and a green ring spreads on the ground from 10 to 135 in half a second.

**Seen**: the Wood Elf's bubble of the level 5, an orange ball of vines and green leaves flying from her hand (docs/re/evidence/effects.md, "The bubble beside the game's").
**Seen**: the bush lays its dark shadow on the ground beside it in every frame it stands (docs/re/evidence/effects.md, "The bubble's shadow").
**Seen**: stopped by a tree's cell, the bubble stood there, gathered at every update, struck a spider once more 0.37 s after its stop and ended 0.50 s after it (docs/re/evidence/effects.md, "The bubble stopped by a cell probed").
**Seen**: burst by the Wood Elf's own arrow, it stood at its place, struck a spider 0.38, 0.88 and 1.38 s after its burst and ended 1.73 s after it (docs/re/evidence/effects.md, "The bubble burst by an arrow probed").
**Seen**: her second arrow, shot through the burst bubble's place 1.35 s after the burst, found it at its stage 3 and ended there unburst, striking nothing, and a third, after its end, struck the spider (docs/re/evidence/effects.md, "The arrows at a burst bubble probed").
**Seen**: a hostile archer's arrow shot at her found her flying bubble and burst it, its 906 striking a hostile creature for her, and that archer's next arrow ended at the burst bubble unburst, neither striking her (docs/re/evidence/effects.md, "The arrows at a burst bubble probed").

## The soulcatcher

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The Dark Elf's soulcatcher, the art 1044 | 869 `FX_SOULCATCHER` | `cParticleSystem_soulcatcher` (`0x8978A0`) | `0x76A6D0`, `0x76AA40`, `0x76A860`, `0x76A960` |

Its FX event (`0x5D`) follows its target, the Dark Elf, at his neck (`0x44CB80`: the bone 3 `Bip01 Neck`, else 0 `__Root`).
- Its constructor (100 particles) loads `PARTICLE_TWIRL01` and fills two ramps: the gold (0.977, 0.883, 0.1875) from nothing to the alpha 0.25 over 128 entries and back to nothing over 128, and the black from nothing to 0.996 over 128 and back over 128.
- Its start: its seconds its record's value 0 at the level times the event's factor, the effect 35 keyed by 1044 on its target for them (docs/re/arts.md); two layers of the life −500 a second (0.51 s) and −250 (1.02 s); two blocks alike, of the size 20 ± 8, the angle π ± π, the spin 6 ± 2, the place (0, 0, 40) ± 1 along each axis, one every 0.02 s at the detail 2; its flags `0x204` (the flag 4 its particles riding with its bearer, `0x200` at his bone each frame), no light; `DELF_SOULCATCHER_LOOP` (2068) looping at the sample's own rate and the place's factor 1 (`0x76AC66`: the two 0.5 of the call are the rate's factor and the pan of a sound not placed, docs/re/sound.md, "A sound's place").
- Its run: its twirls age; its blocks' size is its pulse and 20, its pulse falling by 13 a second; while its seconds last it makes twirls, four in five of the first layer and one in five of the second (`0x7687F0`); past them it ends at once, its twirls with it; a soul's signal (its word `+0x74` bit 8) plays `DELF_SOULCATCHER_ABSORP` (2069) once and sets its pulse to 20.
- Its draw: billboards of `PARTICLE_TWIRL01` of the flags `0x0C` (the ramp's colour, turned), the grid 1, in one batch in their slots' order, the first layer added by its alpha (`SRCALPHA`, `ONE`) and the second laid over (`SRCALPHA`, `INVSRCALPHA`), the blend switched at each change of layer; while its pulse lasts a glow of the style 4 (`PARTICLE_SPARK07` added whole, `0x762E10`), its half side twice the pulse, in `0xFFFFEF80`, 40 over the bone, depth tested.
- So for its time a cluster of spinning twirls 24 to 56 across hangs 40 over his neck, riding with him, about 30 alive: faint gold, darkened where a black one falls late in the batch; at each soul its twirls swell to twice their size and shrink back over 1.5 s under a pale yellow flash.

**Seen**: the Dark Elf's soulcatcher of the level 5, a gold vortex over his head (docs/re/evidence/effects.md, "The soulcatcher and the souls beside the game's").
A creature's ordinary death makes no soul (780); its body makes one 20 s later as it vanishes, homing on a soulcatcher that has come within 550 of it, else on nothing ("The souls" below; docs/re/arts.md, "The Dark Elf's").
**Seen**: a goblin killed by the Dark Elf without his soulcatcher starts no 780, one killed with it one (the trace of `0x76CD50`; docs/re/evidence/effects.md, "A goblin's soul traced with and without the soulcatcher").
Beside a soulcatcher a body vanishes 2 s after its death, its death's stamp put back, and its soul homes (docs/re/fight.md, "The bodies' end").

## The souls

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A soul homing on the soulcatcher | 780 `FX_PUZZLE_SOLVED` | `cParticleSystem_puzzleSolved` (`0x897944`) | `0x76C930`, `0x76CD50`, `0x76C9D0`, `0x76CB10` |

Its FX event (`0xC`, docs/re/arts.md) puts it at the dying creature's place at its height; homing on a soulcatcher, its flag `0x4000`.
- Its constructor (500 particles) loads `PARTICLE_SPARK06` (and `PARTICLE_FACE01`, never drawn).
- Its start: its four corners `0x00A0FFB0`, pale green (160, 255, 176); homing, its layer's pull (`+0x1C`) 50, its life's rate 0 and its size's −2, its block's buoyancy −50 (rising) and size 5; then, its target a model, a particle at every `⌊V/500⌋`-th vertex of each of its meshes, skinned to its pose (`0x767FB0`, `0x44FC30`), up to 500, of its block's values and the life 255.
- Its run: its speed `⌊10 t⌋` toward its target's neck (`0x44CBB0`, the bone 3, else the root); its pull grows by 100 a second and its size's rate by 0.5 a second up to 0; its sparks age, each drawn toward its place (`0x7640C0`: its velocity less `dt` times the pull along the unit way from its place to it); at its arrival, or at a cell that stops it (its word `+0x74` bit 2), every spark's velocity is zeroed and its life's rate −250; with no spark alive it asks the soulcatcher's signal 8; past 10 s it ends.
- Its draw: billboards of `PARTICLE_SPARK06` of the flags `0x13` (the corners' colour, its alpha 0 ORed with the life, added whole), the grid 1; added whole (`ONE`, `ONE`), the blend reads no alpha, so the sparks keep their colour to their death ("The classes' alphas").
- So the dead creature's figure in up to 500 pale green sparks, their half side 5 shrinking to 1 over 4 s, rises and is pulled ever harder to a place speeding from its feet to the Dark Elf's neck: a swirling green cloud streaming to him; at its arrival the sparks stop and vanish together 1.02 s later.
- A soul that homes on nothing (no flag `0x4000`, `0x76CDD4`, `0x76CA9D`), as a body's that vanishes as it has lain its time: its layer's life −100 a second and size −2, no pull, its run neither growing them nor ending it at 10 s, so that its sparks rise straight up and are gone in 2.5 s, where their size reaches 0 (docs/re/fight.md, "The bodies' end").

**Seen**: a goblin's figure in pale green sparks streaming up and to the Dark Elf, its sparks vanishing at his soulcatcher (docs/re/evidence/effects.md, "The soulcatcher and the souls beside the game's").

## The spikes

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| Anducar's demon's rings, the spell 69 | 1163 `FX_ANDUCAR_DEMON` | `cParticleSystem_anducar_demon` (`0x898F58`) | `0x7C0020`, `0x7C04B0`, `0x7C0150`, `0x7C02B0` |
| The demon prince's fan, the spell 71 | 1166 `FX_DAEMONENFUERST` | `cParticleSystem_daemonenfuerst` (`0x898F80`) | `0x7C0830`, `0x7C0CC0`, `0x7C0960`, `0x7C0AC0` |

The two draw no particles: each object raises spikes about its place, its constructor loading the models `anducar_spikes1.grn` to `anducar_spikes5.grn`, the texture `Andukar_demon_512.tga` and a glow, `Andukar_demon_glow.tga` (1163) or `andukar_demon_glow2.tga` (1166).
- Their start: 3, 6 or 10 spikes by the detail (0, 1, 2); each of a size `0.65 + 0.55 r` (1163) or `0.45 + 0.25 r` (1166), a turn `2π r` about the vertical, an offset of `140 r − 70` (1163) or `130 r − 65` (1166) along each of y and x, a wait of its distance from the wave's origin (the event's `+0x2C`: the target's place for 1163, the caster's for 1166) over 350 (1163) or 550 (1166), a standing time of 0.75 s (1163) or 0.5 s (1166), and one of the five models by `rand() % 5`, `r` each a roll of `rand()/32767`; 1166 keeps its event's `+0x38`, the colour that the act gives by the prince's type (`0x529037`: 250 `0xFFFFA010` orange, 185 `0xFF20FF20` green, 251 `0xFF6060FF` blue, others a register's value, **hypothesis** white).
- Their run: each spike waits, then its growth rises by 2 a second to 1 (its object's flags `0x400` set, so it strikes, docs/re/arts.md), it stands for its time, and its growth falls by 2 a second to 0, when it is gone; the object lives while one is not gone.
- Their draw: each spike not waiting nor gone in its world matrix, its scale half its size times its growth across and its size times its growth up, turned and at its place and offset; its texture overridden by `Andukar_demon_512` (`0x401BD0`); at the detail 2 its shadow (`0x406FF0`); its model lit, its depth written (`0x405C90`); at the detail 2 again added in its glow's texture and colour (`0x40D310`), white for 1163.
  The model is lit, so the night darkens it; the glow is unlit, so the night leaves it as by day.
- So a field of tall thin dark red spikes, their tips aglow in orange, springs from the ground as a wave from the target (1163) or from the prince along his line (1166), stands and sinks back within 2 to 3 s.

**Seen**: Anducar's demon's rings about the Mage, a field of dark red spikes with glowing tips (docs/re/evidence/effects.md, "The spikes beside the game's").

## The element stones

**Confirmed** by code unless marked.

| Object | FX types | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The main quest's elements, quest 74's heart and the finale's symbols | 827 to 830, 841, 939, 768 `FX_ELEMENTSTONE01` to `_07` | `cParticleSystem_elementstone` (`0x898108`) | `0x788ED0`, `0x7897E0`, `0x7892C0`, `0x789310` |

The set-up's case `0x5A1776` makes all seven of one particle, never alive: the class draws no particle.
The scripts' `CreateObj` gives each its variant (827 → 1, 828 → 2, 829 → 3, 830 → 4, 841 → 5, 939 → 6, 768 → 7, `0x48961E` … `0x489CBA`) and the FX event `0x36`, which the object's handler (`0x5A3840`) sends to the kind 7's case: the system stands at the event's point and follows nothing.
- Its start (`0x7897E0`): by the variant a sign's texture (`FX_WATER`, `FX_AIR`, `FX_EARTH`, `FX_FIRE`, `FX_VOID`, `FX_HOLY`, `FX_UNHOLY`) and a model of `models.pak` named by an item type's record (6107, 6105, 6106, 6108, 6109, 6112, 6113): `HQ_WaterElement`, `HQ_AirElement`, `HQ_EarthElement_01`, `HQ_FireElement`, `HQ_LostElement` (the forge's elements', "The forge's elements"), `SACREDSymbol01_01`, `SACREDSymbol02_01`; its phase 0.
- Its run (`0x7892C0`): the phase grows by `dt` and wraps at 2π, a radian a second; nothing else changes, and the system never ends (the set-up's persistent types keep it, "The set-up: one system per type").
- Its draw (`0x789310`), each frame in this order:
  - the model at twice its size, 200 over the point, turned by the phase about the upright, in its rest pose (**hypothesis**: no animation is set), drawn by `cGranny::render` (`0x40D310`) in `FX_MULTITEXBASE01` (the variant 7 `FX_MULTITEXBASE03`) in place of its own texture, white, unlit, its depth tested and not written, added whole;
  - three upright 40 × 40 squares of the sign, each tangent to a circle of radius 40 about the upright and centred 210 high, 120° apart and turning with the phase, in (160, 160, 255), added by the texture's alpha, the depth test off;
  - the beam: an upright 20 × 82 strip from 118 to 200, facing the viewer and not turning, of `FX_LIGHTSTRIKE05`, its colour the variant's at its foot and black at its top, added by the alpha; its `u` from `r` at its top to `r + 0.4` at its foot and its `v` the texture's top eighth across it, `r = rand()/32767` rolled anew at each frame drawn;
  - a large glow, a camera-facing square of `PARTICLE_GLOW03` of the half side 100 at 210, and a small one of `PARTICLE_GLOW05` of the half side `10 + r` at 118, the beam's foot, both added whole with their depth test off.
- Its colours: the variants 1 to 6 the beam's foot (255, 255, 255), the large glow (128, 128, 192), the small one (240, 240, 240); the variant 7 (255, 64, 64), (192, 128, 128) and (240, 64, 64).
- It gives no light (its radius `+0x9C` stays 0), makes no Direct3D light, starts no sound (their loops are the sound manager's, docs/re/sound.md, "The element stones and the stargates"), and never reads the night's tint: the stones look the same by day and by night.
- So a veined, see-through element floats over its stone and turns, three of its signs going round it, a jagged lightning flickering under it down to a bright spark, and a large pale glow about it, all blue-white but the unholy symbol's, which is red.

**Seen**: at the water's stone (827, cell 204,3303) the floating veined element, the zigzags of its signs, the flickering beam and spark and the pale glow about it (docs/re/evidence/effects.md, "The water's element stone beside the game's").

## The scripts' traps

**Confirmed** by code unless marked otherwise, **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The field of pills and ghosts | 891 `FX_TRAP02_PARENT` | `cParticleSystem_trap02_parent` (`0x89872C`) | `0x7A1EB0`, `0x7A20C0`, `0x7A1EF0`, `0x7A1F10` |
| A pill | 892 `FX_TRAP02_PILL` | `cParticleSystem_trap02_pill` (`0x89874C`) | `0x7A20E0`, `0x7A23D0`, `0x7A2170`, `0x7A21A0` |
| A ghost | 893 `FX_TRAP02_GHOST` | `cParticleSystem_trap02_ghost` (`0x89876C`) | `0x7A23F0`, `0x7A26D0`, `0x7A2480`, `0x7A24A0` |
| The maker of the fences of lightning | 894 `FX_TRAP03_PARENT` | `cParticleSystem_trap03_parent` (`0x89878C`) | `0x7A26F0`, `0x7A2900`, `0x7A2730`, `0x7A2750` |
| A fence's segment | 895 `FX_TRAP03_LASER` | `cParticleSystem_trap03_laser` (`0x8987AC`) | `0x7A2920`, `0x7A3570`, `0x7A2C50`, `0x7A2CE0` |

The scripts make the two parents alone, one record each in the `Enter` of their sectors, the same in every tree: 891 in 38,98, at the corner of the cell 2438,6286, in a cave that a teleport leads into; 894 in 69,9, at the cell 4463,593, by the door and the trigger of main quest 61.
`CreateObj` gives both the same FX event: the kind `0x6C` or `0x6F`, no caster nor target, the record's point at the height of its tag `0x7E` (0 for both), `+0x38` and `+0x3C` 0, the flags `0x2C0`.
The parents' systems count a clock, live for ever and draw nothing; all their play is their object's: their event's case in the handler (`0x5A40E2`, `0x5A45CC`), and a routine of each type (`0x5AA7E0`) that the object's update calls at each frame for an object of `+0x48` bit 8.
None of the five starts a sound, and their sound profiles are 0.
891, 892 and 893 are not persistent: the tick destroys them as their sector goes, and the sector's `Enter` makes the field anew at each coming, its pills all back (**seen**, docs/re/evidence/effects.md, "The scripts' traps in the cave": a pill taken, the sector left and come back to, the pill there again).

**The field (891).**
- Its event: for each column `i` of 0 to 20 and, within it, each row `j` of 0 to 18, the world's point `(⌊x₀ + 107.33·i⌋, ⌊y₀ + 107.33·j⌋)`, `(x₀, y₀)` its own place and 107.33 twice a cell's side, so the grid runs from its place toward the world's +x and +y alone; where the point's cell may be walked on (`0x636890`), a pill at the point on the ground's height (`0x449950`), sent the event `0x6D`, and while fewer than twelve ghosts are made, where both `i` and `j` hold the bit 4, a ghost at the same point, sent the event `0x6E` with `i` and `j`; each pushed in the order made onto the field's list.
  Its place truncated, the points lie a hair before the cells' corners, so each tests the cell before the corner along each axis.
- Each frame, with the local hero there (`0x603E30`), it takes its list in order, each child that lives and lies within `dx² + dy² < 4000` of the hero (about 63 world units): a pill ends, and the hero gets the event `0x10D` of 10 experience, which ends the frame's test; a ghost, while the field's `+0x11C` is 0, sets it to 1 and sends the hero the event 5 from nobody (the attacker 0) of 200 of each of the four kinds, the factor 1.
  The update counts `+0x11C` down by the time: the ghosts strike at most once a second for the whole field.
  No other creature, nor a follower, takes a pill or a strike.
  **Seen** (docs/re/evidence/effects.md, "The scripts' traps in the cave"): the hero's experience 30 to 40 at a step onto a pill, and a strike from nobody every second or so while a ghost touched it, the god mode sparing it; after the strikes the hero glowed green, poisoned.
- A pill (892) stands at its point until it is taken (its update ends it at its word `+0x74` bit 8); its draw (`0x7A21A0`) a camera-facing glow 20 over its point of `PARTICLE_BUBBLE01`, `0x00FFEB09` (255, 235, 9), added whole, depth tested and not written, its half side beating once a second from 10 up to 13 over 0.3 s and back (`0x768790(t, 10, 3)`); no light.
- A ghost (893) walks (its system's flag `0x20000`, `0x5A8C45` to `0x5A914E`): its step grows by twice the time, and at 1 its indices step along its heading (0 to 3: the world's +x, +y, −x, −y, its first `rand() % 4`); then, up to 50 tries, it keeps its heading where the point a grid's step on from its place lies on a cell that may be walked on, both indices stay within 0 to 20 and `rand() % 11` falls below 7, else it takes `rand() % 4`; its step 0.
  Its place is `(⌊x₀ + 107.33·(i + s·dx)⌋, ⌊y₀ + 107.33·(j + s·dy)⌋)` on the plane of the height 0: a grid's step in 0.5 s, on along the corridors seven times in eleven where it can.
  Its draw (`0x7A24A0`) a glow 20 over its place of `PARTICLE_FACE01`, `0xFF0F26FF` (15, 38, 255), added by its alpha, its half side beating from 15 to 18; no light; it strikes nothing itself.
- So in a cave of corridors between stacks of crates a yellow ball lies every two cells, blue faces glide along the corridors, and the hero eats the balls for experience while the faces hurt it.
  **Seen**: some 230 balls and twelve faces on the corridors of the cave, the balls beating in step (docs/re/evidence/effects.md, "The scripts' traps in the cave").

**The fences of lightning (894).**
- Each frame two timers of its object count down by the time, both 0 as it is made; as the first falls below 0 it is set to 3 and a slow fence is made, as the second falls below 0 it is set to 5.5 and a fast one (`0x5AA82C`).
- A fence is eight segments 895 end to end along the line `n = (−1, 1.1)` normalised in the models' frame, from `230·n` to the maker's point, 40 over it: seven of 30 and one of 20, each made at its start, sent the event `0x70` with its length, its index `K` from the far end, two indices of joints `A` and `B` (`rand() & 0xFF`, a joint shared by the two segments it joins) and their sways, and the direction `−n`; the fast fence moved by (800, 880).
  The sways are `4 sin(π·L/230)` for `A` and `4 sin(π·(L − 30)/230)` for `B`, `L` the distance of the segment's far end from the maker's end, 230 down to 20 by 30 (`0x5AA7E0`, the type `0x37E`'s update; π/230 the float at `0x8919F8`).
  The last segment, of `⌊L⌋` = 20, still takes `L − 30` for its near joint: the joint at the maker's end sways `4 sin(−π/23)`, about −0.55, and the far end's joint `4 sin(π)`, 0.
- A segment (`0x7A3570`): the slow fence's flies along (1, 1.1) normalised at 100 a second for 12 s, the fast one's back along (−1, −1.1) at 450 for 2.6 s, through walls (the flight's flag `0x10`, docs/re/effects.md, "Their flight"; a cell that stops it is not read); then it stops, its fade falls by twice the time, and it ends below 0 (`0x7A2C50`).
  So both sweep one strip about 6 cells deep along the world's +y from the maker, about 32 cells along +x, the slow ones four or five at a time.
- Its strike (`0x5ABD80`, the case `0x37F`): while it has targets and its `+0x11C` is 0, the cooldown 1 and to each target an event 5 from nobody of 200 physical and 100 magic, the factor 1; its targets every living creature on its floor nearer its start's point than its size, 20, and the creature's, the hero or another, hostile or not.
  So each segment strikes at most once a second, and the hero in the strip takes the strikes of the two to four segments within its reach as a fence passes.
  **Seen** (docs/re/evidence/effects.md, "The scripts' traps in the cave"): 296 and smaller numbers over the Seraphim at each pass.
- Its draw (`0x7A2CE0`): a flat quad and an upright one from its start to its length, 50 to each side, of `FX_LIGHTNING01` (a bolt along its `u`), their colour grey of half `⌊255·fade⌋`, added whole, depth tested and not written, two-sided; their `u` from `30K/300` to `(V + 30K)/300` on the flat one and from `30K/50` to `(V + 30K)/50` on the upright one, `V` its length; each frame its start's vertices moved across and up by the entry `(A + frame) & 255` of the systems' manager's table of 256 random vectors times its sway and its end's by `B`'s, and its `u` by the first's x; a glow of `PARTICLE_GLOW06` of the half side `17 + 6·rand()/32767`, rolled each frame, at the fence's far end (`K` 0) and at the maker's end (the last segment, shorter than 29), its colour the fade's grey whole.
- Its lights: a world light of `⌊150·fade⌋`, the first segment's `⌊100·fade⌋`, and the first segment's Direct3D light, (0.7, 0.7, 1.0) of the priority 2, at its place ("The systems' Direct3D lights").
- So ribbons of blue-white lightning, a glow at each end, sweep slowly across the corridor away from the door and fast back, and whatever stands in their way takes their strikes.
  **Seen**: a fence crossing the hero at the door, its glows at both ends, another sweeping farther along the corridor (docs/re/evidence/effects.md, "The scripts' traps in the cave").

**889 and 890**, which no script makes: 889 lays a grid of 6 by 6 runes 890 at its place, and a cursor stepping over them every 0.5 s and turning at random every 1 to 3 s arms and disarms the rune under it; an armed rune bursts what touches it (`0x4E8DA0(1, 2)` at `0x5AEE4E`, docs/re/fight.md, "The senders of the event 9").

**Seen**: the field's balls eaten for 10 experience each, the faces' strikes, and the fences' ribbons and glows crossing the hero at the door and striking it, the creatures that wandered into them killed (docs/re/evidence/effects.md, "The scripts' traps in the cave").
**The save** (**confirmed** by code unless marked; docs/re/saves.md, "The file"):
- The save keeps both traps as they stand: its part of the items writes every object of the object manager's table by its own virtual save (`0x602300`), an FX object's (`cObjectFX`, `0x5B6A50`) its fields from `+0x44` on, its timers `+0xA8` and `+0xAC` and its cooldown `+0x11C` among them, and its list of children's ids at `+0xD0`, onto which the field pushes each pill and ghost it lays (`0x5A42B8`); its part of the particles writes every living system by its own save (`0x7CC3B0`); the objects destroyed, an eaten pill's among them, are written with their mark `+0x14` bit `0x10` and come back out of the world (`0x602D10`).
- The sectors' part writes each sector's flags word `+0x30` (`0x63B580`, `0x623240`), whose bit `0x800` marks a sector whose `Enter` has run since it came into the 3 × 3; only the exit handler clears it in a game of one player (the bit's writers: the entry `0x6261A0` sets it at `0x6261F9` and `0x626279`, the walk's network branch at `0x626660`; the exit handler `0x6262A0` clears it at `0x626366`, a network event at `0x7E5824`), and the entry runs a sector's `Enter` only where it is clear (`0x6261A0`, the one caller of the `Enter`'s runner `0x4939F0`, itself called by the walk and by that network event alone).
- So a save made in the cave and loaded keeps the field's pills eaten and its ghosts and cooldown as they were, and no `Enter` lays the field anew until its sector has left the 3 × 3 and come back, as before the save.
  **Seen**: three pills eaten (the experience 0 to 30), a save and its load through the saves' window, whose log rebuilt 221 pills 892, 12 ghosts 893 and the field 891 among the particle systems; the hero put again on the cells of the eaten pills gained nothing, and only after the hero had gone to another region and come back did a pill there give 10 again (docs/re/evidence/effects.md, "The scripts' traps through a save").
  **Seen**: at the fences' door a save and its load brought the maker 894 and a flying segment 895 back among the object manager's objects, and the fences swept the corridor across the hero again within seconds of the load, their timers' values not read (docs/re/evidence/effects.md, "The scripts' traps through a save").
- The fences alike: the maker's two timers are its object's `+0xA8` and `+0xAC` (`0x5AA82C`), and its segments, flying, are objects and systems of their own, all written and read back.

## The stargates

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The waypoints' gates | 802 `FX_STARGATE` | `cParticleSystem_stargate` (`0x897E9C`) | `0x77FBE0`, `0x780BB0`, `0x780450`, `0x780790` |
| The add-on's gates | 1180 `FX_STARGATE_UW` | `cParticleSystem_stargate_uw` (`0x899118`) | `0x7C5C10`, `0x7C6BE0`, `0x7C6480`, `0x7C67C0` |

The scripts make them by `CreateObj` (the Seraphim's tree's 65 of 802, the waypoints' functions `OMO_Wegpunkte_*` after their `teleporter` where the bit `Teleporter_WP` is not set, the quests' and the regions'; the add-on's of 1180 alike); their FX events (`0x22`, `0xB3`) put the system at the event's point, a cell's centre at the height 0, with no variant.
Their waypoint triggers, `Teleporter` record, and travel handling are in docs/re/netscript.md, "Quick-travel portals (`Teleporter`, `EE_USEPORTAL`)", and their cursor picking and click behaviour in docs/re/cursor.md, "The stargates (`FX_STARGATE`, `FX_STARGATE_UW`)".
That height is `CreateObj`'s, 0 unless the script's tag `0x7E` gives one (`0x485DA8`, `0x4861BF`), not the ground's: the handler's cases `0x22` (`0x5A5AE2`, the element stones' `0x36` alike) and `0xB3` (`0x5A3BE8`) put the system at the event's point (`0x7CBB00`) and start it (`0x7CC040`), adding no ground, and the draw (`0x780790`) stands the window 95 over the system's `z`.
Of the scripts' 65 gates 802, 2 give the tag `0x7E` the value 0 and the rest none; the ground under them stands mostly at 5, under the gate of 937,5503 at about 20 (**estimate**: the sectors' corner heights), so that a gate stands mostly 5 below the ground about it.
The two run one code: their runs, draws, saves and loads are equal instruction for instruction but for their addresses, their constructors but for the FX type handed to the base (802, 1180) and the textures' names.
- Their constructor loads sixteen pictures of the world map's sectors (`MINIMAP<x><y>.TGA`: 802 058028, 063031, 049032, 034035, 061032, 044044 to 044041, 045044, 050036, 050035, 050037, 051034 to 051036; 1180 seven of the add-on's sectors in its sixteen slots, two of them thrice) and two whirls (`FX_WHIRL01` and `02`, bluish; 1180's `03` and `04`, reddish); it builds a window of 20 columns by 34 rows of pre-lit vertices in the plane of the models' `x` and `z` (upright, facing the viewer), at `x = 6(i − 10)` and `z = 6(j − 17)`, its texture's `u = i/33` and `v = 1 − j/33` (the picture's left 57 % at its whole height), twice, for the picture shown and the next; each vertex's fade `3.2·(10 − d)` truncated to 0 to 15, `d` its distance in steps from the segment of (9.5, 10) to (9.5, 24), so a capsule whose sides fade over their outer five columns and whose round ends fade out; the alpha of a picture's level `a` and a fade `b`, 0 to 15 each, `a·b·17/15` of 255; two quads of the whirls in `0x8FFFFFFF` and `0xAFFFFFFF`.
  Its start (`0x780BB0`, `0x7C6BE0`, the constructor's end alike): two pictures at random of the sixteen, the shown at the level 15 and the next at 0, its whirls' turns π/4, its flags 0; the constructor alone gives its world light 200 (`+0x9C`, `0x7801BF` and `0x7C61EF`), which nothing of it changes after.
- Its run (`0x780450`, `0x7C6480`; nothing past a second's frame): its clock; its ripples' phase by 5 a second; its growth `g` by 0.5 a second to 1; at 3 s the next picture's level rises as `15.9·(c − 3)`, at 4 s the shown's falls as `15.9·(5 − c)`, and at 5 s the next is shown, a new one rolled, its clock again 0; each vertex's ripple `5·cos(2r − t)` toward the viewer, `r` its distance in steps from (9.5, 17) and `t` the phase, its grey `127.9·(1 + N·L)` of a slope `sin(r − t)` along `r` under the light (2/3, −2/3, 1/3), 213 when flat; its whirls turning by `0.3 k` and `0.4 k` a second, `k` 1/`g` (0.1 while `g` is below 0.1), their corners on an ellipse of 125 across and 220 up.
  Each vertex's ripple and grey are `0x7802A0`'s, which the run calls at `0x7805F8`: `r` by the approximate inverse square root (`0x5F3759DF` and one Newton step, within 0.2 % of the distance), the normal `(−dx·s/r, −1, −dy·s/r)` normalised, `s = sin(r − t)`, and the light at `0x897EB8`.
  The grey `⌊127.9·(1 + N·L)⌋` (`0x8907BC`) goes into its three channels, ORed with the alpha of the pictures' levels and its fade from the table at `+0x10918`.
- Its draw (`0x780790`, `0x7C67C0`): a world matrix of the scale `sin(g·π/2)`, 95 over its point; the depth tested and written, unlit, laid over by their alpha (`SRCALPHA`, `INVSRCALPHA`): the window in the shown picture while its level is above 0, then in the next over it while its level is; then the depth neither tested nor written: the first whirl laid over, and the second added by its alpha (`SRCALPHA`, `ONE`); the night's tint left out.
  Note: `0x643430`'s bit `0x100` sets the depth's write on with its second argument 1 (the billboards' draws call it with 0, the write off).
- So an upright window 114 by 198, centred 95 over the waypoint, shows a sector of the map rippling in rings from its middle, its edges fading; every 5 s another picture fades in over it; two whirls of 250 by 440 turn about it over everything, the blended one at 0.3 a second and the added one at 0.4; it grows from a point over 2 s, its whirls spinning fast while it is small; by night it lights the ground within 200 of it, its own colours as by day.

**Seen**: at the Kernland's waypoint (2642, 3057, `OMO-1Wegpunkte_Kernland`) a window of a sector's map inside the stone arch, a violet and blue whirl about it (docs/re/evidence/effects.md, "The Kernland's stargate beside the game's").
The window's depth is written over its whole rectangle, its clear corners included: its draw (`0x780790`) asks the switch `0x643430` for no alpha test (the bit `0x4000`), and the test is off as it starts.
Every draw that turns the test on turns it off before it returns (the pairs `0x405D33`/`0x406203` of `cGranny::render`, `0x406316`/`0x4064D3`, `0x40BE15`/`0x40BF98`, `0x40C07D`/`0x40C2D0`, `0x40C3C9`/`0x40CB22`, and the sprites' `0x6303A3`/`0x6309A9` and `0x62E77D`/`0x62ED79`), and the device's set-up (`0x643190`) leaves it off.
**Seen**: the switch's cached states held no `0x4000` at each of the window's draws at the Kernland's waypoint (docs/re/evidence/effects.md, "The stargate's states probed").

## The hell gates

**Confirmed** by code unless marked otherwise, **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The gate up | 1160 `FX_HELLGATE_UP` | `cParticleSystem_hellgate_up` (`0x898EC0`) | `0x7BDF50`, `0x7BE3A0`, `0x7BDFF0`, `0x7BE060` |
| The gate down | 1161 `FX_HELLGATE_DOWN` | `cParticleSystem_hellgate_down` (`0x898EF8`) | `0x7BEA70`, `0x7BEBF0`, `0x7BEB00`, `0x7BEB50` |
| The gate's head | 1181 `FX_HELLGATE_HEAD` | `cParticleSystem_hellgate_head` (`0x899138`) | `0x7C6CA0`, `0x7C7040`, `0x7C6D30`, `0x7C6E00` |

The set-up's cases `0x5A2DE5`, `0x5A2E1B` and `0x5A3167` make them of 999, 999 and 250 particles; none makes a Direct3D light nor writes a world light's radius, and each start ignores its event's values.
`CreateObj` (`0x48A26F`) gives the three one event but their kinds `0xA4`, `0xA5` and `0xB4`: no caster nor target, the record's point at the height of its tag `0x7E` (none for the gates up and down, 0 for the heads), `+0x38` and `+0x3C` 0, the flags `0x2C0`.
The handler's cases `0xA4` and `0xB4` place and start the system for an event's `+0x3C` 0, and for any other write 8 to its word `+0x74`, the signal; `0xA5` places and starts the gate down whatever its event holds.
The scripts' `SetObjState` with the tag `0x3C` sends an FX object of its name its own kind with `+0x3C` 1 (`0x48B187`, `0x48B8F3` to `0x48B95E`): the signal of a gate up or a head.
The add-on's trees make the gates up and down at their dimension gates in the main quests 14, 15, 25, 26, 36, 37, 42 and 43 and at the start, and every tree makes a head in the `Enter` of 12,79 (cell 789,5084) and of 39,55 (2541,3564); the add-on's quests 15 and 26 signal the heads as they make a gate up beside them.

**The gate up (1160).**
- Its start (`0x7BE3A0`): fifteen threads, of the half sides 20, 12, 10, 6, four of 4 and seven of 2 and the lengths 1000, three of 800 and eleven of 600 times the detail's factor (1, 1.5 or 2.2 by `DETAILLEVEL` 2, 1 or 0); each one's foot at `r` of 50 times a roll at an angle of a turn times a roll; its rates `A` 0.8 + 0.2 r, `B` 0.02 + 0.0467 r and `C` 2.2 + 2.5 r; ten waves along each of x and y, each of the amplitude 5 + 3 r, the frequency along the height 0.00667 + 0.0333 r and the speed 0.2 + 2.5 r, each `r` a roll of `rand()/32767`; it draws no particle.
- Its run (`0x7BDFF0`): its clock `τ`; at the signal its fade falls by 0.07 a second, and below 0 it ends, 14.3 s after.
- Its draw (`0x7BE060`), each thread: `⌊L/s⌋` glows of `PARTICLE_GLOW08` up its 300 at the heights `t = 300k/N`, each of its half side `s` at `(x(t), y(t), t)`, `x(t)` its foot's x and the sum of its ten waves `a sin(f t − v τ)`, `y` alike; added whole, depth tested and not written, untinted; its colour `q·(128, 128, 196)`, `q = 0.6 + 0.5 sin²(B t − C τ)`; then a flat quad of `PARTICLE_GLOW03` of the half side `4.5 s`, (160, 160, 255), added whole, on the ground at the point of the thread's first glow (`t = 0`).
  That point is `(x(0), y(0))`, its foot plus its ten waves at the height 0, so that the pool sways with them (`0x7BE30D`–`0x7BE31D` keep the first glow's point, `0x7BE36C` lays the quad there through `0x7631E0`).
  A lower detail draws more glows of the same threads (some 3,000 at the detail 2, 6,700 at 0), a quirk of the original.
  Once signalled, a thread shows while `2(F − 0.5) + (sin Aτ + sin Bτ + sin Cτ)/3` holds at 0 or more, `F` the fade, and two gaps of no glow run up it from `(50 C τ) mod 300` and `(133 C τ) mod 300`, `160 A (1 − F)` and `114 A (1 − F)` long.
- So fifteen thin lavender threads of light rise 300 over the gate, swaying and banded with brighter light climbing them, each over a pool of blue light on the ground; signalled, they break up and blink out over 14 s.

**The gate down (1161).**
- Its start (`0x7BEBF0`): two layers, the life −50 and the size −35 a second; two blocks, the buoyancy 4 (falling), the size 140 ± 15, any angle turning at 0.5 ± 0.15 a second, each of its layer's frame of `particle_multi03`'s grid of 2 × 2 (a ring of dots), at the gate's point, one every 0.005 s times the detail's factor, the layer 0 four times in five; its turn grows by 2.5 a second each second (`0x764330`).
  Its ramps: the layer 0 from (254, 9, 9) at an alpha of 89 to (99, 4, 4, 254) over 80 entries, (199, 9, 9, 239) over 50, (49, 4, 4, 229) over 50 and black at 139 over 76; the layer 1 from a transparent (249, 208, 80) to the same at 254 over 20, (219, 179, 64, 239) over 160 and (79, 44, 14, 139) over 76.
- It loops `DEMON_TENTAKEL_LOOP` (2123) at its object while it lives; it never ends of itself, and has no signal: the scripts take it away by `del_npc`.
- Its draw (`0x7BEB50`): its billboards of the flags `0x10D` with the identity matrix, so that each lies flat on the ground at its place, turned by its angle about the upright, in its ramp's colour, untinted; the layer 0 laid over by its alpha, the layer 1 added by it; culling off.
- **The order of its two layers** (**confirmed** by code, **seen** where marked):
  - The draw sets its texture on the stage 0 (its `+0x29BC` through `0x65ED90`, `SetTexture` at the device's `+0x8C`), turns the culling off (the engine's state 2 with 0, `0x7BEB8F`), makes one call of the billboards (`0x761B00` at `0x7BEBC8`) with the identity (`0x653710`), the flags `0x10D`, its ramps at `+0x21BC`, the grid 2, no trail, the size factor 1.0, the byte `b` 1 and the byte `c` 0, and turns the culling on again.
  - So the states are those of "The billboards": the depth test on and its write off, the lighting off, the blending on, the source factor `SRCALPHA` (no flag `0x10`).
  - Its run (`0x7BEB00`) emits with two layers (`0x764760`'s last argument 2, which it keeps at `+0xA8`), so the billboards switch the destination factor by the particles' layers ("The billboards"): with `b` 1 the layer 0 `INVSRCALPHA`, laid over by its alpha, and the layer 1 `ONE`, added by its alpha.
  - Its 999 particles are drawn in one pass over the array in their slots' order, each run of consecutive slots of one layer a draw of its own: a red particle covers by its alpha whatever particles of lower slots lie under it, red or yellow, and a yellow one adds onto them; neither layer is drawn whole before the other.
  - Each particle's layer is a roll of its own (`0x7687F0` with two layers: `rand()/32767·100` below 80 the layer 0), so the yellow ones lie scattered through the array, one in five.
  - A new particle takes the lowest dead slot and keeps it ("The update"), so the order of two living particles never changes while they live: the pool's mix changes only as particles are born and die, and is the same from one frame to the next.
    The particles die by their sizes, 140 ± 15 at −35 a second, 3.6 to 4.4 s after their births (the life's −50 would last 5.1 s), so that after the first seconds the slots no longer follow the particles' ages.
  - At the detail 2 some 200 particles are born a second and some 800 live at once, about 256 runs of one layer a frame, as many draws.
  - Nothing sorts them and they write no depth, so they never hide one another; the depth test alone sets them against what the frame held before them.
- So a whirlpool of red rings of sparks, 280 across, lies on the ground at the gate, each spinning faster as it shrinks to nothing in some 4 s and sinks a little, one in five yellow; it hums with the tentacles' loop.
- **Seen**: at the gate down that `tor_beschworen2` makes at 6258,3871, in every frame a dense red pool, its red of many small rings of dots, with small yellow and orange specks scattered evenly through it, and its middle dark, where the smallest rings end black; never all yellow nor all red; the stones of the gate's statics in front of it hide its near edge (docs/re/evidence/effects.md, "The gate down's pool in frames").

**The gate's head (1181).**
- Its start (`0x7C7040`): one layer, the life −65 and the size +12 a second; one block, the buoyancy −30 (rising ever faster), the size 25 ± 6, any angle turning at 0 ± 1 a second, the velocity (−30, 60, 0) ± 6, from (−22, −113, 30) ± 5 off its point, a frame of `PARTICLE_SMOKE03`'s four at random, one every 0.06 s times the detail's factor; its ramp a pale red (254, 99, 99), its alpha up to 49 over 20 entries, held over 30, gone over 206.
- Its run (`0x7C6D30`): its clock `τ`; before the signal its smoke aged and emitted, the emission only while its fade is above 0.75 (`0x7C6DA8`), which always holds then, the fade 1 from its start (`0x7C7040`) to the signal.
  After the signal the smoke stands and its fade falls by a quarter of its whole clock at each run (`0x7C6D5F`, 0.25 at `0x8907C4`), not of the frame's time, so that a head signalled after 4 s goes at once (**hypothesis**: a fade over 4 s was meant).
- Its draw (`0x7C6E00`): the smoke, camera-facing, turned, laid over by its alpha and tinted by the night; then two eyes at (−36, −257, 60) and (57, −207, 60) off its point, each a large glow of `PARTICLE_GLOW01` added by its alpha, of the half side `80 (1 + 0.2 sin 0.945τ) F` and the colour (255, 48 + 16b, 48 + 16b), and a small one of `PARTICLE_GLOW08` added whole, of the half side `17 F` and (255, 112 + 16b, 112 + 16b), `b` the beat of `0.945 τ` (`0x768600`), untinted.
- Its place in the order: it is drawn in the list 3 at its point's cell, after that cell's other objects, its smoke and its eyes all at that place ("Where in the frame"; docs/re/drawing.md, "The effects among the creatures").
  Its smoke's billboards are depth tested and write no depth ("The billboards"); its eyes' glows (`0x762E10`) are depth tested, each call given the argument 1 that `0x762E10` hands the engine's state 1 (as at `0x7C6F0B`), and write none (`0x100` off).
  The sprites are drawn without the depth test and write none (docs/re/drawing.md, "The models"), so against the statics every part of the head lies at its point's place in the order, whatever its own depth.
  So the eyes, 257 and 207 behind its point, show over the great head's statics drawn before it; against a model each part is tested at its own depth.
- So two red eyes glow and pulse in the great demon's head over its mouth, pale red smoke drifting from before them toward the viewer.
  **Seen**: at the head of 12,79 two red glows at the stone head's eyes and a pale red cloud before its mouth (docs/re/evidence/effects.md, "The hell gate's head at 12,79").

None of the three starts a sound but the gate down's loop; `HOELLENTOR` (221) is played by no call found (docs/re/sound.md).

A signal to a gate down is taken for its event again, which places it again at an unwritten point and starts its loop a second time (**hypothesis**: the add-on's quest 37 signals a name that a gate down holds too).

## The dwarves' magic

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The dwarves' magic | 832 and 833 `FX_DWARFMAGIC` | `cParticleSystem_dwarfmagic` (`0x898154`) | `0x78A2D0`, `0x78A5D0`, `0x78A360`, `0x78A3B0` |

The scripts' `CreateObj` makes them (about 900 in the Seraphim's tree, the sectors' `Enter` functions of the dwarves' halls and the caves: 34,83, 70,14, 10,95 and others), 832 with the variant 1 and 833 with the variant 2 (`0x4898B2`, `0x489920`); their FX event's kind `0x38` takes the fires' case (`0x5A5AE2`), the system at the record's point at its height (`0x7E`), following nothing.
- Its constructor (100 particles, either type) loads `PARTICLE_SPARK04`, a white star of four points on black; no model, no Direct3D light, no sound.
- Its start, by its variant: one layer of the buoyancy −10 (−12 for 2), the life −175 (−150: 1.46 s, 1.7 s), the size +1.5 (+2.5) and the angle +2.1 a second; one block of the buoyancy −30 (−40), the size 1 ± 0.5 (2 ± 1), the angle π ± π, the place (0, 0, 100) ± 5 (± 15) along each axis, one every 0.2 s, not scaled by the detail; one ramp from white to (1, 1, 0.6) over 128 entries (pale blue (0.7, 0.7, 1) for 2) and to black over 128; its world light 350 (400); its flags 0.
- Its run: one star every 0.2 s, its stars aged; it never ends (its alive byte stays, and the types are on the set-up's persistent list).
- Its draw: billboards of the flags `0x1D` (the ramp's colour, turned, added whole, `ONE`, `ONE`), the grid 1; untinted by the night.
- So about 100 over its place a faint twinkle of small stars, seven to nine at once, each rising some 37 (68) units as it swells, turns and fades through pale yellow (pale blue) to nothing; and a pool of the world's light of 350 (400) about it by night or in a dungeon.

**Seen**: at 4510, 915 (the dark elves' cave, 70,14) the blue stars twinkling over the blue crystal lamps (docs/re/evidence/effects.md, "The dwarves' magic beside the game's").

## The Underworld's glyphs

**Confirmed** by code unless marked; not seen in the running original.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The temple door's spikes | 1174 `FX_DOORSPIKE` | `cParticleSystem_doorspikes` (`0x8990AC`) | `0x7C4470`, `0x7C4780`, `0x7C4520`, `0x7C45C0` |
| A lock's glyph | 1175 to 1178 `FX_UW_GLYPH01` to `04` | `cParticleSystem_uw_glyph` (`0x8990CC`) | `0x7C4A00`, `0x7C5100`, `0x7C4B40`, `0x7C4C10` |
| The glyphs' fire | 1179 `FX_UW_GLYPH_FIRE` | `cParticleSystem_uw_glyph_fire` (`0x8990F8`) | `0x7C54C0`, `0x7C58C0`, `0x7C5600`, `0x7C5680` |

The set-up's cases `0x5A3025`, `0x5A3058` to `0x5A30D9` and `0x5A310C` make them of 1, 1 and 300 particles; none makes a Direct3D light, writes a world light's radius, reads the night's tint, sets system flags or starts a sound, and the six types' sound profiles are 0.
`CreateObj` gives each its kind (`0xB0`, `0xB1` with the variants 0 to 3, `0xB2`), the record's point at the height 0 (none of the records carries a `0x7E`) and no caster nor target.
The handler's case `0xB0` places and starts the spikes for an event's `+0x3C` 0 and signals them otherwise (its word `+0x74` 8); `0xB1` and `0xB2` place and start their systems whatever the event holds.
1175 to 1181 are persistent; 1174 is not.

The scripts (every add-on tree, the same records):
- the spikes: `StartCode` makes `SPIKED_DEMON_TEMPLE_DOOR` at the cell 695,2630 (sector 10,41) and the trigger `TRG_SPIKED_DEMON_TEMPLE_DOOR`, closed and barred over the cells 694 to 696, 2630; quest 53's `QIS_OnEnter53` signals the spikes and, in its next record, unbars and opens the trigger.
  The spikes block nothing; the trigger shuts the door.
  Made at the start in a sector away from the hero's, a non-persistent type, they end at their first tick in the original, so that the signal finds nothing ("The set-up: one system per type"; **hypothesis** for this one, which the driver cannot show).
- the glyphs: quest 52's four locks, each a holder (1397) with a `Take:` function that opens its lock's gates and makes the glyph `1174 + N` at the holder's point (sectors 81,88 to 83,86); nothing signals or takes them away.
- the fire: quest 53's `MouseEvent` at the cell 5963,4955 (its text 17832, its function `ot_nimmt_flamme`, one use), then `CreateObj "res:17832"` 1179 at the corner of the cells 5963 to 5964, 4955 to 4956, and the compass on it; `ot_nimmt_flamme` takes it away by `DelNPC` and gives the hero the quest's item 4932.
  The cursor picks no FX object but the stargates (`0x5B6680`): the flame is taken through the mouse event's cell.

**The spikes (1174).**
- Its start (`0x7C4780`): ten spikes, the `i`-th of the size `7 + 2.7·⌊i/2⌋` at `±13·(⌊i/2⌋ + 0.5)` along the models' (1, 1), the even ones forward; its growth 0.
- Its run (`0x7C4520`): the growth rises by the time to 1 (1 s); it stands until the signal (one that comes while it grows waits); then it falls by the time, and below 0 the system ends (1 s).
- Its draw (`0x7C45C0`): the first six alone, each `door_spike.grn` in `door_spike.tga`, its scale its size times the growth, its up tilted 0.6 rad toward its +x and then turned by `3π/4` (the even ones) or `−π/4` (the odd), so that every spike leans in over the middle; lit, its depth written, its shadow at the detail 2.
- So six tall brown spikes stand across the temple door, leaning in over its middle, growing from the ground in a second and sinking back in a second once signalled.

**A lock's glyph (1175 to 1178).**
- Its start (`0x7C5100`): its variant's model, `glyph_a.grn` to `glyph_d.grn`; twenty rings, each of the speed `−0.45 − 0.8 r` and the radius `10 + 5 r`.
- Its run (`0x7C4B40`): its clock and its turn a radian a second; it never ends.
- Its draw (`0x7C4C10`): the model at 0.35 times its size, 140 over its point, turned by its turn, drawn twice by `0x40D310` in `FX_MULTITEXBASE06` (gold veins) of the grey 128, added whole, unlit, its depth tested and not written, its texture's coordinates moved by `(sin 0.285t, cos 0.193t)` and then by `(sin 0.063t, cos 0.143t)`; then the twenty rings 145 over its point, each a strip of nine points, an arc of 160° of 1.2 times its radius at the height `2(k − 10)`, turning at its speed times π a second, 3 to each side across its way and the view's `(0, −2, −1)`, of `fx_demonform_demon` (a soft streak with a bright head) in (100, 75, 0), added whole, culling off; then a glow of `PARTICLE_GLOW03` of the half side 100 and (94, 71, 0) at 145, its depth test off.
  The texture's rates are the floats 0.285 at `0x898DC0`, 0.193 at `0x898DBC`, 0.063 at `0x8990F0` and 0.143 at `0x8990EC` (`0x7C4C47`–`0x7C4CBB`).
  A ring's side at a point is the way to the next point crossed with the view's `(0, −2, −1)` (the floats `0x89094C` and `0x89074C`), normalised, and none where its length is below `0x890D70` (`0x7C4F25`–`0x7C4FBB`).
- So over each lock a see-through golden sign turns, its veins shimmering as its two copies slide, wrapped in twenty arcs of gold light swirling about it, in a large dim amber glow.

**The glyphs' fire (1179).**
- Its start (`0x7C58C0`): `fire-glyph.grn`; one layer, the life −150 a second; one block, the size 20 ± 5, still, within (25, 25, 45) of 128 over its point, one every 0.015 s times the detail's factor; its ramp from black to (32, 3, 0) over 40 entries, to (32, 11, 1) over 160 and to black over 56, its alpha 0.
- Its run (`0x7C5600`): its turn a radian a second; its glows aged and emitted; it never ends of itself.
- Its draw (`0x7C5680`): the model at 0.16 times its size, 130 over its point, turned, drawn twice added whole, in `FX_MULTITEXBASE03` (red veins) white and in `FX_MULTITEXBASE06` of the grey 128, both textures sliding as the glyph's; then its glows, camera-facing billboards of `PARTICLE_GLOW03` (the flags `0x19`), added whole in the ramp's colour.
- So a see-through red sign with gold veins turns 130 over its point in a faint orange-red cloud.

## Shaddar's slaves

**Confirmed** by code unless marked; the slaves' look and the mark **seen** (docs/re/evidence/effects.md, "Shaddar's slaves in the finale's hall").

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The pentagram | 920 `FX_SHADDAR_PENTA` | `cParticleSystem_shaddar_penta` (`0x898998`) | `0x7A9ED0`, `0x7AA140`, `0x7A9F60`, `0x7A9F80` |
| A slave | 921 `FX_SHADDAR_SLAVE` | `cParticleSystem_shaddar_slave` (`0x8989B8`) | `0x7AA250`, `0x7AA6F0`, `0x7AA330`, `0x7AA4B0` |

The set-up's cases `0x5A25E6` and `0x5A261C` make them of 400 particles each; neither type is persistent, their sound profiles are 0 and neither starts a sound.
`CreateObj` gives them the kinds `0x80` and `0x81`, the record's point at the height 0 and no caster nor target.

The scripts:
- the pentagram: the `Enter` of the sector 98,22 makes one at the cell 6303,1437, in every tree.
- the slaves: `steve_test` makes thirteen at the pentagram's point and offsets of it within some 22 units, four points doubled, in the nine classic trees; the death function of the seven priestesses about the pentagram (the type 311, group 81, quest 81) calls it once the group is dead, so the slaves come once, at the last priestess's death.
  No script names, signals or takes them away.

**The pentagram (920).**
Its start sets a block of golden sparks, but its run only counts its clock and its draw is empty: it shows and does nothing, an invisible marker (the block reads as a leftover, **hypothesis**).

**A slave (921).**
- Its event's case (`0x5A4E53`): the object's bits `0x04` and `0x10`; its heading `(2r₂ − 1, 2r₁ − 1)` normalised and its turn `0.1 + 0.4 r₃` radians a second, `r` rolls of `rand()/32767`; its system at the event's point, following nothing.
- Its constructor: `PARTICLE_LINE01`; a Direct3D light (1, 0.8, 0.7) of the priority 1 at its place ("The systems' Direct3D lights").
- Its start (`0x7AA6F0`): one layer, the life −200 and the size −25 a second; one block, the size 30 ± 7, any angle, 40 over its place ± 1, no velocity, one every 0.0066 s times the detail's factor; two ramps, orange from (254, 96, 1) and red from (254, 1, 1), each fading in over 76 entries, dimming over 66 and fading to a grey nothing over 114; its flags `0x8002` (the wandering), its speed `⌊shaddar_slave_speed⌋` (`Balance.bin` 85).
- Its run (`0x7AA330`): its flash falls by the time and at its end sets the orange ramp again; the block's size `30·(2f + 1)` by the flash `f`; its rays aged and, unless it fades, emitted; then its signal, the last written in a frame: `2` fades it out (no more rays, it stands, it ends as they die), `8` sets the flash to 0.5 s, `0x10` turns it from orange and wandering at 85 to red and homing (`0x10002`) at `⌊3 · 85⌋` = 255, or back.
- Its draw (`0x7AA4B0`): its light to its place; each ray a camera-facing streak standing on its foot (the billboards' flags `0x8D`, the factor 0.125), `0.25·s` wide and `2·s` long outward at its angle, its texture's bright end at the foot, in its ramp's colour by its alpha, added, depth tested and not written, untinted by the night.
- So a slave is a star of some 190 orange rays up to 74 long, each shrinking over 1.2 s, about a point 40 over its place; a hero's touch makes its new rays twice as long for half a second, and hunting it turns red.

**Its flight** (the object's update, `0x5A6680`).
- Wandering (`0x5A8885`, the butterflies' code): it moves by its speed along its heading in the effects' frame ("Their flight"), its heading turns by its turn, it gathers its touches and acts on them, and where its new cell is of a low nibble that stops it (3 and 5 to 10, `0x636D70`) or may not be walked on unless an arrow flies over it (`0x636D20`), it goes back, its heading reversed and its turn `0.2 r`; so it flies over the lava and the pentagram.
  Its height stays its record's, the plane of the height 0.
- Homing (`0x5A7DD0`, the lost souls' code): a target that is no longer a living creature is dropped; without one it takes the nearest living creature of any side on its floor within a squared 100,000 of its place (some 316 units, `0x600570`), and without that it fades.
  It steers its heading toward the target at most 3 radians a second, flies level, gathers its touches and acts on them, and on a cell that may not be walked on, unless an arrow flies over it, it fades.
  It keeps its target's stamp at `+0x64`, the byte `+0x38` of the object that the target's id names, as `0x5FE8D0` gives it (0 for an id that names none), taken with the target (`0x5A7ED3`).
  At each update with a target, a stamp that differs, its target's object destroyed or its id another object's, ends the system at once (`0x7CBA10` of its system with 1, `0x5A7E16`–`0x5A7E29`; "Each frame") and drops the target.
  One that matches keeps the target while it is a living creature whose neck or root `0x44CBB0` finds.
  So a hunting slave whose prey leaves the world vanishes with its rays, where one whose prey dies takes the nearest; the same holds for every flight of the flag `0x10000` (`0x5A7DBF`), the homing fires 910 and 1164 among them.
- Its touches (`0x5AB490`): every living creature on its floor, the hero, its followers and Shaddar alike, nearer its place than the sum of its size and the creature's (`0x5FF7C0`: `dx² + dy² < (s₁ + s₂)²` on the objects' whole places, each `items.pak +0x14`, 50 where 0, `0x428CE0`).
  The slave's own 0 counts 50, and the heroes' and Shaddar's (the type 700) 0 count 50, so that a touch reaches 100 from a hero or Shaddar (**confirmed** by the code and by `items.pak`, which gives 0 to the heroes, to 700 and to 921).
- Its acts (`0x5ABD80`, the case `0x399`):
  - wandering, while its touches' cooldown is out: a player's hero (an id up to 16) takes the effect 32 for 5 s, one alone, a touch renewing its seconds, and the slave flashes; Shaddar (the type 700) turns it to homing on the local hero (`0x603E30`);
  - homing: each creature but Shaddar takes an event of `0x51CB00` from nobody of the damages `⌊shaddar_slave_dmg_ph⌋`, `_fi`, `_ma` and `_po` (100 each in `Balance.bin`; `0x5AF593`–`0x5AF5F2`, the floats `_ph` at `0xAD4DF8`, `_ma` at `0xAD4DFC`, `_fi` at `0xAD4E00` and `_po` at `0xAD4E04`, each truncated to its kind's word), and the slave turns back to wandering, its target dropped, its cooldown 1 s.
- So a wandering slave marks the hero who touches it; one that reaches Shaddar turns red and hunts the hero at three times its speed, strikes the first creature but Shaddar in its way for up to 400 before its resistances, and wanders again.
  As one signal stands a frame, a hero and Shaddar touched in one frame give the flash or the turn by their order; a flash's end sets the orange ramp on a homing slave too, whose next strike turns it red and homing again with no target, so that it takes the nearest creature.
- It ends by its signal 2, fading; at once by its target's stamp (the homing above); at once by a move that fails; or with its object as its sector stops being active; the scripts never make the slaves again.
  A move (`0x5AA330`, after each wandering and homing step, `0x5A8959` and `0x5A853E`) takes the system's place into the world's units, truncated; where both are above 0 it takes the object out of its cell's chain (`0x5FC8B0`) and puts it into the new place's (`0x5FCCB0`).
  Where that place lies in no sector (`sdk_SECTOR_RESOLVE`) or the object cannot be put there, the move writes 1 to the system's word `+0x74`: the tick then destroys the system and its object, with no fade ("Each frame").
  The move's test of the ground, which ends a system of the flag 1 whose height lies at or under the ground's (`0x636310`), takes no slave, whose flags (`0x8002`, `0x10002`) lack it.

**The effect 32, Shaddar's ward and the mark.**
- The effect 32 sets the creature's `+0x1F4` bit `0x40000000` while it holds (`0x582D50` at `0x5847B8`, `0x587AA8`) and changes no stat.
- The strike's resolution (`0x56B130` at `0x56DAD2`) takes a strike's whole damage away where the defender is of the type 700 and the attacker is nobody or lacks the bit, after the player's cap and the rounding (docs/re/fight.md, "A strike's resolution"); the later steps scale the damage, so it stays 0.
  So only a hero who touched a slave in the last 5 s harms Shaddar, with its weapons, arts and spells alike; its followers never can, nor anything from nobody.
- The model's draw (`cCreature_render` at `0x599FCE`) draws over a creature of the bit the emblem `FX_SACREDLOGO` (`0x40A690` of the style 0): one upright square from 15 to each side and from 12 to 42 over its `Bip01 Head`, turned about the upright by the real clock's milliseconds modulo 65,536 over 512 radians (a turn in some 3.2 s), white, added whole, unlit, two-sided, depth tested and not written.
  Its turn is `0x653790`'s in the models' frame, its side's `x` toward `−y` as the clock grows (`0x40A8BD`, **confirmed** by code; "The turns about the upright and the quads' sides").
  **Seen** (docs/re/evidence/effects.md, "Shaddar's slaves in the finale's hall"): the Seraphim touched by a slave in the finale's hall wore the spinning cyan emblem over her head, and her strikes then harmed Shaddar, who took none before.

## The zhadum

**Confirmed** by code unless marked otherwise, **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The zhadum | 1165 `FX_ZHADUM` | `cParticleSystem_zhadum` (`0x89904C`) | `0x7C2E50`, `0x7C3000`, `0x7C2EE0`, `0x7C2F90` |

The `Enter` of the sector 91,35 makes one in every tree at the cell 5871,2267, its point raised by the record's `0x7E` of 36; the start lays a sword (the item 1779) three cells from it, in a dark cave strewn with skeletons, under the eye of a great black tentacled shape of the world's statics, which the zhadum's point lies in.
Its `items.pak` record gives it the size 1,000 (`+0x14`) and no sound profile.

- Its constructor: `particle_glow01`, never drawn; no Direct3D light; its start (`0x7C3000`): its clock, its hold and its fade 0, its system flags `0x400` (the targets and the hits), no particle.
- Its run (`0x7C2EE0`): the signal 8 sets its hold to 1; a hold above 0 falls by the time, and below 0 it is 0 and the fade 1; a fade above 0 falls by 1.5 a second to 0.
- Its draw (`0x7C2F90`): a glow (`0x762E10` of the style 0, `PARTICLE_FLARE02`, `ONE`, `ONE`) at its place, of a half side of 60, grey `⌊255·b⌋`, `b` 1 while it holds and its fade after, depth tested; so it shows nothing until it strikes, then a white flare for a second fading over two thirds of one.
- Its targets (`0x5AB490` with no caster, `0x5FF7C0`): every living creature on its floor within its size and the creature's (`items.pak +0x14`, 50 for 0) of its place, of any side, the hero among them.
- Its hit (`0x5ABD80`, the case `0x48D`), while its cooldown `+0x11C` is 0: the cooldown 1 s; one of its targets at random (`0x443B20(0, n − 1)`); the beam (`0x604030`, the variant 5, "The laser beams") from its place toward the target's neck, else its root (`0x44CBB0`), the way normalised in three dimensions (`0x529660` at `0x5B2166`) and taken 500 on (`0x5B216B`) in the frame that `0x623AD0` takes with its flag 1, four times the effects' frame ("Their flight"), so 2,000 of that frame: some 2,710 to 2,860 of the world's units by the direction, the neck far nearer; its signal 8; and the target's health (its stats' `+0x130`) 0 and its AI's state 9, dead, with its sub-state 0 (`0x5B2285`…`0x5B22BD`).
  No strike, no damage's number, no killer: the target dies outright, the hero too, whom the driver's `god` does not save (**seen**: she fell and rose at her home, docs/re/evidence/effects.md, "The zhadum's beams at the sword"), and drops nothing (**hypothesis**: no death's event).
- **Seen** (docs/re/evidence/effects.md, "The zhadum's beams at the sword"): the Seraphim teleported 13 cells south of it was struck by a purple streaming beam from its point through her chest and some 2,800 units on, its end `wp(315508,124461)`; west of it, north of it and south-east of it the ends lay 2,859, 2,846 and 2,713 away along her directions; the creatures made beside it out of the view died alike, their three beams aimed at the world's origin, as a creature whose model is not drawn has no bones to aim at (**hypothesis**).
- So the sword lies in a death trap: whoever comes within some 20 cells of the zhadum dies within a second, a purple beam flashing from the tentacled shape's eye.

**Seen**: a beam from the shape's eye eastward to the cave's wall (docs/re/evidence/effects.md, "The zhadum's beams at the sword").

## The terror sprinters' aura

**Confirmed** by code unless marked otherwise, **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The aura of the spell 72 | 1167 `FX_TERRORSPRINTER` | `cParticleSystem_terrorsprinter` (`0x898FA4`) | `0x7C1050`, `0x7C1390`, `0x7C1120`, `0x7C11C0` |

The mage's spell 72 makes one at the mage, its variant 0, and the aura gives each terror sprinter it reaches a copy of its own, of another variant (docs/re/arts.md, "The creatures' own spells").
- Its constructor: `Fx_circle03` (`+0x20B0`) and twenty runes (`+0x20B4`), each `fx_terrorsp_rune<n>` of `n = rand() % 5 + 1`.
- Its start (`0x7C1390`): its clock and its fade 0, its phase 0, the variant from the event's `+0x38`: the mage's (0) of 8 s, a purple Direct3D light (1, 0.1, 1) of the priority 1 (`0x7C1474`–`0x7C14BC`), the effect 35 to the mage and the system flags `0x2200`; a copy (any other) of the spell's value 0 at its level in seconds, the effect 3 of 4.0 and the record's effects to its sprinter (the action 6), the flags `0x200`; both follow their bearer.
- Its run (`0x7C1120`): its clock grows; its fade rises by 2 a second, and past 1 it is 1 and the phase 1; past its seconds the phase 2, where the fade falls by 2 a second, and below 0 it ends.
- Its draw (`0x7C11C0`): the mage's moves its light to its place; then a flat quad (`0x7631E0`, `ONE`, `ONE`) of `Fx_circle03` at its place, of the half side 40 for the mage's and 25 for a copy, turned by `−3.2·t` radians, `t` its clock, in `(⌊k·f⌋, ⌊k′·f⌋, ⌊k·f⌋)`, `f` its fade, `k` 120 and `k′` 20 for the mage's, 70 and 10 for a copy; then a ring of its twenty runes (`0x7638E0`, "The tentacles"), black and laid over by their alpha, unturned, from `34 − 4f` to `34 + 4f` for the mage's and from `21 − 2.5f` to `21 + 2.5f` for a copy.
- So the mage stands in a purple glowing circle crowned by a band of black runes, lit purple, for 8 s; each sprinter it reaches wears a smaller, dimmer one for the copy's seconds; each grows in over half a second and shrinks away over half a second.
- **Seen** (docs/re/evidence/effects.md, "The terror sprinters' aura beside the game's"): the mage's purple circle with its band of black runes about its feet, its legs lit purple.

**Seen**: the sprinters' smaller circles hidden under their models (docs/re/evidence/effects.md, "The terror sprinters' aura beside the game's").

## The big demon's illusion

**Confirmed** by code unless marked otherwise, in Sacred.exe, in the installation's `granny.dll` and in the scripts and the models; **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The illusion of side quest 402 | 917 `FX_BIG_DEMON_ILLUSION` | `cParticleSystem_big_demon_illusion` (`0x898928`) | `0x7A8550`, `0x7A8A40`, `0x7A8780`, `0x7A87B0` |

- **Who makes it**: side quest 402's function `take402` alone, once in each of the eleven trees that hold the quest (the eight classes' of the Ancaria campaign, `netscript`, `netscriptcamp` and `addon-netscript`).
  Region 4's start binds the function to a click on the quest's object 6029 at the cell (2142, 2928) (a `MouseEvent`); under its test of the quest's variable, whose bit 2 it then sets, so once, the function gives the hero that object, sets a timer of 5 of the game's minutes (`SetTimer`) at which the quest's creatures rise about the place, and makes the 917 by `CreateObj` at the world point (114732, 156875) with the tag `0x7E` 0 and no heading.
  So `CreateObj` sends it the FX event `0x7D` with the variant 0 ("Who makes them" above), which the handler takes as the kind 7 (`0x5A5AE2`): the system stands at the event's point, the script's point in the models' frame at the height 0, in the sector 33,45 at the cell (2137.9, 2923.2), some six cells from the object taken, and follows nothing.
  **Seen**: docs/re/evidence/effects.md, "The big demon's illusion's taking and its place".
- **Its constructor** (`0x7A8550`): `BIG_DEMON_TEX_FX` (`+0x20AC`) and the model `big_demon.grn` (`+0x20B0`) with its clip of the slot 154 (`0x9A`), `BDMN_CAST_MAGIC01` of 8.97 s, as a controlled animation (`0x4040D0`, `GrannyAddControlledAnimation`, the control at `+0x20C0`); it sets the control's parameter 3 to 1.0 and its parameter 2 to 0.5 (`GrannySetAnimationParameter`), and takes its life `T` (`+0x20A4`) as the control's parameter 1 less its parameter 0 (`GrannyGetAnimationParameter`); it makes no Direct3D light.
  The objects' factory allocates its `0x20CC` bytes (`0x5A254A`, the runtime's `new`, `0x849842`) and constructs it with one particle as the object 917 is made (`0x5A0C50` in `cObjectFX`'s constructor `0x5A0A10`).
  **Seen** (docs/re/evidence/effects.md, "The big demon's illusion taken nine times"): `T` is 17.933334 in every life seen.
- **Whether it lives**: the byte `+0x20A8` of its system says that it is alive (its virtual `+0x0C`, `0x7C7A40`, which the manager's `0x7CB9C0` asks), and its run alone writes it, 0 at its end: the systems' constructor (`0x7616F0`), its own and its start leave it as the heap's block held it, where the summoning's start beside it (`0x7A92E0`) sets its own (`+0x20A0`) to 1.
  The object's first draw (`0x5A9C50`), in the frame of its making, asks it before anything else: at 0 it ends the system and the object at once (`0x7CB960`, `sdk_DESTROY`), before any run or draw of the system, and at anything else the ghost lives until its run clears the byte.
  So whether the ghost shows is a matter of the memory's leftovers: a defect of the original.
  **Seen**: docs/re/evidence/effects.md, "The big demon's illusion's start bytes and its lives".
- **Granny's parameters**, read in `granny.dll` at its image base `0x10000000` (the exports `_GrannySetAnimationParameter@24` and `_GrannyGetAnimationParameter@20` into `0x10033460` and `0x100332C0`, the control's constructor `0x10001880`, its clip's time `0x10001920`): a control holds its start on Granny's clock (the parameter 0, a double at `+0x18`), its speed (the parameter 2, `+0x20`, 1.0 as made) and its loops (the parameter 3, `+0x28`, 1.0 as made); the parameter 1, its end, is held nowhere but worked out at each asking, the start plus the clip's length over the speed times the loops (`0x10001480`).
  A controlled animation starts at Granny's clock as it is added (`0x10032916`), and the game advances that clock by each frame's time below a second (`0x401920`, `GrannyAdvanceTime`) while the first byte of its own clock's object (`0x6413E0`) is clear: while it is not paused, and by the time that the systems' runs take (**seen** in the illusion's poses, docs/re/evidence/effects.md, "The big demon's illusion taken nine times").
  The clip's time is the clock less the start, times the speed; with the loops exactly 1.0 it is never wrapped, and past the clip's length it stays at the length, the clip's last pose (`0x10001797`); with any other count it wraps by the clip's length while it is below that count of lengths, so the largest float loops for ever.
  Setting the speed moves the start so that the clip's time at that moment stays what it was (`0x1003350E`); setting the end moves the start by the difference (`0x10001560`).
  So the hell disk's, the shields', the berserk's and the hit class 862's controls of the parameter 3 at the largest float loop for ever, and their parameter 2 is their speed.
- So the illusion's clip plays once from its beginning at half its own speed, with no `GameSpeed` in it (the creatures' clips take `GameSpeed · f` through `0x413610`, docs/re/movement.md), and `T` is twice the clip's length, 17.93 s, whatever the speed's setting did to the start.
  **Seen**: docs/re/evidence/effects.md, "The big demon's illusion's poses by its clock".
- **Its start** (`0x7A8A40`): its clock 0, a world light of 200 (`+0x9C`), no system flags.
  The world light is an entry of the frame's table of lights, a place and a radius with no colour of its own (docs/re/daynight.md, "The light"): by night or in a dungeon it raises the light's level within 200 of the object's place, the same at every frame of its life, not fading with the ghost.
  **Seen**: docs/re/evidence/effects.md, "The big demon's illusion's world light by night".
- **Its run** (`0x7A8780`): its clock grows by the frame's time, and once it reaches `T` it ends.
  **Seen**: docs/re/evidence/effects.md, "The big demon's illusion's clock under the pause".
- **Its draw** (`0x7A87B0`): a matrix of a turn about the vertical by 5π/4 (`0x653790`) moved to its place, which it hands to the models' renderer for this draw alone (`0x4021D0`); the model drawn only by `0x40D310` in `BIG_DEMON_TEX_FX`: depth tested and not written, culled as the models are, unlit, linear, added whole (`ONE`, `ONE`), every vertex of the grey `⌊255·min(1, 3·sin(π·t/T))⌋`, `t` its clock.
  `0x653790`'s rows are `(cos, −sin, 0)` and `(sin, cos, 0)`, so the model's `x`, a creature's front (docs/re/drawing.md, "The models' turn"), goes to `(−0.71, 0.71, 0)` of the models' frame: the ghost faces the screen's left and a little down, 24° below the level, as a creature of the heading 156° does (a heading is an angle on the screen, and the view shows a unit 1.92 pixels across and 0.86 toward the viewer), within 3° of the grid's `y`.
  **Seen**: docs/re/evidence/effects.md, "The big demon's illusion's matrix, grey and turn".
- **The device at its draw** (**seen**, docs/re/evidence/effects.md, "The big demon's illusion's device probed"): dgVoodoo2's Direct3D 7 device asked for its states, its stages, its transforms and its textures at `0x40D517`, where `0x40D310` begins to push the arguments of its one `DrawIndexedPrimitiveStrided` (the device's `+0x78`), at the frames 1, 2, 60, 300, 540, 541 and 800 of two lives, every answer the same at each of the fourteen.
  `0x40D310` draws the whole model in one call a frame: one mesh of 2,549 vertices and 2,954 triangles, a list of triangles of the vertex format `0x142` (a position, a diffuse colour, one set of texture coordinates), its positions posed already, its diffuse one colour for every vertex (a stride of 0), the grey in its red, green and blue over an alpha of 0 (`0x00020202` at the first frame, `0x00858585` at 1.0 s, `0x00FFFFFF` at 5, 9 and 13.4 s).
  The states: the depth test on with `LESSEQUAL`, the depth write off; the alpha blending on, its source and its destination `ONE`; the alpha test off (its reference 64 and `GREATER` left set); the faces of counter-clockwise corners culled; the lighting, the fog, the specular, the dither, the stencil and the colour key off; the shading Gouraud's; the world matrix the one handed on (`0x4021D0`); the engine's state word (`[[0xCD7A7C]+4]`) `0x3E1F`.
  The texture stage 0 modulates the texture by the diffuse, for the colour and for the alpha alike (`COLOROP` and `ALPHAOP` `MODULATE`, the first argument `TEXTURE`, the second `DIFFUSE`), by the coordinate set 0 with no texture transform (`TEXTURETRANSFORMFLAGS` `DISABLE`; the stage's matrix holds another draw's leftover offset, 0.27 along both axes in one life and 1.18 in the other, which nothing applies), wrapped, its magnifying and its minifying filter linear and its mip filter none.
  The stage 1 is off (`COLOROP` `DISABLE`), a 256 by 256 texture of an earlier draw still bound to it.
  The texture bound to the stage 0 is `texture.pak`'s record 7961 `BIG_DEMON_TEX_FX.TGA` itself, the one record of that name: a managed surface of 512 by 256 in 16 bits (`A4R4G4B4`) with no mip levels, whose texels, locked and read, are the record's own, each of the 131,072; every alpha is full, 12.5 in 100 of the texels are lit at all, their mean (77, 39, 11) of 255, and 11 texels in all are full in red.
  The texture coordinates handed to the device are the `BIG_DEMON` model's first set, its only one: the three pairs of each of the 2,954 triangles equal bit for bit, the first two corners swapped as Granny's transform of the mirrored model turns the winding (docs/02 §4.5).
  So each frame takes the texels' own values times the grey, added once, at the texture's one level by the model's own coordinates: no stage, alpha, transform or smaller level thins or dims the veins, which are as thin and as orange in the texture itself.
  The stage's linear filter mixes the texels' stored values, which Direct3D 7 has no state to decode (docs/re/drawing.md, "Blending").
  **Seen**: over the still net of its hooves the ghost adds the light of its mesh with its texture filtered by the stored values, within 3 in 100 on the mean, where its texture filtered by the texels' light would add 7 to 14 in 100 more over the net's upper part, where the veins are thinnest (docs/re/evidence/effects.md, "The big demon's illusion beside the game's, its mesh drawn once").
- So a ghost of a big demon in its effect's texture grows in over 1.94 s (the sine reaches a third at 0.108 of `T`), casts once at half speed and fades away over its last 1.94 s, 17.93 s in all, where it lives at all.
- **Seen**: docs/re/evidence/effects.md, "The big demon's illusion's look by day and by night".

## The Daemon's forms

**Confirmed** by code unless marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The Daemon's forms 1097 to 1100 | 1014 `FX_DEMONFORM` | `cParticleSystem_demonform` (`0x898BEC`) | `0x7B1D50`, `0x7B27D0`, `0x7B20F0`, `0x7B2230` |

The Daemon's executor makes the object 1014 at the form's bearer as the form takes hold (`0x51A47B`), its FX event `0x8F` with the variant 3 for 1097 (physical, white), 2 for 1098 (fire, orange), 1 for 1099 (poison, green) and 0 for 1100 (energy, pale blue), and the form's seconds `min(44 + L, 180)` (the event's `+0x48`); its case (`0x5A56D2`) follows the bearer at her head (the bone 20, `Bip01 Head`), the system flag `0x200` putting it there at each frame, its orientation the head bone's.
Set 55's ten pieces make one too (`0x563CC2`), of the variant 3 and the seconds 1,000,000, at each update of the bearer's that finds no effect keyed by `0x4321`; its effect keyed by 1097 keeps its id, and the take-off of that key ends it (docs/re/sets.md, "Set 55's form").
**Seen**: the set's 1014 is the cast 1097's white crest over the Daemon's head with its white ribbons about her (docs/re/evidence/sets.md, "Set 55's form on a Daemon").
- Its constructor (1 particle, never emitted) loads seven ray bursts, each `fx_punk_1` to `3` at random, the streak `fx_demonform_demon`, and its flares' `PARTICLE_FLARE04`; a Direct3D light (`fx_lights`'s table).
- Its start: its colour by its variant, (116, 190, 255), (107, 255, 128), (255, 170, 101) or white, and its light's (0.5, 0.7, 1), (0.4, 1, 0.5), (1, 0.7, 0.4) or (1, 1, 1); its growth 0; its flags `0x200`, no world light; `DEMON_CAST` (2122) once.
- Its run (`0x7B20F0`): its growth by 0.5 a second to 1; three rings of nine points about its place, the point `i` of the ring `r` at `R·(cos φ, sin φ, E + D·sin(C·φ))`, `R = H + G·sin(F·φ)`, `φ = π·(A·t − i·B/9)`, of the figures (A, B, C, D, E, F, G, H) (2, 0.6, 0.35463, 1.2, −0.7, 1.463, 7, 18), (1.7, 0.5, 0.6351, 1.1, −0.9, 1.946, 5, 16) and (1.5, 0.65, 0.2755, 1.05, −0.78, 1.102, 5.8, 17): each ring a comet's tail along its head's path, turning once a second or so, 11 to 25 about the head and from 12 over it to some 45 under it; its light at the first ring's head; past its seconds it goes at once, and with its form (the effect 60's end, docs/re/arts.md).
- Its draw, untinted by the night: seven squares of the ray bursts added whole (`ONE`, `ONE`), each of a half side `13·g·(1.5 + 0.5·sin(t + 0.8k))` in the plane of the head bone's `x` and `y`, fanned by `(k − 3)/17` about the world's upright, 8 over the head (below), its colour its light's times `0.2 + 0.3·(1 + sin(2.4t + 1.5k))`; three ribbons of `fx_demonform_demon` added whole along the rings, each point's edges 3 either side across its way and the line of sight (0, −2, −1), its texture's `v` from the head to the tail; three flares of the style 8 of a half side of 8 at the rings' heads, in its colour.
  The draw (`0x7B2230`) reads its numbers from pooled floats: 13 (`0x897814`), 1.5 (`0x8909A8`), 0.5 (`0x890670`), 0.8 (`0x890820`), 2.4 (`0x898C0C`), 0.2 (`0x8907D8`), 0.3 (`0x8907E4`), the lift and the flares' 8 (`0x890918`), the ribbons' 3 (`0x890768`), the sight's −2 and −1 (`0x89074C`, `0x89094C`).
- **The crest's squares** (**confirmed** by code, **seen** where marked):
  - Each square `k` (0 to 6) is a strip of four corners `(±h, ±h, 0)` in its own frame, `h` the half side above on both axes alike (the draw writes it over the constructor's `±15` at each frame), its texture's `u` 0 at `−x` and 1 at `+x` and its `v` 0 at `+y` and 1 at `−y` (`0x7B1D50`), the `k`-th of the seven bursts its texture.
  - The squares' states (`0x643430`, before the first): the depth test on and its write off (`1` on, `0x100` off), unlit (`0x20` off), no culling (`2` off), so that a square shows from either side, and added whole (`4`, `8` and `0x10` on).
  - Its world matrix (`0x7B24B6`) is the system's turn `T` (`+0x14` … `+0x34`, three rows) times a turn `Z` by `−a` about the models' frame's `z`, `a = (k − 3)/17` (`+0x20B0`, −0.176 to 0.176): `0x653790` makes `Z` of the rows `(cos a, −sin a, 0)`, `(sin a, cos a, 0)`, `(0, 0, 1)`, and `0x653B30` multiplies `T` on its left, so that a corner `l` lies at `l·T·Z + p`.
  - Its place `p` (the matrix's fourth row) is the system's place `+0x08` … `+0x10` with 8 added to its `z`: the lift goes up the world's upright, not along a bone's axis, and comes after the turns, so that each square turns about the upright through its own middle, 8 over the head bone's point.
  - The system's turn is the head bone's, taken anew at each frame: the flag `0x200`'s branch of `0x5A9C50` takes it from `0x44CDF0`, Granny's bone state of the flags 2, into `0x7CBB50`.
    `granny.dll` makes that state's 3 × 3 from the bone's turn in the world, a quaternion (`_GrannyGetBoneState@20` at `0x1002C6B0`, `0x10035210`, `0x10037D40`), and hands it over transposed while its preference `+0x244` holds its default 1 (`0x1003694E`), which only `_GrannySetPreference@12` (`0x1002D570`) changes and the client does not import: so `T`'s rows are the bone's own axes `x`, `y` and `z` in the models' frame, a rotation of rows of length 1, and no scale of the model or the bone reaches the squares; the draw normalises nothing.
  - So each square lies in the plane of the head bone's `x` and `y`, its normal the bone's `z`, the burst's left edge towards the bone's `−x` and its top towards the bone's `+y`, and the seven fan out by ±10° about the world's upright.
  - The client mirrors the files' `y` as it loads the models (`GrannyTransformModel` with the diagonal `(s, −s, s)`, docs/02 §4.1), so that a bone's `y` in the models' frame is the file's `−y`.
    The halo of 806 takes its offset in those axes ("The burning light and the holy conversion"), and the dragon's breath leaves along the bone's `−y`, the file's `+y` ("The dragons' fire"): the two say the same.
  - In the Daemon's bind pose her `Bip01 Head`'s `x` in the models' frame runs up the head, its `y` backward and its `z` to her side (**confirmed** by the data of `DAEMONIA.GRN`, docs/02 §4.5).
    So the crest stands upright in the middle plane of her head from front to back: each burst's rays, which fill five eighths of a turn of its picture from its left round its top to below its right, run from straight down the head round behind it and over the crown to forward and up, and leave the rest, below and before the middle, over her face, empty; it is a narrow upright spike seen from the front or from behind, and a wide burst over and behind her head seen from the side.
  - **Seen**: `T`'s rows were of length 1, the first some 6° off the models' `z`, up; as she stood facing the screen's left, the second (0.98, 0.19, 0.10), toward the screen's right, behind her head, and the third (−0.18, 0.98, −0.03), toward the viewer (docs/re/evidence/effects.md, "The Daemon's crest probed").
    **Seen**: the crest showed from behind as a narrow upright spike, and from the side as a wide burst over and behind her head, none before her face (docs/re/evidence/effects.md, "The Daemon's crest probed").
- So three comets of the form's colour whirl about the Daemon's head and chest, each led by a flare, and a crest of rays in its colour grows over her head over 2 s, pulsing, as long as the form holds.

**Seen**: in the Daemon's fire and energy forms, the comets whirling in their colour about her head and chest, her crest of rays over her head (docs/re/evidence/effects.md, "The Daemon's forms beside the game's").
The tongues of flame about her hands in the original's frames are her form's casts' sights ("The casts' sights"), not the crest.

## The casts' sights

**Confirmed** by code unless marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A cast's sight | 791 `FX_CAST_SPELL` | `cParticleSystem_castSpell` (`0x897BE8`) | `0x776AB0`, `0x7773D0`, `0x776BB0`, `0x776CA0` |

The spells' cast (`0x51E110`, its table `0x521C34` by the spell) makes them for the spells that it names, the Daemon's executor (`0x51B46E`) for 1101 to 1103 and her forms, and the scripts' queued `Partikel` of `n0` −2; each its own object at the caster's place, its FX event 23 (`0x5A496E`) following the caster at its bone (`+0x38`: 21 `Bip01 L Finger3`, 22 `Bip01 R Finger3`, 0 the root, 36 and 37 the feet), its style at the event's `+0x3C`, its clock's rate at the point's `x` (the caster's casts' speed over 100 for the cast, 1 for the Daemon's arts); no seconds.
- Its constructor (300 particles) loads `PARTICLE_GLOW03`, `GLOW01`, `SPARK06`, `SPARK08`, `LINE01` (never drawn) and `Fx_twirl_rays`; no light of either kind.
- Its start: its style, 13 instead where the handler marks the system's `+0xA9` (a caster above the id 16 not found, or the event's `+0x28` not 1.0), so that a creature's casts take the style 13, as the cast writes the point's `x` alone.
  **Seen**: Anducar's demon's fire bolt's sights drawn of the style 13, their `+0xA9` 2 (docs/re/evidence/effects.md, "Anducar's demon's cast sights probed").
  Its flags `0x200` (`0x40` for the style 22), so that it stands at its bone each frame and leaves its particles where they are born; by its style one layer, one block and one ramp:
  - the clock's times from which and to which it shows: 0 1.0–4.0, 1 0.7–2.3, 2 0.5–1.2, 3 0.5–2.0, 4 0.3–3.5, 5 1.0–2.9, 6 0.7–2.9, 7 2.0–3.5, 8 and 24 4.2–8.0, 9 and 12 0.1–1.0, 10 0.5–2.3, 11 1.0–2.9, 13 0.5–2.5, 14 to 16 0.2–1.7, 17 to 20 0.2–2.8, 21 0.7–1.7, 22 1.8–10;
  - its particles: 0 and 1 the life −300 and the size +2, the size 8 drifting by 5 within 2, one every 0.02 s, magenta (0) or blue (1) ramps to black; 2 and 3 the life −150 and −200, rising (−10), the size 4 within 2, every 0.005 s; 4 the life −100, the size 2.5, every 0.015 s, green; 5 to 8 and 24 their own colours about 0x808080, 0x5050E0, 0x505050 and 0x505080 by a channel's spread, dying as they shrink; 9 and 12 the orange (255, 175, 47) or pale cyan (143, 252, 244) glows of a size 10 within 1 shrinking by 16, living 0.36 s, one every 0.045 s; 11 turned sparks of a five-key ramp from green to orange to black to white; 14 and 15 orange and green sparks of the size 10 ± 3 and 7 ± 2, the life −80 and the size −7; 16 dark puffs laid over by their alpha;
  - its particles of 17 to 21: 17 to 20 rising sparks (the buoyancy −10 ± 2) of the size 4 ± 2, the life −60 and the size −1.5, green, orange, pale blue and grey-white; 21 pale blue sparks of the size 4 ± 2 that do not rise (the buoyancy 0), the life −200 and the size −1.5;
  - the angles: the blocks of 11, 14, 15 and 17 to 21 roll each particle's angle π ± π, by which only 11's draw turns its quads (the flags `0x1D`; the others' `0x19` lack the turn `0x04`, `0x776D04`), so that 14, 15 and 17 to 21 are drawn unturned;
  - the intervals times 1.5 and 2.2 at the detail levels 1 and 0; the styles 5, 6 and 7 hold their three written out (0.02, 0.03, 0.044; 0.035, 0.0525, 0.077; 0.1, 0.15, 0.22), the others multiply theirs by the factor;
  - the ramps of 0 to 4, built entry by entry from `x = i/256` (`0x89208C`) at the alpha 0: 0 `(i, ⌊128x⌋, i)`, magenta; 1 `(⌊128x⌋, ⌊128x⌋, i)`, blue; 2 to 4 `(⌊128x⌋, i, ⌊128x⌋)`, green (128 at `0x890D2C`, 256 at `0x8907B8`);
  - the ramps of 11 and 14 to 21, keys handed to `0x763F50` (`0x7785F5`), their colours floats, here in 256ths:
    11 from (129, 255, 6) through (106, 255, 10) over 119 entries, (254, 173, 0) over 15, (34, 35, 24) over 108, (249, 248, 240) over 5 and (254, 254, 253) over 9, its alphas 1, 1, 0.988, 0.137, 0.973 and 0.992, of no part in its draw;
    15 from (2, 255, 97) through (77, 254, 132) over 76, (68, 168, 99) over 66 and (56, 56, 55) over 114, its alphas 0.996 but the last key's 0 (14's below);
    17 to 21 from black through their colour over 10, held over 150 and to black over 96, all at the alpha 0: 17 (50, 250, 50), 18 (255, 110, 50), 20 (200, 200, 200), 19 and 21 (140, 140, 160);
  - the fixed colours of 9 and 12, the words `0xFFAF2F` and `0x8FFCF4` written into the ramp's first four words (`0x777B84`, `0x777BFF`, `0x777C0A`–`0x777C1C`).

The start's switch on the style (`0x77744C`) jumps through the table `0x7786FC`, 25 words for the styles 0 to 24; 23 and any style above 24 go to its end (`0x7786C1`) and set nothing.
Each case holds its style's times, layer, block and ramp as immediates or pooled floats:

| Style | Its case | Style | Its case | Style | Its case |
|---|---|---|---|---|---|
| 0 | `0x777453` | 8 | `0x777A8B` | 16 | `0x778022` |
| 1 | `0x777540` | 9 | `0x777B16` | 17 | `0x778100` |
| 2 | `0x777628` | 10 | `0x777C27` | 18 | `0x778212` |
| 3 | `0x7776FD` | 11 | `0x777C40` | 19 | `0x778324` |
| 4 | `0x7777CE` | 12 | `0x777B91` | 20 | `0x7783BA` |
| 5 | `0x777886` | 13 | `0x777DC3` | 21 | `0x7784CC` |
| 6 | `0x77792D` | 14 | `0x777DDC` | 22 | `0x7785FF` |
| 7 | `0x7779E4` | 15 | `0x777F19` | 24 | `0x77861F` |

- Its run: its clock by the time times its rate; from its first time its particles age by the real time, and to its second it makes them at its bone; past it it ends with its last; the styles 10, 13 and 22 end past their second time.
- Its draw, untinted by the night: billboards added whole, `SPARK06` (0 to 4, 14, 15, 17 to 21), `GLOW03` (5 to 9, 12, 24), turned `SPARK08` (11), and `GLOW01` laid over (16); a glow at its bone while it shows, its half side `S·sin(π·(t − A)/(B − A))`: the style 10 green of 35 and 13 blue of 40 (the glow style 7), 17 to 21 of 15 in their colours (the style 8); the style 22 two twirls of `Fx_twirl_rays` flat on the ground at the root in `0xFF804122`, of the half sides `80·(1 − f²)` and `70·(1 − f²)`, turning by `−1.7 t` and `−1.3 t`.
  The flares of 17 to 21 (the glow style 8) are 17's green (20, 255, 20), 18's orange (255, 128, 20), and 19's, 20's and 21's one pale blue (144, 144, 160), so that the grey-white 20 flares pale blue.
  The styles drawn by their own colours or fixed ones at the alpha of their life (5 to 9, 12 and 24, the flags `0x31` and `0x13` of the draw `0x776CA0`) are added whole (`ONE`, `ONE`), so the blend reads no alpha and their alpha does nothing (**confirmed** by code; "The billboards", "The classes' alphas").
- **The styles 7, 8, 14 and 16** by their start (`0x7773D0`):
  - 7: the block's colour `0x505050` and its spread `0x303030`, the size 10 ± 5 and the interval 0.1 s; the layer's life −1 and size −6 a second.
  - 8: the block's colour `0x505080` and its spread `0x101030`, the buoyancy −30 ± 10, the size 6 ± 2 and the interval 0.025 s; the layer's life −1 and size −6 a second.
  - 14: the block's size 10 ± 3 and its angle π ± π (not drawn), every 0.01 s; the layer's life −80 and size −7 a second; the ramp from (0.996, 0.379, 0.0078) through (0.992, 0.516, 0.301) over 76 entries and (0.656, 0.387, 0.266) over 66 to (0.219, 0.215, 0.219) over 114.
  - 16: shown from 0.2 to 1.7 of its clock; the block's size 8 with no spread, every 0.017 s at the detail 2; the layer's life −200 and size +10 a second; the ramp black at the alpha 0.996 over 80 entries, then to transparent over 176.
  - The emission (`0x764760`) rolls each particle's colour a channel apart, each within its block's spread about its base, so that each particle of the styles 5 to 8 and 24 takes a hue of its own.
  **Seen**: her 21's two sights of the style 8, one at each hand, 6.0 s after the order, their clocks 7.06 to 7.08 at the rate 1.2, held 45 to 49 particles each, their red and green bytes within 64 to 95 and their blue within 80 to 174 (docs/re/evidence/effects.md, "The Seraphim's puffs probed").
  **Seen**: her 18's one sight of the style 7 at her right hand held 4, 9 and 13 particles at 2.0, 2.4 and 2.8 s, each channel within 32 to 127, cyan (35, 119, 120), green (72, 113, 46), pink (127, 57, 90) and olive (102, 125, 34) among them (docs/re/evidence/effects.md, "The Seraphim's puffs probed").
  So the sight of 18 is a few soft puffs whose hues differ from cast to cast, green and cyan in some.
- **The sights on the device** (**seen** of her 21's sights at the draw `0x776CA0`, the billboards `0x761B00` and the device's `DrawPrimitive`: docs/re/evidence/effects.md, "The Seraphim's puffs probed"):
  `PARTICLE_GLOW03` is a 64 × 64 surface of A4R4G4B4, texel for texel its record's own; the states are the depth tested and not written, `ONE` and `ONE`, the stage's `MODULATE` of the texture and the vertices' colour, linear filtering, no mipmaps and no fog.
  Each live particle is one quad of the half side its size in the world's units, square to the view: its corners at ±1 across and ±(0, −0.447, 0.894) up, times its size, from its place; every live particle of a sight is drawn in one call.
  The blend adds as it is: like particles of (32, 32, 32) and the size 8 stacked at one place over her head added 32 each at the quad's middle until white, and 19,725 each over the frame in the three channels, as a quad of 30.6 pixels a side at the zoom 1 gives (1.915 pixels a unit).
  A depth test set off through the device at `0x776CA0` changed the frame by some 6% alone, so that the billboards' own states win over it (**hypothesis**).
- **The style 22's twirls**: each a flat quad (`0x7631E0`) of `Fx_twirl_rays` (`+0x2550`) at the system's place with no offset, the depth tested and not written, added (`ONE`, `ONE`), in (128, 65, 34) times the texture, so that they only brighten the ground under them, in a dim warm brown.
  The flag `0x40` sets the system's place once, at the caster's root as the cast begins, so that they lie where the caster's feet stood and do not follow the caster.
  The clock runs at the cast's rate, the casts' speed over 100, and `f = (t − 1.8)/8.2` from its 1.8 to 10: at the rate 1 they show 1.8 s after the cast began at their largest, 160 units across, and shrink to nothing 10 s after it.
  So a dark-brown ring with a star in it on the ground some 1.5 cells from the Daemon toward her target, at 2.0 and 2.8 s after her 60's order, is not the twirls, which can only brighten and lie at her feet: it is the hell disk's shadow, its model's three rings cast on the ground under it ("The hell disk", `0x406FF0`).
  **Seen**: with the Daemon's 60 at the level 1 the twirls were drawn at every frame from 1.535 s after the order, their clock then 1.82, to 6.0 s, their clock 7.16 to 7.18 (docs/re/evidence/effects.md, "The style 22's twirls by day and by night").
  So their clock ran 1.2 times as fast as the time from her casts' start 0.03 s after the order, the rate of a casts' speed of 120, and they show from 1.53 to 8.37 s after it.
  **Seen**: by day they do not show in the frames, so dim against the lit ground; at 22:30 a warm orange-brown brightening of the ground at her feet shows from 1.6 s, wide, smaller at 4.0 s with faint red rays, faint at 6.0 s and gone by 9.0 s, the hell disk's light over her from 3.2 s perhaps adding to it (docs/re/evidence/effects.md, "The style 22's twirls by day and by night").
- The sights by the spell: 3 both hands 3; 5 the left 9 (12 for an undead caster); 6 the left 0; 11 the right 9; 13 both 1; 15 the right 6; 17, 20, 21 and 22 both 8; 18 the right 7; 23 and 43 the left 5; 24 the left 6; 26 the left 1; 29 the left 9; 35 and 41 both 5; 36 both 10; 37 both 11; 39 the left 2; 40 the right 4; 52 both 12; 60 both 14 and the root 22; 61 to 65 and 67 both 14; 66 both 16; 72 both 24; by the Daemon's art: 1101 both 15, 1102 both 14, 1103 the right 21, her forms 1097, 1098, 1099 and 1100 both 20, 18, 17 and 19.
- So the Mage's fireball pops small orange glows at his left hand as he casts, left along its way; the Daemon's forms raise sparks and a flare of their colour at both her hands; the others alike in their colours.
  **Seen**: the Mage's fireball's orange glows at his left hand, and tongues of flame about the Daemon's raised hands in her fire form (docs/re/evidence/effects.md, "The casts' sights beside the game's").
- **The puffs and the crown, measured**: her 21's two sights held at her hands 6.0 s after the order, their light the rise of a frame's red, green and blue over the frame with them put out, in a box of 160 × 290 pixels about her and their lift, per unit of their particles' sizes squared times their three colour bytes.
  The spell does not turn her: her facing `(1.12, 1.12, 0)` before it and after, `0x44DBF0` not called for her (**seen**: docs/re/evidence/effects.md, "The Seraphim's puffs and the crown").
  At 4133,2660 no crown lies over her: in place her sights shed 1.54 per unit (1.52 to 1.57) and turn 545 pixels white (464 to 650).
  Moved 300 units toward the viewer along the line of sight they keep 1.00 of their light lifted 80 units over her, and in place 0.92 to 0.93 of their light so moved, the rest hidden by her body (**seen**: docs/re/evidence/effects.md, "The Seraphim's puffs and the crown").
  There her puffs are bright white cores in pale blue-violet halos (**seen**: docs/re/evidence/effects.md, "The Seraphim's puffs and the crown").
  At 4133,2657 the crown of the tree on her right lies over her whole figure, its veil dimming her own colours and her cell's effects (docs/re/drawing.md, "The effects under a faded tree").
  There, moved toward the viewer, her sights keep 0.69 of their lifted light, in place they shed 1.11 per unit and turn 12 pixels white, and lifted 80 units, some 137 pixels up the screen and clear of the veil, 1.73 per unit (**seen**: docs/re/evidence/effects.md, "The Seraphim's puffs and the crown").
  **Seen** there: lifted 80 units the same particles added half as much light again over the frame (623,000 against 415,000, the three channels summed) and turned 640 pixels white against 10 (docs/re/evidence/effects.md, "The Seraphim's puffs probed").
  So at 4133,2657 her puffs read as pale grey-white discs that add to her skin and cloth without reaching white.
- **The Daemon's 66, 65 and 64**, at the level 1 on a goblin two cells off by noon (**seen**: docs/re/evidence/effects.md, "The Daemon's 66, 65 and 64 at two cells").
  At 4133,2657 she faces the screen's left after the load, the crown of the tree on her right lies over her, and her 65's and 64's trails show as one wide arc.
  At 4133,2660, under no crown and facing the camera, her 66's black puffs at her hands darken 3.8, 8.9, 10.2 and 7.7 thousand pixels anew at 0.5, 0.9, 1.4 and 2.0 s after the order, and her 65's and 64's trails are two curls and an upright column of flame.
  The spells do not turn her (docs/re/arts.md, "The spells' cast").

## The Dwarf's guns' fires

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The flamethrower's flames (1085) | 1016 | `cParticleSystem_dwarf_flamethrower` (`0x898C40`) | `0x7B34D0`, `0x7B3870`, `0x7B35F0`, `0x7B37A0` |
| The cannon's flash (1087) | 1017 | `cParticleSystem_dwarf_shoot` (`0x898C68`) | `0x7B40D0`, `0x7B4480`, `0x7B41B0`, `0x7B4410` |
| The mortar's burst (1086) | 1018 | `cParticleSystem_dwarf_grenade` (`0x898C94`) | `0x7B4CB0`, `0x7B50F0`, `0x7B4DC0`, `0x7B5080` |

- Their makers are the Dwarf's executor (`0x514790`) alone, at the moments of docs/re/arts.md: the flamethrower at the clip's first hit point (`0x516BF9`), the cannon's flash at `1 − h₀ + 0.05·r` (`0x51724D`), the mortar's at its first hit point (`0x516894`), `r` the clips' rate, the stats' `+0x3E` over 100, 1.2 at the start (docs/re/arts.md, "The Dwarf's").
  The cannon's moment is tested at `0x5172BB`–`0x5172CF`: its 0.05 the double at `0x890F08`, its `r` the stats' `+0x3E` times the float 0.01 at `0x890CB0` (`0x5172AD`).
  Their FX events `0x94` to `0x96` follow the Dwarf at his bone 46 (`canon_fx01`, the muzzle of his back's cannon); none has a delay, a variant or a world light; each its Direct3D light (1, 0.8, 0.4); none tinted by the night.
- The flamethrower (999 particles; `particle_flamethrower`, a 2 × 2 grid, and `particle_smoke04`): its flag `0x200` stands it at the muzzle each frame with the bone's turn; its three blocks' velocity is 200 along the bone's `x` axis, set again each frame, their sizes 2 ± 1, 2 ± 1 and 2 ± 0.7, spinning, the velocity ± 5, ± 8 and ± 10, every 0.003, 0.001 and 0.001 s (times 1.5 and 2.2 at the detail levels 1 and 0), each particle of its block's frame, three layers of the life −250 and the sizes +13, +4 and +20 a second; it streams them until `3.25/r` s, and once the last is gone a smoke rises at the muzzle every 0.05 s until `6.25/r` (a buoyancy of −55 ± 10, the size 1, the life −200 and the size +4), ending with its last puff.
  As it turns to the smoke it sets the moment of the last emission to its clock (`0x7B378A`) and keeps the last point the flames left: its first puff comes an interval on, the time since the last flame owes none, and the first puffs lie on the way from that point to the muzzle ("The emission").
  Its draw: the flames turned, of their layer's ramp's colour (the flags `0x10D`, the byte `b` 1), the layer 0's dark smoke laid over by its alpha and the layers 1 and 2, white-yellow and orange, added; the smoke laid over by its alpha.
  Its light shines at the muzzle until the last flame dies; its sound 2113.
  Its flags are `0x200` alone (`0x7B3870`, `0x7B35F0`), so that each flame is born at the muzzle in the world and keeps the velocity it was born with, the muzzle's `x` axis times 200 at its birth (`0x653EA0` with the system's matrix), its spread of ± 5 to ± 10 apart; no buoyancy, no ground and no target stop it, and each lives 1.02 s (255 at −250 a second), so the stream reaches about 204 along the axis the muzzle had as each flame left it, bending only as the muzzle turns.
  It makes no blaze at what it reaches: the blaze over a burned creature is the burning bones 788 that the burn's effect 62 sets on about a third of its bones as it is added (docs/re/arts.md, "The effect 62"), each of the size 12 in the grey 135, from its burn's start for its seconds and half a second more.
  **Seen**: its first run comes 1.29 s after the order, its position 42 to 44 units over the ground, and the `x` row of its matrix, the axis along which each flame is born, swings on with the muzzle's bone as his clip runs, some 85° to and fro over about 2.2 s, its upward part 0.05 to 0.12 (docs/re/evidence/effects.md, "The flamethrower's axis probed").
  **Seen**: at 2.0 s the stream runs straight at the goblin, at 2.8 s it bends up and away to the screen's upper left from a white-yellow blaze on it (**hypothesis** for the bend: the flames born under the earlier axes flying on along them, as the code above gives; docs/re/evidence/effects.md, "The flamethrower's axis probed").
- The cannon's flash and the mortar's burst (500 particles each; `particle_shoot`, a 2 × 2 grid): at the second run the flag `0x40` places it once at the muzzle with the bone's turn, where it stays; four blocks along the bone's `x` axis, smoke at 25 (a buoyancy of −60 ± 20, the size 10 ± 4), sparks at 100 ± 40 (the size 4 ± 1), fire at 15 (4 ± 2, its place ± 5) and streaks at 1500 (5 ± 1, a buoyancy of 11 ± 10), every 0.001, 0.00007, 0.0006 and 0.0001 s, chosen by their rates; their layers the smoke's of the life −100 and the size +20, the sparks' of −300 drawn back by 80 a second, the fire's of −350 and +17, the streaks' of −1200 blown back along the shot; streamed until `0.18/r` s (the cannon's) or 0.15 s (the mortar's), lit until then, and ended with the last particle; drawn as the flamethrower's, the smoke laid over and the rest added; the sounds 2116 and 2114.
  The mortar's object asks its impact, the object 1020 (`cParticleSystem_grenadeimpact`), at its target's place 0.775 s on (its action 1, `0x5B40C4`); it does not fly.

## The light strikes

**Confirmed** by code unless marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The stone skin (2) | 769 `FX_SHIELDED` | `cParticleSystem_shielded` (`0x897A20`) | `0x770C70`, `0x7712E0`, `0x770EA0`, `0x770F30` |
| The water form (4) | 783 `FX_SUPERFLUID` | `cParticleSystem_superfluid` (`0x897AE0`) | `0x773880`, `0x773EC0`, `0x773AB0`, `0x773B40` |
| The crusader's strength (21) | 818 `FX_CRUSADERSTRENGTH` | `cParticleSystem_crusaderstrength` (`0x897FEC`) | `0x7851B0`, `0x785800`, `0x7853E0`, `0x785480` |
| The quickening (27) | 825 `FX_SPEEDUP` | `cParticleSystem_speedup` (`0x8980C4`) | `0x788180`, `0x7887E0`, `0x7883C0`, `0x788460` |

- The four are copies of one code with a few constants changed, each derived from `cParticleSystem` alone.
  None emits a particle (their particles lie dead), none has a layer, a block, a ramp or a Direct3D light, and the scripts' `CreateObj` makes none of them: the spells' executor alone does.
- Their makers: 769 the executor's case 2 (`0x522CDD`), its object at its bearer's place, its FX event of the kind 5 with the bearer as its caster and its target; 783 the case 4 (`0x52313A`), the event `0xF`; 818 the case 21 (`0x5244EF`), the event `0x2D`; 825 the case 27 (`0x524C8C`), the event `0x34`; those three at the caster's place.
  Each follows its creature at `Bip01 Neck` (3; the flags `0x1200`): 769 its bearer, 783 and 825 their caster, who is the bearer under the launch type 5, and 818 its target.
  A creature's stone skin on its friend comes through the same executor (docs/re/ai.md), and `ECS_SUPERFLUID` gives a script's creature the water form.
- Their start: the clock, the flicker and the frame 0, the world light 200, and for all but 818 the event's `+0x20`, the cast's rate.
- Their run: the clock by the frame's time, times the rate but for 818's; the flicker by the frame's time alone, and each time it passes 0.07 s it loses 0.07 and the frame becomes `rand() & 7`.
  Once the clock is above 1.6 s (`0x8912CC`) the system ends and asks its action 6, which gives the spell's effects and sends the bearer the event `0x109` of its overlay (below).
  A bearer gone or in another sector before ends it at once, and the action never runs (**hypothesis** in play: the spell is lost).
- Their draw, its depth test and write off, unlit, both faces drawn: a strike of light, a quad of four pre-lit corners in the models' upright plane `x`–`z` about the neck, from −30 to 30 across and from 20 under the neck to 200 over it, opaque at its foot and clear at its top, the texture's `u` up it and its `v` across, added by its alpha (`SRCALPHA`, `ONE`), untinted by the night, turned neither to the camera nor by the bone; then a glow facing the camera (`0x762E10`) of the half side 30, 2 under the neck, added whole.
  The frame `f` takes `FX_LIGHTSTRIKE0(⌊f/2⌋ + 1)`, an even frame the top half of its breadth (`v` from 0.5 at the left to 0 at the right), an odd frame the bottom half (from 1 to 0.5); each texture holds two pale blue-white bolts, one along each half, so that a bolt flickers down onto the neck.
  The ring of frost's strike is the same at twice the size, without the fade ("The ring of frost").

| | 769 | 783 | 818 | 825 |
|---|---|---|---|---|
| The strike's colour | white, `0xFF8080` where its bearer is no hero (`+0xA9`) | white | white | white |
| The glow | `PARTICLE_GLOW04` in the strike's colour | `PARTICLE_GLOW05`, white | `PARTICLE_SPARK07`, white | `PARTICLE_GLOW03`, (160, 160, 255) |
| The clock | times the rate | times the rate | the frame's time | times the rate |
| The action 6's data and texture | 7, none | 1, none | 6, `FX_CROSS` | 10, `FX_SPEEDUP` |

- The overlays that their action 6 asks (the event `0x109`, kept at the creature's `+0x60`, `+0x68` and `+0x6C`; `0x44A520`, `0x44A9D0`), for the seconds `⌊v₀(L)·f⌋`:
  - the state 1, the water form (`0x44AB44`): the model drawn instead by `0x40BD70`, lit, its depth tested and written, laid over by its alpha with the alpha test on, in `GRN_SHADETEXTURE02` (64 × 1, white, its alpha from 0 at its ends to 136 in its middle) by its vertices' normals as its texture's coordinates (the draw hands the device the normals' stream again as its texture's, `0x40BD70`: the coordinates the normals' x and y in the model's frame, before the world's transform), a faint translucent figure, its outlines brightest; then the state 3 for 2 s, that look and the plain model in turns every 0.2 s (`⌊5t⌋` odd or even of the seconds left);
  - the state 7, the stone skin (`0x44ACAA`): the model, then again by `0x40CA20` in `FX_MULTITEXGLOW01` by its own coordinates scrolled by 0.05 a second of the real clock along both, unlit, its depth tested and not written, added whole, white; then the state 8 for 2 s, blinking so;
  - the state 6, the crusader's strength (`0x44AD29`): the model, then again by `0x40CD30` in `FX_CROSS` by its coordinates times 3, unlit, its depth tested and not written, added whole, in a grey of `⌊50·(1 + sin(0.007·ms))⌋` of the real clock's milliseconds, a pulse of about 0.9 s from 0 to 100: crosses glowing over the whole body, to its seconds' end without a blink;
  - the state 10, the quickening (`0x44AD7B`): the fire skin's skin of lava's draw in `FX_SPEEDUP` ("The fire skin").
- The state 11, the raised dead's skin (**confirmed** by code): the Vampiress's raising (1034, docs/re/arts.md) and the tag `0x85` of `CreateNPC` and `SetNPCState` (docs/re/netscript.md, "`SetNPCState`") send it with the texture `FX_BLOODLINES.TGA` and 0 seconds; its update counts its timer up for ever (`0x44A520`), so it never ends.
  Its draw (`0x44AA8E`) draws the model (`0x44A8C0`) through the light manager's material `+0x120`, of the diffuse and the ambient (0.6, 0.6, 0.3), and sets the default `+0x10` again (`SetMaterial`, the device's `+0x40`; "The systems' Direct3D lights").
  Then its second pass as the skin of lava's (`0x44AACE`): the model again in the texture by its own coordinates, unlit and added, in a grey of `⌊192 + 64·sin(4t)⌋` (the float 192.0 at `0x890D30`), `t` the timer, a pulse of about 1.57 s from 128 up.
  So the pulse runs in game time from the state's start, stands while the game is paused (`0x44B9D0` runs no update then), and each creature has its own phase.
  `cGranny::render` lights the model (`0x405CE4`) and sets no material of its own, so the raised dead's material `+0x120` alone gives its darker yellow tint (**confirmed** by code).
  The vertex format stays `0x112` (no colours) unless the object holds a blood-spatter slot in `0xA23FC0` matching the sub-mesh, which binds its vertex colours with `0x152` (`0x40610D`, `0x406112`–`0x40618E`; docs/re/saves.md, "The file").

**The overlay on what a creature holds** (**confirmed** by code, **seen** where marked):
- An object's draw (`cObject3D`'s `0x44B230`) hands the overlay's draw (`0x44A9D0`) a state, a timer, a texture and flags, by its type's category (`0x426610`, `items.pak +0x2E`, docs/02-data-formats.md: 2, 3 and `0x20` the creatures):
  - a creature its own: its state `+0x60`, its timer `+0x68`, its texture `+0x6C` and its flags `+0xB0` masked by `0xD10F8000` (`0x44B7B3` to `0x44B7CF`);
  - any other object fastened to a holder (its `+0x14` bit `0x400`, its holder's id at `+0x2C`, `0x449920`; `sdk_EQUIP` fastens so each item it puts on, `0x5560D3` through `0x4498F0`) its holder's, the holder looked up as a `cObject3D`: the holder's state `+0x60`, timer `+0x68` and texture `+0x6C`, and its flags `+0xB0` masked by `0x40007800` (`0x44B87C` to `0x44B8A7`);
  - but the state 15 where the holder's virtual `+0x24` answers its query `0x4D`, that answer handed as the texture: the Daemon's (the type 9) held items while one of her forms holds, `0x55D260` answering 1, 2, 3 and 4 for the effects 1098, 1099, 1097 and 1100 (`0x582B00` on `+0x3A8`), else 0;
    the state 15 (`0x44AEC9`) takes the answer for one of four looks of `0x40C320`, the visions' draw: the styles 3, 2, 5 and 4, in `GRN_SHADETEXTURE07`, `06`, `09` and `08` (`cGranny +0xEC`, `+0xE8`, `+0xF8` and `+0xF0`, loaded at `0x401300`–`0x4013F9`);
    **seen**: the item she holds drawn as thin bright lines in her form's colour, orange, green, grey-white and blue (docs/re/evidence/effects.md, "The Daemon's held item in her four forms");
  - and the state 12 (`0x40C320` of the style 0, `0x44ADA0`, in `GRN_SHADETEXTURE04`, `cGranny +0xD0`) where the holder's type is 7 and the item's type lacks the bit 25 of its record's first word (`0x426550`);
    the Vampiress's night form brings none of her items to this draw (**seen**: docs/re/evidence/effects.md, "Her held items in her night form probed"; docs/re/arts.md, "The Vampiress's"), so it draws nothing in a game of one player (**hypothesis**: another player's night form alike);
  - an object fastened to nothing its own state, timer and texture, its flags none.
- The overlay's draw lays each state's passes over the object's own model (`+0x40`, `+0x44`), by the timer and the texture it is handed (`0x44AD7B` and `0x44AAB6` read the timer from its argument, `0x44AAD5` the texture), so that a held weapon wears its holder's skin in step with it: the lava and the quickening's speed (10) added over it in the same pulse, the stone skin's glow (7, then its blinks of 8), the crusader's crosses (6), the stone's (9), and the water form's look (1, then its blinks of 3) instead of its plain model.
- So the Mage's staff in his hand turns orange-red under the fire skin (24), blue under the quickening (27), glows under the stone skin (2), and fades with him to a faint figure in the water form (4).
  **Seen**: the staff orange-red under 24 and blue-silver under 27, and under 4 gone with the body but for its shadow and a faint tip (docs/re/evidence/effects.md, "The overlays on the Mage's staff").
- The holder's flags `0x800` to `0x4000` (`FX_RESSKIN` in four colours, `0x40D590`) reach its held items alone, a creature's own draw masking them out, and its flag `0x40000000` (a look of `0x40BFD0` while an effect `0x2E` holds) both; neither was read further.

**Seen**: the stone skin's and the quickening's bolts and their glows, white and violet (docs/re/evidence/effects.md, "The light strikes beside the game's").
**Seen**: the stone skin's pale glow over the Mage (docs/re/evidence/effects.md, "The light strikes beside the game's").
**Seen**: at the Mage's start at 22:00 and the zoom 2 the quickening's blue streaks over her own colours rise and fall, the bluish pixels' mean from (43, 55, 74) to (82, 101, 135), and the crusader's crosses on the Seraphim are faint (docs/re/evidence/effects.md, "The skins' pulse beside the game's").
Whether the light follows its object's creature is not read (**hypothesis**: it stands).
**Seen**: in the water form at the Mage's start at 22:00, a faint translucent figure of light outlines, her head and limbs edged (docs/re/evidence/effects.md, "The light strikes beside the game's").
**Seen**: by day her staff gone with the body under the water form, as the code draws it ("The overlay on what a creature holds" above; docs/re/evidence/effects.md, "The overlays on the Mage's staff").
A script creature may take the water form by `ECS_SUPERFLUID`, which no record of any tree names.

## The holy shield, the shield wall, the mana's spring and the regeneration

**Confirmed** by code unless marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The holy shield (22) | 819 `FX_HOLYSHIELD` | `cParticleSystem_holyshield` (`0x898010`) | `0x785860`, `0x785DE0`, `0x785970`, `0x785A20` |
| The shield wall (30) | 834 `FX_MAGICSHIELD` | `cParticleSystem_magicshield` (`0x898174`) | `0x78A8A0`, `0x78B040`, `0x78AAF0`, `0x78AC00` |
| The mana's spring (31) | 835 `FX_MANAREGEN` | `cParticleSystem_manaregen` (`0x898198`) | `0x78B160`, `0x78B4B0`, `0x78B200`, `0x78B230` |
| The regeneration (32) | 836 `FX_HPREGEN` | `cParticleSystem_hpregen` (`0x8981B8`) | `0x78B5B0`, `0x78B900`, `0x78B650`, `0x78B680` |

- `0x5A0C50` makes them with 200, 100, 1 and 1 particles; none of the four emits or draws a particle, none calls the light manager, none rolls `rand()` or reads the detail level, and none uses the tint: all four keep their colours by night.
- Their world light is 300 for 819 and 834, none for 835 and 836.
- The scripts' `CreateObj` makes none of them; the spells' executor makes each (`0x524611`, `0x5252C3`, `0x5253AF`, `0x52549E`), its object following its bearer (the order's target, else the caster) at the bone 0 (`__Root`), for the record's value 0 at the level times the factor: 43 + 2·L s for 819 and 44 + L s for 834, at most 120, and 70 + 2·L s for 835 and 836, at most 180.
- The flat quads' helper (`0x7631E0`) turns a square by `(x, y)` to `(x·cos θ + y·sin θ, −x·sin θ + y·cos θ)`, so that a growing angle turns it counterclockwise on the screen, the texture's `u = (x/s + 1)/2` and `v = (y/s + 1)/2` over it.

**The holy shield.**

- Its cylinder: 31 pairs of pre-lit vertices, the pair `i` at the angle `a = i·2π/30` about the bearer, at `(35 sin a, 35 cos a)` in the models' frame, from 0 to 120 up, its `u` 0.1·i (its texture `FX_SHIELD` wrapped three times about it) and its `v` 1 at the foot and 0 at the top; the pair 30 at the pair 0's place.
- Its run: its band's phase falls by half a turn a second, wrapping from 0 to 1; its flash, an integer from 255, falls by `⌊400·dt⌋` each frame; past its seconds it dies at once, its loop 2040 with it.
- Its draw, the depth tested and not written, unlit, the culling off: first `FX_SHIELDGROUND` (an arc of a radius of about 0.875 of its half side on black) flat at the bearer's root, the half side 41, white, turned by `2π·phase + π − 0.1`, added whole; then the cylinder, added whole, the feet of the pairs `k`, `k + 1`, … (modulo 31, `k = ⌊31·phase⌋`) in the greys 255, 223, 191, 159, 127, 95, 63 and 31 and the rest black, each plus the flash, held at 255, and every top in the flash's grey.
- So a band of eight columns lights the cylinder's foot and fades up each column, its head stepping clockwise on the screen a turn every 2 s over the ground's arc beneath it.
- An arrow that its effect `0x19` keyed by 22 turns aside is ended and flashes it (`0x5B6620(8)`, its system's `+0x74` bit 8): the whole cylinder lit, fading over some 0.6 s.
  The FX event's case (`0x5A4AEF`) also flashes or ends it where its `+0x38` is set, which no maker read sends (**hypothesis**: the network's copies).

**The shield wall.**

- Its strip is the holy shield's but 70 high, its `v` 1 at the foot and 0.02 at the top, every vertex the opaque (255, 128, 128); its glows' square of the half side 10, flat, of the corners (255, 128, 128), (255, 64, 128), (255, 128, 64) and (255, 64, 64).
- Its run: built by 30 columns a second up to 30, when it asks its action 6 (the effects 7 to 10, 1 s after the act); standing until its seconds, its flash, a float set to 1, falling by 0.75 a second; then unbuilt by 30 a second and gone, 1 s after its seconds; its loop 2022.
- Its draw, the depth tested and not written, unlit, the culling off: at the foot of each of its `⌊build⌋` built columns `PARTICLE_GLOW01` flat, its half side scaled by `2 + 0.3 cos t`, added by its alpha; then its strip's first `⌊build⌋` segments twice, in `RUNESHIELD_GRADIENT` scaled up by `1 + 0.2 cos 3t + flash` and in `RUNESHIELD_GRADIENT2` by `1 + 0.2 sin 2.6t + flash`, added whole.
- So the walls rise column by column from the front counterclockwise on the screen over a second, bob between 56 and 84 high out of step, and double their height at once at an arrow turned aside by its effect `0x19` keyed by 30, or a spell by its effect `0x1A` (`0x5622D6`).

**The mana's spring and the regeneration.**

- One class but for their textures, their colours, their turns and their sounds: a symbol (`FX_MANAREGEN`, blue on an alpha mask; `FX_HPREGEN`, pale pink-white) flat at the bearer's root, the half side 40, white, turned by `−0.5·t` (clockwise) or `+0.5·t`, added by its alpha; then five flat `PARTICLE_GLOW03` of the half sides 100, 90, 80, 70 and 60 at the heights 0, 3, 6, 9 and 12, unturned, in (143, 143, 255) or (255, 79, 79) at the alpha 64, added by their alpha.
- Their run: the clock, and past their end they die at once; their start asks the action 6 (the effects 11 and 12); 835 loops 2028, 836 plays 2042 once.
- The effects' adder also makes an 835 of 7.5 s for the Mage of the set 32's seventh piece, as it takes the effect 40 anew (`0x582D50`'s case 40, `0x57AF53`); no adder's path gives an 836.
  Its start asks the action 6 as a cast's does, so that it gives him the spring's effect 11, and the effect 40's taker keeps it at him, sending it the event `0x3A` at every second, for as long as the set is whole: **seen**, one 835 standing at the Mage for 170 s past its 7.5 s (**hypothesis**: the event sets its clock back), ended as a piece was taken off (docs/re/sets.md, "Set 32's spring").

**Seen**: at the Seraphim's and the Mage's starts at 22:00 and the zoom 2, the holy shield's pale blue band sweeping about her over its arc on the ground, the shield wall's red walls over their bright ring of glows, and the mana's spring's blue symbol over its glow (docs/re/evidence/effects.md, "The shields beside the game's").
**Seen**: the regeneration's ring at the Mage's feet by noon, under no crown, adds (96.9, 53.8, 54.2) over the frame before it in a box of 170 × 85 pixels about her at 3.4 s, and less under the faded crown of a tree before her, the crown's veil dimming it (docs/re/evidence/effects.md, "The regeneration's ring measured beside the game's"; docs/re/drawing.md, "The effects under a faded tree").

## The Dark Elf's wards

**Confirmed** by code unless marked, the models' shapes by their files' data.

- The arrowproof (1045) makes an object 883 (`cParticleSystem_fernumleitung`, its constructor `0x7A0790`, start `0x7A0D10`, run `0x7A0940`, draw `0x7A0A60`), and the spellproof (1046) an object 870 (`cParticleSystem_magieumleitung`, `0x7A01D0`, `0x7A0740`, `0x7A0380`, `0x7A0490`): the Dark Elf's executor (`0x506770`), once less than 0.2 of the art's clip is left, at the action's target where `0x426610` admits its type, else at himself (`0x5085DE`, `0x508760`; `0x50894B`, `0x508ACD`), with the FX event `0x67` or `0x5E` from the bearer to the bearer, its direction `(44 + L, 0, 0)`, the effect's seconds, before the bearer takes the effect `0x19` or `0x1A`.
  The handler's cases (`0x5A4E2A`, `0x5A4DF2`) follow the bearer at its bone 0 (`__Root`).
- Each draws a Granny model, not chains: 883 `magicshield2.grn` in `MAGICSHIELD2.TGA`, 870 `magicshield.grn` in `MAGICSHIELD.TGA`, each with its clip of the slot 1 as a controlled animation whose parameter 3 is the largest float (looping for ever, as the hell disk's; "The big demon's illusion").
  `magicshield2`: a band of radius about 53 and 63 high with a disc at its foot and one at its top, of a magenta ring with cyan arcs, and the band of a magenta wave with cyan runes; `magicshield`: a band of radius about 29 and 59 high with four discs of cyan rings and magenta runes across it.
- Its run: the clock by the frame's time; the turn falls by 0.5 a second; the breadth `0.75 + 0.03 sin t` for 883, 1 for 870; within its seconds the rise grows by 0.5 a second up to π/2, past them it falls by as much and at 0 the system dies, so it lives `44 + L + π` s; a flash falls by 1 a second, and the word `+0x74`'s bit 8 sets it to 1: an arrow sent back by the effect `0x19` keyed by 1045 (`0x5614E1`), or a spell turned aside by `0x1A` keyed by 1046 (`0x562254`).
- Its draw: the model scaled `(s, s, sin rise)` with `s` the breadth plus a tenth of the flash, turned by the turn about the upright (clockwise on the screen), at the bearer's root; its vertices all one grey, `0x808080` plus `0x707070` times the beat of the clock (128 up to 240 over the first 0.3 s of each second, back over the rest); added (`ONE`, `ONE`), unlit, depth tested and not written, culled (`0x40D310`); its world light 300; no tint by the night.
- Its place among the creatures (**confirmed** by code and in a frame of the running original, below): drawn after its bearer, its faces before his surface added over him and those behind it hidden, so that he stands inside the ward.
  - Its start (`0x7A0D10`, `0x7A0740`) sets the system's flags (`+0x7C`) to `0x200`, so that the FX object's update (`0x5A6680`, run at the object's update `0x5A6210` and at its draw `0x5A9C50`) runs `0x5AA480` (`cObjectFX::updateWorldPositionFromOwner` by its log line): it takes the object out of its cell's list (`0x5FC8B0`), and `0x5FDE80` gives it its bearer's place and chains it at the head of the bearer's cell's list.
  - The types 883 and 870 have the flags `0x2` alone, so the object goes to list 3, and the walk takes a cell's FX objects after its other objects (docs/re/drawing.md, "The models"): the ward is drawn after its bearer and after every other creature of his cell, and the object's draw (`0x5A9C50`, the flag `0x200`'s case) puts the system at the bearer's bone 0 as it draws.
  - Its model's draw (`0x40D310` with the arguments 1 and 0) turns the depth test on (`LESSEQUAL`), the depth write off, the blending to `ONE`, `ONE`, the lighting off and the culling of counter-clockwise faces on.
    Each model's band is double-sided, its 150 faces each laid twice, one facing out and one in, and its discs' 300 faces face up (the models' data), so that the culling leaves the band's far half seen from within and its near half from without, and the discs whole.
  - So the bearer's model, drawn before with its depth written, hides the ward's faces behind his surface, and the faces nearer than his surface are added over him: its near arcs lie over his body and its far ones pass behind it.
    A creature drawn after the ward, of a later row or of a later cell of his row, covers it whole where its texels lie, the ward having written no depth; one drawn before it, of an earlier row or cell, or another of his cell, hides the ward's faces behind its own surface as his model does.
- **Seen**, a ward about the Dark Elf standing (the arrowproof by its magenta rings, **estimate**): a magenta band crossing behind his legs, at its full strength on either side of them and absent over them (docs/re/evidence/effects.md, "The Dark Elf's ward in the maintainer's frame").
  **Seen**: the cyan arc just below the band added over his legs, and the band across his waist added over his body (docs/re/evidence/effects.md, "The Dark Elf's ward in the maintainer's frame").

## The Dark Elf's casts

**Confirmed** by code unless marked.

- The Dark Elf's executor (`0x506770`), at the art's first run after its clip starts, makes for the testosterone (1047) and the adrenaline (1048) an object 865 (`cParticleSystem_dark_sm_cast`, its constructor `0x793D80`, start `0x794300`, run `0x793E50`, draw `0x793FD0`) at him (`0x50A996`, `0x50AA5A`) with the FX event `0x58` from him, `+0x3C` the art; the handler (`0x5A52A3`) follows him at his root.
  His empty-handed 1065 to 1067 make one that its start kills at once (nothing shows), and its case of 1043 (a magic circle) has no maker found.
- Its start for 1047 and 1048: the start time 3.0; a helix of radius 20, half width 3, rise 0.1 and turn −0.4 a step, its base angle `rand()/32767·2π`, its colour (255, 64, 64) for 1047 and (255, 255, 64) for 1048; `DELF_CAST` (2066) once at him.
- Its run: nothing before 3.0 s; then the phase grows by 0.6 a second and at 1 the system dies (4.67 s); the colour's alpha `⌊255 sin(π·phase)⌋`; each frame the rise a step times `1 + 1.5 dt`.
- Its draw, from 3.0 s: `FX_HELIX01` through the helix helper `0x762C30` with `t = 100·phase`: 50 steps, the angle `θ₀ − 0.4 t − 0.4 k` and the height `(t + k)·dz`, a flat ribbon from 17 to 23 out and an upright one 3 above and below 20 out, `u = k/49` along each; depth tested, not written, no culling, added by its alpha (`SRCALPHA`, `ONE`); no tint by the night, no light.
  So a coil of about 3.2 turns winds up from his root, red or yellow, spinning and stretching as it rises, brightest 0.83 s after it shows.

## The Gladiator's sights

**Confirmed** by code unless marked.

- The Gladiator's executor (`0x4FF0B0`), at the art's first run after its clip starts, makes an object 803 (`cParticleSystem_glad_sm_cast`, its constructor `0x78F640`, start `0x78FD20`, run `0x78F6E0`, draw `0x78F890`) and sends it the FX event `0x41`, whose handler (`0x5A522D`) follows its caster at the bone `+0x38` (22, `Bip01 R Finger3`, or 0, `__Root`): for the hand of god (1012) at him, at his right hand (`0x5035A1`); for the awe (1014) at the action's target where `0x5490B0` admits it (his follower, of his party, or an allied hero), else at himself, at the root (`0x5036A0`); for the heroism (1015) at him, at his right hand (`0x50375D`).
  The 1003 and 1057 to 1059 with empty hands, and the Dwarf's 1078 to 1080 and the Daemon's 1091 and 1092 with empty hands, make an 803 that its start kills at once (1013 and 1054 end at once without a weapon in hand, before it, "The arts' streaks" below): its start (`0x78FD20`) keeps a look for the arts 1002, 1012, 1014 and 1015 alone (1002's a hand of god's of 1.3 s, its sparks of the size 15 and faster), and for any other clears its flag of life (`+0x20AC`), so nothing shows (**confirmed** by code).
  With a weapon in hand the same arts lay the weapon's streak instead ("The arts' streaks" below): the Gladiator's executor's case of 1003, 1013, 1054 and 1057 to 1059 (`0x5032BC`) takes the item of the slot 13, else 12, and streaks it where it is a weapon, else, both hands empty, makes the 803.
- Its sparks are `PARTICLE_SPARK06` billboards (the flags `0x19`: added whole, the ramp's colour), its ramp's entry `i` (`⌊i/2⌋`, `i`, `⌊i/2⌋`), pale green at a spark's birth to black at its death, their life falling by 400 a second (0.64 s); no tint by the night, no light, no sound.
- The hand of god: for 2.6 s a spark every 0.05 s (0.0375 and 0.055 s at the lower details) within 5 of the bone along each axis, of the size `2 + 3.5 t`, left where it is born; a `PARTICLE_GLOW04` glow of (128, 255, 128) and the half side `7 t` at the bone, added whole.
- The awe: five timers, the first set to 3.0, each falling by 2 a second, the first below 2.85 starting the next at 3.0; for each timer `i` above 0 a flat quad of `FX_AURA` at the root, of the half side `30 + 20 i`, turned by π/6 for the even `i`, white, opaque while its timer is above 1 and at the alpha of the timer below, laid over by its alpha: five snowflake auras 0.075 s apart, each held a second and fading over half of one, the last gone at about 1.8 s.
- The heroism: from 0.65 s, a burst of its 100 sparks at the bone, of the size 3.5 and the velocity up to 100 along each axis, its layer's pull drawing them back to the bone at 400 a second each second; a `PARTICLE_SPARK07` star of (128, 255, 128) and the half side 20 at the bone, added whole; at 1.3 s it dies whatever lives.
- Where the numbers stand:
  - the start (`0x78FD20`, its switch through the table `0x78FFA0`) holds each art's as immediates: the heroism's wait 0.65 s (`0x78FD9D`), its pull 400 (`0x78FDE5`), its end 1.3 s, its size 3.5, its spread 100 and the life −400; the hand of god's 2.6 s (`0x78FE18`), its size 2, its spread 5, its life −400 and its three intervals; the awe's first 3.0 (`0x78FEE3`);
  - the run (`0x78F6E0`): the hand of god's growth 3.5 a second (`0x8982BC`, at `0x78F811`); the awe's fall by the frame's time doubled (`0x78F79F`), its 2.85 (`0x8982C0`, at `0x78F7D2`) and the next timer's 3.0 (`0x78F782`);
  - the draw (`0x78F890`): the hand of god's glow `7 t` (`0x8909EC`, at `0x78F9AE`); the awe's half sides `30 + 20 i` (`0x890F18`, `0x890798`, at `0x78FA8C`–`0x78FA92`); the heroism's star 20 (`0x78FB27`); the glows' colour `0xFF80FF80`.

## The arts' streaks

**Confirmed** by code unless marked, **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A weapon's streak in an art | 797 | `cParticleSystem_magicfade` (`0x897DA0`) | `0x77C970`, `0x77CCB0`, `0x77CA10`, `0x77CA90` |

- **Who makes it**: eight executors at an art's first run (the sub-state 0), after the art's clip starts, each through a switch on the art that follows its first run's own (the table below), found by the colours they push before the weapon's virtual `+0x34`: the Gladiator's (`0x5033F6`, `0x503415`), the Seraphim's (`0x5063BC`, `0x50650F`), the Wood Elf's (`0x50C9DC`, `0x50CB25`), the generic arts' 1000 to 1002 (`0x50E444`, `0x50E595`), the Vampiress's (`0x5140DC`, `0x514225`), the Dwarf's (`0x518FA4`, `0x5190E7`), the Daemon's (`0x51C80A`, `0x51C957`) and the Dark Elf's (`0x50A72D`, `0x50A880`, its calls of the virtual at `0x50A754` and `0x50A8A7`; its colour `0xFFFF80`, none of the others' three).
  A hand's item is `0x556F50` of the slot 13 (the right hand, `+0x1D8`) or 12 (the left, `+0x1D4`), none for a cosmetic default item (`0x426550`, the Gladiator's belt 4054 among them), cast to `cItemBase` (`0x94EBC0`); its virtual `+0x34` makes the streak only for a `cWeapon3D` (the object factory's `0x451300` makes one of the categories 5, the weapons, and 33, the cannons), a `cShield3D`'s, a `cArmor3D`'s and `cItemBase`'s own (`0x5BA9A0`) doing nothing, so that a shield in hand lays nothing.
  The weapon's virtual `+0x34` (`cWeapon3D`'s `0x5CDA50`, which the game's log names `cWeapon3D::forceVisuals` in a line it writes at each call with the object's and the weapon's ids) makes the object 797 at the place it is given (the creature's) and sends it the FX event `0x1E` with the weapon its caster, `+0x38` the colour and `+0x3C` the time in milliseconds; it tests nothing, no detail level nor setting.

| Executor | Arts that lay it | The hands | Without a weapon |
|---|---|---|---|
| the Gladiator's `0x4FF0B0` (its switch at `0x503299`, the case `0x5032BC`) | 1003 (the jump), 1013 and 1054 (the hurled blades), 1057, 1058, 1059 (`Rundum`, `Hardhit`, `Attacke`) | the slot 13's item, else the slot 12's: one streak | an 803 that its start kills ("The Gladiator's sights"; `0x5034D6`) for 1003 and 1057 to 1059; 1013 and 1054 end at once without a hand's weapon (`0x4FF82E`), before the switch |
| the Seraphim's `0x5038F0` (its switch at `0x506254`, the byte table `0x506720`, the case `0x506277`) | 1003, 1013, 1017 (her jump), 1020, 1054, 1069, 1070, 1071 (`Rundum`, `Hardhit`, `Attacke`) | each of the slots 13 and 12 that holds an item: two streaks with two weapons | an 844 (`0x506561`, the FX event `0x43` with the art) that its start kills ("The Seraphim's casts") |
| the Wood Elf's `0x50AC00` (its test at `0x50C884`) | 1061, 1062, 1063 (`Rundum`, `Hardhit`, `Attacke`) | both, as the Seraphim's | an 861 (`0x50CB83`, the event `0x54` with the art): for 1061 its ring of 1.3 s ("The Wood Elf's sights") at a point that the call leaves unset, for 1062 and 1063 nothing (below) |
| the generic arts' `0x50CD10` | 1000, 1001, 1002 | both | an 844 (`0x50E5EF`) that its start kills |
| the Vampiress's `0x50E6C0` (its switch at `0x513E15`) | 1073, 1074, 1075, her day's `Rundum`, `Hardhit` and `Attacke` | both | an 863 (`0x51426F`) that its start kills ("The Vampiress's casts") |
| the Dwarf's `0x514790` | 1078, 1079, 1080 (`Rundum`, `Hardhit`, `Attacke`) | both | an 803 (`0x51912A`) that its start kills |
| the Daemon's `0x5192E0` | 1091 (the charge), 1092 (`Attacke`) | both | an 803 (`0x51C99B`) that its start kills |
| the Dark Elf's `0x506770` (its switch at `0x50A5E1` on the art less 1047, the bytes at `0x50ABE8` into the table at `0x50ABD8`, the case `0x50A5E8`) | 1065, 1066, 1067 (`Rundum`, `Hardhit`, `Attacke`) | both, the slot 13's item first | an 865 (`0x50A8D7`, the FX event `0x58` with the art) that its start kills ("The Dark Elf's casts") |

- **Not laid**: by the arts of those executors that the table leaves out, among them the Gladiator's 1010, 1012, 1014 to 1016 and his kick 1060, the Seraphim's 1018, 1019, 1021 and her kick 1072, the Vampiress's night arts, the Dwarf's and the Daemon's others, and the Dark Elf's 1042 to 1046, 1049 to 1053 and his kick 1068 (the switch's default `0x50AAED`; his 1047 and 1048 take its two other cases, `0x50A986` and `0x50AA4A`, the helices 865 of "The Dark Elf's casts", whatever he holds); by the plain strikes and the shots.
- **The Dark Elf's** (**confirmed** by code, **seen** where marked): each of his 1065 to 1067 reaches the switch after its clip starts, 1065 through its case `0x50A419` (its clip, then the stance queued by `0x5491F0`, then `0x50A5C5`), 1066 and 1067 through `0x50A59A` and `0x50A5A1`, 1066 mounted too (the rider's 194 at the blend 0.2, its mount turned first, `0x50A2C0`); with a bow or a crossbow (`0x546F80` 7 or 12) each is a shot that returns before it (`0x50A233`, `0x50A3BB`, `0x50A4EA`), laying nothing.
  The case takes the item of the slot 13 (`0x556F50(0xD)`) and of the slot 12, and for each that is a `cItemBase` (`0x84A961` to `0x94EBC0`) calls its virtual `+0x34` with his place, the colour `0xFFFF80` and the clip in play's time in milliseconds, the same time as the others' (the controls' parameters 1 and 0 through `0x4E4D80`, a second where they are out of order, times the double 1000.0 at `0x890818`, truncated); with neither hand holding an item it makes the 865 instead.
  So a pale yellow ribbon (255, 255, 128) sweeps behind each weapon blade he holds through the whole of his `Rundum`, `Hardhit` and `Attacke`, the kicks and the hand's blows of 1067's clip among them, as the other classes' ribbons; his kick 1068 lays none.
  **Seen** (docs/re/evidence/effects.md, "The Dark Elf's streaks"): a pale yellow-green ribbon along his blade, its pixels at about 255 in red and green and 120 to 165 in blue over the ground, through 1066 from 0.2 s to 0.9 s after the order, 1065 from 0.2 s to 1.4 s and 1067 at its kick and its hand's blows; the original's log wrote `cWeapon3D::forceVisuals` for each, its `fxRef` the new object's id (1070 for 1065 and 1066, 1071 for 1067, ids and not types).
- **The gates before the switch**, each executor's first run:
  - an art of the launch type 1 whose distance is above 0 (`+0x4C`, `+0x48`) with no straight way to its target ends there and lays nothing (`0x4FCC80`, docs/re/arts.md, "The other classes' clips"), but where a bow in hand (`0x54A2A0`) lets it on to its shot;
  - with a bow or a crossbow in hand (`0x546F80` 7 or 12) the `Rundum`, `Hardhit` and `Attacke` of the Gladiator, the Seraphim, the Wood Elf, the Vampiress, the Dwarf and the Daemon's 1092 (`0x51B475`–`0x51B5A7`) are shots (the action 5) and return before the switch, laying nothing; the generic arts test no bow, so a bow in hand is streaked;
  - the Seraphim's 1013, 1020 and 1054 refused with a bow or a crossbow (the AI's state 0) still reach the switch, which streaks the bow in her left hand on the clip in play, the art having played none;
    **Seen** (docs/re/evidence/effects.md, "The Seraphim's 1020 and 1054 with bows in her hands"): with the bow 1733 in her slot 12 beside her sword 7901 in 13, then with a second 1733 in 13, her 1020 and 1054 on a goblin were not refused: each struck it and streaked both her items, the bows too, 6,863 ms for each 1020, from a stand and after a walk alike, and 3,289 ms for the 1054.
  - the jumps 1003 and 1017 and the Daemon's charge 1091 whose way or landing place fails end at once (the sub-state 2) and still reach the switch, which streaks the weapon on the clip in play;
  - riding gates nothing: on horseback the arts reach the switch as on foot, the Wood Elf's and the Dwarf's `Hardhit` playing 194 at the blend 0.2, and the streak takes the length of the rider's own clip.
- **Its colour**: `0x8080FF`, a pale blue, for the Seraphim's, the generic arts', the Dwarf's, the Daemon's and a hero Gladiator's (an id up to 16); `0x80FF80`, a pale green, for the Wood Elf's; `0xFF8080`, a pale red, for the Vampiress's; `0xFFFF80`, a pale yellow, for the Dark Elf's; for a Gladiator of no player's id, by the weapon's own record (`0x5BEB30(−1)`): a poison's most damage (`+0x2A`) `0x80FF80`, else a magic's (`+0x28`) `0x4040FF`, else a fire's (`+0x26`) `0xFF8080`, else `0x808080`.
  The Gladiator's executor alone tells a creature from a hero; the others push their colour whoever makes the art.
- **Its time**: the clip in play's end less its start (Granny's parameters 1 and 0 of the action's control, `+0x235` where the blend's `+0x22D` is above 0, else `+0x48`; one second where the start lies after the end or more than 10 s before it), times 1000 and truncated: the art's clip, or where the art played none (the gates above) the clip it found playing, by its loops (its end the start plus its length over its speed times its loops, "Granny's parameters"):
  - a clip of 10,000 loops (the standing action's, the queued stance, the walk and the run; docs/re/motions.md, "A queued clip", "A creature's first clip") ends more than 10 s after its start, so that its streak lasts 1 s;
  - a clip of the largest float's loops (the stop `0x54E6D0`) ends so far off (about 10³⁸ s) that its end less 1.0 is its end in a double, so that the time is 0 ms and the streak, one pair at its first run and no quad, shows nothing;
  - a clip of one loop still in play, an art's or a strike's, gives its own length over its speed.
- **The event's case** (`0x5A4FB3`, the kind `0x1E` of the table `0x5A5EC4`): the system follows the weapon (`+0x68` the event's `+0x08`) at its root (`+0x70` 0), its points the weapon's bones 15 and 16 (`+0x72` the 15 that the switch's `0x5A3B02` loads, `+0x74` 16: `weapon_fx01`, `weapon_fx02`, the blade's two ends; its flags `0x1200`, the points taken at each draw, `0x5AA0C3`).
- **A weapon without the bones**: the draw sets a point only where `0x5B6730` finds its bone on the weapon's model (`0x5AA103`, through `0x7CBB90`), so a weapon whose model lacks one keeps that point as the system's memory held it.
  Nothing else sets the points 0 and 1 (`+0x38`, `+0x44`): neither the constructors `0x7616F0` and `0x77C970`, nor the start `0x77CCB0`, nor the event's case `0x5A4FB3`, and the factory `0x5A0C50` takes the system's memory of the runtime's `operator new` (`0x849842`, at `0x5A12CB`), which clears nothing.
  So a weapon with neither bone shows no ribbon, every pair born at the same two points, and a weapon with one, as the torches, lays its ribbon from that bone to a point that an earlier object's bytes left.
  **Seen** (docs/re/evidence/effects.md, "A torch's streak's unset point probed"): through the Seraphim's 1071 with her sword and the torch 5633, the torch's point 1 stood at one place for all 78 draws, 27 over the ground near her and 25 to 94 units from the torch's tip as the tip swept, while the sword's two points moved with its blade, 36.7 apart.
  At the zoom 1 no ribbon of the torch's was told apart from her body and its flame in the frames.
  Of the 240 types of the category 5 and the 4 of 33 in `items.pak`, by their models' data, 212 weapons have both bones; 26 weapons and the four cannons have neither: the crossbows 1730 and 1731, the Daemon's heavy bow 1377, the Gladiator's gauntlets 4067 to 4072, the Dwarf's hammers 1711 and 1846, the pistols 1855 to 1857, the muskets 1849, 1853 and 1854, the ogres' 1800 to 1804, and 1777, 1820, 1850 and 3175; the torches 5632 and 5633 have `weapon_fx01` alone, so that their ribbons run from it to the unset point 1 (above).
- **Its constructor** (500 particles) loads `PARTICLE_POINT01` (`+0x2144`) and `FADESTREAK` (`+0x2148`); its **start** puts the event's colour on its four corners (`+0x20B0`…`+0x20BC`), its seconds the time over 1000 (`+0x20A4`), one layer of the life −1000 a second (0.255 s; `+0x20C0`, its rate `+0x20C4`) and one block (`+0x20E0`), all 0 but its size 1 (`+0x20E8`), its speed 0 and its flags `0x1200`.
- **Its run**: while its seconds last, each frame its particles shift two slots on and a pair is born at the front, the one at its point 0 and the other at its point 1 (`0x767920` with the points 0 and 1), each of the life 255, the size 1, the velocity 0 and the buoyancy 0; past them it emits no more and ends with its last pair.
  `0x767920` spreads a particle's place, velocity, size or angle only where the block's own spread is not 0, and the start leaves every one 0, so each pair lies exactly on the bones' points of its frame and stays there, the ageing (`0x7640C0`) moving it by its velocity of 0.
- **Its draw** (`0x762650` of the flags 3): `FADESTREAK` bound, a quad for each two pairs whose first particles live, its corners a pair and the pair born a frame before (`DrawPrimitive` of a strip of four pre-lit vertices), the texture's `u` from 0 at the point 1 to 1 at the point 0 and its `v` 0, added by its alpha (`ONE` the destination), its depth tested and not written, unlit, both faces, not tinted by the night (no flag `0x40`).
  Each corner takes the event's colour with the alpha of its own particle's life truncated (the flag 2: `0x762B5D` on, the life at `+0x2C` of the particles `k` to `k + 3`; the flag 8, a ramp by the life, is clear), the life falling from 255 by 1,000 a second (`0x7640C0` adds the layer's rate times the time), so that each quad fades from its newer pair to its older and a pair is gone 0.255 s after its birth (**confirmed** by code).
- So a weapon in an art sweeps a ribbon of light along its blade, from its hilt to its tip, that fades within a quarter of a second behind each stroke, pale blue for most, green for the Wood Elf, red for the Vampiress; a ribbon for each weapon in hand, but the Gladiator's one.
- **The creatures**: a creature makes an art through its class's action of the arts (`0x5500D0`, `0x95583C`; docs/re/ai.md, "The dispatch and the common ground"), so it lays the streak as a hero does, where it holds a weapon with the bones:
  - the Gladiator's class: the minimummies 192, 329, 342 and 343 (their `Attacke` 1059, and the champions' and bosses' daggers by 1013), Tuktuk 363 (its daggers by 1013, a dagger 1712 made in its hand for each throw) and the hell golems 204 and 350 (their 1059; made by the driver they hold nothing, docs/re/arts.md, "The arts' clips"), each streaked by its weapon's record's colour;
  - the Seraphim's class, the ice druid 141, whose minds order her 1018 and 1019 alone, which lay nothing;
  - the Wood Elf's class, the dryads 218 and 219, whose 1062 is a shot with their bow and a green streak with a weapon of the hand;
  - the Mage's class, whose action runs the generic executor: the types 137 and 701, the generic 1002 holding a case of its own for 701 (`0x50E156`: 701 faces its target turned by −0.79 rad); which of them a mind orders is not read;
  - the Vampiress's class by night, the type 80, whose night arts lay nothing;
  - every other type takes the Dark Elf's class, whose 1065 to 1067 lay the pale yellow streak on a weapon of the hand with the bones: the ice elf champion 146's 1066 and 1067, and the 1067 of the Fetzers 202 and 344 and of the queens 247 and 354 (docs/re/ai.md, "The other marks"); a script's `Attack` with an art (docs/re/netscript.md) goes through the creature's own class's executor too.
- **The Fetzers' and the queens' 1067** (**confirmed** by code and by the data: the scripts of the 20 trees and the models):
  - the case takes the items of the slots 13 and 12 as they are, and the 797 follows the item and takes its points from the item's own model (`0x5B6730`, its bone's state by `0x44CA30`), so that the bone of the holder that the item hangs from only places that model;
  - a Fetzer of a fill holds in its right hand the ogres' axe 1800 or sword 1803 or 1804, which its type's own list makes of any first item, from its rules' pool 203 at 23 % or from the general maker (docs/re/spawning.md, "`MakeGroup`"), or nothing; it hangs from the Fetzer's `Bip01 R Hand` (docs/re/equipment.md, "The right hand's bone"), and its 1067 makes the 797 on it;
  - its rules' second and third items have the chance 0, and the general maker's second, a shield beside a first of the kind 1, stays only beside the axe 1800, the test at `0x4807DE`–`0x48080C` reading the kind of the list's item; a shield in its left hand lays nothing;
  - the ogres' five models, `o_axe`, `o_club`, `o_mace`, `o_sword_01` and `o_sword_02`, have `Bone_weapon_01`, `Bone_weapon_02` and `bip01_particle01` but neither `weapon_fx01` nor `weapon_fx02`, so that no ribbon shows at the Fetzer's weapon ("A weapon without the bones" above), as none showed at the Dwarf's 1711 (**seen**: docs/re/evidence/effects.md, "The arts' streaks by hero");
  - the scripts' Fetzers, `grab_uw`'s 344 and quest 9521's 202, come of `CreateNPC`s of no item and no operand `54`, and hold nothing; a Fetzer with neither hand holding an item makes the 865 that its start kills;
  - the queens hold no item: no `MakeGroup` rule and no fill names 247 or 354, their `CreateNPC`s (quests 5085, 7606, 7607, 7610 and 7611) carry no item and no operand `54`, no `EquipNPC` names them, and their models (`Schleimwurm01.grn`, `Insektenlarve02.grn`) fill none of the general maker's eight slots, their one attack the bare hands' 79; so their 1067 makes the 865 that its start kills.
- **The Wood Elf's 861 of empty hands**: the call's event (`0x41E1D0`, at `0x50CBFA`) takes two vectors that `0x4B3590` constructs without writing them, so that they hold what the stack held there.
  The ring of 1061 takes its point from the event's `+0x20` at its start (`0x795880`), and its first run makes it an offset from the system's place along the ground, its height kept (`0x795140`), so that the ring stands wherever the stack's leftover bytes put it.
  **Seen** (docs/re/evidence/effects.md, "The Wood Elf's 1061 with empty hands probed"): in three orders that vector held the frame's origin to every purpose (about 4·10⁻¹⁶, 3·10⁻²⁹ and 7·10⁻³⁹), so that the ring lies at the world's (0, 0), far from every sector, and no ring showed about her or her target in 18 frames.
  For 1062 and 1063 its start sets neither its start time `+0x20A4` nor its seconds `+0x20A8` and leaves its block 0, whose sparks are born of the size 0, which the ageing counts dead (`0x7640C0`), so nothing shows.
- **Seen**: a Gladiator at the level 1 making 1003 with his sword on a goblin: a pale blue ribbon swept behind the blade through the art's leap and stroke, over some 0.6 s of frames 0.1 s apart, each stretch fading behind the blade; nothing of it stood after the clip (docs/re/evidence/effects.md, "The Gladiator's streak").
- **Seen** (docs/re/evidence/effects.md, "The arts' streaks by hero"):
  - the Seraphim with her sword 7901 in her right hand and nothing in her left: her 1071 made one object, a pale blue ribbon swept behind the blade through her strikes; with a second sword 7901 put into her slot 12 by the driver, her 1071 and then her 1069 each made two objects in the same millisecond, one on each blade, and two ribbons showed; her kick 1072 made none;
  - the Dwarf with his hammer 7909 (its record's parent 1759, `HAMMER_WAR`, whose model has both bones): his 1080 made one object and a pale blue ribbon followed the hammer's head; with the hammer 1711 (`DWARF_WARHAMMER`, whose model has neither) put into his hand, his 1080 made the object and no ribbon showed about him in eight frames over 1.5 s;
  - Tuktuk 363 of level 5 made hostile beside the Seraphim: each throw of its volleys made an object on the dagger it threw (a new weapon's id each time, 0.7 to 0.9 s apart), in the action 8; the frames did not tell a ribbon apart from the hits' flashes on her.

An art that plays no clip of its own (the Seraphim's 1013, 1020 and 1054 refused with a bow, the jumps and the charge that fail) lays its streak on the clip it finds playing.

## The bleed and the parade

**Confirmed** by code unless marked.

- The creature events' handler (`0x52E590`), at a strike's resolution (the event 5, `0x56B130`), makes after the floating numbers and the overlay's flash:
  - for a blow that does a fiftieth of the struck creature's most health at least (`0x532617`, `0x549460(1)`), an object 772 (`cParticleSystem_bleed`, its constructor `0x76AE60`, start `0x76B060`, run `0x76AEF0`, draw `0x76AFF0`) at the struck creature (`0x532635`), its FX event of the kind 8 from the creature itself, `+0x38` its type's blood colour (`0x427160`) and `+0x3C` its gib set (`items.pak +0x6F`, `0x427630`);
  - for a blow whose damage comes out at 0 or below, a miss or a damage resisted whole (`0x5320B8`), after a clash's sound at the creature, an object 773 (`cParticleSystem_parade`, `0x76C150`, `0x76C8E0`, `0x76C2F0`, `0x76C630`) at it (`0x5329FB`), its FX event of the kind `0xA`;
  - both at every such strike: the handler tests no sector (**confirmed** by code); the bit `0x800` of a sector's `+0x30` (`0x634840`) marks a sector among the nine about the hero (docs/re/movement.md, "The active sectors"), and an FX object made in a sector without it does not run there (its tick, "Each frame"), which a strike that the hero sees never meets.
  The handler's cases 8 (`0x5A5315`) and `0xA` (`0x5A5354`) follow the creature at its neck, else its root.
- The blood colour by the gib set: 1 (0, 170, 0), 2 (17, 17, 17), 3 (115, 86, 35), 4 (171, 190, 205), any other (170, 0, 0); a type outside the categories 2, 3 and `0x20` bleeds black.
- The bleed: a burst of its 50 particles at its first update, of the buoyancy 60, the size 8 ± 3 growing by 15 a second, the angle π ± π, the velocity `(r cos φ, r sin φ, 0)` ± 40 on each axis (`φ` at random and `r` from 50 to 80, rolled once), born at `(U·12 − 6, U·12 − 6, U·30 − 30)` ± 3 about the neck (rolled once), their life falling by 600 a second (0.425 s); drawn as `PARTICLE_DOTS03` billboards in the blood colour at the alpha of their life, turned by their angles, laid over by their alpha (the flags 6), untinted; the blood colour's alpha byte is 0, so the life alone is their alpha (**confirmed** by code; "The classes' alphas").
  At its death, but for the gib sets 3 and 4, it asks a blood puddle (903) within 15 of it, which only the setting `VIOLENCE` makes (`0x5B34A8`).
- The parade: ten streaks of five points at 20, 15, 10, 5 and 0 along `e = normalise(d + U(±0.2)³)`, `d = normalise(cos φ, sin φ, 4)` with `φ` at random, all of the velocity `350·e`, which loses `4 dt` of itself each update, their life falling by 1,000 a second (0.255 s); each drawn as an untextured line strip through its five points coloured from the head (240, 209, 0) opaque, (240, 209, 0), (208, 177, 0) at 191, (176, 145, 0) at 127, to (144, 113, 0) at 63, laid over by their alpha, depth tested, in the draw's matrix at the creature's neck (**hypothesis**: the camera's, so that the streaks show in the screen's plane).

The clash's sound is the striker's weapon's `PARADE`, or the fist's for a strike of no weapon, played at every strike that does no damage (`0x532731`; docs/re/sound.md, "The weapons", "The animals' parade").

## The force of hell

**Confirmed** by code unless marked.

- The spells' executor's case 63 (`0x5283B4`) makes two objects 1173 (`FX_FORCEOFHELL`, `cParticleSystem_forceofhell`, its virtual table `0x89908C`, constructor `0x7C3EF0`, start `0x7C40E0`, run `0x7C3F80`, draw `0x7C4000`) at the bearer, the order's target else the Daemon (`0x5283E9`, `0x5284B2`), each with the FX event `0x93` from the Daemon, `+0x38` 0 for the first and 1 for the second.
- The handler's case `0x93` (`0x5A56E9`) follows the bearer and keeps the bones 11 (`Bone_weapon_01`), 15 (`weapon_fx01`) and 16 (`weapon_fx02`).
  The object's flag `0x400000` (`0x5A9FC4`) takes its points each frame from those bones of the item the bearer holds (`0x5B6840`): the first object's of the left hand's item (`+0x1D4`), the second's of the right hand's (`+0x1D8`); a bone missing, the item's bone 0; no item, the points as they were (**hypothesis**: none at first).
- The start: its seconds the spell's value 0 at its level, `29 + L` at most 90; on a creature, from each object, the spell's effects keyed by 63 (docs/re/arts.md, "The Daemon's spells": counted twice, **hypothesis** there); its colour (255, 170, 101) at each corner; a layer of the life falling by 300 a second (0.85 s); a block of the buoyancy 60 ± 10, the size 0.65, the velocity 0 ± 20 on each axis and the interval 0.01 s (1.5 and 2.2 times as long at the lower details); the flags `0x400004`, riding with the bearer.
- The run: the clock on, past its seconds stopped; its sparks aged; until stopped a spark every interval at a point at random on the blade from its point 0 to its point 1, the blade as it stood at the spark's moment on its straight sweep since the last emission (`0x766200`, "The emission between two points"); stopped, it dies with its last spark.
- The draw: its sparks as `PARTICLE_GLOW01` billboards in its colour at the alpha of their life (its corners' alpha byte 0, **confirmed** by code; "The classes' alphas"), added by their alpha, untinted; at the top detail a trail behind each (steps of 0.01 s back along its velocity, each 0.03 smaller): its draw (`0x7C4000`) passes the billboards (the flags 3, the grid 1, the factor 1) its own one layer (`+0x20C0`, the life −300 a second) as the trail's at `DETAILLEVEL` 2 and none below (**confirmed** by code), so the trail is the bats' of "The Vampiress's casts", by the same draw (`0x761B00`), of that layer: of the half side `min(0.65, 0.63)` less 0.03 a step, up to 21; then a glow line (`0x40DA80`) from its point 0 to its point 1, `max(1, ⌊0.5·length⌋)` camera-facing quads of `PARTICLE_GLOW01` every 2 units, each of the half side 3 and a roll of up to 1 more, in the colour (255, 170, 101) opaque, added by their alpha, depth tested without writing it.
  The draw lays that line at every draw, its seconds past too (it reads no stop, `+0x20AC`), and the run (`0x7C3F80`) ends the system only once it is stopped and no spark lives (`+0x20A4` cleared), so that the line burns on while its last sparks die, up to 0.85 s after the stop.

An item without either bone takes its bone 0 for them.

## The Dwarf's burrowing

**Confirmed** by code unless marked, **seen** where marked.

- The spells' executor's case 57 (`0x5287A4`), below 0.9 of the clip left, makes an object 1152 (`FX_DWARF_SHIELD`, `cParticleSystem_dwarf_shield`, its virtual table `0x898D98`, constructor `0x7B96E0`, start `0x7B9C80`, run `0x7B98C0`, draw `0x7B99D0`) at the caster with the FX event `0x9D`, which follows him at his bone 0; `DWARF_EINGRABEN` (2112) plays.
- Its constructor takes `Fx_dwarf_shield.tga` (violet-blue veins on dark blue, opaque), `Fx_dwarf_shield2.tga` (teal caustics, opaque), `particle_glow03`, and the models `fx_shield_phase1.grn` to `fx_shield_phase4.grn`, a mesh `Hedra01` each: the dome's cap, its upper part, it down to the ground, and it whole.
- The start: its seconds the spell's value 0 at its level, `7 + L`; his effect 58 and the record's by its action 6 (docs/re/arts.md, "The Dwarf's spells").
- The run: the clock on; its brightness `b = 0.7 + 0.3·sin 2.5t`; in its first stage its progress up by 2.7 a second, its phase the progress's whole part, and past the third phase (1.11 s) its second stage, the phase 3 (the whole dome) and the progress 3.5; past its seconds its third stage, the progress down by 2.7 a second and the phase with it, and below 0 it dies (1.30 s on).
- The draw: `particle_glow03` flat (`0x7631E0`) of the half side 60 in `(⌊96·b⌋, ⌊100·b⌋, ⌊255·b⌋)`, added whole, twice.
  Then its phase's model at 1.2 times its size, turned about the upright by `t` (`0x653790`, the rows `(cos t, −sin t, 0)` and `(sin t, cos t, 0)`, its `x` toward its `−y` as `t` grows: anticlockwise as seen from above, a radian a second), at its place, its texture coordinates moved by the texture transform (`0x8000`); first lit (`0x40D060`) in `Fx_dwarf_shield` moved by `(sin 0.285t, cos 0.193t)`, white at the alpha `⌊128·b⌋`, laid over by its alpha, depth tested and not written, culled; then unlit (`0x40D310`) in `Fx_dwarf_shield2` moved by `(sin 0.247t, cos 0.125t)`, of the grey `⌊255·b⌋`, added.
  The draw turns the switch's `0x80` (`SPECULARENABLE`) on before the lit pass (`0x7B9B72`), but `0x40D060` sets it off again among its own states (`0x40D0EF`, with the alpha test and the depth write), so the lit pass draws no specular highlight (**confirmed** by code, and by the running original below).
- The order, once a frame (**seen**, docs/re/evidence/effects.md, "The dome's draws and device probed": 119 draws of the dome in 119 frames, each with one indexed draw of the lit pass, the FVF `0x152`, and one of the added pass, `0x142`): the two glows, then the lit pass over them, then the added pass over it, so that the added light lies on top of the lit pass's veil.
- The mesh `Hedra01` of the four models (`fx_shield_phase4`'s 72 triangles) holds each face twice, wound both ways, 36 facing out and 36 in, so that with the culling the near wall shows its outer faces and the far wall its inner ones (**confirmed** by the model's data).
- The device at the lit pass's draw (**seen**, docs/re/evidence/effects.md, "The dome's draws and device probed"): the lighting on, the specular off, the blending `SRCALPHA`, `INVSRCALPHA`, the culling `CCW`, the depth write off; the stage 0's alpha the texture's times the diffuse's, its texture transform of two coordinates, the stage 1 off; the world's light the directional white of the direction (0.302, −0.302, −0.905) and the ambient 0.8, the share `s` 0.8 (docs/re/drawing.md, "The models' light"), so that it is lit as an object, `min(1, 0.7·0.8 + max(N·L, 0))`.
  At the added pass's draw: the lighting off, the blending `ONE`, `ONE`, the rest as the lit pass's.

Its facets toward the upper left are bright by the lit pass's diffuse light and by the added pass over it, the lit pass drawing no specular highlight (**seen**, docs/re/evidence/effects.md, "The dome's passes measured beside the game's").
**Seen**: a pale blue translucent dome of large flat facets about him, turning, its facets toward the upper left bright, near white at their brightest, the others grey-blue and nearly clear, so that the highlights move from facet to facet as it turns (docs/re/evidence/effects.md, "The dome at the Dwarf's start").

**The passes' light** (**seen**, docs/re/evidence/effects.md, "The dome's passes measured beside the game's"):
- The whole dome's light is near the sum of its passes', its added pass's light whole over the lit pass's veil, which darkens the red and green behind it and adds blue.
- The lit pass covers what lies behind it by its alpha, `⌊128·b⌋/255` (0.40 at `b` 0.802), more in the top band of rows, where the near wall's outer faces lie over the far wall's inner ones; the texture `Fx_dwarf_shield` is opaque (its alpha 255 throughout, by its data).
- The source colour that the lit pass lays is 0.85 to 0.90 of the texture's mean, its light.
- By the model's mesh, the faces turned toward the camera, weighed by their area on the screen and averaged over the turn, take `min(1, 0.56 + max(N·L, 0))` of 0.87 under the world's light, 0.85 to 0.89 by the turn (an **estimate**, the camera's slope taken as 2:1), as the source colour's 0.85 to 0.90 above.

**Its outline as it turns** (**confirmed** by code and the model's data, **seen** where marked; "The turns about the upright and the quads' sides"):
- The dome's mesh is nearly a regular decagon about the upright: the outer vertices of `fx_shield_phase4` lie at −159.4°, −124.4°, −89.8°, −55.3°, −20.1°, 15.8°, 52.8°, 90.4°, 127.8° and 164.8° about its centre in the file, 34.5° to 37.6° apart (**confirmed** by the model's data), so that its outline on the screen changes as it turns, some ten corners at most angles and six where two pairs of its corners stand one over the other.
- The client loads the model with its `y` mirrored (docs/02 §4.1) and turns it by `0x653790` of the clock in the models' frame.
- **Seen**: the dome at its clocks 1.52, 1.92, 2.34, 2.77 and 3.15 (read at its draw `0x7B99D0`, `+0x20A0`) fits the outline of the mirrored file turned by the clock, its upper edge within 1.9 to 6.4 pixels on the mean against 6.1 to 9.6 for the same turned an eighth less, some ten corners at 1.52 (docs/re/evidence/effects.md, "The dome and the skull turned beside the game's").

## The Dwarf's berserk

**Confirmed** by code unless marked.

- The Dwarf's executor's case 1082 (`0x514790`), below 0.9 of the clip left (`0x51604A`), gives him the effect 47 and makes an object 1019 (`FX_KRIEGSRAUSCH`, `cParticleSystem_kriegsrausch`, its virtual table `0x898CB4`, constructor `0x7B5950`, start `0x7B64D0`, run `0x7B5F30`, draw `0x7B60D0`) at him (`0x5160AA`) with the FX event `0x98`, its direction `(0, 39 + L, 0)`, whose `+0x30` the start takes for its seconds; the handler's case `0x98` follows him at his bone 0 and keeps the bone 20 (`Bip01 Head`).
- Its constructor takes `fx_kriegsrausch.tga` (16 by 128, a pale green-white streak down the middle) and the model `fx_dwarf_kriegsrausch.grn`, no mesh but the points `particle_source_01` to `09`, `Point01` and `path`, its bind pose an arc of radius 46.7 from 0° to 143°, 18° apart, and its clip `FX_G_IDLE_BH` of 3.18 s, played as a controlled animation whose parameter 2 is `0.7 + 0.6·U` and whose parameter 3 the largest float (its speed, and a loop for ever; "The big demon's illusion").
  In the clip the points but the first sweep round about 210° in the model's horizontal plane at a radius from 0 out to about 65, 80 and 213 and back to 0; the first keeps within 70 of the middle.
- The start: one ribbon of the width 0.5; its scale `35/(55 + 10·U)`; eight turns `2π·U` and tilts `2U − 1`; its seconds; the flags `0x3200`, its points each frame from its model's nine (`0x1000`), the point 0 his head, and its step run (`0x2000`); its world light 150; `SERA_LICHTSCHILD_LOOP` (2040) looping.
- The run: the nine points from its clip's bone states; the fade up by 1 a second to 1, held through its seconds, down by 1 a second, at 0 it dies (`40 + L` s); where its word `+0x74` has the bit 8, the bit cleared, its ribbons `⌊p/12⌋ + 1` held within 1 and 8 and their width `p/150` held within 0.4 and 1.5, `p` its `+0x78` (`0x7B5F30`, **confirmed** by code).
  So at a frenzy of 0 one ribbon of the width 0.4 stays for the berserk's whole time, a little narrower than the start's 0.5; the frenzy never passes the effect's whole value (docs/re/arts.md, "The Dwarf's"), so `p` is at most 100, eight ribbons at most from 84, and the width at most 0.67, the cap of 1.5 never reached.
- The step's case `0x3FB` (`0x5B04DC`), once a second while the Dwarf stays in its sector: `p = ⌊100·f/w⌋` into `+0x78`, `f` his frenzy (`+0x584`) and `w` the effect 47's whole value, `28 + 2L`, and the bit 8 raised.
- The draw, depth tested and not written, unlit, unculled, added (`ONE`, `ONE`) in `fx_kriegsrausch`: for each ribbon `n`, each point `P_k` turned about the upright by its turn `a_n`, then in the plane of `x` and `z` by its tilt `b_n`; its way to the next point turned alike (the last keeping the eighth's), its side the unit of that way crossed with `(0, −2, −1)`, its pair the point and `10·width·fade` either side along it; a strip of the nine pairs (`u` 0 and 1, `v` `k/8`), white, in the scale's matrix moved to his place at his head's height.

## The Dwarf's war cry

**Confirmed** by code unless marked, **seen** where marked.

- The Dwarf's executor at the war cry's (1089) first run on foot, as its clip starts (`0x518ABA`), makes an object 1023 (`FX_KRIEGSSCHREI`, `cParticleSystem_kriegsschrei`, its virtual table `0x898D2C`, constructor `0x7B7DD0`, start `0x7B8300`, run `0x7B7F10`, draw `0x7B80F0`) at him with the FX event `0x9A`, its point `(r, 0, 0)`, `r` his clips' rate (`+0x3E6` over 100), and its direction his heading in degrees (`0x450680`); the handler's case `0x9A` follows him at his bone 0.
- Its constructor takes `fx_dwarf_ghost.TGA` (the Dwarf's skin in grey), `particle_spark07`, `particle_glow03`, and the model `fx_dwar_ghost.grn`, a dwarf's figure floating over its origin.
- The start: three ghosts of the scale 1.5, the height 0 and the phases 0, −0.5 and −1; a layer of the life falling by 50 a second and the size by 1.5; a block of the buoyancy 280 ± 60, the size 2 ± 1, the velocity `(0, 0, 80) ± (25, 25, 5)` at a point within `(12, 12, 0)`; a ramp from white through (79, 115, 133), (67, 127, 232) and (40, 82, 151) to black over 14, 13, 60 and 169 entries; `DWARF_KRIEGSSCHREI` (2105) once.
- The run, its time `d = dt·r`: the clock on by `d`; past 0.7 its ghosts rise, each phase `φ` on by `2·d`, the height `50.2·sin(φ/2)`, the scale on by `0.013·φ` a run (as many as the frames), until the last's phase passes π; until its burst its glow's half side `25·t`, and at 1.1 its glow 27.5 and a burst of 170 sparks; after it its sparks age, bouncing on the ground (`0x7645C0`, the mode 0), and its glow shrinks by 10 a second of the frame's time, at 0 it dies.
- The draw: `particle_glow03` flat (`0x7631E0`) of its glow's half side in (64, 128, 240), added whole; while they rise, each ghost whose phase lies within 0 to π at its scale, turned by the heading and a right angle, its height over his place, unlit (`0x40D310`) in `fx_dwarf_ghost`, of `(⌊32·v⌋, ⌊64·v⌋, ⌊128·v⌋)` with `v = sin φ·(1 − 0.3·i)`, added, depth tested and not written; after the burst its sparks as `PARTICLE_SPARK07` billboards in its ramp, added whole (the flags `0x19`), where they were born.
  At the rate 1.2 the ghosts show from 0.58, 0.79 and 1.00 s to 1.89, 2.10 and 2.31 s, the burst comes at 0.92 s and the cry ends at 3.67 s.
- **Its rate** (**confirmed** by code): the Dwarf's `+0x3E6` times 0.01 (`0x518ABA`, the float at `0x890CB0`), 1.2 as long as nothing raises it, whatever the rate of the clip that his first run then plays (the slot 154 at 1.0).
  The run's time is the frame's real time, the clock and the phases moving by it times the rate, the scales growing at each run, the glow shrinking by the real time alone; the glow is `(64, 128, 240)` before the burst and after it.
  So the ghosts are brightest, `sin φ` at 1, at 1.24, 1.45 and 1.66 s from the object's start, at the shares 1, 0.7 and 0.4, and at 2.0 s the column is fading (the second and third ghosts at about 0.17 and 0.27 of their colour).
  **Seen**: its column at its brightest about 2.0 s after the order and its glow at 0.9 s small and soft, unburst (docs/re/evidence/effects.md, "The war cry timed").
- **Seen**: the object is made and started at the first world tick after the order, 0.050 s after it on himself and 0.017 s after it on the goblin, in the tick that starts his clip 154 at the blend 0.5 and the rate 1.0, with no turn or walk before it (docs/re/evidence/effects.md, "The war cry timed").
  Its run read the rate 1.2 and the frame's real time (1/60 s, once 1/30), its clock (on the goblin) 0.18 at 0.17 s after the order, 1.0 at 0.85 s and 2.0 at 1.69 s; so it bursts, its clock at 1.1, 0.94 s after the order on the goblin and 0.97 s on himself.
  The frames at 0.9 s show the soft glow at his feet and the first ghost over his head, unburst, and those at 2.0 s the ghosts faint and high over him, as the code's times give.

## The Dwarf's war cry's sign

**Confirmed** by code unless marked.

- The Dwarf's executor's case 1089 (`0x514790`), below 0.2 of the clip left, gives the boons to the action's target, else to himself where he is of a hero's class, and makes an object 1150 (`FX_KRIEGSSCHREI_SIGN`, `cParticleSystem_kriegsschrei_sign`, its virtual table `0x898D54`, constructor `0x7B8740`, start `0x7B8E10`, run `0x7B88E0`, draw `0x7B89C0`) at him with the FX event `0x9B`, the bearer its caster, its array's word 0 the level and word 2 the boon's seconds, `29.5 + 0.5·L` (`0x51630A`); each follower within 500 gets one at his place, and each other player's hero within 500 likewise (`0x516499`, `0x516744`); the handler's case `0x9B` follows the bearer at its bone 0.
- Its constructor takes `particle_line02.TGA` (16 by 128, white, its alpha a thin line down the middle) and `particle_glow03`, and builds a ray's quad from `x` −4 to 4 (`u` 0 to 1) and `y` 20 (`v` 1) to 65 (`v` 0) at `z` 0.
- The start: its seconds the event's `+0x48`, the boon's.
- The run: the clock on; its phase `p` back by 0.35 a second, wrapped at 0 (a lap in 2.86 s); the fade up by 0.5 a second to 1, held until the clock passes its seconds, then down by 0.5 a second, and below 0 it dies.
- The draw: `particle_glow03` flat (`0x7631E0`) of the half side `30·fade` in (64, 128, 255), added whole.
  Then, depth tested, unculled, added by their alpha, of the 80 rays at the shares `f = i/80` of the round, each within the sweep of 0.4 past the phase (wrapped): its outer end at `20 + 45·(1 − 2.5·δ)·fade`, `δ = f − p` wrapped, turned about the upright by `2π·f` (D3DX's turn about `z`), at its place, in (64, 128, 255) whole; where `S = sin 2π(f + p)` passes 0.5, three times more at the alpha `⌊510·(S − 0.5)⌋`; then the same turned a further π.
  Two opposite fans of rays flat about the bearer, their leading rays the longest, going round and flashing.

## The Dwarf's greed

**Confirmed** by code unless marked otherwise.

- The spells' executor's case 55 (`0x528A87`), below 0.5 of the clip left, makes an object 1155 (`FX_DWARF_GIER`, `cParticleSystem_dwarf_gier`, its virtual table `0x898E2C`, constructor `0x7BB540`, start `0x7BB8D0`, run `0x7BB620`, draw `0x7BB830`) at the caster, its FX event `0xA1` from him to him, which follows him at `Bip01 Neck`; `DWARF_GIER` (2106) plays.
- Its constructor takes `particle_spark07.tga` and a Direct3D light of the kind 2.
- The start: its seconds the spell's value 0 at its level, `19 + L`; his effect 42 (docs/re/arts.md, "The Dwarf's spells"); a block of the size 3 ± 2 at a point within (18, 18, 20) of (0, 0, −15) from the neck, still, every 0.007 s (1.5 and 2.2 times as long at the lower details); a layer of the life falling by 800 a second (0.32 s) and the size growing by 1; two ramps from black to (223, 153, 17), the gold, over 60 entries, held over 140, to black over 56, and the same in the white (254, 254, 254).
- The run: the clock on; its sparks aged, and within its seconds made; past them it ends with its last spark.
  Its light's time down by `dt`; below 0 it is 0.2 again and the light leaps to a point at random within the block about the neck (its rolls of `z`, `y`, then `x`); its colour `2·sin(5π·τ)·(1, 0.5, 0.1)`, `τ` the time left, flaring up and out over each 0.2 s.
- The draw: its sparks as `PARTICLE_SPARK07` billboards in the gold ramp, added whole (the flags `0x19`); then again in the white ramp at 0.4 of their size.
- **The system** (`0x7BB8D0`) holds 100 particles (its maker `0x5A2D40`'s count), its flags `0x202`, so that it stands at the neck each frame and its sparks lie about its origin and ride with it.
  Its block's numbers are those above (the size `+0x08` 3 and its spread 2, the place `(0, 0, −15)` and its spreads `(18, 18, 20)`, the interval 0.007 s, the count `+0x5C` the system's 100), its layer's life −800 and size +1.
  Both ramps' alphas are 0, which the draw, added whole (`ONE`, `ONE`, the alpha test off), leaves unused; its draw's factors are 1.0 and 0.4 (`0x7BB830`).
  So about 46 sparks live at once at the detail 2, every one within 18 across and 20 up or down of a point 15 below his neck, much of that box inside his chest, beard and head, where the depth test hides them.
  **Seen**: the object 1155 came 1.17 s after the order, some 45 of its 100 slots living from its clock's 0.43 s on, its sparks within the box about the neck, from his feet to his head, of the sizes 1.1 to 5.3, each drawn twice (docs/re/evidence/effects.md, "The greed's sparks probed").
- **Its stars on the screen**, the Dwarf of the level 1 by noon at the zoom 1:
  **Seen**: some 7 to 12 small four-pointed gold stars at once from his head and shoulders down to his belt, none over his legs, their white cores fewest as he faces the screen's right and most as he faces its left (docs/re/evidence/effects.md, "The greed's sparks probed", "The greed's stars beside the game's" and "The greed's stars in three facings").
  The other 35 or so are inside or behind his body, where the depth test hides them, or dim at their ramps' black ends (**hypothesis** for the share of each).
- **What dims them** (docs/re/evidence/effects.md, "The greed's draw probed in three facings"):
  - **Seen**: the greed is drawn after its bearer whatever his facing, a sixth model after it as he faces left (**hypothesis**: a creature of a later cell), its sparks drawn alike and its box at his figure's centroid in every facing; with the billboards' depth test turned off (`0x761B00`'s `0x643430(1, 1)` made `(1, 0)`) the white cores as he faces right are as few, so that his body is not what hides them.
  - **Seen**: at 4134,2656 and at 4133,2657, the save's cell, the crown of a tree of a later row lies over his whole figure, faded about him and laid over him and his sparks, and each core under its leaves is dimmed to some 200 of 255; at 4134,2658 its faded edge lies over the screen's right of his figure, and at 4132,2658 none (docs/re/drawing.md, "The trees about the heroes", "The effects under a faded tree"; docs/re/evidence/effects.md, "The crown over the Dwarf in the greed's frames" and "The level-up's sparks moved before the Dwarf").
    The dimming is an **estimate** by the brightest pixels.

## The Dwarf's armour and steel

**Confirmed** by code unless marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The armour (58) | 1021 `FX_PANZER` | `cParticleSystem_panzer` (`0x898CFC`) | `0x7B7800`, `0x7B7B50`, `0x7B78E0`, `0x7B79A0` |
| The steel (59) | 1022 `FX_STAHL` | `cParticleSystem_stahl` (`0x898DC8`) | `0x7B9F00`, `0x7BA240`, `0x7B9FE0`, `0x7BA0A0` |

- The spells' executor's cases 58 (`0x52869E`, below 0.5 of the clip left) and 59 (`0x52888F`, below 0.2) make one at the action's target, else the caster, with the FX event `0x99` or `0x9E` from the caster, which follows the target at its bone 0; `DWARF_PANZER` (2108) or `DWARF_STAHL` (2109) plays.
- Each takes its texture, `fx_dwarf_panzer.TGA` or `fx_dwarf_stahl.tga` (a white ring of runes about a glyph, opaque on black), and a Direct3D light of the kind 2.
- The start: its seconds the spell's value 0 at its level (the armour's `44 + L`, the steel's `29 + L`), its target's effects (docs/re/arts.md, "The Dwarf's spells": the armour's effect 35 and its action 6, the steel's effects 56, 1 and 2).
- The run: the clock on; the fade up by 0.5 a second to 1 (2 s); held until the clock passes its seconds less 0.5; then down by 0.5 a second, and below 0 it dies.
- The draw: with `c = cos 0.5425·t`, the armour's colour `R = 0.15 + 0.35·(1 + c)`, `G = 0.15 + 0.35·(1 − c)` and the blue 0.137 (its vertices' 34), the steel's `R = 0.25 + 0.2·c`, `G = 0.25 − 0.2·c` and the blue 1; the light of that colour at its place, unfaded.
  Its texture flat (`0x7631E0`) of the half side 45 at the alpha `⌊140·f⌋`, turned by `−0.6524·t` (the steel's `+0.6524·t`), depth tested, added by its alpha; then 70 copies, the `i`-th `i·0.2·(sin t + 2)·f` over it at the alpha `⌊45·(1 − i/70)·f⌋`: a column of rings breathing up and down, its colour swinging between red and green.

## The call of death's sign

**Confirmed** by code unless marked.

- The creature events' handler (`0x52E590`, at `0x5339F3` and `0x533ABD`), at the death of a creature whose killer holds the effect 46 (the call of death's, `0x5539D0` on the killer's `+0x3A8`), makes an object 1010 (`FX_CALLOFDEATH`, `cParticleSystem_callofdeath`, its virtual table `0x898B40`, constructor `0x7AFB80`, start `0x7AFD70`, run `0x7AFC10`, draw `0x7AFC60`) at the corpse, its FX event `0x8B` from the dead creature with no target, its point the corpse's place at the ground's height (`0x636310`), its direction `(S, 0, 0)`, `S` the dead type's size (`0x428CE0`, `items.pak +0x14`, 50 for 0); the handler's case `0x8B` stands it at its point.
- Its constructor takes `Fx_transdim_sign.tga` (`+0x20B0`); its particles are not used.
- The start: its size `S` (`+0x20AC`), its clock 0 and its fade (`+0x20A8`) 3; `VAMP_SHORTCAST` (2078) once at its owner.
- The run: the clock on by `dt`, the fade down by `1.7·dt`; at 0 or below the fade is 0 and it dies, 1.76 s on.
- The draw, nothing while the clock is 0: `⌊f⌋` flat quads of the sign (`0x7631E0`) of the half side `1.4·S`, white and opaque, the `j`-th turned by `0.3/(t + 0.2·j)`; then one more of the alpha of the fade's fraction, turned by `0.3/(t + 0.2·⌊f⌋)`; at the corpse on the ground, depth tested, added by their alpha.
  The turn falls as the clock runs: the signs spin, braking.

## The Seraphim's casts

**Confirmed** by code unless marked.

- `cParticleSystem_sera_sm_cast` (844, `FX_SERA_SM_CAST`, its virtual table `0x8982E8`, constructor `0x7905E0`, start `0x790CE0`, run `0x790680`, draw `0x790820`) takes `PARTICLE_SPARK06` and `PARTICLE_SPARK07`, and does by its art (`+0x2568`, of the event's `+0x3C`) one of two sights; any other art's object dies at once.
- **The charge (1018).** The BFG's first run makes it as its clip starts (`0x506077`) at the Seraphim, the FX event `0x43` following her at the bone 22 (`Bip01 R Finger3`, the handler `0x5A522D`); the bit `0x10` of her `+0x200` keeps it to one.
  Its start: the sparks' start 3.0 s and its seconds 4.3; a block of the size 3 ± 0.3, the velocity 0 ± 45 on each axis and the interval 0.01 s; a layer of the life falling by 300 a second (0.85 s), the size by 0.1 and the pull 50; `HELF_CAST_LANG` (2065) once.
  Its run: from 3.0 s its Direct3D light (0.7, 0.7, 1), of the kind 2, moved to its place at each update; from 3.0 s its sparks age, and until 4.3 s it makes them at its place; past 4.3 s it lives while a spark does; its clock on last.
  Its sparks stand in the world, as the bolts' do ("The bolts' sparks in the world"): each is born at the finger's place of its moment, then moves by its own velocity and is pulled toward the finger's place of the moment by the pull 50 (the flags `0x200` at the start's end, the emitter `0x764760` and the ageing `0x7640C0`, as the bolts').
  Its draw: its sparks as `PARTICLE_SPARK07` billboards in its ramp, added whole (the flags `0x19`); then until 4.3 s one glow at its place of (160, 160, 255), depth tested, added whole: to 3.0 s of the style 2 (`PARTICLE_GLOW05`) and the half side `7t`, after of the style 4 (`PARTICLE_SPARK07`) and 30.
- **The bolts (1019).** Once less than 0.35 of the art's clip is left, as her effect 17 comes, it makes two (`0x504B96`, `0x504C4F`), at the bones 1 (`Bip01 L Hand`) and 2 (`Bip01 R Hand`), each for `29.5 + 0.5·L` s, the effect's seconds; `SERA_CAST` (2071) once each.
  Its start rolls four axes, each three uniform numbers of −1 to 1 made unit, and its phase 0; at its first update a burst of its 200 sparks, of the size 2.5 and the velocity 0 ± 60 on each axis, their life falling by 400 a second (0.6375 s) under the pull 250.
  Its run: the phase on by 5 a second, wrapped at 2π; its sparks aged; past its seconds it dies.
  Its draw: for each axis 20 glows of the style 5 (`PARTICLE_GLOW03`), the first at the hand plus `(6, 0, 0)` turned about the axis by the phase (the local matrix's translation 0), each next turned a further 0.15 about it, the `i`-th of the half side `0.1·i`, of (96, 96, 192), depth tested, added whole; then its sparks as `PARTICLE_SPARK06` billboards in its ramp.
  It is the Wood Elf's multi-shot's sight (861) but for its four headless comets 6 from the hand, their glows' sizes and its colours.
- Both share the ramp whose entry `i` is `(⌊i/2⌋, ⌊i/2⌋, i)`, pale blue at a spark's birth and black at its death, and the ageing `0x7640C0`, which pulls every spark toward the system's place by its layer's pull.
- **The bolts' sparks in the world**: the system's place follows her hand, and its sparks burst from that place and age in the world, pulled toward its place of the moment by the pull 250.
  **Seen**: in twelve runs her hands stayed within 3 units of the burst's place until 0.25 to 0.3 s after it and then moved 16 to 18 units by 0.45 to 0.5 s, while the sparks' mean place moved 2 to 5 units, 13 to 15 behind the hand (docs/re/evidence/effects.md, "The Seraphim's bursts over her figure").
- **Her energy bolts' start**: in the frame of her act one 856 of the variant 2 in `0xFF8080FF` starts at her sword, the one item in her hands (500 slots; "The level-up's sparks"), and the two 844s (200 slots each), and no cast's sight (791).
  **Seen**: all three started in one frame, 1.38, 1.41, 1.42 and 1.48 s after the order in four casts (docs/re/evidence/effects.md, "The Seraphim's energy bolts' start probed").
  **Seen**: at 1.3 s the sword still in her hand; at 1.5 and 1.7 s a pale grey-white puff at each hand, the 844s' bursts, and a smaller one by her foot at the sword's tip, the 856's sparks; at 2.0 s the bolts' arcs about her hands, the puffs fading (docs/re/evidence/effects.md, "The Seraphim's energy bolts' start probed").
  Her turn and her clip are docs/re/arts.md's ("The maker's turn").
- **The bolts' bursts over her figure** at 4133,2660, under no crown, 0.18 to 0.22 s after the bursts, their light measured in the box of "The puffs and the crown, measured" above (**seen**: docs/re/evidence/effects.md, "The Seraphim's bursts over her figure"):
  - The 844s' sparks add the most lifted 80 units clear of her and less in place, and over the 856 they keep some 0.6 of their light: what they add is lost where the 856 has already lit a pixel toward white.
  - The 856's own light, her sword's 500 sparks of the size 7 ± 3, is some 0.2 per square unit of its sparks' sizes; her body hides some 0.08 of it, and its glare at her right hip spreads over her hip and thigh.
  **Seen**: with the 856 in place, the 844s' sparks lifted added 882 and 911, and in place they turned 736 and 754 pixels white and kept 0.90 and 0.96 of their light moved toward the viewer, in two runs near those ages (**estimate** for the ages; docs/re/evidence/effects.md, "The Seraphim's puffs and the crown").
  **Seen**: at 4133,2657, under the crown, the bursts turned 40 pixels white; with no crown over her they show a white glare with violet rims (docs/re/evidence/effects.md, "The Seraphim's puffs and the crown").

## The Wood Elf's sights

**Confirmed** by code unless marked, **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The changeling (36) | 845 `FX_CHANGELING` | `cParticleSystem_changeling` (`0x8983EC`) | `0x795B30`, `0x795E20`, `0x795BC0`, `0x795C00` |
| The changeling's ring (36) | 888 `FX_CHANGELING_CAST` | `cParticleSystem_changeling_cast` (`0x8986CC`) | `0x7A13C0`, `0x7A1750`, `0x7A1450`, `0x7A14C0` |
| The speed (37) | 846 `FX_HIGHSPEED` | `cParticleSystem_highspeed` (`0x8984BC`) | `0x79A750`, `0x79AB70`, `0x79A840`, `0x79A8F0` |
| The plants' healing (42) | 851 `FX_NATUREHEALING` | `cParticleSystem_naturehealing` (`0x898520`) | `0x79BE50`, `0x79C1D0`, `0x79BEF0`, `0x79BF60` |
| A soul's mark (41), and other marks | 779 `FX_TEMPTEX` | `cParticleSystem_temptex` (`0x897990`) | `0x76DA70`, `0x76DD40`, `0x76DAC0`, `0x76DB40` |
| The multi-shot's sight (1005), and 1061's ring | 861 `FX_ELVE_SM_CAST` | `cParticleSystem_elve_sm_cast` (`0x8983C0`) | `0x7950A0`, `0x795880`, `0x795140`, `0x7952C0` |

- Only 846 calls the light manager: a Direct3D point light of (0.2, 1, 0.2) for each of its two objects, moved to the system's place at each draw.
  None sets a world light; none of the billboards passes the tint flag `0x40`, so 845, 846, 851, 861 and 888 keep their colours by night, and 779 alone is tinted.
- **The changeling (845).** As the local hero's spell 36 changes a creature (`0x525E5A`, the object made at the creature's place, or the one of its reserved id reused where it lives), or as its effect 20 ends and the taker changes it back (`0x587F91`, its start run before the creature's type and model are given back, so of the animal's figure), an object is made with the FX event `0x45`, whose case (`0x5A4B90`) places it once at the creature's `Bip01 Neck` at its first draw (the flag `0x40`); it does not follow the creature after.
  Its start bursts up to 500 `PARTICLE_SPARK06` sparks at the skinned vertices of the creature's model as it stands (every `⌊V/500⌋`-th of its `V` vertices), in (128, 255, 128), added whole, of the size 5 ± 2 shrinking by 2 a second, never ageing.
  At the change they fall (the buoyancy 150 ± 30, the velocity ± (3, 3, 0)) and bounce at the ground without loss (`0x7645C0`, the mode 0, at the system's height less its `+0xA4`, which `0x5A6680` sets to the ground's height under the object); at the change back they rise ever faster (the buoyancy −150 ± 30).
  The sparks stand in the world where the vertices were (**hypothesis**: the vertices in the models' frame as last drawn); each lives `size/2`, 1.5 to 3.5 s, and the system ends with its last.
  The change's start gives the effect 20 of one of the 14 animal types at random and plays 2064 once.
- **The changeling's ring (888).**
  The spell 36's cast (`0x51E110`, its case for 36, `0x51FF65`–`0x5201F7`) makes it as the cast starts, before the act that changes the creatures at 0.35 of the clip (docs/re/arts.md, "The Wood Elf's spells"), besides the two sights 791 of the style 10 at her hands ("The casts' sights") and `HELF_CAST` (2059) at her.
  It makes up to 16 objects 888, the `i`-th (0 to 15) 200 from her place at the angle `i·π/8 + π − 0.5` (`0x8910EC`, `0x8910E8`, `0x890D48`): its `x` her `x` plus `200·sin`, its `y` her `y` plus `200·cos`, each truncated to a whole unit.
  Each is made only where that place on her floor may be walked on (`0x636890`), at the height of the ground or her floor there (`0x449950`), by `sdk_CREATE` (`0x5200F9`), and sent the FX event `0x69` with `i` and that place as its point (`0x52017A`); so a ring beside a cliff or a wall has gaps.
  `HELF_VERWANDLUNG_CAST` (2063) plays at the objects 0 and 8 as each is made, at neither where it is not made (`0x5201A9`–`0x5201DE`).
  The handler's case `0x69` (`0x5A498E`, its code at `0x5A5A29`) keeps the caster's id and places the system at the event's point (`0x7CBB00`) before its start; the start clears its flags (`+0x7C`), so that it stands where it was made and follows nobody.
  Its constructor (`0x7A13C0`, 100 particles) takes `PARTICLE_GLOW03`; it has no light, its radius `+0x9C` left 0, and its type's light flag `0x20000` (the radius 40) gives none ("Lights").
  Its start (`0x7A1750`): the clock 0; one layer, its life falling by 200 a second (1.275 s) and its size growing by 5 a second; one block of the buoyancy −20 ± 10, the size 5 ± 2, the velocity (0, 0, 15) ± (0, 0, 3), born at (0, 0, 10) ± (3, 3, 5) from its place, one every 0.05 s times the detail's factor; its ramp's entry `i` the colour `(⌊48·i/256⌋, ⌊255·i/256⌋, ⌊64·i/256⌋)`, green at the birth and dark at the death.
  Its run (`0x7A1450`): the clock on by the frame's time and its particles aged; while the clock is below 1.0 s it emits at its place, and after it the system ends with its last particle, near 2.3 s.
  Its draw (`0x7A14C0`), untinted by the night: while the clock is below 1.5 s a flat quad (`0x7631E0`) of `PARTICLE_GLOW03` at its place, of the half side 40, in (48, 255, 64) at the alpha 255 to 1.0 s and `⌊255·(3 − 2t)⌋` after, so that it fades out from 1.0 to 1.5 s, added by its alpha (`SRCALPHA`, `ONE`), its depth tested; then its particles as `PARTICLE_GLOW03` billboards facing the camera in its ramp, added whole (the flags `0x19`).
  So each object is a column of green glows rising ever faster, some 45 high as they die (**estimate** from the block and the buoyancy), on a green pool 80 across; the 16 pools, 1,280 together against the ring's 1,257 round, touch into a band 400 across about her.
  **Seen**: at 3440,2703 11 of the 16 were made, those on the cliffs' edges left out, so that the ring stood open at its left and right ends (docs/re/evidence/effects.md, "The changeling's ring at 3440,2703").
  **Seen**: a band of green glow lay about her with a bright column at each object from 0.24 to 0.8 s after they were made, fading at 1.1 s and gone at 1.37 s, as the goblins changed; the columns were thinner at 1.75 s, a few specks at 2.23 s and none at 2.93 s (docs/re/evidence/effects.md, "The changeling's ring at 3440,2703").
- **The speed (846).** The spell 37 makes two objects at the bearer's root, riding with it, for the record's value 0 (19 + L s, at most 60), each its loop 2010.
  Each emits squares drawn with the identity matrix in place of the camera's, so that they lie flat on the ground about the bearer's feet, turned at random, added whole in a ramp of their life of 1 s, born within ± 5 and drifting ± 5 a second.
  The first: `PARTICLE_TWIRL02` every 0.1 s, of the half side 40 ± 1, its ramp green, yellow, green, cyan, deep blue, sea green, blue and near white.
  The second: `PARTICLE_DOTS02` every 0.25 s, of the half side 30, its ramp at half brightness from dark blue through teal and green to grey.
  Their ramps are keys of the start (`0x79AB70`) handed to `0x763F50` (`0x79AF1D`), each colour a float in 256ths, every alpha 1, here the 256ths:
  the twirls' (`0x79ADB2`–`0x79AF01`) from (20, 255, 22) through (249, 233, 18) over 53 entries, (80, 243, 13) over 54, (17, 245, 252) over 12, (22, 23, 252) over 12, (6, 254, 155) over 57, (27, 69, 255) over 56 and (237, 240, 255) over 12;
  the dots' (`0x79AC69`–`0x79AD27`) from (5, 25, 127) through (3, 127, 111) over 119, (40, 127, 8) over 14, (50, 127, 6) over 110 and (120, 127, 119) over 13.
  Both grow from 0.2 of their size by 0.66 a second; both go at once at the spell's end.
  The run (`0x79A840`) raises the growth `+0x252C` from 0.2 by 0.66 a second up to 1 and writes the block's size `+0x24D0` as the growth times 40 (the twirls) or 30 (the dots), so that a particle keeps the size of its birth's moment; the draw (`0x79A8F0`) passes the flags `0x1D` to the billboards (`0x761B00`: the ramp's colour at the life, turned, `ONE` both source and destination), so that each square adds its ramp's colour times its texel, its alpha of no part.
  **Seen**: over some 600 billboards of about two frames, each of the 194 twirls (the half side 40 ± 1) held the colour of the twirls' ramp at its life, and each of the 76 dots (the half sides 30 and 26) the dots' ramp's, within 1 of 255 on each channel (docs/re/evidence/effects.md, "The speed's ramps probed").
- **The plants' healing (851).** The spell 42's object follows the bearer's root for 3 s, emitting one particle every 0.01 s (times the detail's factor), left in the world.
  A particle rises (the buoyancy −35 ± 10, the velocity (0, 0, 15) ± (15, 15, 5)), born within ± 12 of the root, of the half side 3, in a colour at random about the grey 128 (± 127 each channel), living 1.457 s.
  It is drawn as `PARTICLE_BUTTERFLY01`'s 64 frames by its age, laid over by its alpha, then `PARTICLE_GLOW03` in (80, 80, 80) added whole.
  The object asks the heal (the action 3) at its start; the executor plays 2060 at the bearer.
  Its butterflies are opaque from their birth to their death: the start (`0x79C1D0`) sets the block's colour `0xFF808080` and its spread `0x7F7F7F` (`0x79C2EE`, `0x79C2F8`), so that each particle's colour is rolled in its three channels and keeps the alpha byte `0xFF`, and the draw's flag `0x20` ORs the life into that byte, which changes nothing ("The billboards").
  **Seen**: each of the 398 particles drawn in one frame of the healing held a colour word whose alpha byte was `0xFF`, whatever its life, from 60 to 255 (docs/re/evidence/effects.md, "The healing's butterflies probed").
  **Seen**: from 1.4 to 4.0 s after the order its butterflies stand about her up to her chest as opaque specks of every colour (docs/re/evidence/effects.md, "The healing's butterflies beside the game's").
- **A soul's mark (779).** The spell 41 lays at each soul's starting point (`0x526B49`) a square of `FX_STREAKS01` (a black blot with streaks raying out, on an alpha mask) of the half side 30, flat on the ground at a turn at random, laid over by its alpha in the light's colour, for 10 s, its alpha then falling by 0.25 a second.
  Its kind 6 puts it in the list 0, under what stands on the ground.
  The same class lays a creature's blood under its burst of `VIOLENCE` (60 s, the half side 45) and the body parts' (30 s, 25).
- **The multi-shot's sight (861).** The art 1005 makes it at the Wood Elf's `Bip01 L Finger3` for the art's seconds (20 s).
  `min(L + 1, 6)` comets circle the hand 4 from it (`(4, 0, 0)` turned about each axis, `0x7952C0`) on axes at random at 5 radians a second: each a `PARTICLE_SPARK07` star of the half side 5 and 20 `PARTICLE_GLOW03` glows behind it of the half sides `k/15`, in (128, 255, 128), added whole.
  At its first frame 200 `PARTICLE_SPARK06` sparks burst out at up to 60 along each axis and are pulled back to the hand (250 a second), from (127, 255, 127) to black over 0.64 s.
  The sparks stand in the world, pulled toward the hand's place of the moment, as the bolts' of 1019 do ("The bolts' sparks in the world"; **confirmed** by code, not seen).
  The 861's start for 1005 (`cParticleSystem_elve_sm_cast`, `0x795880`) gives its block and its layer the 844's values for 1019 (`0x790CE0`): the size 2.5, the velocity's spread 60 on each axis, the life's rate −400 and the pull 250 (`+0x24CC`), with the flags `0x200`, the system following its bone at each frame, and a burst at its clock's 0.
  Its run (`0x795140`) and its draw (`0x7952C0`) make, age and draw the sparks through the same base functions as the 844's run (`0x790680`) and draw (`0x790820`), line for line: the emitter `0x764760`, the ageing `0x7640C0`, which pulls each spark toward the system's place of the moment, and the billboards `0x761B00` of the flags `0x19`.
  They differ only in the comets (`min(L + 1, 6)` against 4, each led by a star and 4 from the hand against 6, their glows of the half sides `k/15` against `0.1·i`), their colour (128, 255, 128) and the sound.
  **Seen**: at the level 1 its 200 sparks stand at her hand at its first draw, all of the life 255 and the half side 2.5, one life for all of them thereafter (docs/re/evidence/effects.md, "The multi-shot's burst probed and paced").
  **Seen**: their mean distance from the system's place grows to about 7.4 (the farthest about 17) by 0.27 to 0.30 s of its clock and falls back to about 3.6 by 0.58 s; the last is drawn at 0.62 s at the life 15, none at 0.66 s (docs/re/evidence/effects.md, "The multi-shot's burst probed and paced").
  **Seen**: a whitish green flash at her left hand some 0.1 s after the order, a cloud of green sparks about the hand at its widest 0.2 to 0.3 s after its first frame, a compact blob at 0.4 to 0.5 s, a small star at 0.6 s, and the comets alone from 0.7 s after the order (docs/re/evidence/effects.md, "The multi-shot's burst probed and paced").
  A `Rundum` with a bow (1061) makes it for 1.3 s at the shooter's root: a horizontal ring of 50 `PARTICLE_GLOW03` glows through the left hand's place, biggest beside the hand and none on the far side, the last on the hand, and a `PARTICLE_SPARK07` star of the half side `25·(1.3 − t)` there, all shrinking away.
  The shot sends it the FX event `0x54` with the point of its `Bip01 L Finger3`, the bone 0 to follow and the art 1061; the system follows the shooter's root (`+0x7C` `0x200`), by its place alone, and at its first run keeps the hand's point as an offset from the root along the ground, its height the hand's own; it emits nothing, has no light and no sound, and ends past 1.3 s.
  Its draw: the glow `i` of 50 (style 5) at the offset turned about the upright by `(i + 1)` steps of `2π/50`, from the models' `x` toward `y`, so that the last lies on the hand, of the half side `0.2·|i − 25|·(1.3 − t)` (6.5 a step past the hand, none on the far side); then the star (style 4) at the hand of the half side `25·(1.3 − t)`; all in (128, 255, 128), added whole, depth tested, untinted.

### The speed's ring seen

- **Seen**: a flat ring of green, yellow, cyan, blue and white swirls about her feet, growing over its first second (docs/re/evidence/effects.md, "The speed's ring at the Wood Elf's start").
- **Seen**: from the order to the cast's start (`0x51E110`) 0.02 s, and from the cast's start to the system's (`0x79AB70`) 0.767 to 0.800 s (docs/re/evidence/effects.md, "The speed's onset beside the game's").
- **Seen**: the ring once grown reaches some 72 pixels right of her and some 32 down the screen before her at the zoom 1, as quads of the half side 40 give, and less at 2.0 s, before the last particles born small have died (docs/re/evidence/effects.md, "The speed's ring once grown, measured beside the game's").
- The red that the ring adds a pixel fell from 18 to 7 between 2.8 and 6.0 s of one capture while its green and blue held, as the orange health ring under it would if it faded (**hypothesis**: the health ring's timer not read; docs/re/evidence/effects.md, "The speed's ring once grown, measured beside the game's").
- At 4133,2657 the crown of the tree on her right lies over her and her ring, faded about her point and blended over the effects of her cell, which it dims there by some quarter (docs/re/drawing.md, "The effects under a faded tree").
  **Seen**: the ring grey under the leaves on her right and her legs veiled (docs/re/evidence/effects.md, "The speed's ring once grown, measured beside the game's").
- In the identity matrix the billboards' template lays each quad's texture with its top row toward the viewer, and `PARTICLE_TWIRL02` is no turn of its own mirror image, so that its mirror image would swirl the other way round ("The turns about the upright and the quads' sides").
- **The ring's light, held still** at 4133,2660, the world paused 3.0 s after the order (**seen**: docs/re/evidence/effects.md, "The speed's ring held still beside the game's"):
  - Each of the two systems holds a vector of 250 particles, the dead zeroed; 10 twirls and 4 dots live at once, as one every 0.1 and 0.25 s living a second gives.
  - The particles' own colour `+0x34` is 0, their ramp's colour taken at the draw (the flag `0x08`).
  - The blend adds and clips alone, the twirls' light the sum of each one's, clipped at 255.
  - A lone twirl adds about its ramp's colour times `PARTICLE_TWIRL02`'s mean value times its quad's area on the screen, and the twirls drawn so, the texture filtered bilinearly in its values, fit the frame within a few of 255 a pixel on the mean.

## The body parts

**Confirmed** by code unless marked.

- **The throw.** A creature's burst under `VIOLENCE` (`0x4E8DA0`, docs/re/fight.md, "The burst") makes each part an 800 (`FX_BODYPARTS`) at the creature's place and sends it the FX event 9 with the part's model type (`0x427650` by the gib set and the part), the set's colour (`0x427160`) and the creature's point.
- **The event 9** (`cObjectFX`'s receive `0x5A3840`, its case `0x5A5447`): a horizontal direction at an angle at random (0 to 2π), a time `T` of 0.2 to 1.2 s (`rand()/32767 − 0.8 + 1`), a hop's height `H` of 20 to 70 plus the event's `+0x28`, a rate `ω` of 6 to 12 radians a second, and the ground's height under the event's place on the ground's layer (`0x636520` with 0, `0x5A551A`), taken once.
  The event's `+0x28` is the height of the creature's model position (`+0x84`), which the throw takes as its point (`0x4B2FF0` at `0x4E9161`), so that a creature on raised ground throws its parts the higher by it.
- **The hop** (`0x5A6680`, the system's flag `0x800`): with `t` its time and `s = (T − t)/T`, it moves along its direction at `300·s` units of the models' frame a second (the system's speed `+0x98`), at `s·H·|cos ωt|` over that ground.
  Its place goes to the world through `0x5AA330` (`0x5A7017`; "The frames of the offsets about a point"): 300 a second is 455 world units a second across the screen and 407 up or down it.
  At each crossing of `cos ωt` through 0 it bounces (`0x5AA560`), laying a 779 of the set's blood at its place (30 s, the half side 25) where the set has a blood texture (`0x4271E0`).
  A cell it hops into that may be neither walked on nor flown over by an arrow (`0x636D20` at `0x5A7039`) turns its direction about (`0x5A703E`), the system left in it; past `T` the system takes the flag 4: it lies.
  The Daemon's breath of fire (`0x3EE`) flies by the same code, its bounces making its flames (docs/re/arts.md).
- **The system** (`cParticleSystem_bodyparts`, `0x897F60`; its constructor `0x783810`, start `0x783B50`, run `0x783900`, draw `0x7839C0`).
  Its start takes the event's model type (`+0x3C`) and colour (`+0x38`, on the four corners), its end 30 to 60 s from its start (`(rand()/32767 + 1)·30`), two turns from 0 at 2 to 4 radians a second each (`2·(rand()/32767 + 1)`), and its trail: a puff of `PARTICLE_CLOUD01` every `0.01·f` s (`f` 1, 1.5 or 2.2 by `DETAILLEVEL` 2, 1 or 0), living 0.85 s (its life falling by 300 a second), growing by 15 a second.
  The trail's block at `+0x20DC` is an emission block ("An emission block"): a buoyancy of 2, a size of 3 ± 1 (`+0x20E4`, `+0x20E8`), an angle of π ± π, a velocity of ± 2 (`+0x2108` … `+0x2110`) and a place of ± 3 (`+0x2120` … `+0x2128`) along each axis.
  Its run: the turns go on and the trail is emitted along its way while it flies; landed (the flag 4), both stop; past its end it goes.
  Its draw: the part's model at its place at twice its size (`0x6539D0` of 2), turned about the models' `x` by its first turn (`0x653910`) and then about `y` by its second (`0x653850`), lit as the world's models; then its trail as billboards of the flags `0x46` (the corners' colour at the alpha of the life, turned, tinted by the light at it), laid over by their alpha; the start clears the alpha byte of the set's colour (`0x783B50`, `& 0xFFFFFF`), so that the life alone is the puffs' alpha ("The classes' alphas").

## The burning light and the holy conversion

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The burning light | 816 `FX_BURNINGLIGHT` | `cParticleSystem_burninglight` (`0x897E64`) | `0x77F5C0`, `0x77FA60`, `0x77F6B0`, `0x77F840` |
| The holy conversion | 806 `FX_HOLYCONVERT` | `cParticleSystem_holyconvert` (`0x897F20`) | `0x7827D0`, `0x782EF0`, `0x782A60`, `0x782AD0` |

- The burning light (200 particles, `PARTICLE_SPARK06`, no light): the FX event `0x2B` follows its creature at its neck (3), else its root.
  Its makers: the Seraphim's irritation (18) at the act, for the record's value 0 times its factor (docs/re/arts.md); every knock-back, the creature's event 3 (`0x531BB6`), for 3 s; the Dwarf's 1083 on its held target, its flyer's blows, the Gladiator's 1003 at each creature it stuns (made on the Gladiator himself, for 0.5 s, and **seen** there, nothing at the stunned: docs/re/arts.md, "The Gladiator's"), the stun of 862 (0.5 s) and the laser stare of the types 203, 351 and 352.
  Its start: its spread the half of its creature's size (`items.pak +0x14`, 50 for none); its seconds the event's array `[1]` read as an unsigned whole (`0x77FAF0`–`0x77FB0F`), 0.5 where it is 0, and the record's value 0 times its factor where the array's `[13]` names a record (the irritation, its action 7, the hold).
  Its run, skipped for a frame longer than a second: until its seconds, each time its timer of 0.01 to 0.2 s runs out, 30 sparks burst together at a point within its spread across and 10 up and down of its place, falling (a buoyancy of 30), of the size 4 ± 2 shrinking by 2 a second, turned at random, flying ± 17 on each axis, living 1.02 s, left in the world; it ends with its last spark.
  Its draw: the sparks turned and added by their alpha, from (0.7, 0.7, 1) to black over their life, untinted.
  **Seen**: at the stun of 862 (docs/re/fight.md, "The rare effects") three bursts beside the goblin's head and shoulders at 0.05, 0.22 and 0.40 s, each a white ball as it is made, which scatter into small pale blue sparks, fall, and are gone 1.2 s after the stun (docs/re/evidence/effects.md, "The flashes of the variants 0, 6 and 8").
- The holy conversion (40 particles, `PARTICLE_GLOW03`; `GLOW01` loaded and never drawn; no light): the Seraphim's conversion (19) alone, at a target of no big type; its FX event `0x25` follows its creature at its head (20), standing there each frame with the bone's turn.
  Its start: its seconds the record's value 0, its action 7, the hold; its forty glows at `a = 2πi/40`, at `(10 − 0.2·(5 cos a + 2), 5 cos a + 2, 5 sin a)` in the head bone's axes, a ring of about 5 about the point (9.6, 2, 0), tilted by `atan(0.2)`, some 11°, off the plane across the bone's `x`, over the head.
  Its run: past its seconds its scale grows by 10 a second and its fade falls by 1; it ends faded.
  Its draw, unlit, added whole, untinted: at each glow a quad facing the camera of the half side of its scale in (100, 100, 255) times its fade, and at the glows of the indices 10, 20 and 30, counted from 0, one of eight times its scale in a grey of 64 times its fade: a halo over the creature's head.

**Seen**: the irritation's bursts of white and pale blue sparks about a goblin, and the conversion's white halo over its head (docs/re/evidence/effects.md, "The burning light and the halo beside the game's").

## The mortar's impact

**Confirmed** by code unless marked; **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The mortar shell's impact | 1020 `FX_GRENADEIMPACT` | `cParticleSystem_grenadeimpact` (`0x898CDC`) | `0x7B67E0`, `0x7B70A0`, `0x7B6BE0`, `0x7B6DD0` |

- Its constructor (300 particles) loads `fx_dwarf_explosion1` to `4` and its crater, `fx_krater04` or `fx_krater03` one in two, and lays out 75 tongues: each a quad turned on from the one before by up to a whole turn, its near edge from (−10, 10) to (10, 10) on the ground and its far edge from (15, 25) to (−15, 25) at a height of 21 to 33, across scaled by 0.3 to 1, of a cell of `explosion4`'s 2 × 2 grid at random.
- Its maker is the mortar's burst 1018's action 1 (`0x5B40C4`), at the shell's point on the ground 0.775 s after the burst; the FX event `0x97` places it there.
- Its start shakes the screen by 8 pixels (`cEventWeather` 7, the value 24) and plays 2115; no light of either kind; the hit flag `0x400` is its object's strike (docs/re/arts.md).
- Its run: while it bursts, its flash's half side grows by 200 a second and past 70 its alpha falls by 4, its cloud's grows by 170 and past 25 falls by 10, its tongues' scale grows by 4 and past 1.3 their alpha falls by 4; at its first run 210 sparks burst at its place, each of its block by a roll of 211 against their counts (150, 30, 30): the first of the size 3 ± 1 flying up at (0, 0, 150) ± (100, 100, 50), living 0.64 s, the others of the size 2 ± 1 turning, flying up at 130 ± 40 and falling (a buoyancy of 300 ± 50), living 1.02 s, bouncing on the ground; with all faded and the sparks gone (about 1 s) it waits until 10 s from its start, then its crater's alpha falls by a quarter a second and it ends (about 14 s).
  So its flash, from its full alpha, spreads to the half side 70 in 0.35 s and fades out over the next 0.25 s, its half side 120 by then, gone 0.6 s after the impact; when the impact comes after the order is docs/re/arts.md's ("The Dwarf's", 1086).
- Its draw: the crater flat on the ground, of the half side 50, laid over by its alpha and tinted by the night; while it bursts, `explosion2`'s flash flat on the ground added, `explosion1`'s cloud laid over, untinted; the tongues of `explosion4` scaled about its place, laid over and tinted; the sparks of `explosion3` facing the camera, each of its layer's frame, the first layer added and the others laid over (the byte `b` 0), untinted, the first's ramp from white through orange and grey to nothing, the others' white fading.

**Seen**: the Dwarf's mortar shell's flaming ring, dark cloud and crater at a goblin (docs/re/evidence/effects.md, "The mortar's impact beside the game's").
The sparks' roll of 211 against their counts, which sum to 210, sends its last value to a fourth block that the start never sets: about one spark of an impact's 210.

## The teleport

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The departure and the arrival | 774 `FX_TELEPORT_OUT`, 775 `FX_TELEPORT_IN` | `cParticleSystem_teleport` (`0x897A40`) | `0x771370`, `0x771E20`, `0x771410`, `0x771C10` |

- One class for both (500 particles, `PARTICLE_SPARK02`, its world light 170 constant; no Direct3D light, no sound of its own); the spell 1's executor (`0x522742`) alone makes them at the act, 775 at the arrival on the ground (the FX event 3, placed there) and 774 at the caster (the event 2, following him at his root, carrying the arrival), both of the cast's rate `s` (the caster's `+0x3E6` times 0.01).
  The spells 9 and 10 make none: the black magician's blink makes the object 856 (docs/re/ai.md).
- Its start: the arc and the height 0, its corners' blues `0xFF5566FF`, `0xFF6655FF`, `0xFF6666FF`, `0xFF5555FF`.
- Its run, by the time times `s`, skipped for a frame longer than a second: at its first, each spark on the ring at the angle 0 at its own rate of ± (0.5 to 3) a second, its bob's phase at random; each frame a spark on the ring at `(30 cos φ, 30 sin φ, 50 + H sin θ)` about its place, `φ` held within the arc and `θ` running at 1 a second, and one of 5001 breaking away at 10 to 20 a second outward from its place, falling by 90 a second, bouncing on the ground at 0.9 and shrinking by 2 a second from 7 until it is put back on the ring.
  Its stages: the arc opens by 6 a second to 2π, the height rises by 25 a second to 50, it holds 0.3 s, when the departure's puts the hero at the arrival (the event 8, `0x52F206`) and stays where he was and the arrival's rides on him; 0.3 s more; the height sinks and the arc closes as they came; it ends, `6.69/s` s after the act (the hero put at `3.35/s`).
- Its draw: its sparks of the half side 7, the loose ones' their life, now and then 10 to 12 more, facing the camera and added by their alpha in its corners' colours, untinted.
  The billboards' flags are 5 (`0x771C10`), the destination `ONE` and each quad turned by its particle's angle (`+0x30`); the run gives a spark its angle at random over a whole turn as it puts it on the ring, at its first frame and each time a loose spark comes back to it, and never turns it after (the class runs no common update, `0x7640C0`, which would add an angle's speed), so that each star of `PARTICLE_SPARK02` stands at a turn of its own, fixed while it rides the ring or flies loose.
- **The arrival's fog**: at the end of its hold the departure, as it sends its caster the event 8 that puts it at the arrival, stamps the land explored about the arrival's cell (`0x771B19`, `0x5997C0`) with the mask of the place and the time (2 in a dungeon, the renderer's `+0x9E0C`; 1 at night, `0x41BAB0`; else 0), whoever its caster; the creatures' moves stamp as the local hero's cell changes (`0x59825F`, docs/re/maps.md, "The lens and the fog of war"), so the local hero's arrival's disc is the one that his first cell there gives, and another caster's departure stamps the land about its arrival as well.

**Seen**: the two rings open as arcs, close into rings and rise into cylinders at the Mage's feet and at the arrival, white and blue (docs/re/evidence/effects.md, "The teleport's rings").
At 1024 × 768 the stars are a few pixels each and the rings saturate to white where they crowd, so that no star's turn can be told: the fixed turns are **confirmed** by code alone.

**The jump and the two pillars**:
- The run (`0x771410`) tests a stage's end before it steps on, so that each of the arc's and the height's stages ends a frame after its value is reached; the hold's 0.3 s are its timer `+0x20B4` (set by the start, `0x771E20`).
- At the hold's end, in one frame: the arrival (its `+0x20BC` 0) takes the flags `0x200` and follows its caster from then; the departure (its `+0x20BC` the caster) takes the flags 0 and stays at the place it last followed, sends its caster the event 8 with the arrival's place, which puts him there (`0x52F206`), and stamps the fog about it.
- So the jump is the departure's own act, and from it the two pillars stand at once, the departure's at the old place and the arrival's on him, each for its 0.3 s more, its sinking and its closing, `3.347/s` s after the jump (2.79 s at the Mage's rate of 1.2; docs/re/arts.md, "The Mage's other spells").
  **Seen**: two pillars after its jump at about 3.17 s after the order, the old one standing until between 4 and 6 s (docs/re/evidence/effects.md, "The teleport's two pillars").

## The healing

**Confirmed** by code unless marked; **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A heal | 784 `FX_HEALING` | `cParticleSystem_healing` (`0x897B00`) | `0x773F30`, `0x774330`, `0x773FC0`, `0x774120` |

- Its constructor (400 particles) loads `PARTICLE_SPARK02`; no light of either kind.
- Its makers send the FX event `0x10` (`0x5A49E6`: following the target at its root, the start's flag `0x200`): the spell 7's executor (`0x523A36`), the hero's or a healer's, at the order's object, else the caster; and the goblin mages' ball at each creature it lands among not hostile to its caster (`0x5A7336`), of the spell 7's record at ⌊caster's level / 4⌋, at least 1, its factor 1.
- Its start: a layer of the life −104, the size −8 and the angle +3 a second; its corners' colours, a hero's `0xFFFF0000`, `0xFFFF7F7F`, `0xFFFF0000`, `0xFFFF0000`, a creature's `0xFF8080FF` each; its sound 2020 once.
- Its first run: all its 400 particles on a ring of 20 about its place, each at an angle at random, the velocity (0, 0, 2), a buoyancy of −(80U + 10) (rising ever faster), the size 20 and an angle at random; and its action 3, the heal, once (`0x5B53A3`): the record's value 0 at its level times its factor times `1 + lore/100`, the caster's magic lore, given to the target up to its most health, with the effect 30 for 1 s keyed 100 (the event 6 of the sub-kind 3, whose effect 30 of the values 0 cures every poison); none where the caster or the target changed since the event.
- Its run ages them and ends with them (2.45 s); its draw turns them and adds them by their alpha in its corners' colours, whatever their life, untinted.

**Seen**: the Mage's heal as a white disk at his feet rising into a pink column and its sparks (docs/re/evidence/effects.md, "The healing beside the game's").
A soul's heal (docs/re/arts.md, "The Dark Elf's") and the Vampiress's bite's drain (docs/re/arts.md, "The Vampiress's") come by the same event 6 of the sub-kind 3 as the heal's, its effect 30 the adder's cure of every poison (docs/re/arts.md, "The effects", the row 30).

## The summoning

**Confirmed** by code unless marked; **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A summoning | 777 `FX_BIGSUMMON` | `cParticleSystem_bigsummon` (`0x897874`) | `0x7699A0`, `0x76A440`, `0x769C60`, `0x769FC0` |

- Its constructor (20 particles) loads `FX_TRIBALS3_VAMP`, `FX_TRIBALS3_VAMP_G`, `FX_TRIBALS3_ELVE` and `FX_TRIBALS3_ELVE_G`; no Direct3D light.
- Its makers send the FX event 4 (`0x5A3BE8`: at the event's point, following nothing), its `+0x38` the creature type, its `+0x3C` the colour of its caster's type (`0x427130`: the Wood Elf's (5) `0x40FF40`, the Vampiress's (6, 7) `0xFF4848`, any other's `0xE749FF`): the spell 3's executor (`0x523413`), the heroes' and the creatures' above the id 16, and the Vampiress's wolves 1026 and 1027 (`0x512B39`).
- Its start: its middle's colour at the alpha `0xAA`, its rim's at none; its flags 0; its sound 2002 (docs/re/sound.md).
- Its run, skipped for a frame longer than a second: its clock by the time, its phase by twice it; at its first run each particle's azimuth and elevation of a whole turn (6.28) at random and their rates of 1 to 3 a second either way by an odd roll, and ten bolts' steps of ±30 along each axis; each frame every particle at `80·(1 − cos φ)` along its angles from the middle (the phase before the step), the angles on by their rates within 6.29; its world light `⌊100·(1 − cos φ)⌋`; its bolts while φ lies within 2.9 and 3.4; once φ passes 3.0 its action 1 makes the creature (docs/re/arts.md); it ends as φ passes 6.28 (3.14 s).
- Its draw, `k = 1 − cos φ`: for a hero's summoning (`+0xA9` 0) its runes flat on the ground (the Vampiress's for her colour, else the elves'), the plain pair black at the alpha `⌊127k⌋` laid over by its alpha, of the half sides 55 turned by its clock and 40 against it, then the glowing pair grey at that alpha added whole; ten triangles from its middle 20 over its place to two particles each, laid over by their alpha with no depth test and no texture; while they show, ten white bolts of six points from the middle, a step its bolt's and ±10 more along each axis rolled each frame, alike; two glows of `PARTICLE_FLARE04` (`0xFFFFA0A0`) at the middle added whole, of the half sides `20k` and `15k²`, their depth tested (the argument 1 pushed at `0x76A3CA` and `0x76A403`), where the triangles and the bolts before them turn the depth test off (`0x76A162`).

**Seen**: the Wood Elf's unicorn summoned in a green flare, its rays fanning out over the ground and its green rings of runes under it (docs/re/evidence/effects.md, "The summoning beside the game's").

## The plant cage

**Confirmed** by code unless marked; **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A cage about a held creature | 849 `FX_PLANTCAGE` | `cParticleSystem_plantcage` (`0x898498`) | `0x799720`, `0x79A610`, `0x799D30`, `0x799E10` |

- It is the thorns' plant's code (848, "The thorns' plants") on another vine: its constructor loads `PARTICLE_GLOW01` and `PARTICLE_GLOW03` and makes a Direct3D light (range 200, the attenuations (1, 0, 0.000125)); no world light; no sound of its own.
- Its makers send the FX event `0x49` (the caster, the target, the target's place on the ground), whose case (`0x5A4CC5`) follows the target at its bone 3 (`Bip01 Neck`), else its root, the start's flag `0x200` standing it there each frame: the spell 40's executor (`0x52634B`), the hero's or a creature's, `⌊min(20, ⌊v₀·f⌋)/5⌋` cages at the target; the terror of a swooping flyer's pass (`0x4E26F1`; docs/re/ai.md, "The flyers"), ten at the flyer set down, the swoop's target that bears the items' effect 855 their caster, of the spell 40's record at the level ⌊target's level / 3⌋; the set bonus `UI_SET_ROOTEN` in melee (`0x4E074A`, ten at the level 2) and the killer crab 348 (`0x4E58EF`, ten on an odd roll).
  Every maker but the pass's plays `HELF_PFLANZENKONTROLLE` (2061) at every fifth cage, from the first.
- Its rolls: its seven spurs' points as the thorns' plant's; its stem's five rolls, `x = sin(0.1k(U₂ + 0.5))·sin(k/128)·(U₁ + 2.5)`, `y = sin(0.1k(U₄ + 0.7))·sin(k/128)·(U₃ + 3.5)`, `z = k/2`, turned by `2π·U₀` about the upright; its two sways', `sin(0.1k(0.8V₂ + 0.2))·(2V₁ + 1.5)` and `sin(0.1k(0.4V₄ + 0.1))·(V₃ + 3)`, `sin(0.1k(W₂ + 0.5))·(W₁ + 1.5)` and `sin(0.1k(W₄ + 1))·(W₃ + 3)`, each turned and its 64 points mirrored; at its start its base point within 50 of the event's along each axis on the ground, its `y` rolled first.
- Its start: its rise −2; a hero's cage (`+0xA9` 0) green (`0xFF40FF40`, its light (0.25, 1, 0.25)) holding for the record's value 0 times the factor, a creature's blue (`0xFF4040FF`, (0.25, 0.25, 1)) for 3 s.
- Its run: its rise grows by 3 a second to 0 (0.667 s), when its action 7 holds the creature (the effect 15 for the hold's seconds, 3 s for a caster above the id 16, `0x5B5CC8`); it stands its hold's seconds; its rise falls by 3 a second, and it ends at −2.
- Its draw: its light at its base point; a glow of `GLOW03` flat on the ground at the base, of the half side `10·(rise + 2)`, added by its alpha; its vine of `GLOW01` dots facing the camera added by their alpha in its colour, the point `k` the stem's, the sways' times `sin(πk/127)` and the share `k/127` of the way from the stem's end to the base, so that it runs from the neck to the base, of the half side `1 + k/128 + rise` where above 0, so that it grows from the ground up; at each spur's point while the rise is above −1, dots 0.75 apart along the stem's way there, of the half side `1.5 + rise` less 0.1 a dot while above 0.5.
- **The vine's points** (the draw `0x799E10` and the start `0x79A610`): the dot `k` (0 to 127) lies at the system's place, the neck, plus the stem's point `k` (`+0x20D0`, 12 bytes each), plus the sways' times `sin(πk/127)`, plus `k/127` of the way from the stem's last point (`+0x26C4`) to the base point.
  The stem's `z = k/2` so cancels, and the vine's height falls evenly from the neck to the ground, its way across the ground the straight line to its base, wiggled by the stem's and the sways' few units.
  The base is the event's point (its `+0x20` and `+0x24`, the target's place on the ground, which the case `0x5A4CC5` passes on unchanged) plus a roll within 50 along each axis of the ground, `y` rolled first, at the event's height (`+0x28`).
  So each vine reaches 0 to 50 units along each axis from the creature, up to 71 along a diagonal, and a cast's cages spread as wide as their rolls fall.

**Seen**: the Wood Elf's cages about a goblin, green vines from its neck to their glowing bases on the ground (docs/re/evidence/effects.md, "The plant cages beside the game's").
**Seen**: one cast made its three cages together, 0.88 s after its 791, each event's point the goblin's place on the ground, their bases (+34.4, −39.5), (+41.9, −29.0) and (−6.6, −28.4) from it, each within 50 along each axis (docs/re/evidence/effects.md, "The plant cages traced at 4133,2657").
**Seen**: long vines, a cast's bases 70 to 95 pixels to the goblin's left, away from the Wood Elf, where two of the traced cast's three lay toward her: the side is the roll's (docs/re/evidence/effects.md, "The plant cages traced at 4133,2657").
A creature's cage whose event's height `+0x28` is exactly 1.0 takes a hero's look, its `+0xA9` written 0 by the FX handler (`0x5A3A4A` to `0x5A3A7B`), which only a target at exactly that height meets.

## The flesh to stone

**Confirmed** by code unless marked; **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The stone about a held creature | 822 `FX_STONED` | `cParticleSystem_stoned` (`0x898030`) | `0x785EE0`, `0x786120`, `0x786000`, `0x786030` |

- Its constructor loads the model of the item type 5095 (`freeze_stone.grn`, a mound of about 60 across and 31 high), its texture `FREEZE_STONE01` and `FX_AURA` (never drawn); one particle, never used; no light of either kind.
- Its maker is the spells' executor's flesh to stone alone (`0x5249CC`), the hero's or a creature's cast at a target of no big type; its FX event's kind `0x31` (`0x5A57D5`) follows the target at its root.
- Its start: a turn about the upright at random (`rand()` / 32767 of a whole turn), its life the hold's (`v₀·f` for a hero's cast, 3.0 s for a creature's), the flag `0x200` (it stands at its creature's root each frame), and its action 7 with the stone's texture, which holds the creature (the effect 15, docs/re/arts.md) and sends it the event `0x109` of the state 9 for the hold's seconds.
- Its run ends it at its life's end, at once.
- Its draw: the model at the scale 1 turned by its turn at its place, in the item's texture, lit as the models are, laid over by its alpha with its depth written: a block of stone about the creature's feet.
- The state 9 (`0x44A9D0`'s case 9, `0x44AD50`): the creature's model drawn as ever, then again in the stone's texture by its own coordinates, lit, laid over by its alpha (`0x40D060`), the texture opaque; the items it wears, merged onto it, take it too; the state ends with its seconds (`0x44A520`).

**Seen**: the Mage's goblin stands grey-olive in stone on its block (docs/re/evidence/effects.md, "The flesh to stone beside the game's").

## The Vampiress's casts

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The Vampiress's casts' sights | 863 `FX_VAMP_SM_CAST` | `cParticleSystem_vamp_sm_cast` (`0x898328`) | `0x7915C0`, `0x791FB0`, `0x7918D0`, `0x791AB0` |

Its constructor (200 particles) loads `FX_TRIBALS2_VAMP`, `FX_TRIBALS2_VAMP_G`, `PARTICLE_SPARK07`, `PARTICLE_GLOW03`, `PARTICLE_MULTI01` (2 × 2), `PARTICLE_SPARK06` and the model `cast01` (its bone `particle_source_01` and its clip `FX_D_IDLE_BH`, 3.98 s), and makes a Direct3D light (0.8, 0.8, 1.0) for every object, which only the case 0's draw moves (to its ribbon's head); the case is the art at its event's `+0x3C`.
The light is made at the frame's origin (`0x642B90` at `0x791824`, of the priority 1) and moved only in the case 0's draw (`0x642EF0`, `0x791C80`–`0x791CBA`), so that each of the cases 1 to 4 keeps its light there for its object's life.
There it lights nothing, the frame's places of the play lying tens of thousands of units out (**seen**: the Daemon's at 352,1722 at (−34,293, 57,998); docs/re/evidence/effects.md, "The Daemon's fire stopped at its charge's end"), but it holds a slot of the device, and where the slots are full it takes an older light's of the priority 1, which stays out ("The systems' Direct3D lights").
- The case 1, the bats (1035 to 1037): the executor (`0x50E6C0`, its running phase: `0x510B89`, `0x51190A`, `0x51210B`) makes one once what is left of the art's clip falls below 0.87, at the called bat's place, following nothing.
  Its start bursts ten sparks at once: a buoyancy of 180 ± 40 (they fall), a size of 6 ± 1, the velocity (0, 0, 100) ± (20, 20, 10) and the place ± 10 on each axis, living about 1 s (the life's rate −250) and shrinking by 4 a second, in a ramp worked out entry by entry, the entry `i` (i, ⌊i/4⌋, ⌊i/4⌋) (the rounding **hypothesis**), from (255, 63, 63) to black.
  Its run turns its runes by 2 a second and fades them from 1 by 0.75 a second; it ends with its last spark, so that its runes are cut off at about a quarter of their alpha.
  Its draw: four squares flat on the ground at its place (`0x7631E0`), `FX_TRIBALS2_VAMP` of the half sides 18, turned by the turn, and 30, against it, white at the fade's alpha, laid over by their alpha, then `FX_TRIBALS2_VAMP_G` alike, grey at the fade, added whole; then the sparks added (the flags `0x19`), each with its trail: copies a hundredth of a second apart back along its way, its fall undone at each step, of the half side `min(size, 0.63)` less 0.03 a step, up to 21, a young spark's stopping where its life stepped back would pass its birth; none tinted by the night.
- The cases 2 to 4, the claws (the night's `Rundum` 1038, `Hardhit` 1039 and `Attacke` 1040): the executor's start of the art (`0x513E3B`) makes two in the tick its clip starts, at the bones 22 and 21 (`Bip01 R Finger3`, `Bip01 L Finger3`, the names a **hypothesis**), each standing at its bone each frame (the flag `0x200`) and gone with its owner.
  Each makes a glow of the size 6 every 0.01 s (times 1.5 and 2.2 at the detail levels 1 and 0) until 2.2, 0.7 and 1.5 s, left where it is born, of the life −400 and the size −20 a second, so gone in 0.3 s, in the red ramp of the case 1; drawn `PARTICLE_GLOW03` added (the flags `0x19`), untinted.
- The case 0, the change (1022 and 1023): the executor's start of the art (`0x51431A`) makes four in the tick its clip starts, at the caster's root once (the flag `0x40`), of the angles 0, π/2, π and 3π/2 (`+0x2C`); each samples the bone `particle_source_01` of the model `cast01` on its clip at each run, turns the point about the upright by its angle, and makes its three blocks' particles along that way (block 0's interval 0.01 s; the sizes 8 ± 1, 8 ± 1 and 2 ± 0.3, the velocity 0 ± 12 on each axis, the frame its block's of `MULTI01`), of three layers (the life −260 and the size −1, the life −320, the life −150) in three ramps from magenta to orange to nothing; at the ribbon's head while its clock is within its span (below) a red glow (`GLOW03`, half 25) and a white spark (`SPARK06`, half 12), added; the object of the angle 0 alone lights the night by 250 at the caster's cell.
  Its span `+0x20A8` is its own control's end less its start on Granny's clock, asked once at its start (`_GrannyGetAnimationParameter@20` of the parameters 1 and 0, `0x7927B2`–`0x7927E4`).
  That control is the one its constructor adds for `cast01`'s clip (`0x4040D0`, granny.dll's control `0x1001AC40`), whose speed and loops nothing sets from their 1.0, so that the span is the clip's length as granny.dll holds it (`0x10001480`; "Granny's parameters" above), whatever the game's speed.
  While its clock is within the span each run makes the blocks' particles (`0x764760` in `0x7918D0`) and each draw lays the head's glow and spark (`0x791AB0`); past it the run only ages them, and the object lives while any lives (`+0x20B4`), at most 1.7 s more (the life's rate −150 of its third layer).
  That granny.dll's length of the clip is its last key's time, 3.98 s, is a **hypothesis**: the file holds no length (docs/02 §4.2), and where granny.dll makes the double that its control copies (`+0x80`, from the animation's `+0x08`) was not read.

**Seen**: her change's ribbons, chains of magenta glows with bright heads rising over her head and sweeping about her, turning orange, with golden stars among them (docs/re/evidence/effects.md, "The Vampiress's casts beside the game's").
**Seen**: 2.8 s after the order of 1022 a low smoke of grey-white and orange rings her, her figure seen through it (docs/re/evidence/effects.md, "The Vampiress's change at 2.8 s" and "The Vampiress's change every 0.2 s").
Her change makes no ring of 781's variant 2 (docs/re/arts.md, "Her change's event").

## The Vampiress's domination and raising

**Confirmed** by code unless marked, **seen** where marked.

- The domination (1024, 1025): her executor (`0x50E6C0`, `0x5123A2`), once less than 0.6 of the clip is left, makes an object 857 (`cParticleSystem_beherrschung`, its constructor `0x79D480`, start `0x79DBF0`, run `0x79D610`, draw `0x79D770`) at her own place (`0x5124CE`) and sends it the FX event `0x51` from her to the target, `+0x38` the domination's seconds in milliseconds, `+0x3C` the target's type's size (`items.pak +0x14`, 50 for 0); the handler (`0x5A4D63`) follows the target at its bone 3 (`Bip01 Neck`), else its root, the flags `0x204` measuring its place from the object's at the height 0 so that it stands at the bone.
  - Its constructor lays a band of 31 pairs of vertices, the pair `i` at the angle `a = i·2π/30`, `(sin a, cos a, ∓7.5)` with `(u, v) = (i/15, 0)` below and `(i/15, 1)` above, white: a band of radius 1 and height 15 with its texture twice round it, and a copy of it; and a Direct3D light (1, 0.28, 0.28).
  - Its run: the turn up by 0.5 a second and the phase down by as much, both wrapped; the second strip's columns from the head `⌊31·phase⌋` on take the greys 255, 235, … falling by 20, held at 15 from the twelfth on; it grows by 1 a second to 1, holds until the clock reaches its seconds, and shrinks by 1 a second, so it lives `max(v, 1) + 1` s.
  - Its draw: the band scaled `(r, r, growth)` with `r` the size times `1 + 0.1` of the beat of the clock, turned by the turn, at the bone; `FX_TRIBALS_VAMP` laid over (`SRCALPHA`, `INVSRCALPHA`), then `FX_TRIBALS_VAMP_G` added twice in the strip's greys (`ONE`, `ONE`), the culling off; a `PARTICLE_GLOW03` of (255, 72, 72) and the half side `13·growth` at the angle `2π·phase + turn` on the ring, and the light there; `VAMP_BEHERRSCHUNG_LOOP` while it lives; no tint by the night.
- The raising (1034): her executor (`0x511088`), after the raising, makes an object 866 (`cParticleSystem_liveundead`, `0x79E180`, `0x79E5D0`, `0x79E250`, `0x79E300`) at the corpse (`0x51127E`) with the FX event `0x5A`, which follows it at its root.
  - Its start plays `VAMP_PENTA` (2082); its run turns it by 2 a second and fades it in by 3 a second to 1, then out by 0.75 a second: it lives 1.67 s.
  - Its draw: four flat quads at its place (`0x7631E0`), depth tested: `FX_PENTA` of the half side 30 turned by the turn and `FX_TRIBALS3_VAMP` of 40 turned by minus it, white at the alpha `⌊255·fade⌋`, laid over; then `FX_PENTA_G` and `FX_TRIBALS3_VAMP_G` alike in the grey of that value, added whole; no tint by the night.
- **Its other makers** (the type 866 pushed to `sdk_CREATE`): five more, each with the event `0x5A` at the creature it raises or marks, right after it gives that creature the flags' (`+0x1F4`) bit `0x2000000` and sends it the event `0x109` of the overlay's state 11 with the texture `FX_BLOODLINES.TGA`, as 1034 does (docs/re/arts.md, "The Vampiress's"):
  - the raised dead's kills: a creature of the bit `0x2000000` that kills a creature of an id above 16 makes it its master's follower (`sdk_HIRE`, the killer's level less 1, its health filled, its mark cleared to its `0xF000` bits, its side 3), in the creatures' handler's death of the event 9 (`0x52F4CD`–`0x52F606`, docs/re/ai.md, "Followers") and in its death of a strike's resolution (`0x534D71`–`0x534E9B`, a game of one player, where `0x4FC900` and `0x553C20` admit the killer);
  - the scripts' `CreateNPC` (`0x48344E`–`0x4835C6`) and `SetNPCState` (`0x461540` at `0x46176A`–`0x461852`) for a record whose flags carry `0x2000000`, the tag `0x85` (docs/re/netscript.md), which also put the creature on the side 2, hostile (`0x52E420(1, 2)`), and clear its `+0x200` bit `0x40`;
  - a creature made again from the network's packet (`0x601070`, from `0x7E4965`) that carries the bit.
  So every raised dead stands up in its pentagram, and a script's creature of the tag `0x85` shows one as it is made or changed.
- **The overlay's state 11** (`0x44AA8E`): the model (`0x44A8C0`) through the light manager's material `+0x120`, then again (`0x40D310`) in the texture of the event, `FX_BLOODLINES`, in a grey of `⌊192 + 64·sin(4t)⌋`, `t` the overlay's timer, which its update counts up in game time from 0 (`0x44A520`), as the skins' second passes ("The fire skin").
  Its seconds are 0, and its update never ends it, so that it stands while the creature lives ("The light strikes").

Two of the pushes of the type 866 in `Sacred.exe` are the tag `0x85`'s, `SetNPCState`'s at `0x461852` and `CreateNPC`'s at `0x48351D` (docs/re/netscript.md, "`SetNPCState`"); the others are at `0x52F606`, `0x534E9B`, `0x56D80C` and `0x6012CC` beside the raising's `0x51127E`.
**Seen**, by night: a hired creature of the bit `0x2000000` killed ten goblins in turn, each kill through the resolution's path (`0x534D71`), its roll of `0x443B20(0, 1)` giving 0, 0, 1, 0, 1, 1, 0, 1, 0, 1 (docs/re/evidence/effects.md, "The raised dead's kills by night").
**Seen**: the five of 1 rose at once as the hero's followers at the killer's level less 1, the word `0x2000100`, the side 3, each in a red pentagram in its ring of runes, its body overlaid with red lines that stayed on it after; the five of 0 lay as bodies (docs/re/evidence/effects.md, "The raised dead's kills by night").
The tag `0x85`'s own pentagram and skin are seen in docs/re/netscript.md, "`SetNPCState`".

## The goblin mages' ball

**Confirmed** by code unless marked; **seen** where marked.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The ball's impact | 786 `FX_GOBLINIMPACT` | `cParticleSystem_goblinimpact` (`0x897B40`) | `0x774670`, `0x774C40`, `0x774730`, `0x774910` |

- Its constructor (200 particles) loads `PARTICLE_LIGHTNING01` (a 2 × 2 grid of white bolts), `PARTICLE_GLOW03` and `PARTICLE_LINE01`; no Direct3D light; its world light 200 for every variant.
- Its makers are the goblin mages' ball's landing alone (docs/re/arts.md, "The creatures' own spells"): the variant 0 at each hostile creature it strikes, at its place on the ground; the variants 1 to 3 at its own place where it lands on no creature, by its caster (2 the god 144, 3 the undead goblin mage 143, else 1).
  Its FX event's kind `0x12` (`0x5A3BE8`) puts it at the event's point, following nothing.
- The variant 0, the hit: one layer of the life −256 a second (about 1 s), one block of a size 30 ± 8 turned by π ± π, one of the grid's four frames at random, one every 0.01 s, no velocity nor offset; its ramp pale blue (0.6, 0.8, 1.0), its alpha from 0 to 1 over 10 entries and back to 0 over 15, nothing over the last 231, so that a crack shows over the first tenth of its life.
  It makes them while its glow's half side (`+0x20AC`), from 20 falling by 5 a second, stays above 10, and ends at once at 10 (2 s).
  Its draw: each crack a quad flat on the ground (the identity matrix, the flags `0x18C`: its frame, anchored at its foot, its ramp's colour, turned), from its place out to twice its size along its angle, its size to each side, laid over by its alpha; and while the half side is above 0 a flat square of `GLOW03` of that half side in (160, 176, 255), added whole: lightning cracks radiating on the ground about the struck creature under a fading glow.
- The variant 1, the miss: one layer of the life −100 (2.55 s) and the size −10 a second, one block of a size 40 ± 10 every 0.004 s; its ramp blue (0.39, 0.39, 1.0), its alpha from 0 to 1 over 10 entries, held over 200, to 0 over 46.
  While its turn (`+0x20A4`), growing by 10 a second, stays below 2π, it sets the block's offset to the turn's point of a circle of 15 about its place and makes its streaks there, so that it traces the circle once in 0.628 s; once the turn passes π (0.314 s) its action 1 makes its creature (76, 145 or 142 by the variant; docs/re/arts.md); it ends with its last streak.
  Its draw: each streak a quad upright in the frame's `x`–`z` plane (turned about `x` by π/2, the flags `0x89`: anchored at its foot, its ramp's colour, added by its alpha), an eighth of its size to each side and twice its size high: a ring of blue light streaks traced once about the spot.
- The variants 2 and 3 emit nothing and draw nothing: they only summon.

**Seen**: the miss's column of blue streaks, brighter at its right edge and its foot (docs/re/evidence/effects.md, "The goblin mages' ball beside the game's").
The ring's action 1 (`0x5B2600` at `0x5B45CD` to `0x5B4680`) gives a summoned 145 the magic wand 1850 (`0x5FB530`), made by the item maker at the 145's level (`0x5D5080`), in its slot 13, its right hand (`0x555E00`), and makes it a boss by its flags word's bit `0x80000` alone, at its level, before `sdk_HIRE`, which clears the bit (docs/re/fight.md, "Bosses and champions").
The `cParticleSystem` constructor (`0x7616F0`) zeroes `+0x88` and `cParticleSystem_goblinimpact` (`0x774670`, `0x774C40`, `0x774730`) never sets it, so `0x5B2600` (`0x5B42A0`, reading `+0x88` via `0x7CBDF0`) skips the loop (`0x5B42A0`–`0x5B45B1`) that kills an existing follower of the same creature type.
The sound of the ring's FX event is the handler's common play of its type's sound profile (`0x5A3840`), and the type 786 has none (`items.pak +0x24` 0, of no weapon's record to fall back on), so that it plays nothing.

## The guns' sights

**Confirmed** by code unless marked otherwise.

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| A gun's flash | 1172 | `cParticleSystem_gunfire` (`0x89906C`) | `0x7C3200`, `0x7C3AC0`, `0x7C38C0`, `0x7C38F0` |
| A shot's impact | 1151 | `cParticleSystem_shoot_impact` (`0x898D78`) | `0x7B9020`, `0x7B9180`, `0x7B90B0`, `0x7B9110` |

- The flash is made by the shot's maker (`0x4DCB80`) for any shooter that holds a gun, as a shot's clip starts (`0x4DD1FE`) and as each shot repeated starts its own (`0x4DF442`, `0x4DFE85`), and by the Dwarf's executor (`0x514790`) at each of his `Rundum`'s strikes (`0x515E27`), his `Hardhit`'s point (`0x515298`) and each of his `Attacke`'s points (`0x514E8F`) with a gun.
  Its point is the gun's bone 48 (`Canon_fx01`), its direction that bone's `y` axis, the barrel's way; its FX event's kind `0xAF` places it there and follows nothing.
- Its constructor builds 24 lit vertices, four quads in its own frame whose `y` is the shot's axis: a narrow flame of (255, 176, 159) flat (`z` 0) of the half width 5 and upright (`x` 0) of the half height 10, from 2.5 behind its place to 12.5 ahead, and a wide one of a grey of 160 of the half sides 10, from 5 behind to 25 ahead; the texture's top, the flame's tip, ahead.
  One corner of the narrow flat quad lies 12.5 behind in its table, read as a slip of its 2.5 (**hypothesis**).
- Its start chooses one of `particle_gunfire01` to `04` by `rand() % 4`, plays its sound (docs/re/sound.md), scales it by the gun's type (the event's `+0x38`: 1855 2, 1856 0.7, 1857 1.4, any other 1) and turns its `y` onto the event's direction; its world light 300, and a white Direct3D light (1, 1, 1) 5 ahead of it along the shot (**hypothesis**: `+0x2C` times 5).
- Its run lives 0.1 s and moves nothing; its draw, depth tested and not written, unlit and untinted by the night, adds the texture times the vertices' colours whole (`ONE`, `ONE`), no face culled.
- The impact is made only by the Dwarf's executor: for each creature that his `Rundum`, `Hardhit` and `Attacke` strike with a gun, right after their flash (`0x515F04`, `0x515372`, `0x514F67`), unless the struck object is destroyed already (its `+0x14` bit `0x10`, which `cObjectManager::destroy`, `0x5FBDB0`, sets: docs/re/spawning.md, "The sectors' functions"); and for each hostile creature near his cannon's (1087) line (`0x517A10`).
  Its FX event's kind `0x9C` follows the struck creature at its bone 3 (`Bip01 Neck`), the system's flag `0x40` placing it there once; its direction the gun's bone's `y` axis, or for the cannon the line's far end less the creature.
- Its start bursts all its 200 particles of `particle_dots03` at its first run: a buoyancy of 30 ± 5 (they fall), a size of 5 ± 1 growing by 4 a second, turned by π ± π, the velocity 120 along the shot ± 40 on each axis and the place ± 5, drawn back to its place by 80 a second, living 0.73 s (the life's rate −350); laid over by their alpha, turned and tinted by the night (the flags `0x4C`), in its red ramp (`+0x3C` 0) from (254, 12, 0) opaque to (164, 3, 0) at 164 over 124 entries, to (137, 3, 0) at 139 over 61 and to nothing over 71; no light; it never ends itself, drawing nothing once its particles are gone.
- An ordinary shot of a gun, the hero's or a creature's, makes the flash alone.

The cannon's own flash is the 1017 (`dwarf_shoot`, "The Dwarf's guns' fires").

## The arrows' elements

**Confirmed** by code unless marked otherwise; **seen** where marked.

- **The element.** As an arrow is shot (`0x5BD2D0`, its handler of the event 9) it takes one element from the item that shoots it: the item of its shooter's slot 12, the left hand, or of its slot 13 while the shooter's `+0x200` has the bit `0x200000`, the effect 16 (`0x556F50` at `0x4DE766`–`0x4DE798`, the item's id the event's `+0x18`).
  It reads that item's own record (`0x5BEB30(−1)` at `0x5BD560`, the item's `+0x118`, each kind's two ends put in order first), each kind's most damage at `+0x24` to `+0x2A`.
  The element is the largest of the fire, the poison and the magic where it is larger than both others (`+0x248` 0, 1 or 2; 3 where all three are 0), its share that most over twice the physical most, held to 0 … 1 (`+0x1B0`, `+0x1B8`, `+0x1C0`).
  That record holds what the items in its sockets added to it (docs/re/blacksmith.md, "A socket filled (`0x5BFF60`)"); nothing else the shooter holds or wears is read.
  An element shows where its share passes `+0x1DC`, 0.1 for every item (`cItemBase`'s constructor `0x5BE130`): a fire makes an object 796 (`FX_MAGICFIRE`, the FX event `0x1C`, its variant 1) kept at `+0x1AC`, a poison an object 808 (`FX_MAGICGIFT`, the event `0x1D`, variant 1) at `+0x1B4`, a magic sets `+0x1BC`; the client logs each.
- **A weapon in hand** (`cWeapon3D::toggleVisuals`, `0x5CDB60`, as its model is put into a hand) takes its element from its own most damage of each kind, whole: the largest of the fire, the poison and the magic where it is larger than both others and than a third of the physical; the fire's and the poison's share `(v − min/2) / (max/3 − min/2)`, the magic's `(v − min/3) / (max/4 − min/3)`, `min` and `max` the balance's `SpawnWeaponMin` and `SpawnWeaponMax`, held to 0 … 1, shown where it passes 0.1.
  It makes the same FX events `0x1C` and `0x1D` on its bones 15 and 16, of the variant 1 (below), and draws the same line of glows.
  The whole switch (`0x5CDB60`, with its argument on) makes first the torch's `0x13` (`0x428150`), else the `0x52` of `0x428360`, else the bonus's `0xB` (`0x5CEA50`) where its model has the bone `weapon_gl01` (`0x5CDD82`, "776, a weapon's glow"; a weapon of a style without the bone makes nothing of these), else the `0x33` of `0x428190`, which ends it, else a `0x3C` for each of its model's bones `fx_streak01` on (`0x4282F0`, kept at `+0x1C4` by its model's load `0x5BE5E0`); then the elements' shares and their objects for every one but the `0x33`'s.
- **The objects 796 and 808** (`cParticleSystem_magicfire`, start `0x77A8E0`, run `0x77A650`, draw `0x77A6C0`; `cParticleSystem_magicgift`, start `0x77C3E0`): the events' variant 1 keeps the system at the arrow's bones 0, 15 and 16 (`weapon_fx01`, `weapon_fx02`; their cases `0x5A5212` and `0x5A4FAC`), the system's flags `0x1204` (its points at those bones at each frame, its origin at the arrow's place, so that its particles ride with it).
  Their event's `+0x38` is 1, and its `+0x3C`, which the start takes times 0.001 as its share, is 0 for an arrow (the shot's pushes `0x5BD76E` of `EDI`, which the test of `+0x1AC` just before shows to be 0) and the weapon's share a thousand times, truncated, for a weapon in hand (`0x5CE308`); one layer of the life −600 a second and the size `15·share + 10`; one block of the size `2·(share + 1)`, every 0.1 s at the detail 2, each spark at a point at random on the segment between the system's two points as it stood at the spark's moment on the way it swept since the last emission (`0x766200`, "The emission between two points"); drawn as billboards of `PARTICLE_GLOW01` of the flags 3, their four corners' colour (`0x00FF8844`, orange, and `0x0044FF44`, green) at the alpha of their life, the words' own alpha 0, added; the fire's light `200 + 200·share` (`0x77A9C7`), the poison's none.
- **The item's own glows** (`0x5BEE90`, after the model's own draw in `0x5BEE60`, the draw of every `cItemBase` that its classes' tables name: the weapons in hand, the items worn, the arrows):
  - for each element shown, a line of glows (`0x40DA80`: glows of a half side `s` facing the camera, `⌊length · d⌋` of them, at least one, from the line's start along it, added by their alpha) over the bones 15, 16 and 17 that the model has, counted: a single glow at the bone 15 for one, from 15 to 16 for two, and on from 16 to 17 for three; the magic's of `d` 0.7, `s` `10·share` and the colour `0x507033FF`, the poison's and the fire's of `d` 0.5, `s` `4·share + 2` and `0x4044FF44` and `0x40FF8844`;
  - at each of its model's bones `stdfx_bone01` to `stdfx_bone10` that its load keeps at `+0x1D0` (`0x5BE5E0`, the names of `0x401010` from `0x8E7840`, while they are found from the first), a single glow (`0x40E2B0`: one glow facing the camera, added whole, the source `ONE` of the render flag 8, where the lines take the source's alpha) of a half side 15 and `0xFF1080FF`: the Seraphim's wings 2 and 4, her lance 4019 and the long swords 1742 and 1851 have one;
  - the type `0xEE1` (3809, the Seraphim's staff `SeraBFG`): a line from 15 to 16 of `d` 0.3, `s` 15 and `0x388888FF`;
    the staff's model (`SeraBFG.GRN`, **confirmed** by the data) runs along its `Bone_weapon_01`'s `y` from −12.9 to 72.3 units, a butt from −12.9 to −4.4, nothing from there to 38, a crystal from 47 to 55, its bone 15 `weapon_fx01` at the tip, 72.1, and its bone 16 `weapon_fx02` at the butt, −12.5;
    so the line runs its whole length of 85 units in 25 glows of the half side 15, the only shaft it shows, and with no bone `fx_streak01` it has no streak `0x3C` (**seen**: the long bright streak up and to her right with which the original's frames show it arriving is this line on the staff held slanting up in her raised hands, its shaft showing along the streak at 4.0 and 4.5 s after the order, docs/re/arts.md, "Her lift and the staff raised");
  - a type whose entry has the second renderer's effect 9 (`0x426520`, `items.pak +0x6E`; the wings 3111 `SeraWings05`): a single glow at each of its model's bones `sera03_fx0` to `sera03_fx3`, white, of a half side `3 + rand()/32767` rolled at each draw;
  - a lightsaber (`0x4283C0`: the type `0xC00`, or one whose own weapon record's parent `+0x24` is `0xC00`, the ten of 2296 to 2305; not 3073, of the same model): two lines from 15 to 16, of `d` 0.8, `s` 1.5 and `0xFF8888FF`, a thin core, and of `d` 0.1, `s` 10 and `0x408888FF`, a faint halo.
  The lines take the display's `+0xD4`, `PARTICLE_GLOW01`; the single glows its `+0xD8`, `PARTICLE_GLOW03`, and the wings' glitter its `+0xE0`, `PARTICLE_SERA03` (the display's textures loaded at `0x401341` and on: `+0xD8` `PARTICLE_GLOW03`, `+0xDC` `GRN_SHADETEXTURE05`, `+0xE0` `PARTICLE_SERA03`).
- **At its hit** (`0x5BCCF4`), an arrow with its fire's object (`+0x1AC`) whose `+0x39` is the local player's sets its target's head burning: an object 788 with the FX event `0x14` of the bone word 0, which the handler's case `0x5A556E` makes the bone 20 (`+0x70`), the target its followed object (`+0x68`); and plays `TORCH_HIT01` (708) at it, at a rate's factor of `0.4 + (rand() % 20) / 90`.
  The arrow's `+0x39` is its shooter's `+0x2B5` (`0x4DEF6B`), which each shot's start sets to the local player's id (`0x4DD3A4`, `0x4DF718`): so every arrow of a game of one player passes, a creature's too, and a creature's burning arrow sets the hero's or a follower's head burning.
  Both wait on a gate, `0x5FA150` with its list of triples at `0xAD5C18`: asked with the mode 1 (`0x5BCD2A`) it refuses while the list holds the triple of the target's id, 788 and 20, and then neither the object nor the sound comes; once the object is made the mode 2 (`0x5BCDFB`) adds that triple.
  Only the arrows' two calls and the critical hit's (docs/re/fight.md, "The rare effects") ask the gate or fill it: the fire skin's 788 (`0x5AD4F0`) and the effect 62's (`0x584E17` to `0x584F60`, docs/re/arts.md, "The Daemon's") are made with no question and add no triple.
  So neither holds an arrow's burn back, and the fire skin makes one at each target it strikes whatever burns there.
  The triple goes as an object 788 or 856 is destroyed whose followed object is that creature and whose bone word is 20 (`sdk_DESTROY` at `0x5FC7FE`, the mode 0, the object's query `0x44` answered by `0x5A61A0` with `+0x68` and `+0x70`).
  That is the arrow's own burn at its end, or an effect 62's flame at the bone 20 as it ends, which opens the gate while an arrow's head burn still burns.
  So a creature's head burns from one arrow at a time, and the next arrows' hits burn and sound nothing until that one is out, whatever else burns on it.
- **Stuck in a creature** (**confirmed** by code, **seen** where marked): the arrow that sticks is the shot `cArrow3D` itself, its element whole.
  - Its hit (`0x5BB010`'s cases `0xBFD`, `0xBFE`, `0xC02` and `0xC07`, the arrows 3069, 3070, 3074 and 3079, at a target other than the local hero, 3069, 3070 and 3079 only where they do not pass through it) calls `0x5BAB40`, which sets its `+0x1E4` bit `0x20`, its creature at `+0x25C` with that creature's stamp at `+0x260` (`0x5FE8D0`), its place and direction in the frame of the creature's neck at `+0x264` on (below), and its time stuck `+0x238` to 5.0; the hit clears its bits 1 and 4 of `+0x1E4` and its flight's time `+0x234`.
  - **Where it sticks** (`0x5BAB40`, **confirmed** by code, **seen** where marked):
    - It asks Granny where its line meets the creature's model (`GrannyLockSequenceForRayIntersection` on the creature's sequence `+0x40`, `0x44FC30` first calling the creature's virtual `+0x28` with 1 where its `+0x14` bit `0x4000000` is clear): a ray from the arrow's point (`+0x1E8`, where its step of that frame left it) along its flight's unit direction (`+0x1F4`), forward with no end.
    - Granny tests the ray against every triangle of every mesh of the model as its bones pose it at that moment (its vertices deformed by `0x1001E660`, not read further), from either side, and keeps the hits at a distance of 0 or more, the nearest first (granny.dll's `0x100359B0`, its test of a triangle `0x1003AE70`, its order by the distance at `0x10035F20`).
    - The arrow takes the nearest (`GrannyGetNextIntersection`) and reads its point alone (the client logs it, `cArrow3D: intersection point`), nothing of the triangle or its bone.
    - Without a hit it does not stick, and ends at its hit as a stopped arrow does, as one at a creature of a size up to 20 does.
    - The point it keeps, `P`, is the hit's moved back along its direction `d` by 8.5 (the float at `0x890CA0`), towards the shooter.
    - It keeps that point and its direction in the frame of the creature's neck, `Bip01 Neck`, else its root (`0x44CB80`), whatever triangle the ray met.
      The frame is the bone's place in the world, `b` (`0x44CA30`, `GrannyGetBoneState` of the flags 1), and its turn, `R` (`0x44CDF0`, the flags 2: a 3 × 3 matrix whose rows are the bone's axes in the world), the vectors taken as rows, so that a point of the frame `l` lies in the world at `l·R + b`.
      `+0x264` to `+0x26C` hold the point in that frame, `(P − b)·R⁻¹`, and `+0x270` to `+0x278` the direction, `d·R⁻¹` (the frame inverted by `0x642850` and `0x5BDF10`).
    - Each step of its 5 s (`0x5BB010`'s stuck branch, `0x5BB083` to `0x5BB342`) takes the neck's place and turn anew and puts the arrow back: its point `l·R + b` (`+0x1E8`), its direction `d_l·R` (`+0x1F4`), its cell by that point (`0x5BAA60`, as in its flight, its answer not asked), its model turned along the direction as in its flight (`0x44D970`) and placed at the point's height (`0x44D520`).
      So it rides the neck's moves and turns, wherever on the body it went in.
    - So the arrow's model, whose origin is about its middle, stands with that origin 8.5 before the surface its line met: the model `ARROW_LONG.GRN` runs 22.8 from its origin to its point and 23.0 to its feathers, so that some 14 of its point lie in the creature and the rest stands out, its feathers towards the shooter (**estimate** from the model's extent, its type's scale not read).
    - **Seen**: the Wood Elf's arrows in wolves stuck where their rays met the model, not where they were as they hit, their kept point 8.5 back from that hit, riding the neck's moves and turns after, the arrow standing in the neck with its feathers out towards her (docs/re/evidence/effects.md, "Arrows stuck in the wolves").
  - Neither touches its element: its fire's and its poison's objects (`+0x1AC`, `+0x1B4`), its magic's flag (`+0x1BC`) and the three shares (`+0x1B0`, `+0x1B8`, `+0x1C0`) stay as its shot set them; they are cleared only by its method `+0x30`, `cArrow3D::toggleVisuals` with 0 (`0x5BD940`, which logs each element it turns off), which nothing of the arrow's hit, its sticking or its end calls (**seen**: no such line in the client's log, docs/re/evidence/effects.md, "A burning arrow stuck in a wolf").
  - Its draw (`0x5BAF00`) runs while it is stuck as in its flight: its step (`0x5BB010`, whose stuck branch puts it back in its creature's neck at each frame and counts its time down), its shadow, and the item's draw `0x5BEE60` with the glows of `0x5BEE90`, which tests the shares and the objects alone; so its line of glows shows while it is stuck.
  - Its objects 796 and 808 follow its bones while its stamp holds (`0x5A9C50`, the flags `0x1000` and `0x200`), so their sparks go on in the creature, and the 796's world light, made at each draw at the object's own place (`0x5AA259`–`0x5AA27E`: the renderer's `0x41B200` with the object's `+0x1C` and `+0x20` and the system's light radius), lies where the arrow is (**seen**: the object 796 in the wolf's cell beside its stuck arrow, docs/re/evidence/effects.md, "A burning arrow stuck in a wolf").
  - It ends as its 5 s run out or as its creature goes (`0x5BB010`: no object of its id, or another stamp, sets the time to 0), destroyed (`sdk_DESTROY`); its objects then find no object of their stamp to follow (`0x5A9C50`, the system asked `0x7CC0D0` and `0x7CBA10` with 1, not read further) and go with it (**seen**: both gone from the cell within two seconds after the 5 s, docs/re/evidence/effects.md, "A burning arrow stuck in a wolf").
  - So a burning arrow stuck in a creature keeps its whole look for its 5 s: its line of glows, its sparks and its light.
  - **Seen**: each arrow of a bow of fire turned its fire on and stuck in the wolf's back, its shaft standing out of it with an orange glow along it in every frame of its 5 s, the burning bone 788 at the wolf's head in the first (docs/re/evidence/effects.md, "A burning arrow stuck in a wolf").
- **The burning bone** (`cParticleSystem_burningBone`, 788, start `0x775750`, run `0x7754B0`): its event `0x14` keeps it at its creature's bone 20 (`Bip01 Head`, the case `0x5A556E`), the event's `+0x34` and `+0x3C` both 0 from the arrow; its clock starts at `−0.1` times `+0x3C`, and until it passes 0.5 s it makes a flame of `PARTICLE_FIRE01` every 0.02 s within 6 of the bone, of the velocity (5, 5, 15) ± 3, the buoyancy −100 ± 20 falling by 100 a second (rising ever faster), the size 10 for a `+0x34` of 0 (a fifth of it up to 60, else 12) growing by 4 a second, living 0.36 s (−700); its four corners' grey `+0x34 + 35`, white where that is 35 or above 255; drawn of the flags `0x15` and the grid 4 (added whole, turned, its frames by age); its light 150, its system's flags `0x1200`; it ends with its last flame.

The spider arrow 3074 sticks as the others do (`0x5BB010`'s case `0xC02` calls `0x5BAB40`, above).
**Seen**: 1006's arrow stood in the goblin after its hit (docs/re/evidence/effects.md, "The Wood Elf's arts beside the game's at 4133,2657").
**Seen**: 1063's stuck arrow stood out of the goblin's neck towards her, about 5° off the screen's horizontal (an **estimate** from the frames; docs/re/evidence/effects.md, "The Wood Elf's arts beside the game's at 4133,2657").
The direction kept is the flight's unit direction at the hit (`+0x1F4`), kept in the neck's frame (`+0x270` to `+0x278`) and given back at each step as "Where it sticks" tells.
**Seen**: for 1063 on the goblin (−0.887, −0.174, −0.427), its upward part −0.427, some 25° downward from her left hand to the goblin's neck (docs/re/evidence/effects.md, "The stuck arrow's slope probed").
- The model is turned by `0x44D970` with that direction, at the stuck step (`0x5BB32B`) as in the flight (`0x5BB6F1`): it writes the object's facing (`+0x70`, `+0x74`) from the direction's part along the ground turned by 45° and its `+0x78` 0, and, the object's `+0x14` bit `0x4000000` set, as an arrow's is, turns the model's own `+Y`, its shaft, onto the direction (about the axis `(d.z, 0, −d.x)` by `acos(d.y)`, `GrannySetSequenceOrientationM`), so that the shaft lies along the direction whatever it is.
- So the arrow's angle on the screen is the shot's slope turned by the neck since the hit.
  **Seen**: 17° to 40° off the screen's horizontal in two captures and 2° to 5° in a third, the goblin turning as it fought (docs/re/evidence/effects.md, "The stuck arrow's slope probed").
**Seen**: the Wood Elf at the level 25 with the bow 1789 (42 to 53 physical and 32 to 45 fire, the share 0.41) in her hand at rest shows an orange line of glows along it (docs/re/evidence/effects.md, "The weapons' elements and glows beside the game's").
**Seen**: on the Seraphim at her start by night, the long sword 1742 shows a blue glow at its hilt, the wings 3111 a white glitter at each of their roots, the staff 3809 a broad lavender glow along it and the lightsaber 3072 its bright core and faint halo (docs/re/evidence/effects.md, "The weapons' elements and glows beside the game's").
  The original's lines of the lightsaber, traced at `0x40DA80`, ran 59.6 from end to end, as the model's 60 between its two bones, its magic's line beside them.

## The Wood Elf's arrows' sights

**Confirmed** by code unless marked, **seen** where marked: what the special arrows 1004, 1006, 1007 and 1008 make as they fly and where they strike (their flights and hits `0x5BB010`, docs/re/arts.md, "The Wood Elf's").

| Object | FX type | Class (virtual table) | Its constructor, start, run, draw |
|---|---|---|---|
| The trail of 1004's arrow and 1008's blades | 807 `FX_ARROWTRAIL` | `cParticleSystem_arrowtrail` (`0x897F40`) | `0x783000`, `0x783400`, `0x7830A0`, `0x783190` |
| The spider arrow's smoke | 855 `FX_ARACATTACK` | `cParticleSystem_aracattack` (`0x898258`) | `0x78E4C0`, `0x78E630`, `0x78E550`, `0x78E5C0` |
| The sparks of 1004's hit, the club arrow's ring | 860 `FX_ELVE_SM_HIT` | `cParticleSystem_elve_sm_hit` (`0x898308`) | `0x791010`, `0x791410`, `0x7910B0`, `0x791150` |

- **The trail's makers.** The arrow sums the length of its every step (`+0x24C`, `0x5BBA47`–`0x5BBA6B`) and, by its type (`+0x210`):
  - 3078, the explosive arrow of 1004 (`0x5BB7FA`–`0x5BB957`): while the sum passes 40 (`0x890974`), it takes 40 off, moves a point of its own (`+0x250` … `+0x258`) 40 on along its direction (`+0x1F4`), and makes an object 807 at its own place (`+0x18`, `0x5BB89D`), started by the FX event `0x26` at that point, its direction the arrow's, its caster the arrow and its variant 0: an even trail of one every 40 units, two or more in a frame that flew farther (where the point starts is not read; **hypothesis**: at the arrow's place as it is shot);
  - 3077, the homing blade of 1008 (`0x5BB95C`–`0x5BBA44`): where the sum passes 40, it takes 40 off and makes one alike at its place of that frame (`+0x1E8`): one a frame at most.
  - In a network game (`0x182EBEC`) only the local player's arrows make them, at `DETAILLEVEL` 2 alone; in a game of one player every such arrow at every detail.
- **The trail's event** (`0x26`, the case `0x5A501E`): the system's points 0 and 1 at 20 to either side of the event's point along its direction (`0x890798`, `0x7CBB90`), the system at the point, standing there.
- **The trail's start** (`0x783400`), its variant 0: one layer of the life −1 a second in a game of one player (−8 in a network game) and the size −8; one block of the buoyancy −30 ± 4 (they rise), the size 7 ± 5, the place ± 3 on each axis, the colour (80, 224, 80) ± (64, 31, 64) at the whole alpha (each glow its own, "The emission"), and a burst of 20 at once at points at random between the points 0 and 1 (`0x766200`, "The emission between two points"), over the 40 units of the way about the event's point; no ramp; its flags 0, its speed 0; 200 particles (the set-up's call `0x5A1490`).
- **Its run** (`0x7830A0`), skipped for a frame longer than a second: its glows aged, each dying by its size within 0.25 to 1.5 s, the system with its last.
  At each run it sets its light to `⌊(20 − d)·5⌋`, `d` the dead slots that the ageing counts (`0x783157`–`0x78317F`) of its 200, so at most −800: the frame's table takes no radius that is not above 10 (`0x41B200`, a signed test), and the trail gives no light (**hypothesis** for the meaning: a light fading from 100 with its 20 glows, written for a system of 20 slots).
- **Its draw** (`0x783190`): billboards of `PARTICLE_GLOW03`, the flags `0x31` (each glow's own colour at the alpha of its life, added whole, not turned), the grid 1, no trail, untinted.
  Added whole (`ONE`, `ONE`), the blend reads no alpha, so a glow keeps its colour to its death ("The classes' alphas").
- So the arrow leaves a line of small green glows of mixed shades along its way, twenty to each 40 units, rising slowly and shrinking away within a second and a half.
- The variant 1 of the class (the start's second branch: two layers, a ramp of four keys from a pale yellow to an orange, `PARTICLE_FIRE03` of the flags `0x0C`, emitted while its clock is below 0.4 s) is no arrow's; its makers are not read.
- **The spider arrow's smoke.** 1006's arrow 3074, at its hit, after its spiders (`0x5BC345`–`0x5BC3E6`): an object 855 at the arrow's place, started by the FX event `0x4F`, its caster the arrow, its target the struck creature, no point and no variant.
  The struck creature is the entry of the objects found about the arrow's place (`0x5FFC70`) that the arrow's strike goes to: its own target (`+0x204`) where they hold it, else their first (`0x5BBC9D`–`0x5BBCD2`); the smoke's event takes the same entry (`0x4B57F0` at `0x5BC3BF`).
  The case `0x4F` (`0x5A51F8`) follows the target at the bone 6, `Bip01 L Thigh` (the handler's register holds 6 from its sound's call, `0x5A3ADE`), and the start's flags `0x40` place the system there once.
  The smoke strikes nothing: its flags lack the gathering of targets (docs/re/arts.md, "The flash 838 and the spider arrow's smoke 855").
  Its start (`0x78E630`): one layer of the buoyancy's rate −30 (they rise ever faster), the life −200 a second (1.275 s) and the size +30; one block of the size 20 ± 5, the angle π ± π, the velocity 0 ± 5 on each axis, the place ± (20, 20, 30), a burst of all 10; its ramp the entry `i` of `(⌊i/2⌋, ⌊196·i/256⌋, ⌊i/2⌋)` opaque, from (127, 195, 127) at the birth to black; no light.
  Its run (`0x78E550`): the burst at its clock's 0, then aged; it lives while one does.
  Its draw (`0x78E5C0`): billboards of `PARTICLE_SMOKE01`, the flags `0x0D` (the ramp's colour, turned, added by its alpha), the grid 1, untinted.
  So ten puffs of a pale green smoke swell about the struck creature's left thigh and rise away, gone within 1.3 s.
  **Seen**: the smoke peaks 1.25 to 1.4 s after the order and is gone by 2.0 s (docs/re/evidence/effects.md, "The Wood Elf's arts beside the game's at 4133,2657").
- **The hits' sparks.** 1004's arrow on a creature that its strike leaves alive (`0x5BC958`–`0x5BC9E9`): an 860 at that creature's place by the FX event `0x55`, its caster (`+0x08`) the creature, its bone the neck else the root (`0x44CB80`), its `+0x3C` 1063 (`0x427`): not 1007, so the class's plain burst of 152 green sparks ("The hit sparks").
  1007's arrow at its hit (`0x5BC653`–`0x5BC6F9`): an 860 alike at the struck creature's place, its `+0x3C` 1007, no direction.
- **The club arrow's ring**, 860's case of 1007: its start (`0x791450`–`0x79151C`) sets no block; its growth `s` (`+0x2534`) 0 and its turn (`+0x2538`) the arc tangent of the event's direction's `x` over its `y` plus π (π for the arrow's, of no direction); its light 200, its flags `0x40`.
  Its run (`0x7910B0`): `s` grows by 2 a second, and past 1 it ends: 0.5 s.
  Its draw (`0x7911C4`–`0x79124A`): one ring (`0x763530`) flat at the system's place and height, between the radii `20·s` and `20·s + 13`, of 20 segments, of `RUNESHIELD_GRADIENT`, of the colour `(⌊128·(1 − s)⌋, ⌊255·(1 − s)⌋, ⌊128·(1 − s)⌋)`, added whole as the bubble's burst's ring (the same two last arguments, "The bubble"), turned by its turn, untinted.
  So a green ring spreads flat about the struck creature's neck, from a disc 26 across to a band from 40 to 66 across, fading away in half a second; its light of 200 lies at the creature's place.

A creature that 1004's strike leaves dead takes the sparks where it rises again, an undead whose death is not its last, and bursts otherwise (docs/re/arts.md, "The Wood Elf's").

## The effect 33's auras

**Confirmed** by code unless marked, **seen** where marked.

- The object's draw (`0x44B230` at `0x44B7B3`) hands the model's draw (`0x44A9D0`) the object's `+0xB0` masked by `0xD10F8000`, after the model itself.
  There, after whatever state's draw (each case of the table `0x44B1B8` ends at `0x44AF0F`, and a state above 23 jumps there at once with no model), each of the bits `0x8000`, `0x10000`, `0x20000`, `0x40000`, `0x80000`, `0x1000000` and `0x10000000` draws `0x40A690` of the style 1 to 7, in that order.
  So a creature wears its auras in every overlay state, over a vision's model (`+0x14` bit `0x200000`, its state made 22 or 23), and through the emerging glow's phase 0 over a figure not yet drawn ("The emerging glow").
  Before them the bits `0x4000`, `0x2000`, `0x1000` and `0x800` draw `0x40D590`'s glows, which the mask leaves to held items ("The light strikes"); an object out of the view returns before all of it (`0x4057D0`, at `0x44B190`).
  The effect 33's adder sets the first six by its whole values 0 to 5 (docs/re/arts.md, "The effects"): a statue's power-ups of the four damage kinds, the purple and the blue potions.
  The seventh, `0x10000000`, is the network game's team in sunglasses: in a network game (`0x182EBEC`) the stats' recomputation (`0x5796A0` at `0x579DA4`) gives the local player's hero wearing sunglasses (the types 3205 to 3210, `Sonnenbrille_*` of the six classes, and 3663 and 3664, the Daemon's and the Dwarf's glasses) the effect 37 of the value 0 for 3 s (`0x579DF1`; one alone, docs/re/arts.md, "The effects"); as it ends, its taker (`0x586D80` at `0x58739D`) takes the local player's team (`0x422820`, `0x4228B0`, `0x4228F0`: the players 1 to 16 of the same team) and tests each member's first slot (`+0x1A4`): the class's sunglasses within 1,500 of the local player (`0x5370B0`), the Daemon's or the Dwarf's glasses at any distance.
  With all of them so and more than one member, each member takes the bit (`0x5874FC`) and the effect renews for 3 s (`0x58751E`); else every player 1 to 16 loses it (`0x587567`).
  The bit also adds to a kill's experience (docs/re/fight.md, "The hero's levels").
- `0x40A690`'s styles 1 to 7: the states of the depth test on, its write off, the lighting off, the blending on and the factors `ONE`, `ONE`, the linear filter and no faces culled; the texture `FX_AURA01` (`cGranny +0xC8`, loaded at `0x401318`), a white ring of rays about a black middle; two quads of four pre-lit vertices (`D3DFVF_LVERTEX`, a triangle strip), each corner in the style's colour, their world matrix a turn about the models' upright times the camera's facing matrix (`sdk_DXDISPLAY + 0x250`), at the bone `Bip01 Head` raised by 5 (`0x890754`), so that both face the camera and turn in the screen's plane.
  Their half side `20·(1 + 0.05·sin(πt/1024))` (`0x40AB46`–`0x40ABD0`: π/1024 at `0x89070C`, 0.05 at `0x8907A0`, 20 at `0x890798` and −20 at `0x89079C` for the corners' two sides), a pulse of 2,048 ms.
  Their turns `t/8192` and `−t/16384` radians (`0x890794`, `0x890790`), each by `0x653790` and laid before the camera's matrix by `0x653B30` (`0x40ADA0` to `0x40AE85`); `t` the real time in milliseconds modulo 65,536 (`0x6413E0`), the same for every aura and on through the pause.
  The colours (`0x40A782` to `0x40A7BE`): 1 `0xFF303030`, 2 `0xFF300000`, 3 `0xFF003000`, 4 `0xFF000030`, 5 `0xFF003030`, 6 `0xFFFF8030`, 7 `0xFFFF1010`.
  The style 0 (white, two quads on the head's bone with `+0xC4`'s texture) and 8 to 10 (the type 183's, at `Bone_weapon_01` and the hands) are other looks.
- **Seen**: a statue's power-up gives a green aura about the Seraphim's head and shoulders for its 60 s, gone after, the frame's green raised by up to 96, two quads of 48 (docs/re/evidence/effects.md, "The effect 33's auras on the Seraphim").
- **Seen**: the effect 33 of the whole value 5 gives an orange ring of rays about her head, its middle saturated, about 95 pixels across at 1,024 × 768 and 134 at 1,080 lines (docs/re/evidence/effects.md, "The effect 33's auras on the Seraphim").

## The generic system's flashes

**Confirmed** by code (Ghidra and a disassembly of the executable) unless marked otherwise.
The class is the 856's, `cParticleSystem_generic` (its constructor `0x796150`, start `0x796E10`, update `0x7962F0`, draw `0x7967B0`); its variant 2 is told in "The level-up's sparks" below.

- **The event**: the type's number is pushed before `sdk_CREATE` (`0x5FBA40`) at 33 places of the code, and each then sends the object the FX event `0x50`, whose `+0x38` is the colour and whose byte `+0x3C` the variant (the fifteenth and sixteenth arguments of `0x41E1D0`).
  Where the event's target `+0x0C` is a creature, the variants 0, 2, 5, 6 and 9 burst at the vertices of its model as last drawn (`0x44FC30`, `0x767FB0`; "The emission at a figure"), and stand where they were made.
  The draw (`0x7967B0`) calls the billboards (`0x761B00`) once for every variant, with the flags `0x11` for the variants 0, 2 and 5, `5` for 1 and 4, `0x19` for 6, `0x0D` for 7 and 8 (after their flat quad of a half side of 50), `0x0C` for 9 and `0x4C` for 10 to 12.
  So every variant is depth tested and not written, each quad at its particle's place, and those at a figure lie each at its vertex's depth against it ("Where they stand" below).
- **The variant 0's colour**: the start copies the event's colour into the ramp's first four words, the quads' four corners, and the draw's flags `0x11` take the corners as they are and add the quads whole (`ONE`, `ONE`; "The billboards"), so that the colour's red, green and blue are the sparks' and its alpha has no part.
  `PARTICLE_SPARK06` is opaque in every texel (**confirmed** by the data), so a colour of a whole alpha added by its alpha comes to the same picture.
  The billboards' draw leaves the alpha test as it finds it (`0x761B00` sets the states 1, 4, 8, `0x10`, `0x20`, `0x100` and `0x800` alone), and the models' draws turn it off after them (**hypothesis**: off at the sparks, as the ramps of an alpha of 0 that are seen, a fire's on the ground among them, could not show under it; 842's sparks of an alpha of 25 of 255 show whole, below).
- **The sparks' light**: `PARTICLE_SPARK06` is a disc of 64 texels a side, its values falling from 255 at the middle through 204, 136 and 68 to 51, 34 and 17 toward its rim, 0 at the outer two texels (**confirmed** by the data).
  The device adds each texel's value times the vertex colour's value, the bytes' product as they are ("Drawing and blending"): in `0xFF842222` (8.8, 2.3, 2.3) of 255 at its texels of 17 and (17.6, 4.5, 4.5) at those of 34, and its green reaches 2 of 255 over 3,012 of the 4,096 texels: the whole quad glows.
  A lone spark of the size 5 so shows as a glow some 15 to 18 pixels across at the zoom 1 (**estimate**), and where they crowd the sparks reach white and spread a glow about the figure.
  **Seen**: lone sparks 15 pixels across in the type 56's figures, round, red at their rims with a white middle (docs/re/evidence/effects.md, "The type 56's dash figures"), and 6 × 12 to 6 × 19 pixels in the Vampiress's, taller than wide (docs/re/evidence/arts.md, "The Vampiress's dash figures beside the game's").
  **Seen**: the Vampiress's three figures of 1028 held 3,209, 2,462, 1,618, 1,062 and 228 white pixels (each channel 220 or more) at 0.35, 0.5, 0.8, 1.2 and 1.6 s after the order, and 3,793 to 1,916 red ones (docs/re/evidence/effects.md, "The Vampiress's dash figures counted").
- **The type 56's figures** (`0x4E1A1F`, the mark 9's dash, docs/re/ai.md, "The other marks"): the same variant in the same colour as the Vampiress's dash's, made at each point of its line, six a tick at the counts 0, 19, … 95, 19 units apart, where hers are 30 apart and three or so in all.
  Its model is not posed again at each, so that each figure is its standing figure as last drawn (**hypothesis** for the pose).
  **Seen**: the 24 figures of a dash of four ticks make one streak that falls and spreads into a pink sheet on the ground, gone by 2.6 to 3 s (docs/re/evidence/effects.md, "The type 56's dash figures").
- **The variant 6**, the green glows (`0x79727E`–`0x79738A`, its update `0x7640C0` alone): its target must be a creature, `s` its type's size (`items.pak +0x14`, 50 for 0, `0x428CE0`).
  Its start reads its target's type with no test (`0x796E10`'s case 6), through a null pointer where the target is no creature; no script's `Partikel` asks the variant 6.
  One burst of the least of 300 and the model's vertices `V`, a glow at every `⌊V/300⌋`th vertex of each mesh in turn (`0x767FB0`), each of the size `0.03·s`, still, of the buoyancy `−5·s`, with no spread and no angle; the layer's rates of the life −512 a second and of the size `+0.3·s`.
  So each glow lives 0.498 s, grows sixfold and rises ever faster, `0.62·s` in its life.
  Its ramp at the entry `k` is `(⌊20·k/256⌋, ⌊127·k/256⌋, ⌊25·k/256⌋)` of 255 at an alpha of 0 (the floats at `0x89208C`, `0x890798`, `0x89075C` and `0x890764`): (19, 126, 24) at the birth, darkening evenly to black at the death.
  Its draw: billboards of `PARTICLE_GLOW03`, opaque in every texel, of the flags `0x19` (the ramp's colour, added whole), the grid 1, unturned, untinted by the night; no light (`+0x9C` stays the constructor's 0); the system's flags `0x40`.
  For a hero's size of 50 that is 300 glows of a half side of 1.5 growing to 9 and rising 31; for a goblin warrior's 25, half of each.
  So green glows over the whole figure that swell, lift off it and are gone in half a second; each is dim, and the 300 added over one another are not.
  **Seen**: at a poison's strike, on the hero and on a goblin warrior of the size 25, green glints all over the figure, then a rim about its outline and a halo about the upper body near white where the glows crowd, a green cloud over the head at 0.45 s and nothing at 0.53 s; the body hides the glows behind it and stands dark within its halo, and the halo is as bright at 00:00, untinted by the night (docs/re/evidence/effects.md, "The flashes of the variants 0, 6 and 8").
- **The variant 9**, a dark smoke (its start `0x7975AA`–`0x79767F`, its update `0x7640C0` alone, its draw `0x796B70`–`0x796BB3`): its target must be a creature, else the system is dead at its start (`+0x20A4` 0).
  One burst of the least of 300 and the model's vertices `V`, a puff at every `⌊V/300⌋`th vertex of each mesh in turn, of the target's model as last drawn (`0x44FC30`, `0x767FB0`); the system's 500 slots never bound it.
  Each puff: the size 5, still (no velocity and no spread of its place), the buoyancy −20, the angle `π ± π` (a whole turn at random), no turning, the layer 0, the life 255.
  Its layer's rates: the life −350 a second (`0xC3AF0000`), the size +10, none of the buoyancy, the angle, the wind or the pull.
  So each puff lives 0.729 s, its half side growing from 5 to 12.3, and rises `10·t²`, 5.3 units in its life; the system ends with its last puff.
  Its ramp at the entry `k` is the grey `0x222222` with the alpha `⌊40·k/256⌋` (the floats 1/256 at `0x89208C` and 40 at `0x890974`): 39 of 255 at the birth, falling evenly to 0 at the death.
  Its draw: billboards (`0x761B00`) of `PARTICLE_CLOUD01` (`+0x2594`), the flags `0x0C` (the ramp's colour, turned, laid over by its alpha: `SRCALPHA`, `INVSRCALPHA`), the grid 1, the factor 1.0, no trail; untinted by the night (no `0x40`).
  `PARTICLE_CLOUD01` is 64 texels a side, white in every texel, its alpha from 0 to 119 (its mean 31, 850 texels of 0): a soft cloud (**confirmed** by the data).
  The stage multiplies the texture by the diffuse, colour and alpha alike, so that a puff is the grey `0x222222` at most `119·39/255²`, 7 % opaque, at its birth (`MODULATE`, **seen** at the billboards of the hail of meteors: docs/re/evidence/effects.md, "The hail of meteors' smoke probed").
  No light (`+0x9C` stays the constructor's 0), no sound; the system's flags `0x40`, placed once at its first draw and standing where it was made.
  So a faint dark veil lies over the figure and a little beyond its outline, and thins away in three quarters of a second.
  **Seen**: at the Vampiress's burn by day, a darker halo over her whole figure within some 10 pixels of her outline from 0.02 to 0.45 s after the making, the grass beside her waist at 0.92 to 0.96 of its brightness at 0.3 s, thinning at 0.6 s and gone at 0.9 s, at the zoom 1 (docs/re/evidence/effects.md, "The variant 9's smoke at the Vampiress's burn").
- **The variant 0** (`0x796E86`) takes the colour of the event's `+0x38`: 500 sparks at its model's vertices (every `⌊V/500⌋`th), each falling at a buoyancy of 150 ± 30, shrinking from 5 ± 2 by 2 a second, moving at ± (3, 3, 0), bouncing at the ground of its frame without loss (`0x7645C0`, the mode 0).
  It draws `PARTICLE_SPARK06` added in the colour ("The variant 0's colour" above), with a light of 100 while one lives.
  At a place with no target it bursts 150 sparks (`+0x2524`) born 30 over the place within ± 10 along each axis, of the velocity ± (3, 3, 0), the buoyancy 150 ± 30 and the size 5 ± 2 falling by 2 a second, bouncing, a light of 100.
  **Seen**: in the critical hit's red, (255, 32, 32), sparks over the goblin's whole figure from 0.03 s, red at their rim and yellow-white where they crowd, staying where they were made as the goblin is knocked aside (docs/re/evidence/effects.md, "The flashes of the variants 0, 6 and 8").
  **Seen**: then a bright heap on the ground at 0.6 s, up again about the figure's middle at 0.9 and 1.4 s, smaller, a few at the feet at 2.4 s, none at 3.2 s, the object ending 3.4 and 3.5 s after its making (docs/re/evidence/effects.md, "The flashes of the variants 0, 6 and 8").
  **Seen**: in 842's red, (240, 64, 64), at an alpha of 38 and of 25 of 255, over the hero's own figure as bright as the critical hit's of a whole alpha, the same red rim and yellow-white middle, so that the alpha has no part; a flash at every strike, the sparks of one still falling as the next is made (docs/re/evidence/effects.md, "The flashes of the variants 0, 6 and 8").
- **The last burnings** (the class's virtual table `0x89840C`): the death's action (`0x53ECA0`) makes one at the last death of three kinds of creature, at the creature's place on the ground, following nothing, then sounds `DIEFLAMES`.
  - The variant 0 for the undead goblins 142 and 143 (its case 5, `0x541A0D`), in `0xFFFF4040`.
  - The variant 7 for the fire ghoul 73 once its dying clip has played (its case 4, `0x5416DD`).
  - The variant 8 for the magic skeletons 48, 80 and 81 (its case 3, `0x541E8D`).
- **The variants 7 and 8** (`0x797394`, `0x79749F`) emit every 0.003 s for their first second `PARTICLE_CLOUD01` of a half side of 20, turned at random, shot up at 350 ± 130 (± 15 across) from within 8 of the place, living 0.34 s, added by their alpha: white to orange to a fading red for 7, a pale cyan to blue for 8.
  Their ramps are two keys handed to `0x763F50` (`0x797AE1`): 7's from white through (1, 0.5, 0.2) over 60 entries to (1, 0.2, 0) at the alpha 0 over 196 (`0x797434`–`0x797492`, the last key's alpha and count at `0x797955`–`0x79795D`).
  8's from (0.7, 1, 1) through (0.5, 0.8, 1) over 60 entries to (0.3, 0.6, 1) at the alpha 0 over 196 (`0x79753F`–`0x79759D`, `0x797ACD`–`0x797AD5`); every other alpha 1.
  Under them lies the scorch (`0x7631E0`), a flat quad of a half side of 50 of `FX_STREAKS02` where the start's `rand()` is even, else `FX_STREAKS01`, laid over by its alpha, whole for 10 s and fading by 0.5 a second after (its alpha `+0x2554`, the update's `0x7966A4`–`0x7966EF`, the draw's `0x796A44`); the system ends with it.
  **Seen**: three magic skeletons 48 that died their last death in one frame burned in pale blue-white flames taller than a skeleton from 0.5 to 1.0 s after the death, gone at 1.6 s, a black scorch left under each and no corpse (docs/re/evidence/effects.md, "The flashes of the variants 0, 6 and 8"); the fire ghoul's is not seen.
- **The variant 10** (`0x796E10`'s case 10, its update `0x7962F0`) is a script's smoke: the quests 10251 and 10252 make it by a `Partikel` in red at a grave.
  At its clock's 0 it bursts 25 particles (`0x764760`, the block's interval 0 and its count `+0x5C` 25) within ± (15, 15, 4) of the system's place, each of a velocity of (0, 0, 5) ± (15, 15, 0), a buoyancy of −60 ± 10, a size of 8 ± 1 that grows by 10 a second and an angle of π ± π, living 1.275 s (−200).
  Then only the update runs (`0x7640C0`), the system ending as its last particle dies.
  Its ramp is the event's colour, each byte over 256, from an alpha of 0.996 through 0.39 over 60 entries to 0 over 196 (`0x763F50`); drawn as `PARTICLE_SMOKE04` with the flags `0x4C`: laid over by its alpha, turned, and tinted by the light at it, so that it darkens by night.
  **Seen**: a bright red puff over the grave by noon, a dark red one by night (docs/re/evidence/effects.md, "The red smoke at a grave by noon and by night").
  The variants 11 and 12 are the same smoke, larger (60 and 80 particles).
- **The class's textures** (`0x796150`): the variants 0, 2 and 5 draw `PARTICLE_SPARK06` (`+0x2570`, `+0x2578`, `+0x2584`), 1 and 4 `PARTICLE_SPARK02`, 6 `PARTICLE_GLOW03`, 7 to 9 `PARTICLE_CLOUD01`, 10 to 12 `PARTICLE_SMOKE04`, and 3 the model `arrow2.grn` in `ARROW2_GOLD` with `FX_HELIX01`.
- **The variant 5** (`0x796E10`'s case 5, its update `0x7962F0`'s case 5): at a creature, 250 sparks of its body (the flag `0x40`); at a place with no target, a burst at the clock 0 (`0x764760`) of 75 sparks (`+0x2524`) born 30 over it within ± 10 along each axis (`+0x2500` … `+0x2514`), still, the flags 0.
  Either way they are of a size of 3 falling by 1.5 a second (gone in 2 s), their buoyancy 0 growing by 30 a second and their life never falling, bouncing without loss at the ground under the system (`0x7645C0`, the mode 0), in the event's colour, with a light of 100.
  A target that is no creature leaves the system empty, and it ends at its first run.
  The Sacred campaign never shows it: its one `Partikel`, `special_R2_OD`'s, names `cpos:res:R2_special_Zombie`, whose key the reader leaves −1, so that it finds no creature and has no cell.
  **Seen**: at its making the name's key was −1 and no creature was found (docs/re/evidence/effects.md, "The variant 5's one maker probed").
  The network game's scripts and every script set of the add-on lay it at cells with no creature, in `0xFF0000`: 25 cells in their quest 26 and 26 in their function `timer_hq`.
- **The variant 3** (`0x796E10`'s case 3, its update `0x7962F0`, its draw `0x7967B0`) is the gold arrow of the Gladiator's quest 30 over its two teleports (3784,335 and 3791,328, `trigger2_2`), never ending:
  - the arrow, `arrow2.grn` in `ARROW2_GOLD`, drawn as a model (`0x405C90`) with its specular highlights (the switch's `0x80`, `SPECULARENABLE`), 45 over the place and bobbing by 10 at 7.5 radians a second (`+0x255C`), turning about the upright at 2 radians a second (`+0x2558`, `0x653790`);
    its matrix is `0x653790` of the turn `+0x2558` (the call `0x796843`) with the system's place as its last row at the height `z + 10·sin(+0x255C) + (+0x2560) − 5`, and the turn grows, so that the arrow turns anticlockwise as seen from above ("The turns about the upright and the quads' sides");
    the model is a flat arrow pointing down, in its file 25 wide, 43 high and 2.7 thick, its broad faces across the frame's `y` at the turn 0, toward the viewer (**confirmed** by the data);
  - the helix (`0x762C30`), two ribbons of 50 segments of `FX_HELIX01`, one flat from the radius 15 to 19, one upright 4 high at the radius 17, each segment a quarter of a unit higher and a fifth of a radian on, the texture's `u` from 0 to 1 along them and `v` across, starting 50 over the place at a cycle's share `s` times 25 up and 20 radians on from an angle at random;
    the cycle runs by 0.3 a second, the helix's alpha `sin(πs)`, a new angle at each cycle's end; added by its alpha (`SRCALPHA`, `ONE`), unlit, both faces, the depth tested and not written, in the event's colour;
  - a light of the radius `100 + 75 sin 5t` (`+0x9C`).
  **Seen**: a gold arrow pointing down over the stairs, turning, with a thin gold ring climbing about its lower half (docs/re/evidence/effects.md, "The gold arrows of the Gladiator's quest 30").
  **Seen**: the arrow a saturated yellow gold, the face turned toward the light an even bright yellow, its edges and the facets toward the upper left a lighter, near-white yellow, the faces turned away a deeper ochre (docs/re/evidence/effects.md, "The gold arrow's light by noon").
  **Seen**: the turn `+0x2558`, probed at the draw (`0x796837`), grew by 2.000 radians a second, the two arrows' turns equal (docs/re/evidence/effects.md, "The gold arrow's turn probed").
  **Seen**: the arrow turns anticlockwise as seen from above, its near side moving from the screen's left to its right: face-on at the turn 0 modulo π, it narrows toward π/2 with its right side rising above its left as that side goes away from the viewer (docs/re/evidence/effects.md, "The gold arrow's turn probed").
  Its record in a save (`0x796C60`; "Through a save") writes the class's fields `+0x20A0` to `+0x2567` whole, the variant and the colour among them, so that a save keeps a gold arrow standing and its load shows it where it stood.
  **Seen**: after a save and its load the arrow stood over the stairs as before, the load rebuilding two systems of the type 856 (docs/re/evidence/effects.md, "The gold arrows through a save").
- **Who makes which**, the colour as the event carries it:

| Maker | Variant | Colour | At |
|---|---|---|---|
| 859's critical hit (`0x56EF58`) | 0 | `0xFFFF2020` | the defender, once an id (docs/re/fight.md, "The rare effects") |
| 842's strike paid with health (`0x570803`) | 0 | `0xF04040` under an alpha by its value | the attacker |
| 846's split (`0x56F530`, `0x56F5E1`) | 0 | `0xFFFFFFFF` | the struck creature and the one made beside it |
| A poison's strike (`0x560872`, `0x560968`) | 6 | 0 | the bearer, and its mount where it rides (docs/re/fight.md, "The poison") |
| The effect 62's blow of the poison's kind (`0x563A4B`, `0x563B36`) | 6 | 0 | the burning target, and its mount (docs/re/arts.md) |
| The effect 31's block of the stats' update, where its whole value after the pass's steps is a multiple of 10, 0 counting (`0x562F0B`) | 6 | 0 | its bearer, not its mount: once, at the one pass of an effect of the art 0 or 1, which none of the game's makers gives (docs/re/fight.md, "The effect 31's glow"; **seen**: docs/re/evidence/fight.md, "The effect 31's pass and its glow probed") |
| The Vampiress's night form burnt by the sun, the effect 22's block of the effects' update (`0x560CD4`, the block `0x560A16`–`0x560DAD`) | 9 | 0 | its bearer, at each burn, every 4 s by day outdoors (docs/re/arts.md, "The Vampiress's"; **seen**: docs/re/evidence/arts.md, "Her night form under the sun probed") |
| The death of a player's hero that rides, in the creature's events' handler (`0x5336D2`) | 9 | 0 | its mount, which then dies in the rider's place (docs/re/fight.md, "The undead that rise again") |
| A level's rise (`0x57F4FF`) | 2 | gold, dark gold or red | the creature (docs/re/fight.md, "The hero's levels") |
| The Seraphim's energy bolts' effect 17 (`0x583B8E`, `0x583C46`) | 2 | `0xFF8080FF` | each weapon it takes out of her hands |
| A statue's power-up (`0x4A958D`, the variant `0x4A95B4`) | 2 | `0xFFD0A527` | the hero |
| `SetGroupState`'s and `SetNPCState`'s change of a side (`0x49F172`, `0x49F276`; `0x461969`, `0x461A50`) | 0 | `0xFFFF4040` hostile, `0xFFF0F0F0` peaceful | the creature |
| The black magician's blink (`0x4D72F5`) | 0 | `0xFF80FF80` | where it stood |
| The last deaths' burnings (`0x541BB2`, `0x5416FD`, `0x542035`; the colour `0x541BDB`) | 0, 7, 8 | `0xFFFF4040` for 0 | the corpse |
| `Partikel` (`0x4A91F6`, `0x4A9385`) | the record's | the record's | docs/re/netscript.md |
| `GroupGoto` with tag `0x8A` (`0x4A0120`, in `0x49FC50`) | 1 | `0x000080FF` | each member's current place (docs/re/netscript.md, "`GroupGoto`"); variant 1 draws `PARTICLE_SPARK02` with flags `5` (`0x7967B0`, `0x761B00`), copying `+0x38` verbatim so its vertex alpha is `0` under `SRCALPHA`/`ONE` while casting a 150-unit light for 2.45 s (not seen) |
| The Vampiress's dash, 1028 and 1029 (`0x50F857`, in her executor `0x50E6C0`) | 0 | `0xFF842222` | herself at the points after the steps 1, 31, 61, … of her line, her model posed again at each with no time passed, her figure in red sparks standing where made and fading within some 2 s (**seen**: docs/re/arts.md, "The Vampiress's") |
| `0x4E1A1F`, in the melee state `0x4E0300` | 0 | `0xFF842222` | the type 56 at each 19th count of its dash's line, six a tick, its standing figure in red sparks falling into a pink sheet and gone by 3 s (**seen**: docs/re/evidence/effects.md, "The type 56's dash figures") |
| `0x545157`, in the standing action `0x544890` | 0 | `0xFF804020` | not read |
| `CreateNPC` (`0x483757`), `CreateObj` (`0x487941`), and queued kind 13 (`0x59DF56`, `0x59E054` in `0x59A840`) | the record's (`0x79`) | the record's (`0x79`) | the new creature or object (`CreateObj` only with `0x54` >= 0; docs/re/netscript.md, "The other kinds, the waits and the cinema") |

- Not seen in the running original: 846's white flash, the variant 9 at a rider's mount, the glow of the effect 62, and a rider's second flash at its mount.

## The level-up's sparks

The 856's variant 2 (`cParticleSystem_generic`, "The generic system's flashes"; its start `0x796E10`'s case 2, its update `0x7962F0`) bursts still sparks at the vertices of its target's model.
**Confirmed** by code unless marked otherwise.

- **Its makers** send it the FX event `0x50`, whose byte `+0x3C` is the variant and whose dword `+0x38` the colour:
  - a level's rise: `addExperience` makes one at each creature whose level rises, its target the creature, the hero's in gold (`0xFFD0A527`), a follower's in a darker gold and another creature's in red (docs/re/fight.md, "The hero's levels");
  - the Seraphim's energy bolts' effect 17: one at each item in her hands as it takes them out of them, its target the item, in `0xFF8080FF` (docs/re/arts.md, "The Seraphim's");
  - a statue's power-up: one at the hero, in the hero's gold.
- **Its start** (`0x796FF8`–`0x797063`) copies the colour to the quads' four corners, finds the target by its id (`0x5FE000`), loads its model (`0x44FC30`) and lays at most 500 (`0x1F4`) sparks at its vertices ("The emission at a figure").
  The model is the target's own: a creature's worn and held items are models of their own, and none of their states is among its.
  **Seen**: the Dwarf's burst took the 1,711 vertices of his body's, head's and skirt's states, not his goggles' state of 204 vertices nor his warhammer's of 85 (docs/re/evidence/effects.md, "The level-up's sparks' points on the Dwarf").
- **Its sparks** are of the size 7 ± 3 (the block's size `0x40E00000` and its spread `0x40400000`), still, shrinking by 5 a second (the layer's size rate `0xC0A00000`), their life never falling, so that each is gone in 0.8 to 2 s.
  The system sheds no light and ends with its last spark.
  **Seen**: 500 sparks of the sizes 4.0 to 9.96, spread evenly (their mean 6.99), each shrinking by 5 times the update's time, the frame's real time, updated before each draw from the burst's own frame on, the last gone 2.0 s after the burst (docs/re/evidence/effects.md, "The level-up's sparks' sizes and life").
- **Its draw** (`0x7969C8`–`0x7969F5`, the variant 0's too) calls the billboards (`0x761B00`) with the flags `0x11`, the ramps at `+0x20A8`, the grid 1 and the factor 1.0 ("The billboards").
  So each spark is `PARTICLE_SPARK06` times the event's colour added whole, its alpha of no part, unturned and untinted by the night: (208, 165, 39) for a hero, (128, 128, 255) for the Seraphim's weapons.
- **Where they stand**: the handler's case `0x50` makes the system follow its own FX object alone, placed once at its first draw (docs/re/saves.md, "A passing sight"), so that the sparks stand where they were laid, a weapon's where the hand held it.
  The FX object, made at the target's place, lies in its cell and is drawn after it (docs/re/drawing.md, "The effects among the creatures"), each quad at its vertex's depth and depth tested against the figure.
- **What they show**: a pale see-through shell about the figure, rounder and some 10 to 20 pixels larger than its outline at the zoom 1, its rim brightest and the figure's own colours showing through its middle, which follows the outline as each facing shows it.
  **Seen**: the Dwarf's level-up (docs/re/evidence/effects.md, "The level-up's sparks: the Dwarf's frames beside the game's"; docs/re/evidence/effects.md, "The level-up's sparks in three facings").
  **Seen**: facing the camera, the Dwarf's tunic over his left shoulder stays its own colour inside a bright rim until the sparks over it shrink, by 0.9 s (docs/re/evidence/effects.md, "The level-up's sparks' light facing the camera").
  So where the body bulges toward the viewer its surface hides the part of each larger spark behind it, and their light falls on the bulge's rim; a shrinking spark shows more of itself (**hypothesis**, by the frames).
- **How much the figure hides**: his figure hides a growing share of his sparks as they shrink, some 0.3 of their light at the burst and some 0.7 by 1.6 s, and none of them once they stand 30 units or more before him.
  **Seen**: docs/re/evidence/effects.md, "The level-up's sparks with no crown over the Dwarf" and "The level-up's sparks moved before the Dwarf".
- **Their light over time**: it falls between the fall of their sizes' sum and that of their squares', to some 0.07 of its first by 1.33 s, and the pixels they turn near white fall from 664 at 0.12 s to a few by 1.6 s.
  **Seen**: docs/re/evidence/effects.md, "The level-up's sparks held at known ages" and "The level-up's sparks with no crown over the Dwarf".
- **Under a faded crown**: the crown of a tree of a later row, faded about the hero, is blended over the effects of his cell (docs/re/drawing.md, "The effects under a faded tree"), so that the Dwarf's late sparks at 4134,2658 shed some quarter less light than with no crown over him.
  **Seen**: docs/re/evidence/effects.md, "The level-up's sparks moved before the Dwarf".

## The steps' small fire (878, `cParticleSystem_smallfire`)

**Confirmed** by code unless marked otherwise.

- A step of a player's hero whose creature `+0x1FC` has bit 1 (six pieces of set 23, docs/re/sets.md M8) makes an object 878 at its place (`0x639222`, `sdk_CREATE(878, place, 0, 0, 0)` of the place `+0x18`, not sent over the network) and starts it with the FX event `0x65`, its caster the hero, its variant (`+0x38`) 2, no target and no array.
  The kind `0x65` takes the kind 7's case (`0x5A5AE2`): the system stands at the event's point, the step's point below, following nothing.
- **The step's foot**: the walker's update makes a step at each moment of its clip in play, `floats_46` of its motion (docs/02 §4.1; docs/re/sound.md, "The steps"), each once a loop of the clip.
  The moment `[1]` steps with `Bip01 R Foot` (36, `0x598410`–`0x5984E8`), `[0]` with `Bip01 L Foot` (37, `0x59851A`–`0x5985CD`), and `[2]` and `[3]`, where not 0, with `Bip01 L Hand` (1) and `Bip01 R Hand` (2) (`0x598616`–`0x598740`).
  So each step makes one fire, at the foot whose moment it is: the feet alternate as the clip's two moments do, and both fire in one update where its fraction passes both at once, as at a move's start.
  The Big Demon's walk `BDMN_WALK_BH` has the left foot at 0.18 of its loop and the right at 0.67; no hero's walk or run has a hand's moment, and the mounted heroes' `*_HORSE_RIDE` none at all (`tables/motions.ron`).
- **The step's point**: the foot's point in the models' frame as Granny gives it at that update (`0x44CA30` of the walker, `GrannyGetBoneState` of the flags 1), its `x` and `y` kept.
  Its height is replaced (`0x639217` for the hero, `0x63952C` for the Big Demon) by the height that the walker's own place `+0x18` stands at, not the foot's: the ground's (`0x636520` of the place on the layer 0), or on a building's floor that floor's `+0x33` times 28 over its layer's (`0x6354D0`, `0x635E50`; docs/re/movement.md, "The height").
  The hero's and the Big Demon's points are made alike, with no offset.
- The object 878 itself stays at the walker's place, its `sdk_CREATE`'s, and the kind 7's case moves only its system (`0x7CBB00`): its hits ("Its hits" below) gather about the walker's place at the step, while its flames and burnt ground lie at the foot.
- **A model without the bone**: where `0x44CA30` answers false, the model lacking the foot's bone or not loaded (the creature's `+0x14` bit `0x4000000` clear), the moment's bit is cleared and no step is made: no fire, no footprint, no sound (`0x59849B`, `0x598588`, `0x59865D`, `0x598704`).
  The heroes' and the Big Demon's models have both feet (`BIG_DEMON.GRN` has `Bip01 L Foot` and `Bip01 R Foot`); a walker aloft, or one for which `0x691260` answers yes, plays the wings and makes no step (`0x5984F7`, `0x5985D4`).
- The class (`0x79F600`, 200 particles; start `0x79F970`, update `0x79F6D0`, draw `0x79F7D0`), its variant 2: the smoke class's `FX_FI_SMOKE_L` in its flame (ramp A; the layer of life −100 a second and size +20; the block of buoyancy −35 ± 34, size 1 ± 0.5, angle π ± π, velocity ± 0.5, place ± (15, 15, 0), 0.02 s).
  Its smoke: a layer of life −180 and size +10, a block of buoyancy −35 ± 5, size 3 ± 1 and spin ± 2, ramp B at the alpha 0.996.
  Both are emitted while its clock is below 8 s (`0x890918`), the system living on until its last particle dies (about 10.5 s); its light is 150, and its particles are drawn at `DETAILLEVEL` 2 alone, as the fires' billboards of `PARTICLE_FIRE03`, untinted.
- Its burnt ground: a flat quad of a half side of 50, turned by a half turn, of `FX_GROUNDSTEP`'s 4 × 4 frames, added whole (the source `SRCALPHA` of an opaque texture, the destination `ONE`), white, at the ground's height with the depth test: the frames 4 to 0 over the first 0.3 s, the frame 0 to 8 s, the frames 0 to 15 over the ninth second (`⌊(t − 3)·16⌋ mod 16`), none after.
  Its quad ("The other primitives"): `0x7631E0` of the grid 4 (`0x79F893`) lays a frame turned a half turn against the grid 1's texture, and the angle π turns it back, so that each frame lies upright, its `u` along the frame's `x` and its top row on the far side.
- No sound of its own; the fires' loop takes it at the place's factor 0.6 (`0x690420`; docs/re/sound.md, "A sound's place").
- Its hits (the system flag `0x400`, `0x5AB490`, `0x5AE436`): at most once a second, each living creature hostile to the hero, never the hero, within 30 and its size (50 for none) of the fire's place in x and y on its floor takes the event 5 from the hero.
  Its physical is `⌊min(0.2·S·m_p, 1000)⌋` and its fire `⌊0.2·min(D·m_f, 1000)⌋` (`0x5AE4C2`–`0x5AE540`; 0.2 at `0x890DA0`, 1,000 at `0x890B54`), `S` and `D` his strength and dexterity and `m_p`, `m_f` his first damage multipliers (`+0x96`, `+0x9A`): no hit chance, through the resistances, not turned aside by the magic defence; each fire keeps its own second.
  Its case writes the physical and the fire 5 and 5 (`0x5AE45F`–`0x5AE476`) before it reads the caster (`+0x54`), and keeps them where the caster is no creature (the cast at `0x5AE481` fails).
- **Seen**: with the six statues of set 23 carried, a trail of flames over glowing cracks behind the Seraphim at her start (docs/re/evidence/effects.md, "The steps' small fire behind the Seraphim").
- The spell 50, the big demons' fire, makes it at the demon's place (`0x527669`, `sdk_CREATE(878, place, 0, 1, 0)`) with the FX event `0x65` of the variant 2, the steps' fire's, its caster the object's own id, for which its strikes gather no target.
  **Seen**: the maker ran as the demon 94 cast, a small fire at its feet (docs/re/evidence/effects.md, "The big demons' fire's small fire traced").
  The Big Demon's steps make it of the variant 2 too, the demon its caster: at a step of a creature of the type 53 (`0x63913D`) that no sector's `Enter` made, an 878 at its place, its system at the step's point as the hero's (`0x639492`–`0x639532`, `sdk_CREATE(878, place, 0, 1, 0)`).
  The test of an `Enter`'s creature is `0x5FE4B0(id, 0x80000000)`, the object's `+0x14` bit `0x80000000`, which `FillSector`'s maker and `CreateNPC` give the creatures of an `Enter` (docs/re/spawning.md).
  Its strikes (`0x5AE44D`–`0x5AE6A0`), of a caster creature (`0x426610`), take only the targets for which `0x548F60` holds of the caster, the living hostile to it by the sides' predicate: the hero and its followers, not the demon's fellows; of no caster or one that is no creature, every target gathered (`0x5AE631`), none for the spell 50's (above).
  **Seen**: a small fire at the steps of a Big Demon of the level 2 as it closed on the Seraphim, the sides' predicate holding for her (`0x5AE5B8`) and the fire sending her its event from the demon once a second (`0x5AE5F2`) (docs/re/evidence/effects.md, "The Big Demon's steps' fire at 50,39").
  Its gathering (`0x5AB490`) first compares its caster's stamp, `0x5FE8D0` of its caster's id `+0x54` (the byte `+0x38` of the object it names, 0 where it names none), with the stamp it kept at `+0x58` as the FX event gave it its caster (`0x5A39E0`–`0x5A39EE`, `0x5A4877`), at `0x5AB4ED`–`0x5AB4F5`.
  A stamp that differs, the caster's object destroyed or its id another object's, ends the system at once (`0x7CBA10` of its system with 1, `0x5AB508`) and gathers no target; the tick destroys it and its object ("Each frame").
  A stamp that matches gathers, with a caster's object (`0x5FE000`), the living creatures other than the caster that are hostile to it by the sides' predicate on the two ids (`0x548F30`); with no caster's object, every living creature found.
  So the steps' fire of a Big Demon goes out as the demon's body is destroyed, 7, 10 or 25 s after its death at the detail 0, 1 or 2, and at once after a sudden death (docs/re/fight.md, "The bodies' end", "The sudden death (the event 9)").
  The spell 50's, its own id its caster and its own stamp kept, never ends by it; it gathers none, its caster being no creature that the sides' predicate finds hostile (**hypothesis** for the reason).
  The Daemon's breath leaves the variant 1 as it flies, one at each bounce of its hop, every 1.05 s (`0x5AA5A9`; "The breath (1006)" above); the lava bursts leave the variant 0 where a burst leaves and where it lands ("The lava bursts" above).
- **The draw by the variant** (`0x79F7D0`, its variant the byte `+0x20AC`): the burnt ground is the variant 2's alone, drawn before its particles, which follow at `DETAILLEVEL` 2 alone; the variant 1 draws its particles alone, of its own texture (`+0x29BC`) and the flags `0xC`, at every detail; the variant 0 its particles alone, of the texture `+0x29B8` in a grid of 4 and the flags `0x81`; another variant draws nothing.
  So the breath's fires burn over the grass with no glowing cracks under them.
  **Seen**: from 2.8 to 6.0 s after the Daemon's 1102 at 4133,2657 no cracks lay on the ground about her (docs/re/evidence/effects.md, "The breath's fires with no burnt ground").

## Open questions

- What the object's `+0x14` bit `4` means (the smoke family, the torch smoke, the traps 892 and 893, the blood puddle 903), and the system flags of the update that no section reads (`0x80000`, `0x200000`; "Each frame" names the others' sections).
- What the update's second argument (0 from the tick, 1 from the draw) changes, so whether an effect off the screen runs at half the rate of one on it.
- Whether a chain lightning's first bolt is ever longer than 570 in play, which leaves it without its strike: the farthest target that its cast takes ("The chain lightning").
- Which classes set the system flag `0x20000`, whose step moves the object from cell to cell (`0x5A8C45`–`0x5A9152`, "Each frame"); and whether the butterfly 873 seen ending in an idle sector wandered there from a sector about the hero ("The set-up: one system per type").
- Whether a class draws a particle's own colour word (`+0x34`) where its block has no colour spread, so that a particle of the intervals or the very first shows the word its slot held before ("The emission").
- Which statics the fires and fire smokes stand on (the units and the frame of their height, the scripts' tag `0x7E`, are read: "Who makes them").
- The FX event's words `+0x10` … `+0x1C`, and the kinds of the handler not listed in docs/re/arts.md.
- The classes of the catalogue that no section above reads.
- `cParticleSystem_anducar_human`'s virtual table (`0x898FEC`) while `0x5A0C50` builds 1169 with `anducar_demon`'s constructor.
- Whether the whitish arc behind a glowing weapon's head is its glow's sparks ("776, a weapon's glow"), and how many of the scripts' and the fills' armed creatures roll a slot of a style (a probe of `0x5CDD69` in the running original over a play through their sectors; none of the 61 weapons met in the dungeon of 59,1 and eight sectors of the main land, docs/re/evidence/effects.md, "The priest's staff in two new games").
- The fire ghoul 73's last burning, not seen, and whose were the red-orange flames and the white flash once seen at a magic skeleton's last death, against the variant 8's pale blue-white of the magic skeleton 48.
- What draws the pale grey wash over the Mage's right side and feet where her purgatory stands on her, in place of its flames there ("The purgatory").
- When an effect that the scripts' start made in a sector far from the start first ticks: as its sector is read into memory beside the 3 × 3 about the hero, or as it enters the 3 × 3 ("The set-up: one system per type")?
- How the frame that `0x623AD0` takes with its flag 1 scales a height against the ground, and so how far along a slope the zhadum's beam, its way normalised in three dimensions (`0x5B2166`), reaches ("The zhadum").
- Which small fires (878) of a caster that is no creature carry the hits' flag `0x400`, and so strike with the physical and the fire 5 and 5 ("The steps' small fire (878, `cParticleSystem_smallfire`)").
- How often a creature's bow carries a fire share above 0.1, so that its arrows set heads burning (its bow made at its level, docs/re/fight.md, "The archers"; "The arrows' elements").
- What else the fire skin's maker tests before it makes its 788 at a struck creature (`0x5AD4F0`; "The arrows' elements").
- Whether a weapon in hand reads its element from its item's own record as an arrow does (`cWeapon3D::toggleVisuals`, `0x5CDB60`; "The arrows' elements").
- Which clip a gated streak finds in play where the Seraphim's 1013, 1020 or 1054 is refused, a bow or a crossbow alone in her hands or beside a shield ("The gates before the switch", "Its time"; docs/re/arts.md, "The Seraphim's"): one of 10,000 loops (1 s) or the stop's (nothing).
- What height the master's bite's ghosts take at a target whose model has no `Bip01 Head`, which the object's uncleared memory gives ("1031, the master's bite").
- Whether a height left on a creature's bolt's maker's stack is ever exactly 1.0, giving the bolt a hero's `+0xA9` (`0x4D4350`, `0x51E1EC`).
- Which objects have `+0xB0`'s bits 20 to 23, which give `0x44A8C0` its second texture ("The emerging glow"): none of the items worn, held or lying in the scenes of docs/re/evidence/effects.md, "The models' second texture's call never reached".
- How the raised dead's model looks under the light manager's material `+0x120` ("The light strikes"): darker and yellowed where its vertices carry no colours (`0x112`), or by its own colours (`0x152`).
