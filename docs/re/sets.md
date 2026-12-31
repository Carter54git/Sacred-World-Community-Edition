# The sets' bonuses

What wearing pieces of an item set gives the hero in Sacred Gold 2.28, and what its tooltip says of it.
**Confirmed** by code unless marked otherwise; a claim seen in the running original says so.
`D` is the difficulty's factor (`0x51CEF0`, `0x55E070`, `0x55E0F0`): 1.0, 1.34, 1.67, 2.0, 2.34 for `0x182EE44` 0 to 4; `⌊c·D⌋` is `0x55E070(c)`, the float product truncated (`__ftol`); `c·D` a float added as it is.
The stats block is the creature's `+0x3A8` (so the stats' `+0x148` is the creature's `+0x4F0`, `+0x14C`/`+0x150` its `+0x4F4`/`+0x4F8`).
Implemented in `opensacred-game` (`ai/pursuit`, `burning_bones`, `daemon`, `demon_forms`, `effects`, `equipment`, `fight`, `glad_rings`, `knock_down`, `script_attacks`, `skins`, `spells/acting`, `spells/sets`, `tooltip/set`) and `opensacred-rules` (`casts`, `fight/adder`, `fight/strikes`, `set_bonuses`) (generated from the code's citations of this note).

## 1. Counting the pieces: the recomputation and `0x5711F0`

The recomputation `0x5796A0(text, flag)` (a `__thiscall` on the stats, `ret 8`) builds the list of worn set pieces and calls `0x5711F0` twice:

1. For the local hero only (the creature's `+0xC` equal to the local player's id, `0x7D84A0()+0x14`): the count vector (`+0x150`, its size `+0x14C`) is zeroed, the items' bonus list `0xAD4218` emptied, and the flags `+0x148` saved and cleared (`0x57970F`–`0x57978C`).
   For every creature: the type list `0xAD4224` (100 dwords), its id list `0xAD4008`, its count `0xAD43B8`, the per-set socket masks `+0x154…+0x1B7` (one byte per set number), the four dominance counters (a dword on the stack) and the creature's `+0x1F4` bit 31 are cleared (`0x579792`–`0x5797F7`).
2. The arts' bonus bytes (`+7` of each 22-byte record of the art list `+0x102`/`+0x106`) and the skills' bonus bytes (`+0x34…+0x3B`) are cleared (`0x579CB8`, `0x579CCF`).
3. The item loop (`0x579D22`–`0x57AD55`) over the slots −1 to 18: −1 the ridden mount's slot 0 (`0x552660`: the creature's `+0x1EC` while its `+0x14` bit 2 is set, of a type `0x4266F0` accepts), and 0 to 18 the creature's 19 slots `+0x1A4 + 4·i` (`0x556F50`; the hands `+0x1D4`, `+0x1D8` are slots 12 and 13).
   An item whose type passes `0x426550` (`items.pak` bit 25, cosmetic default models; docs/re/items.md, "The bonus slots in the values (`0x5796A0`)") is skipped.
   For each item, the item itself (k = −1) and each filled socket k (`0x5BE990` the filled-socket count, `0x5BE9E0(k)` socket k's non-zero kind, `0x5BEB30(k)` the socketed item's `0x82`-byte record; `0x5BE9C0` is the total socket count):
   - its type's `Weapon.pak` record (`0x434030`) with a set number `+0x23` ≠ 0 is a set piece; its type (the object's `+0x10` where the data's type is below 1000) is appended to `0xAD4224` unless the list already holds it (the list holds distinct types, at most 100), and the object's id to `0xAD4008`;
   - for a socket k whose piece's set equals the host item's set, the byte `+0x154 + set` takes `1 << k` by `or` across every worn piece of that set (`0x579EE2`–`0x579F35`).
     Sets 60–65 test this byte for exact equality with 7 in both text and apply modes (`0x5784E8`–`0x578D8C`), so a fourth same-set socket (`mask = 15`) fails the test; stock weapons of sets 60–65 hold three static sockets (`3, 2, 1`) and their rings none;
   - for the item itself only (`k = −1`, skipped for sockets at `0x57A19C`): the dominance counters (`0x57A1A7`–`0x57A2C3`), damages (`0x57A2EA`–`0x57A398`), resistances (`0x57A398`–`0x57A3F4`) and `A`/`D` (`0x57A3F7`–`0x57A424`);
   - for both the item itself and every filled socket (`0x57A427`–`0x57AD24`): its eight bonus slots, including the local hero's bonus list `0xAD4218` (`0x57A4A0`), attributes 815–820 (`0x57A91A`–`0x57A988`), skills (`0x57A9D3`, `0x57AD17`) and arts (`0x57AA32`, `0x57AAC2`, `0x57ACD3`).
4. The carried pieces of set 23 (`0x57AD5B`): for a creature with a player's inventory (`0x5DEBC0(id)` → `0x5DEC90`, `ItemDataMgr`'s `cInventoryEntry`), its 256 backpack entries (`0x5DA2D0(i, 0)`; docs/re/inventory.md) are searched for the types 5101 to 5106 (`0x13ED`–`0x13F2`), each appended once.
5. Only for a creature whose id is at most 16 (a player; `0x57AE56`): the creature's `+0x1FC` bits 4 and 8 are cleared, then `0x5711F0(&counters, 0xAD4224, 0)` applies the bonuses (`0x57AE80`) and, when `text` is given, `0x5711F0(&counters, 0xAD4224, text)` writes their text (`0x57AE9D`).
   A creature of a higher id (every NPC) gets no set bonus.
6. Right after (`0x57AEA2`–`0x57B09B`), for the local hero: set 23's count above 5 (all six) sets the creature's `+0x1FC` bit 1, else clears it, and a change of the bit calls `0x54D760(0x11A)` at the end; a Mage (type 3) with `+0x1FC` bit 8 (set 32) takes the effect 40 (`0x28`; `0x582D50(0x28, 0, 0, 1.5, 0x1F, …)`) once and the effect 11's record `+0x18` = 10.0, losing both without the bit; a Gladiator (type 2) with `+0x148` bit `0x20000` (set 43) takes the effect 40 with 1.5 and the art 1015 (`0x3F7`), losing it without the bit.
7. The rest of the recomputation follows: the items' 815–820 attribute bonuses `g_i` (`0x57B09B`–`0x57B13E`, each clamped to `≥ −a_i`), then the attributes' parts of `A`, `D` and the four flat resistances (`0x57B142`–`0x57B269`), so the sets' attribute points count in `A`, `D` and flat resistances.
   The damage and resistance multipliers `W_k`, `S_k` and `R_k` (`0x57B2BF`–`0x57B579`) read `b_i`, `e_i` and `g_i` alone, so set attribute bonuses count in no multiplier (docs/re/fight.md, "An NPC's attack, defence and damage").
   The skills' effects follow (`0x566070` at `0x57C658`), so the sets' skill bonuses count in their curves.
   At its end (`0x57D148`–`0x57D2C0`, after `0x5711F0`) it applies the speed caps and floors of `+0x3C`, `+0x3E`, `+0x40` unconditionally: floor 80 inline at `0x57D1B1`–`0x57D1E3` for creature type 5 (Wood Elf) and floor 100 out-of-line at `0x57D299`–`0x57D2C0` for every other (docs/re/fight.md, "The speeds' bounds").
   Then follow the events of the flags that changed against the saved ones: set 39's bit `0x2` (checked after both speed floors at `0x57D21B`, cleared branch `0x57D21B`–`0x57D294`, set branch `0x57D2C5`–`0x57D35A`, weather event sent at `0x57D362`), bit `0x40000000` (the effects keyed 1097 removed at `0x57C1B3`) and bit `0x40000` at `0x57D38D`.

The vector itself: 100 zeroed bytes allocated for a creature whose id is below 16 as it is set up (`0x52E287`: `+0x4F8` the buffer, `+0x4F4` = 100); index `n` holds set n's count.
Its readers test the index against the size and read a dummy byte `0xAB78A0` (`0xAD3EEC` at `0x54A71D`) when it is out of range.

**`0x5711F0(counters, list, text)`** (`__thiscall` on the stats, `ret 0xC`):

- With `list` and `counters` both null and a `text`: it calls `0x5796A0(text, 1)` and returns (the equipment window's way in, below).
- Without `text` it first clears the creature's `+0xB0` bits `0x7800`.
- The dominance bonus (`counters`, four bytes built in the item loop at `0x57A1A7`–`0x57A2C3`: an item whose most damage of one kind, its record's `+0x24/+0x26/+0x28/+0x2A`, is non-zero and strictly greater than the three others adds 1 to that kind's byte, and the same again for its resistances `+0x32…+0x38`; a tie adds nothing): the physical byte above 7, or the fire, magic or poison byte above 5, sets the creature's `+0xB0` bit `0x800`, `0x1000`, `0x2000` or `0x4000` and its `+0x1F4` bit 31, and without `text` adds 0.15 (`0x8907E8`, not times D) to that kind's resistance factor `+0xD6`, `+0xDA`, `+0xDE` or `+0xE2`; with `text` it writes the line `%s %+d%%\n` (`0x9577FC`) of the key `INVENTAR_RES_PHYSICAL`, `_FIRE`, `_MAGIC` or `_POISON` and 15 instead.
  The words compared are signed: a kind below 0 counts where it is above the three others, and a kind of 0 never.
  No code reads the `+0xB0` bits `0x800` to `0x4000`, so the bonus is the resistance's factor and the icon.
  **Seen**: docs/re/evidence/sets.md, "Physical dominance on a Seraphim".
- The pieces: 256 byte counters zeroed; for each entry of `list` (`0xAD43B8` of them) whose `Weapon.pak` record has a set number s, `count[s] += 1` and the creature's `+0x1F4` bit 31 is set (the equipment window's set icon, docs/re/inventory.md).
- Then for s = 1 to 255 with `count[s]` non-zero, `0x571710(s, count[s], text)`; its answers are summed in the text mode and the sum dropped.

Callers of `0x5711F0`: `0x57AE80` and `0x57AE9D` in the recomputation, and `0x6B7F0F`, the equipment window's hover of the set icon.
`0x6B7F0F` calls `0x5711F0(0, 0, &text)` on the hero's stats (a recomputation with the text) and, where `text` is not empty, shows a tooltip via `0x75B390(512, 256, text, 0, 0x8B, 1)` (`0x808B` for a text above 700 characters) on the `cUI_Manager_instance` returned by `0x756F40()` (docs/re/interface.md, "The tooltip (`cUI_Tooltip`)").
`0x571710` has no other caller; no item tooltip and no statistics window line calls either (the statistics window reads the vector directly, set 28 below).

## 2. `0x571710(set, count, text)` (`__thiscall` on the stats, `ret 0xC`)

- A set number at or above the sets' table's size (`[0xAAB5E4]+0x563244…+0x563248`, records of 0x70 bytes) answers 0 at once.
- Apply mode (`text` null): `count` is stored at `vector[set]` (the dummy when `set` ≥ `+0x14C`) **before** the switch, so every set's count is kept, set 23's too; then the case adds its bonuses.
- Text mode: nothing is stored or applied; it writes the header and the case's lines for the pieces reached:
  `\n`, `\cffffd070` (`0x957BEC`), the text of the key `SetName<n>` (`0x957C04`), `\n`, then for each piece of the set's record (its count at `+0x2C`, its types from `+0x00`) `\c%x%s\n` (`0x957BDC`) in `0xFF15FF25` where `0xAD4224` holds the type, else `0xFFFF0000`, with the text keyed by the type's decimal number (`_itoa`, `0x672CF0`).
  The lines use `0x672C90(id)` (a text by number, `T<id>` below) and `0x672CF0(key)` (a text by key, `K:<key>`) and `swprintf` (`0x84B7E4`); the formats are in the table's text column (the D0 line, then the D4 line).
- The switch is over `set − 1` up to 64 (sets 1–65, jump table `0x578DC0`); 23 and every number above 65 have no case; 33 to 37 share one.
- The answer is 1 for sets 1–22 once the first threshold is reached, else 0; nothing uses it.
- Adders: a skill's bonus goes to the first slot holding the skill (`0x5827E0(skill, v, 0)` or an inline search of `+0x24…+0x2B` and `0x5824A0(slot, v, 0)`), clamping `+0x34 + slot` to `0..=255` on every call (so negative bonuses clamp to 0 before later items or sets add), doing nothing where no slot holds it.
  An art's bonus goes to its record's byte `+7` via `0x581F80(i, v, 0, 0)`, called per set in ascending set order after the entire item loop (including 845 at `0x57AA32` and 846 at `0x57AAC2`, which pass `skip_linked = 1`), refusing any single call whose sum exceeds 255 without clamping.
  Sets 19 at 5 (`0x574560`), 42 at 4 (`0x576481` by night, `0x57653A` by day) and 47 at 4 (`0x576E49`) pass `skip_linked = 0` in their all-arts loops, raising every mutually linked art pair twice (notably the Vampiress's eight day/night pairs under her sets 19 and 42).
  Flags apply by `or`.
- No case writes the items' bonus list `0xAD4218` or any global (no write leaves the stats block, the count vector and the creature's `+0x1FC`): the list holds only the items' own bonus slots, 12-byte entries `{condition, effect, Σ value}`.

## 3. The table of `0x571710`, per set and pieces

"pieces" is the count from which the row applies (each case tests `count ≥ n`); the values are the five difficulties'; "text" is the case's line in the text mode at D0 and D4; a row "text only" is a line `0x571710` writes without applying anything, its effect, where one exists, being applied by a reader of the count elsewhere (M-numbers, section 4).
Field names: a0…a5 the attributes `+0x10…+0x1A` (texts 1090–1095); m, m′, n the three damage multiplier arrays (docs/re/fight.md); the resistance factors `+0xD6…`; the kinds in the order physical, fire, magic, poison (texts 1078–1081).

| set | pieces | target field / kind | value or formula (D0/D1/D2/D3/D4) | text (D0 line; D4 line) | notes |
|---|---|---|---|---|---|
| 1 | 2 | — (text only in 0x571710) | — | 50% {T1079} {T1161} {T1180} ; 116% {T1079} {T1161} {T1180} | Text only here; applied in the strike (M1): fire ×(1 + 0.6·D) against creature kind 5 — the text says 50 %. |
| 1 | 5 | — (text only in 0x571710) | — | 30% {T1154} {T1161} {T1180} ; 70% {T1154} {T1161} {T1180} | Text only here; applied in the strike (M1): all four kinds ×(1 + 0.3·D) against kind 5. |
| 1 | 6 | poison resistance factor (+0xE2) | +0.6·D (0.6/0.804/1.002/1.2/1.404) | {K:INVENTAR_RES_POISON}: 60% ; {K:INVENTAR_RES_POISON}: 140%<br>+30% {K:UI_RARE_EXORZIST} ; +70% {K:UI_RARE_EXORZIST} | The second line is applied at the death (M5): the undead's rising chance ×(1 − 0.3·D). |
| 2 | 3 | a1 (+0x12) | +⌊10·D⌋ (10/13/16/20/23) | {T1091}: +10 ; {T1091}: +23<br>{T1093}: +10 ; {T1093}: +23 |  |
| 2 | 3 | a3 (+0x16) | +⌊10·D⌋ (10/13/16/20/23) | 〃 |  |
| 2 | 4 | skill 9's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9408}: +3 ; {T9408}: +7<br>{T9410}: +3 ; {T9410}: +7 |  |
| 2 | 4 | skill 11's bonus | +⌊3·D⌋ (3/4/5/6/7) | 〃 |  |
| 2 | 5 | skill 10's bonus | +⌊2·D⌋ (2/2/3/4/4) | 10% {K:TOOLTIP_LEBEN_ABSAUGUNG2} ; 23% {K:TOOLTIP_LEBEN_ABSAUGUNG2} | The text announces a life leech; the code raises skill 10 instead, and the leech's reader never heals (the dead block, §4). |
| 3 | 3 | arts 1014–1016: bonus byte | +⌊2·D⌋ (2/2/3/4/4) | {T8221}: +2 ; {T8221}: +4<br>{T8220}: +2 ; {T8220}: +4<br>{T8222}: +2 ; {T8222}: +4 |  |
| 3 | 4 | flags +0x148 bit(s) | or 0x80000000 | {K:UI_KNOW_ENEMY} ; {K:UI_KNOW_ENEMY} |  |
| 3 | 6 | — (text only in 0x571710) | — | {T1143} 10% ; {T1143} 23% | Text only; no reader of set 3 at 6 pieces (T1143 is the effect 856's line, cf. set 30). |
| 3 | 8 | — (text only in 0x571710) | — | {T1124} 25% ; {T1124} 58% | Text only here; applied in the luck (M2) as ×(1 + 0.2·D), not 25 %·D. |
| 4 | 2 | skill 5's bonus | +⌊4·D⌋ (4/5/6/8/9) | {T9404}: +4 ; {T9404}: +9<br>{T9401}: +4 ; {T9401}: +9 | The text lists skills 5 and 2 at 2 pieces; skill 2 is applied only from 3 pieces. |
| 4 | 3 | skill 2's bonus | +⌊4·D⌋ (4/5/6/8/9) | — |  |
| 4 | 4 | — (text only in 0x571710) | — | {T1132} 5% ; {T1132} 11% | Text only here; applied in the strike's effect 859 (M3): +5·D. |
| 5 | 3 | magic damage mult. m (+0x9E) | +0.5·D (0.5/0.67/0.835/1/1.17) | 50% {T1154} {T1080} ; 116% {T1154} {T1080} |  |
| 5 | 5 | fire resistance factor (+0xDA) | +1·D (1/1.34/1.67/2/2.34) | 100% {T1079} {T1077} ; 233% {T1079} {T1077}<br>30% {T1154} {T1161} {T1181} ; 70% {T1154} {T1161} {T1181} | The second line is applied in the strike (M1): all kinds ×(1 + 0.3·D) against kind 10. |
| 6 | 3 | a4 (+0x18) | +⌊5·D⌋ (5/6/8/10/11) | {T1094}: +5 ; {T1094}: +11<br>{T1093}: +5 ; {T1093}: +11 | The text lists a4 and a3 at 3; a3 is applied from 4. |
| 6 | 4 | a3 (+0x16) | +⌊5·D⌋ (5/6/8/10/11) | — |  |
| 6 | 5 | a0 (+0x10) | +⌊10·D⌋ (10/13/16/20/23) | {T1090}: +10 ; {T1090}: +23<br>{T1092}: +10 ; {T1092}: +23<br>{T1093}: +10 ; {T1093}: +23 | a3 gains a second ⌊10·D⌋ (total ⌊5·D⌋+⌊10·D⌋). |
| 6 | 5 | a2 (+0x14) | +⌊10·D⌋ (10/13/16/20/23) | 〃 |  |
| 6 | 5 | a3 (+0x16) | +⌊10·D⌋ (10/13/16/20/23) | 〃 |  |
| 6 | 8 | arts 15,18,20,22: bonus byte | +⌊2·D⌋ (2/2/3/4/4) | {T817}: +2 ; {T817}: +4<br>{T804}: +2 ; {T804}: +4<br>{T816}: +2 ; {T816}: +4<br>{T819}: +2 ; {T819}: +4 |  |
| 6 | 9 | arts 13,17,19,21,1019: bonus byte | +⌊2·D⌋ (2/2/3/4/4) | — | No text line for these. |
| 7 | 3 | attack speed (+0x3C) | +⌊20·D⌋ (20/26/33/40/46) | +20% {T1100} ; +46% {T1100} |  |
| 7 | 5 | skill 25's bonus | +⌊3·D⌋ (3/4/5/6/7) | +15% {T1074} ; +35% {T1074}<br>{T9424}: +3 ; {T9424}: +7 |  |
| 7 | 5 | A multiplier (+0xE6) | +0.15·D (0.15/0.201/0.2505/0.3/0.351) | 〃 |  |
| 7 | 8 | — (text only in 0x571710) | — | +10% {T1132} ; +23% {T1132} | Text at 8; applied from 7 in the effect 859 (M3): +10·D. |
| 8 | 3 | a0 (+0x10) | +⌊10·D⌋ (10/13/16/20/23) | {T1090}: +10 ; {T1090}: +23<br>{T1091}: + 8 ; {T1091}: + 18 |  |
| 8 | 3 | a1 (+0x12) | +⌊8·D⌋ (8/10/13/16/18) | 〃 |  |
| 8 | 5 | skill 4's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9403}: +3 ; {T9403}: +7 |  |
| 8 | 8 | — (text only in 0x571710) | — | 3% {K:TOOLTIP_LEBEN_ABSAUGUNG2} ; 7% {K:TOOLTIP_LEBEN_ABSAUGUNG2} | Text only; its leech's reader never heals (the dead block, §4). |
| 9 | 4 | skill 2's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9401}: +3 ; {T9401}: +7<br>{T9409}: +3 ; {T9409}: +7<br>{T9408}: +3 ; {T9408}: +7 |  |
| 9 | 4 | skill 9's bonus | +⌊3·D⌋ (3/4/5/6/7) | 〃 |  |
| 9 | 4 | skill 10's bonus | +⌊3·D⌋ (3/4/5/6/7) | 〃 |  |
| 9 | 7 | — (text only in 0x571710) | — | 20% {T1124} ; 46% {T1124} | Text only here; luck ×(1 + 0.2·D) from 7 (M2). |
| 9 | 8 | — (text only in 0x571710) | — | 6% {K:TOOLTIP_LEBEN_ABSAUGUNG2} ; 14% {K:TOOLTIP_LEBEN_ABSAUGUNG2} | Text only; its leech's reader never heals (the dead block, §4). |
| 10 | 3 | skill 7's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T1092}: +10 ; {T1092}: +23<br>{T9406}: +3 ; {T9406}: +7 |  |
| 10 | 3 | a2 (+0x14) | +⌊10·D⌋ (10/13/16/20/23) | 〃 |  |
| 10 | 5 | arts 1004–1008: bonus byte | +⌊2·D⌋ (2/2/3/4/4) | {T8199}: +2 ; {T8199}: +4<br>{T8201}: +2 ; {T8201}: +4<br>{T8202}: +2 ; {T8202}: +4<br>{T8203}: +2 ; {T8203}: +4<br>{T8204}: +2 ; {T8204}: +4 |  |
| 11 | 3 | skill 2's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9401}: +3 ; {T9401}: +7<br>{T9402}: +3 ; {T9402}: +7 |  |
| 11 | 3 | skill 3's bonus | +⌊3·D⌋ (3/4/5/6/7) | 〃 |  |
| 11 | 5 | a0 (+0x10) | +⌊20·D⌋ (20/26/33/40/46) | {T1090}: +20 ; {T1090}: +46<br>{T1091}: +10 ; {T1091}: +23 |  |
| 11 | 5 | a1 (+0x12) | +⌊10·D⌋ (10/13/16/20/23) | 〃 |  |
| 12 | 2 | skill 14's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9413}: +3 ; {T9413}: +7 |  |
| 12 | 4 | skill 19's bonus | +⌊2·D⌋ (2/2/3/4/4) | {T1094}: +10 ; {T1094}: +23<br>{T9418}: +3 ; {T9418}: +7 | Skill 19: the text shows ⌊3·D⌋, the code adds ⌊2·D⌋. |
| 12 | 4 | a4 (+0x18) | +⌊10·D⌋ (10/13/16/20/23) | 〃 |  |
| 12 | 6 | — (text only in 0x571710) | — | {T1138}: +2 ; {T1138}: +4 | Text only; no reader of set 12. |
| 13 | 3 | a2 (+0x14) | +⌊15·D⌋ (15/20/25/30/35) | {T1092}: +15 ; {T1092}: +35 |  |
| 13 | 5 | skill 26's bonus | +⌊2·D⌋ (2/2/3/4/4) | {T9426}: +3 ; {T9426}: +7<br>{T9425}: +3 ; {T9425}: +7 | Skills 26 and 27: the text shows ⌊3·D⌋, the code adds ⌊2·D⌋. |
| 13 | 5 | skill 27's bonus | +⌊2·D⌋ (2/2/3/4/4) | 〃 |  |
| 13 | 7 | arts 1049–1053: bonus byte | +⌊2·D⌋ (2/2/3/4/4) | {T8256}: +2 ; {T8256}: +4<br>{T8255}: +2 ; {T8255}: +4<br>{T8254}: +2 ; {T8254}: +4<br>{T8253}: +2 ; {T8253}: +4<br>{T8252}: +2 ; {T8252}: +4 |  |
| 14 | 3 | a2 (+0x14) | +⌊10·D⌋ (10/13/16/20/23) | {T1092}: +10 ; {T1092}: +23 |  |
| 14 | 4 | a0 (+0x10) | +⌊10·D⌋ (10/13/16/20/23) | {T1090}: +10 ; {T1090}: +23 |  |
| 14 | 5 | skill 25's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9424}: +3 ; {T9424}: +7 |  |
| 14 | 6 | skill 2's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9401}: +3 ; {T9401}: +7 |  |
| 14 | 7 | — (text only in 0x571710) | — | {T1137}: +2 ; {T1137}: +4 | Text only (all arts +2): 0x571710 applies nothing at 7 and no reader of set 14 exists. |
| 15 | 3 | a1 (+0x12) | +⌊10·D⌋ (10/13/16/20/23) | {T1091}: +10 ; {T1091}: +23<br>{T1092}: +10 ; {T1092}: +23 |  |
| 15 | 3 | a2 (+0x14) | +⌊10·D⌋ (10/13/16/20/23) | 〃 |  |
| 15 | 5 | skill 8's bonus | +⌊2·D⌋ (2/2/3/4/4) | {T9426}: +2 ; {T9426}: +4<br>{T9407}: +2 ; {T9407}: +4 |  |
| 15 | 5 | skill 27's bonus | +⌊2·D⌋ (2/2/3/4/4) | 〃 |  |
| 15 | 6 | — (text only in 0x571710) | — | 6% {K:TOOLTIP_LEBEN_ABSAUGUNG2} ; 14% {K:TOOLTIP_LEBEN_ABSAUGUNG2} | Text only; its leech's reader never heals (the dead block, §4). |
| 16 | 3 | skill 12's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9413}: +3 ; {T9413}: +7<br>{T9411}: +3 ; {T9411}: +7 |  |
| 16 | 3 | skill 14's bonus | +⌊3·D⌋ (3/4/5/6/7) | 〃 |  |
| 16 | 5 | phys. resistance factor (+0xD6) | +0.15·D (0.15/0.201/0.2505/0.3/0.351) | {K:INVENTAR_RES_PHYSICAL}: +15% ; {K:INVENTAR_RES_PHYSICAL}: +35% |  |
| 16 | 6 | — (text only in 0x571710) | — | {T1134}: +30 ; {T1134}: +70 | Text only here; applied in the strike (M4): the local defender's effect 866 + 30·D. |
| 17 | 2 | skill 2's bonus | +⌊4·D⌋ (4/5/6/8/9) | {T9403}: +4 ; {T9403}: +9<br>{T9401}: +4 ; {T9401}: +9 |  |
| 17 | 2 | skill 4's bonus | +⌊4·D⌋ (4/5/6/8/9) | 〃 |  |
| 17 | 4 | attack speed (+0x3C) | +⌊30·D⌋ (30/40/50/60/70) | +30% {T1100} ; +70% {T1100} |  |
| 17 | 5 | — (text only in 0x571710) | — | 6% {K:TOOLTIP_LEBEN_ABSAUGUNG2} ; 14% {K:TOOLTIP_LEBEN_ABSAUGUNG2} | Text only; its leech's reader never heals (the dead block, §4). |
| 18 | 3 | a0 (+0x10) | +⌊10·D⌋ (10/13/16/20/23) | {T1090}: +10 ; {T1090}: +23 |  |
| 18 | 5 | skill 2's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9401}: +3 ; {T9401}: +7<br>{T9404}: +3 ; {T9404}: +7 |  |
| 18 | 5 | skill 3's bonus | +⌊3·D⌋ (3/4/5/6/7) | 〃 | Text names skill 5 (`T9404`, `0x57430B`); apply mode raises skill 3 (`0x5743EE`). |
| 18 | 7 | skill 11's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9410}: +3 ; {T9410}: +7<br>+30% {K:UI_RARE_EXORZIST} ; +70% {K:UI_RARE_EXORZIST} | The exorcism line is read at the death with count > 7 (M5), unreachable: set 18 has 7 pieces. |
| 19 | 2 | — (text only in 0x571710) | — | 3% {T1127} ; 7% {T1127} | Text only here; effect 842 + 3·D (M21). |
| 19 | 4 | — (text only in 0x571710) | — | 6% {K:TOOLTIP_LEBEN_ABSAUGUNG2} ; 14% {K:TOOLTIP_LEBEN_ABSAUGUNG2} | Text only; its leech's reader never heals (the dead block, §4). |
| 19 | 5 | every art the creature holds: bonus byte | +⌊2·D⌋ (2/2/3/4/4) | {T1137}: +2 ; {T1137}: +4<br>{T1071}: +10% ; {T1071}: +23% | Every art the creature holds. The experience line is applied by M6: ×(1 + 0.1·D). |
| 20 | 3 | skill 9's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9408}: +3 ; {T9408}: +7<br>{T9410}: +3 ; {T9410}: +7 |  |
| 20 | 3 | skill 11's bonus | +⌊3·D⌋ (3/4/5/6/7) | 〃 |  |
| 20 | 4 | — (text only in 0x571710) | — | {T1132}: +10% ; {T1132}: +23% | Text only here; effect 859 + 10·D (M3). |
| 20 | 7 | A multiplier (+0xE6) | +0.3·D (0.3/0.402/0.501/0.6/0.702) | {T1074}: +30% ; {T1074}: +70%<br>{T1075}: +30% ; {T1075}: +70% |  |
| 20 | 7 | D multiplier (+0xEA) | +0.3·D (0.3/0.402/0.501/0.6/0.702) | 〃 |  |
| 21 | 3 | skill 9's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9419}: +3 ; {T9419}: +7<br>{T9408}: +3 ; {T9408}: +7 |  |
| 21 | 3 | skill 20's bonus | +⌊3·D⌋ (3/4/5/6/7) | 〃 |  |
| 21 | 5 | — (text only in 0x571710) | — | 10% {K:TOOLTIP_LEBEN_ABSAUGUNG2} ; 23% {K:TOOLTIP_LEBEN_ABSAUGUNG2}<br>25% {T1124} ; 58% {T1124} | Text only. Its leech's reader never heals (the dead block, §4); the luck reader (M2) needs 6 pieces, unreachable (5 pieces), and gives 20 %·D. |
| 22 | 3 | fire resistance (+0x6A) | +⌊30·D⌋ (30/40/50/60/70) | {K:INVENTAR_RES_FIRE}: +30 ; {K:INVENTAR_RES_FIRE}: +70 | Stored as the float of ⌊30·D⌋. M7 (the potion drop) reads set 22 at 5 without a line. |
| 22 | 5 | fire weapon mult. m′ (+0xAA) | +1·D (1/1.34/1.67/2/2.34) | {K:INVENTAR_RES_FIRE}: +100% ; {K:INVENTAR_RES_FIRE}: +233%<br>{T1079}: +100% ; {T1079}: +233% |  |
| 22 | 5 | fire resistance factor (+0xDA) | +1·D (1/1.34/1.67/2/2.34) | 〃 |  |
| 23 | 1–6 | — (no case; the count alone is stored) | — | — (header only) | No case: only the count is stored; read by the recomputation (M8). |
| 24 | 3 | phys. spell mult. n (+0xB6) | +0.3·D (0.3/0.402/0.501/0.6/0.702) | {T1076}: +30 ; {T1076}: +70 |  |
| 24 | 3 | fire spell mult. n (+0xBA) | +0.3·D (0.3/0.402/0.501/0.6/0.702) | 〃 |  |
| 24 | 3 | magic spell mult. n (+0xBE) | +0.3·D (0.3/0.402/0.501/0.6/0.702) | 〃 |  |
| 24 | 3 | poison spell mult. n (+0xC2) | +0.3·D (0.3/0.402/0.501/0.6/0.702) | 〃 |  |
| 24 | 5 | phys. least (+0x86) and phys. most (+0x76) | +⌊a0·⌊40·D⌋/100⌋ (as a float) | {T1154}: +40% {T1090} ; {T1154}: +93% {T1090} | Strength part (`0x574B61`): reads `a0` at `0x57AE80` before items' 815 are added at `0x57B09B` (seeing base, spent points and sets 1–23 alone). |
| 24 | 6 | spells' regeneration speed (+0xEE) | +0.2·D (0.2/0.268/0.334/0.4/0.468) | {T1148}: +20% ; {T1148}: +46%<br>{T798}: +10 ; {T798}: +23 | The art 13 found by its id in the art list. |
| 24 | 6 | arts 13: bonus byte | +⌊10·D⌋ (10/13/16/20/23) | 〃 |  |
| 25 | 3 | phys. spell mult. n (+0xB6) | +0.2·D (0.2/0.268/0.334/0.4/0.468) | {T1076}: +20 ; {T1076}: +46 |  |
| 25 | 3 | fire spell mult. n (+0xBA) | +0.2·D (0.2/0.268/0.334/0.4/0.468) | 〃 |  |
| 25 | 3 | magic spell mult. n (+0xBE) | +0.2·D (0.2/0.268/0.334/0.4/0.468) | 〃 |  |
| 25 | 3 | poison spell mult. n (+0xC2) | +0.2·D (0.2/0.268/0.334/0.4/0.468) | 〃 |  |
| 25 | 4 | spells' regeneration speed (+0xEE) | +0.1·D (0.1/0.134/0.167/0.2/0.234) | {T1148}: +10% ; {T1148}: +23%<br>{T814}: +10 ; {T814}: +23 | The art 17 found by its id. |
| 25 | 4 | arts 17: bonus byte | +⌊10·D⌋ (10/13/16/20/23) | 〃 |  |
| 26 | 3 | skill 2's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9401}: +5 ; {T9401}: +11 |  |
| 26 | 4 | D multiplier (+0xEA) | +0.3·D (0.3/0.402/0.501/0.6/0.702) | {T1075}: +30% ; {T1075}: +70% |  |
| 26 | 5 | poison damage mult. m (+0xA2) | +0.4·D (0.4/0.536/0.668/0.8/0.936) | 40% {T1085} {T1081} ; 93% {T1085} {T1081} |  |
| 26 | 6 | — (text only in 0x571710) | — | {T1135}: +10% ; {T1135}: +23% | Text only here; attacker's effect 867 + 0.1·D (M10). |
| 26 | 7 | — (text only in 0x571710) | — | {T783} ; {T783} | Text only here; the Dark Elf's state (M9). |
| 27 | 3 | arts 1049: bonus byte | +⌊6·D⌋ (6/8/10/12/14) | {T8252}: +6 ; {T8252}: +14 |  |
| 27 | 4 | fire damage mult. m (+0x9A) | +0.5·D (0.5/0.67/0.835/1/1.17) | 50% {T1085} {T1079} ; 116% {T1085} {T1079} |  |
| 27 | 5 | — (text only in 0x571710) | — | {T1132}: +5% ; {T1132}: +11% | Text only here; effect 859 + 5·D (M3). |
| 27 | 6 | creature +0x1FC bit(s) | or 0x4 | {T788} ; {T788} | creature +0x1FC bit 4 (via 0x4EB860 + 0xC); cleared each recomputation before 0x5711F0. |
| 28 | 3 | skill 9's bonus | +⌊7·D⌋ (7/9/11/14/16) | {T9408}: +7 ; {T9408}: +16 |  |
| 28 | 4 | — (text only in 0x571710) | — | {T1161} {K:RES_GEG_FERNK} 50% ; {T1161} {K:RES_GEG_FERNK} 116% | Text only here; applied in the strike against a ranged attacker (M11). |
| 28 | 5 | poison damage mult. m (+0xA2) | +0.4·D (0.4/0.536/0.668/0.8/0.936) | 40% {T1085} {T1081} ; 93% {T1085} {T1081} |  |
| 28 | 6 | — (text only in 0x571710) | — | {T1159} +10% ; {T1159} +23% | Text only here; the survival bonus +10·D (M12). |
| 29 | 2 | skill 7's bonus | +⌊8·D⌋ (8/10/13/16/18) | {T9406}: +8 ; {T9406}: +18 |  |
| 29 | 3 | — (text only in 0x571710) | — | {T1130}: +50 ; {T1130}: +116 | Text only here; the map's radius +50·D (M13). |
| 29 | 4 | fire damage mult. m (+0x9A) | +0.5·D (0.5/0.67/0.835/1/1.17) | 50% {T1085} {T1079} ; 116% {T1085} {T1079} |  |
| 29 | 5 | — (text only in 0x571710) | — | {T1132}: +6% ; {T1132}: +14% | Text only here; effect 859 + 6·D (M3). |
| 30 | 2 | skill 21's bonus | +⌊10·D⌋ (10/13/16/20/23) | {T9420}: +10 ; {T9420}: +23 |  |
| 30 | 3 | arts 25: bonus byte | +⌊4·D⌋ (4/5/6/8/9) | {T822}: +4 ; {T822}: +9 |  |
| 30 | 4 | magic damage mult. m (+0x9E) | +0.25·D (0.25/0.335/0.4175/0.5/0.585) | 25% {T1085} {T1080} ; 58% {T1085} {T1080} |  |
| 30 | 5 | — (text only in 0x571710) | — | {T1143}: +10% ; {T1143}: +23% | Text only here; effect 856 + 10·D (M14). |
| 30 | 6 | — (text only in 0x571710) | — | {T1124} 30% ; {T1124} 70% | Text only; no luck reader of set 30. |
| 31 | 2 | skill 17's bonus | +⌊6·D⌋ (6/8/10/12/14) | {T9416}: +6 ; {T9416}: +14 |  |
| 31 | 3 | skill 15's bonus | +⌊6·D⌋ (6/8/10/12/14) | {T9414}: +6 ; {T9414}: +14 |  |
| 31 | 4 | fire damage mult. m (+0x9A) | +0.3·D (0.3/0.402/0.501/0.6/0.702) | 30% {T1085} {T1079} ; 70% {T1085} {T1079} |  |
| 31 | 5 | creature +0x1FC bit(s) | or 0x4 | {T788} ; {T788}<br>{T1151}: +10% ; {T1151}: +23% | creature +0x1FC bit 4; the second line is applied by M15 (open wounds ⌊10·D⌋ %). |
| 32 | 3 | skill 16's bonus | +⌊6·D⌋ (6/8/10/12/14) | {T9415}: +6 ; {T9415}: +14 |  |
| 32 | 4 | skill 18's bonus | +⌊6·D⌋ (6/8/10/12/14) | {T9417}: +6 ; {T9417}: +14 |  |
| 32 | 5 | magic damage mult. m (+0x9E) | +0.4·D (0.4/0.536/0.668/0.8/0.936) | 40% {T1085} {T1080} ; 93% {T1085} {T1080} |  |
| 32 | 6 | — (text only in 0x571710) | — | {T1138}: +3 ; {T1138}: +7 | Text only; no reader of set 32. |
| 32 | 7 | creature +0x1FC bit(s) | or 0x8 | {T835} ; {T835} | creature +0x1FC bit 8; read by the recomputation for the Mage (type 3): effect 40 (0x28). |
| 33 | 3 | all four most damages (+0x76…+0x82) | = a0 (set, not added) | 8 lines `\c%x%s: %d-%d` (T1078–T1081, colours 0xFFFFFFA0, 0xFFFFA0A0, 0xFFA0A0FF, 0xFFA0FFA0, values ⌊a0/2⌋ and a0) and `\c%x%s: %d` (K INVENTAR_RES_PHYSICAL/_FIRE/_MAGIC/_POISON, value a1) | Sets 33–37 share one case (`0x575CA3`, text `0x575A8A`); replaces item values, reading `a0` and `a1` before items' 815/817 at `0x57B09B` (sets `< s` in apply mode, all sets 1–65 in text mode at `0x57AE9D`). |
| 33 | 3 | all four least damages (+0x86…+0x92) | = ⌊a0/2⌋ | 〃 |  |
| 33 | 3 | all four resistances (+0x66…+0x72) | = a1 | 〃 |  |
| 34 | 3 | all four most damages (+0x76…+0x82) | = a0 (set, not added) | 8 lines `\c%x%s: %d-%d` (T1078–T1081, colours 0xFFFFFFA0, 0xFFFFA0A0, 0xFFA0A0FF, 0xFFA0FFA0, values ⌊a0/2⌋ and a0) and `\c%x%s: %d` (K INVENTAR_RES_PHYSICAL/_FIRE/_MAGIC/_POISON, value a1) | Shared case `0x575CA3` (text `0x575A8A`); replaces item values using pre-`0x57B09B` `a0` and `a1` (see set 33). |
| 34 | 3 | all four least damages (+0x86…+0x92) | = ⌊a0/2⌋ | 〃 |  |
| 34 | 3 | all four resistances (+0x66…+0x72) | = a1 | 〃 |  |
| 35 | 3 | all four most damages (+0x76…+0x82) | = a0 (set, not added) | 8 lines `\c%x%s: %d-%d` (T1078–T1081, colours 0xFFFFFFA0, 0xFFFFA0A0, 0xFFA0A0FF, 0xFFA0FFA0, values ⌊a0/2⌋ and a0) and `\c%x%s: %d` (K INVENTAR_RES_PHYSICAL/_FIRE/_MAGIC/_POISON, value a1) | Shared case `0x575CA3` (text `0x575A8A`); replaces item values using pre-`0x57B09B` `a0` and `a1` (see set 33). |
| 35 | 3 | all four least damages (+0x86…+0x92) | = ⌊a0/2⌋ | 〃 |  |
| 35 | 3 | all four resistances (+0x66…+0x72) | = a1 | 〃 |  |
| 36 | 3 | all four most damages (+0x76…+0x82) | = a0 (set, not added) | 8 lines `\c%x%s: %d-%d` (T1078–T1081, colours 0xFFFFFFA0, 0xFFFFA0A0, 0xFFA0A0FF, 0xFFA0FFA0, values ⌊a0/2⌋ and a0) and `\c%x%s: %d` (K INVENTAR_RES_PHYSICAL/_FIRE/_MAGIC/_POISON, value a1) | Shared case `0x575CA3` (text `0x575A8A`); replaces item values using pre-`0x57B09B` `a0` and `a1` (see set 33). |
| 36 | 3 | all four least damages (+0x86…+0x92) | = ⌊a0/2⌋ | 〃 |  |
| 36 | 3 | all four resistances (+0x66…+0x72) | = a1 | 〃 |  |
| 37 | 3 | all four most damages (+0x76…+0x82) | = a0 (set, not added) | 8 lines `\c%x%s: %d-%d` (T1078–T1081, colours 0xFFFFFFA0, 0xFFFFA0A0, 0xFFA0A0FF, 0xFFA0FFA0, values ⌊a0/2⌋ and a0) and `\c%x%s: %d` (K INVENTAR_RES_PHYSICAL/_FIRE/_MAGIC/_POISON, value a1) | Shared case `0x575CA3` (text `0x575A8A`); replaces item values using pre-`0x57B09B` `a0` and `a1` (see set 33). |
| 37 | 3 | all four least damages (+0x86…+0x92) | = ⌊a0/2⌋ | 〃 |  |
| 37 | 3 | all four resistances (+0x66…+0x72) | = a1 | 〃 |  |
| 38 | 5 | all four most damages (+0x76…+0x82) | = a0 (set, not added) | 8 lines `\c%x%s: %d-%d` (T1078–T1081, colours 0xFFFFFFA0, 0xFFFFA0A0, 0xFFA0A0FF, 0xFFA0FFA0, values ⌊a0/2⌋ and a0) and `\c%x%s: %d` (K INVENTAR_RES_PHYSICAL/_FIRE/_MAGIC/_POISON, value a1) | Applied at `0x575F32` (text `0x575D19`); replaces item values using pre-`0x57B09B` `a0` and `a1` (sets `< 38` in apply mode, all sets 1–65 in text mode at `0x57AE9D`). |
| 38 | 5 | all four least damages (+0x86…+0x92) | = ⌊a0/2⌋ | 〃 |  |
| 38 | 5 | all four resistances (+0x66…+0x72) | = a1 | 〃 |  |
| 39 | 2 | skill 14's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9413}: +5 ; {T9413}: +11 |  |
| 39 | 4 | a4 (+0x18) | +⌊10·D⌋ (10/13/16/20/23) | {T1094}: +10 ; {T1094}: +23 |  |
| 39 | 6 | flags +0x148 bit(s) | or 0x2 | {K:SET_SNOWEVER} ; {K:SET_SNOWEVER}<br>6% {K:FROSTSCHADEN} ; 14% {K:FROSTSCHADEN} | Bit 0x2 is one of 0x7C2: the strike multiplies the whole damage by D (docs/re/items.md); its change starts or ends a weather event (`0x57D21B`–`0x57D362`). The text says 6 %·D. |
| 40 | 2 | — (text only in 0x571710) | — | {T1151}: 6% ; {T1151}: 14% | Text only here; open wounds ⌊6·D⌋ % (M15). |
| 40 | 4 | flags +0x148 bit(s) | or 0x2000 | {K:TIERSCHRECK} ; {K:TIERSCHRECK} |  |
| 40 | 6 | flags +0x148 bit(s) | or 0x80000 | 4% {T1073} ; 9% {T1073} | Bit 0x80000: the most health ×104/100 (0x565B51, docs/re/fight.md), not ×D. |
| 41 | 2 | skill 22's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9421}: +5 ; {T9421}: +11 |  |
| 41 | 4 | — (text only in 0x571710) | — | {T1150}: 20% ; {T1150}: 46% | Text only here; a chance ⌊20·D⌋ % (M16). |
| 41 | 5 | flags +0x148 bit(s) | or 0x100000 | 15% {K:MAGIEABWEHR} ; 35% {K:MAGIEABWEHR} | Magic defence: effect 858 + 15·D while the bit is set (M17). |
| 41 | 6 | flags +0x148 bit(s) | or 0x400 | 6% {K:DUNKELSCHADEN} ; 14% {K:DUNKELSCHADEN} | Bit 0x400 (of 0x7C2: all damage ×D). |
| 42 | 2 | skill 28's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9427}: +5 ; {T9427}: +11 |  |
| 42 | 4 | every art the creature holds: bonus byte | +⌊3·D⌋ (3/4/5/6/7) | +3 {T8225} {T9031} ; +7 {T8225} {T9031} | With the creature's +0x14 bit 0x2000 every art the creature holds; without it the arts 1030–1037 only. |
| 42 | 5 | flags +0x148 bit(s) | or 0x200000 | +5 {K:UI_RARE_SCHOCK} ; +11 {K:UI_RARE_SCHOCK} | Stun: +0.05·D while no other stun set applies (M18). |
| 42 | 6 | flags +0x148 bit(s) | or 0x400000 | 40% {T8225} ; 93% {T8225} | Bit 0x400000: 1022's effect 22 lasts 1.4·D times as long, its tooltip and this line tell 1 + 0.4·D (docs/re/arts.md, "The Vampiress's"; section 5). |
| 43 | 2 | skill 2's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9401}: +5 ; {T9401}: +11 |  |
| 43 | 4 | — (text only in 0x571710) | — | {T1137}: +3 ; {T1137}: +7 | Text only (all arts +3): nothing applied. |
| 43 | 5 | flags +0x148 bit(s) | or 0x800000 | {T1128}: +6% ; {T1128}: +14% | Bit 0x800000: a kill's experience gains 0.06·D of its base (0x57DC05, docs/re/fight.md, "The hero's levels"), as the line tells. |
| 43 | 6 | flags +0x148 bit(s) | or 0x20000 | {T8220} ; {T8220} | Bit 0x20000: the Gladiator's effect 40 with the art 1015 (0x57B025; docs/re/arts.md), 1015's bonus to A and D for good (§5, "Set 43's 1015"). |
| 44 | 2 | skill 5's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9404}: +5 ; {T9404}: +11 |  |
| 44 | 3 | flags +0x148 bit(s) | or 0x100000 | 10% {K:MAGIEABWEHR} ; 23% {K:MAGIEABWEHR} | Magic defence: effect 858 + 10·D (M17). |
| 44 | 4 | — (text only in 0x571710) | — | +9% {T1132} ; +21% {T1132} | Text only here; effect 859 + 9·D (M3). |
| 44 | 5 | flags +0x148 bit(s) | or 0x40 | 6% {K:BLUTSCHADEN} ; 14% {K:BLUTSCHADEN} | Bit 0x40 (of 0x7C2). |
| 45 | 2 | D multiplier (+0xEA) | +0.3·D (0.3/0.402/0.501/0.6/0.702) | {T1075}: +30% ; {T1075}: +70% |  |
| 45 | 3 | a4 (+0x18) | +⌊10·D⌋ (10/13/16/20/23) | {T1094}: +10 ; {T1094}: +23 |  |
| 45 | 4 | — (text only in 0x571710) | — | {T1138}: +2 ; {T1138}: +4 | Text only; no reader of set 45. |
| 45 | 5 | flags +0x148 bit(s) | or 0x200 | 6% {K:GEHEIMSCHADEN} ; 14% {K:GEHEIMSCHADEN} | Bit 0x200 (of 0x7C2). |
| 46 | 2 | skill 2's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9401}: +5 ; {T9401}: +11 |  |
| 46 | 3 | a0 (+0x10) | +⌊10·D⌋ (10/13/16/20/23) | {T1090}: +10 ; {T1090}: +23 |  |
| 46 | 4 | the four resistance factors (+0xD6…+0xE2) | +curve(R…Ph/Fe/Ma/Gi, L)/100 (0.12 each at L 1) | {T9410}: +{L} ; {T9410}: +{L} | Resistance skill (11) curves at L = max(1, ⌊level/4⌋), text mode printing +{L} (`0x576ACA`–`0x576AE4`): each factor += curve(R…k)/100, pace = ⌊pace + curve(R…SP)⌋ (`0x565D70`). At level 0 (L 1): +0.12, pace +1; at level 40 (L 10): +0.8461, +0.69356 ×3, pace +3. |
| 46 | 4 | pace (+0x40) | = ⌊pace + curve(R…SP, L)⌋ (+1 at L 1) | 〃 |  |
| 46 | 5 | flags +0x148 bit(s) | or 0x1 | {K:GEGNERTELEPORT} ; {K:GEGNERTELEPORT} | Bit 0x1: the bearer's teleport at a creature teleports that creature along the line from him instead (0x52278F, §5, "Set 46's teleport"). |
| 47 | 2 | skill 26's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9425}: +5 ; {T9425}: +11 |  |
| 47 | 3 | a3 (+0x16) | +⌊10·D⌋ (10/13/16/20/23) | {T1093}: +10 ; {T1093}: +23 |  |
| 47 | 4 | every art the creature holds: bonus byte | +⌊3·D⌋ (3/4/5/6/7) | {T1137}: +3 ; {T1137}: +7 | Every art the creature holds. |
| 47 | 5 | flags +0x148 bit(s) | or 0x100 | 6% {K:SEELESCHADEN} ; 14% {K:SEELESCHADEN} | Bit 0x100 (of 0x7C2). |
| 48 | 2 | skill 2's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9401}: +5 ; {T9401}: +11 |  |
| 48 | 3 | a2 (+0x14) | +⌊10·D⌋ (10/13/16/20/23) | {T1092}: +10 ; {T1092}: +23 |  |
| 48 | 4 | — (text only in 0x571710) | — | {T1151}: 6% ; {T1151}: 14% | Text only here; open wounds ⌊6·D⌋ % (M15). |
| 48 | 6 | A multiplier (+0xE6) | +curve(FEK…AW, L)/100 (0.09 at L 1) | {K:EWT_FERNKAMPF}:+{L} ; {K:EWT_FERNKAMPF}:+{L} | Text mode prints +{L} unconditionally at 6 pieces without testing `0x54A2A0` (`0x576F67`–`0x576FA9`); apply mode gates on `0x54A2A0` (category-5 weapon of kind 7, 12, 13 or 14 via `0x427ED0` or `0x427E80`; `0x576FDE`–`0x57709B`). L = max(1, ⌊level/3⌋): A multiplier += curve(FEK…AW, L)/100, attack speed = ⌊speed + curve(FEK…SP, L)⌋. At level 0 (L 1): +0.09, +6; at level 40 (L 13): +0.63581, +42. |
| 48 | 6 | attack speed (+0x3C) | = ⌊speed + curve(FEK…SP, L)⌋ (+6 at L 1) | 〃 |  |
| 49 | 2 | skill 2's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9401}: +5 ; {T9401}: +11 |  |
| 49 | 3 | a0 (+0x10) | +⌊10·D⌋ (10/13/16/20/23) | {T1090}: +10 ; {T1090}: +23 |  |
| 49 | 4 | flags +0x148 bit(s) | or 0x200000 | +15% {K:UI_RARE_SCHOCK} ; +35% {K:UI_RARE_SCHOCK} | Stun +0.15·D (M18). |
| 49 | 6 | flags +0x148 bit(s) | or 0x80 | 6% {K:GOTTSCHADEN} ; 14% {K:GOTTSCHADEN} | Bit 0x80 (of 0x7C2). |
| 50 | 2 | skill 5's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9404}: +5 ; {T9404}: +11 |  |
| 50 | 3 | arts 1083–1084: bonus byte | +⌊2·D⌋ (2/2/3/4/4) | {T8289}: +2 ; {T8289}: +4<br>{T8290}: +2 ; {T8290}: +4 |  |
| 50 | 5 | — (text only in 0x571710) | — | +15% {T1132} ; +35% {T1132} | Text at 5; effect 859 + 15·D applied from 4 (M3). |
| 50 | 6 | flags +0x148 bit(s) | or 0x200000 | +15% {K:UI_RARE_SCHOCK} ; +35% {K:UI_RARE_SCHOCK} | Stun +0.15·D (M18 reads set 50 at 5, the bit comes at 6). |
| 51 | 2 | skill 2's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9401}: +5 ; {T9401}: +11 |  |
| 51 | 3 | A multiplier (+0xE6) | +0.15·D (0.15/0.201/0.2505/0.3/0.351) | +15% {T1074} ; +35% {T1074} |  |
| 51 | 4 | pace (+0x40) | = ⌊pace × 1.15·D⌋ | +15 {T1100} ; +35 {T1100} | pace = ⌊pace × 1.15·D⌋ (`0x55E0F0(1.15)` times pace; `0x57753B`–`0x57755F`); text announces +⌊15·D⌋ attack speed (T1100). Runs after set 46 in `0x5711F0`'s ascending loop, multiplying set 46 at 4's pace curve by 1.15·D when a Battle Mage wears four pieces of both sets (eight distinct slots). |
| 51 | 6 | flags +0x148 bit(s) | or 0x10000 | 40 {T1098} ; 40 {T1098} | Bit 0x10000: the stored speeds capped at 260 in place of 220 (reader 0x57D153 in the recomputation; docs/re/fight.md, "The speeds' bounds"). |
| 52 | 2 | skill 31's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9430}: +5 ; {T9430}: +11 |  |
| 52 | 3 | a3 (+0x16) | +⌊10·D⌋ (10/13/16/20/23) | {T1093}: +10 ; {T1093}: +23 |  |
| 52 | 4 | — (text only in 0x571710) | — | {T1130}: +100 ; {T1130}: +233 | Text only here; the map's radius +100·D (M13). |
| 52 | 6 | flags +0x148 bit(s) | or 0x800 | 33% {K:NOROOT} ; 33% {K:NOROOT} | Bit 0x800: spell 25 (flesh to stone, 0x4D53F9) or spell 40 (plant cage) at the bearer turned away one cast in three (the query 0x4F, §5). |
| 53 | 2 | skill 33's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9432}: +5 ; {T9432}: +11 |  |
| 53 | 3 | arts 55: bonus byte | +⌊3·D⌋ (3/4/5/6/7) | {T853}: +3 ; {T853}: +7 |  |
| 53 | 5 | — (text only in 0x571710) | — | 3% {K:TOOLTIP_LEBEN_ABSAUGUNG2} ; 7% {K:TOOLTIP_LEBEN_ABSAUGUNG2} | Text only; its leech's reader never heals (the dead block, §4). |
| 53 | 6 | — (text only in 0x571710) | — | 20% {T1124} ; 46% {T1124} | Text at 6; the luck reader needs 7 (M2). |
| 53 | 7 | — (text only in 0x571710) | — | {K:UI_SET_VERSILBERN} ; {K:UI_SET_VERSILBERN} | Text only here; the query 0x51 answers 1 (M19). |
| 54 | 2 | skill 11's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9410}: +5 ; {T9410}: +11 |  |
| 54 | 3 | a2 (+0x14) | +⌊10·D⌋ (10/13/16/20/23) | {T1092}: +10 ; {T1092}: +23 |  |
| 54 | 4 | — (text only in 0x571710) | — | +50%  {T1079} {T1161} {T1180} ; +116%  {T1079} {T1161} {T1180} | Text at 4 names fire; the strike multiplies poison ×(1 + 0.5·D) against kind 5 from 5 pieces (M1). |
| 54 | 6 | poison resistance factor (+0xE2) | +0.25·D (0.25/0.335/0.4175/0.5/0.585) | {K:INVENTAR_RES_POISON}: 25% ; {K:INVENTAR_RES_POISON}: 58% |  |
| 54 | 7 | — (text only in 0x571710) | — | +30% {K:UI_RARE_EXORZIST} ; +70% {K:UI_RARE_EXORZIST} | Text only here; effect 863 + 0.3·D (M20). |
| 55 | 2 | skill 2's bonus | +⌊3·D⌋ (3/4/5/6/7) | {T9401}: +3 ; {T9401}: +7 |  |
| 55 | 3 | skill 25's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9424}: +5 ; {T9424}: +11 |  |
| 55 | 4 | A multiplier (+0xE6) | +0.15·D (0.15/0.201/0.2505/0.3/0.351) | +15% {T1074} ; +35% {T1074} |  |
| 55 | 6 | a0 (+0x10) | +⌊10·D⌋ (10/13/16/20/23) | {T1090}: +10 ; {T1090}: +23 |  |
| 55 | 8 | flags +0x148 bit(s) | or 0x1000 | 66% {K:NOSTUNN} ; 66% {K:NOSTUNN} | Bit 0x1000: two knockbacks of three refused (the query 0x50, §5). |
| 55 | 10 | flags +0x148 bit(s) | or 0x40000000 | {T8299} ; {T8299} | Bit 0x40000000: the Daemon's form 1097 for good (0x563C29, §5, "Set 55's form"); the recomputation that clears it takes the form off (0x57C1B3). |
| 56 | 2 | skill 25's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9424}: +5 ; {T9424}: +11 |  |
| 56 | 4 | a3 (+0x16) | +⌊10·D⌋ (10/13/16/20/23) | {T1093}: +10 ; {T1093}: +23 |  |
| 56 | 5 | — (text only in 0x571710) | — | +9% {T1132} ; +21% {T1132} | Text only here; effect 859 + 9·D (M3). |
| 56 | 6 | poison resistance factor (+0xE2) | +0.25·D (0.25/0.335/0.4175/0.5/0.585) | {K:INVENTAR_RES_POISON}: 25.0% ; {K:INVENTAR_RES_POISON}: 58.5% | The line's format is %3.1f. |
| 56 | 7 | flags +0x148 bit(s) | or 0x10 | {K:NOPOISEN} ; {K:NOPOISEN} | Bit 0x10: the poison refused (0x582DA6 in the effects' adder, §5). |
| 57 | 2 | skill 11's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9410}: +5 ; {T9410}: +11 |  |
| 57 | 3 | D multiplier (+0xEA) | +0.15·D (0.15/0.201/0.2505/0.3/0.351) | {T1075}: +15.0% ; {T1075}: +35.1% |  |
| 57 | 4 | a1 (+0x12) | +⌊10·D⌋ (10/13/16/20/23) | {T1091}: +10 ; {T1091}: +23 |  |
| 57 | 6 | — (text only in 0x571710) | — | {T1130}: +100 ; {T1130}: +233 | Text only here; the map's radius +100·D (M13). |
| 57 | 8 | — (text only in 0x571710) | — | 10% {K:TOOLTIP_LEBEN_ABSAUGUNG2} ; 23% {K:TOOLTIP_LEBEN_ABSAUGUNG2} | Text only; its leech's reader never heals (the dead block, §4). |
| 58 | 2 | skill 32's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9431}: +5 ; {T9431}: +11 |  |
| 58 | 3 | skill 25's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9424}: +5 ; {T9424}: +11 |  |
| 58 | 4 | a2 (+0x14) | +⌊10·D⌋ (10/13/16/20/23) | {T1092}: +10 ; {T1092}: +23 |  |
| 58 | 5 | — (text only in 0x571710) | — | {T1076} {T1161} {T1182}: +50% ; {T1076} {T1161} {T1182}: +116% | Text only here; all kinds ×(1 + 0.5·D) against kind 9 (M1). |
| 58 | 6 | flags +0x148 bit(s) | or 0x4000 | {K:UI_SET_FLUCHT} ; {K:UI_SET_FLUCHT} | Bit 0x4000: a creature that would flee the wearer is struck down (`0x4E1052`, docs/re/fight.md); the text is not in `global.res`. |
| 59 | 2 | skill 14's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9413}: +5 ; {T9413}: +11 |  |
| 59 | 3 | flags +0x148 bit(s) | or 0x100000 | 15% {K:MAGIEABWEHR} ; 35% {K:MAGIEABWEHR} | Magic defence: effect 858 + 15·D (M17). |
| 59 | 4 | a4 (+0x18) | +⌊10·D⌋ (10/13/16/20/23) | {T1094}: +10 ; {T1094}: +23 |  |
| 59 | 6 | flags +0x148 bit(s) | or 0x8000 | +40% {K:UI_SET_FLIEGEN} ; +93% {K:UI_SET_FLIEGEN} | Bit 0x8000: the Daemon's 1094 lasts 1 + 0.4·D times as long (0x519A5E; section 5). |
| 59 | 8 | — (text only in 0x571710) | — | {T1138}: +3 ; {T1138}: +7 | Text only; no reader of set 59 at 8. |
| 60 | 2 | skill 4's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9403}: +5 ; {T9403}: +11 |  |
| 60 | 3 | — (text only in 0x571710) | — | {T1151}: 9% ; {T1151}: 21% | Text only here; open wounds ⌊10·D⌋ % (M15), not 9 %. |
| 60 | 4 | flags +0x148 bit(s) | or 0x1000000 | 5% {K:TOOLTIP_LEBEN_ABSAUGUNG2} ; 11% {K:TOOLTIP_LEBEN_ABSAUGUNG2}<br>30% {K:UI_SET_ROOTEN} ; 70% {K:UI_SET_ROOTEN} | The bit and the second line only while stats +0x154+60 (+0x190) is 7; the leech line always (text only; its leech's reader never heals, the dead block, §4); the bit's readers are the melee's cages (0x4E0713) and the level of the bearer's own plant cage (0x526367), §5. |
| 61 | 2 | skill 5's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9404}: +5 ; {T9404}: +11 |  |
| 61 | 3 | — (text only in 0x571710) | — | +6% {T1132} ; +14% {T1132} | Text only here; effect 859 + 6·D (M3). |
| 61 | 4 | flags +0x148 bit(s) | or 0x6000000 | +15% {K:UI_RARE_EXORZIST} ; +35% {K:UI_RARE_EXORZIST}<br>15% {T778} ; 35% {T778} | 0x2000000 always (effect 863 + 0.15·D, M20); 0x4000000 and its line only while +0x154+61 is 7 (0x53533D: a fireball from the bearer at the struck creature, §5, "The blows' fireball and bolts"). |
| 62 | 2 | a2 (+0x14) | +⌊6·D⌋ (6/8/10/12/14) | {T1092}: +6 ; {T1092}: +14 |  |
| 62 | 3 | phys. weapon mult. m′ (+0xA6) | +0.15·D (0.15/0.201/0.2505/0.3/0.351) | +15 {T1078} ; +35 {T1078} | The text calls it +⌊15·D⌋ T1078. |
| 62 | 4 | flags +0x148 bit(s) | or 0x8000000 | +20% {T1135} ; +46% {T1135}<br>-40% {K:UI_STAT_REDUCE_ENEMY_PHY_RES} ; -93% {K:UI_STAT_REDUCE_ENEMY_PHY_RES} | The first line is applied by M10 (effect 867 + 0.2·D); the bit 0x8000000 and its line only while +0x154+62 is 7 (0x56C825: the defender's physical resistance × max(0, 1 − 0.4·D)). |
| 63 | 2 | skill 7's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9406}: +5 ; {T9406}: +11 |  |
| 63 | 3 | — (text only in 0x571710) | — | +6% {T1132} ; +14% {T1132} | Text only here; effect 859 + 6·D (M3). |
| 63 | 4 | attack speed (+0x3C) | +⌊10·D⌋ (10/13/16/20/23) | {K:UI_SET_DURCHBOHREN} ; {K:UI_SET_DURCHBOHREN}<br>+10 {T1100} ; +23 {T1100} | 0x10000000 always (0x5BBD87: the wearer's arrows pass through what they hit, docs/re/fight.md, "The archers"); the attack speed and its line only while +0x154+63 is 7. |
| 63 | 4 | flags +0x148 bit(s) | or 0x10000000 | 〃 |  |
| 64 | 2 | skill 3's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9402}: +5 ; {T9402}: +11 |  |
| 64 | 3 | flags +0x148 bit(s) | or 0x200000 | +9 {K:UI_RARE_SCHOCK} ; +21 {K:UI_RARE_SCHOCK} | Stun +0.9·D (M18). |
| 64 | 4 | flags +0x148 bit(s) | or 0x20800000 | {T1128}: +6% ; {T1128}: +14%<br>15% {T861} ; 35% {T861} | 0x800000 always; 0x20000000 and its line only while +0x154+64 is 7 (0x535560: 1103's bolts at the bearer's hand, which strike nothing, §5, "The blows' fireball and bolts"). |
| 65 | 2 | skill 14's bonus | +⌊5·D⌋ (5/6/8/10/11) | {T9413}: +5 ; {T9413}: +11 |  |
| 65 | 3 | flags +0x148 bit(s) | or 0x100000 | 10% {K:MAGIEABWEHR} ; 23% {K:MAGIEABWEHR} | Magic defence: effect 858 + 10·D (M17). |
| 65 | 4 | phys. spell mult. n (+0xB6) | +0.15·D (0.15/0.201/0.2505/0.3/0.351) | {T1154}: +15 ; {T1154}: +35<br>{T1148}: +15 ; {T1148}: +35 | The four spell multipliers always; the spells' regeneration speed and its line only while +0x154+65 is 7. |
| 65 | 4 | fire spell mult. n (+0xBA) | +0.15·D (0.15/0.201/0.2505/0.3/0.351) | 〃 |  |
| 65 | 4 | magic spell mult. n (+0xBE) | +0.15·D (0.15/0.201/0.2505/0.3/0.351) | 〃 |  |
| 65 | 4 | poison spell mult. n (+0xC2) | +0.15·D (0.15/0.201/0.2505/0.3/0.351) | 〃 |  |
| 65 | 4 | spells' regeneration speed (+0xEE) | +0.15·D (0.15/0.201/0.2505/0.3/0.351) | 〃 |  |

## 4. The bonuses applied elsewhere: the readers of the count vector

Every reader of `+0x4F8`/`+0x150` with the dummy `0xAB78A0` (159 references, all of them the set counts, plus `0xAD3EEC` once); "≥ n" is the test as coded (`jb`/`jbe`), "attacker local" means the attacker's `+0xC` is the local player's id.
Creature kinds: `0x426A80`, `0x426B70`, `0x426B20` test the creature type's `Creature.pak` record byte `+4` for 5, 10 and 9 (the texts 1180, 1181, 1182 name them).

| M | sets ≥ pieces | where | effect | value |
|---|---|---|---|---|
| M1 | 1 ≥ 2; 1 ≥ 5; 5 ≥ 5; 54 ≥ 5; 58 ≥ 5 | the strike `0x56B130` (`0x56CA85`, `0x56CCB5`, `0x56CE31`, `0x56CEC1`), attacker local, after the four kinds' damages through the resistances | set 1 ≥ 2 vs kind 5: fire ×(1 + 0.6·D) where not 0; set 1 ≥ 5 vs kind 5: all four kinds ×(1 + 0.3·D); set 5 vs kind 10: all four ×(1 + 0.3·D); set 54 vs kind 5: poison ×(1 + 0.5·D); set 58 vs kind 9: all four ×(1 + 0.5·D) | as written |
| M2 | 3 ≥ 8; 9 ≥ 7; 21 ≥ 6; 53 ≥ 7 | the luck `0x564A60` (`0x564AB3`, `0x564B4B`, `0x564BE6`, `0x564C81`), for a player creature (id below 16), the counts read from the local hero (`0x603E30`) | each in turn: ℓ = ⌊ℓ·(1 + 0.2·D) + 0.5⌋ | 0.2·D; set 21 has 5 pieces, so its test never holds |
| M3 | 4 ≥ 4; 44 ≥ 4; 50 ≥ 4; 56 ≥ 5; 61 ≥ 3; 63 ≥ 3; 7 ≥ 7; 20 ≥ 4; 27 ≥ 5; 29 ≥ 5 | the strike (`0x56E8CC`–`0x56EE25`), attacker local | the attacker's effect 859 (`0x35B`, its text 1132) against the target (`0x570ED0`) plus, in that order: 5·D, 9·D, 15·D, 9·D, 6·D, 6·D, 10·D, 10·D, 5·D, 6·D; then a roll `rand() % 101` below min(cap, (1 − a/(b + v))·100 + 0.5) (`0x5F23A0(0x35B)` gives a, b and the cap): critical hit `⌊m·d/10⌋` and red 856 flash (docs/re/fight.md, "The rare effects") | as written |
| M4 | 16 ≥ 6 | the strike (`0x56D83F`), the defender local | the defender's effect 866 (`0x362`, text 1134) + 30·D | 30·D |
| M5 | 1 ≥ 6 (`> 5`); 18 ≥ 8 (`> 7`) | the death (`0x532C6F`, `0x532CD6`), the local player's killer | `c = max(0, ⌊c·(100 − 30·D)·0.01⌋)` for each (`30.0_f32` `0x890F18`, `100.0_f32` `0x890998`, `0.01_f32` `0x890CB0`, `__ftol`: Bronze 90/50/100 → 62/34/69, Platinum 90/45/100 → 35/17/39; docs/re/fight.md) | set 18 has 7 pieces: never |
| M6 | 19 ≥ 5 | the experience of a kill (`0x57DDE3`) | ×(1 + 0.1·D) | 0.1·D |
| M7 | 22 ≥ 5 | the drop (`0x559CA9`), the local hero | in one case of ten a potion: 5137, 5138, 5144 or 5146 in a case of ten each, else 5140 (docs/re/items.md) | — |
| M8 | 23 ≥ 6 (`> 5`) | the recomputation (`0x57AEB8`–`0x57AF02`), the local hero | the creature's `+0x1FC` bit 1, set where the count is above 5 and cleared else, a change calling `0x54D760(0x11A)`; its reader, a creature's step (`0x639080` at `0x63918C`), places an object 878 (`FX_SMALLFIRE`, docs/re/arts.md, "The objects' hits") at the walker's place `+0x18` (`0x639222`, where its hits gather), while FX event `0x65` moves only its particle system to the foot in place of the footprint, its sound played as ever (docs/re/effects.md, "The steps' small fire (878, `cParticleSystem_smallfire`)") | — |
| M9 | 26 ≥ 7 | the creature's update (`0x5396DB`) and the query `0x54A6D0` (`0x54A71D`) | a Dark Elf (type 4) whose action `+0x150` is 0, 1 or 2 and whose AI state `+0xFC` is not 4, 6, 8 or 11: the update gives it the effect 63 (`0x3F`) where it has none, by which it is drawn as a figure of light ("The effect 63" below); the query answers 1, by which the creatures pass it over | — |
| M10 | 26 ≥ 6; 62 ≥ 4 | the strike (`0x56E178`, `0x56E1F4`) | the attacker's effect 867 (`0x363`, text 1135) + 0.1·D, + 0.2·D | as written |
| M11 | 28 ≥ 4 | the strike (`0x56B6D1`), on the stats of the struck one | where `record +0x18 != 17`, `attacker != 0`, and the resolved `cWeapon3D` (`record +0x04`, else attacker's slot 13 then 12, `0x56B340`–`0x56B405`) is non-null, and `0x54A2A0(attacker)` (kind 7/12/13/14) or `0x427E80(weapon->type)` (`+0x1E` 12 or 14, crossbow or musket) holds: attack-record `D` (`[esp+0x198]`, `+0x54` from stats' `+0x5E` via `0x568D70`) × (1 + 0.5·D) | 0.5·D |
| M12 | 28 ≥ 6 | the survival bonus: `0x47D2C3`, `0x48468C`, `0x551126` (the creatures' levels: the whole per cent of the tenth of the curve plus `D`, truncated), `0x56A598`, `0x56C240` (the strike), `0x6A7D34` (`0x6A7C60`), `0x6A83C5` (`0x6A82F0`), `0x6AA0C4` (`0x6AA062`, used by `0x6AB60F` and `0x6AB8D1` after `0x6A6550`) (the statistics window; docs/re/character.md); `0x5374B7` reads the size and drops it | combat (`0x56A598`, `0x56C240`), the weapon panel (`0x6A7C60`, `0x6A7D34`) and the art panel (`0x6A82F0`, `0x6A83C5`) take `curve·LongivityCombatFactor + 10·D` (`+ 100` where in per cent); `0x6AA062`/`0x6AA0C4` adds `10·D` to the unscaled curve without `LongivityCombatFactor`, and both the weapon line (`0x6AB60F`) and the selected art's line (`0x6AB8D1`) scale both by `LongivityCombatFactor` | 10·D |
| M13 | 29 ≥ 3; 52 ≥ 4 or 57 ≥ 6 | the map and overview lens's creature-sight radius on both axes (`0x6CE916`–`0x6CE94F`, `0x6CE9B0`, `0x6CEA26`; docs/re/maps.md): base 650 (day), 350 (night) or 300 (dungeon) plus the local hero's effect 853 (`0x355`) times 8 | + 50·D; + 100·D (either of the two; text 1130) | as written |
| M14 | 30 ≥ 5 | the strike (`0x56F68F`) | the attacker's effect 856 (gold from a hit, text 1143) + 10·D | 10·D |
| M15 | 31 ≥ 5 or 60 ≥ 3; 40 ≥ 2 or 48 ≥ 4 | a hit (`0x535183`, `0x535261`), the attacker's counts | `R(0, 100)` at most ⌊10·D⌋ (resp. ⌊6·D⌋), one roll a block whichever of its sets holds: the blood fountain `0x4E87E0(100, 1)` (`VIOLENCE` 1 alone) and, where the struck one lacks it, the effect 23 (`0x17`, open wounds) by `0x582D50(0x17, 0, ⌊x/10⌋, 10·D, 0, 1, the attacker's id, 0)`, `x` the strike's whole damage that `0x56B130` returns (0 for a miss); in the struck one's handler `0x52E590` after the strike, while it lives, after the items' 857 roll (docs/re/items.md) | (⌊10·D⌋ + 1)/101, (⌊6·D⌋ + 1)/101 |
| M16 | 41 ≥ 4 | `0x4E263D`, a swooping flyer's pass through its target, the melee state's sub-state 7 (`0x4E0300`; docs/re/ai.md, "The flyers"), the target's counts | where the target has no effect 855 (`0x357`) of its own: `rand() % 101` below ⌊20·D⌋, after the pass's strike, sets the flyer down: it stops what it does (`0x54E6D0(1, 0)`), its flyer's bit `+0x1F4` `0x200000` cleared and its model set on the ground (`0x44D520(1, 0)`); in a game of one player the Vampiress's bats swoop at her foes and the mark 2's flyers at the hero and her followers | ⌊20·D⌋ of 101 |
| M17 | 41 ≥ 5; 44 ≥ 3; 59 ≥ 3; 65 ≥ 3 | `0x561860` (`0x5618AC`…), while the target's stats' `+0x148` bit `0x100000` | the target's own effect 858 (`0x35A`, magic defence) + 15·D, + 10·D, + 15·D, + 10·D (each that holds, in turn); then `rand() % 100` below `100·v/(v + X)`, `X` the caster creature's level times `1 + 0.01·c` of its magic lore (docs/re/fight.md, "The rare effects") | as written |
| M18 | 64 ≥ 3, else 49 ≥ 4 or 50 ≥ 5, else any | the strike (`0x56D4D6`), while the attacker's `+0x4F0` bit `0x200000` | the stun's value (the effect 862's sum) + 0.9·D, else + 0.15·D, else + 0.05·D (only one); then `rand() % 100` below its chance by `0x5F23A0(0x35E)` (docs/re/fight.md, "The rare effects"); the bit comes at 50 ≥ 6, so set 50 at 5 counts only with another set's bit | as written |
| M19 | 53 ≥ 7 | the query `0x51` of `0x55D260` (`0x55DE75`) | answers 1 for a player hero (docs/re/inventory.md; the line `UI_SET_VERSILBERN`) | — |
| M21 | 19 ≥ 2 | the strike (`0x570721`–`0x57076A`), attacker local | the attacker's effect 842 (`0x34A`, text 1127) + 3·D (the float 3.0 at `0x890768`), before its raise (docs/re/fight.md, "The rare effects") | 3·D |
| M20 | 54 ≥ 7 | the death (`0x532D9F`) | the killer's effect 863 (`0x35F`, the exorcism, `UI_RARE_EXORZIST`) + 0.3·D, after + 0.15·D for the flag `0x2000000` (set 61); then `rand() % 100` against it (`0x590570`) | 0.3·D |

The effect 842's extra joins the returned damage `x` after the health has fallen by the rest, so that M15's wound counts it and the health does not (**confirmed**: the health falls at `0x56F8B9`–`0x56F9AA`, docs/re/fight.md, "The rare effects").

The sets' life leech (`0x56FF0F`–`0x570663`) is a dead block: it runs for an attacker that is the local player, a strike not of the poison's kind `0x11`, and any of set 2 ≥ 5, 8 ≥ 8, 9 ≥ 8, 15 ≥ 6, 17 ≥ 6, 19 ≥ 4, 21 ≥ 5, 60 ≥ 4, 53 ≥ 5 or 57 ≥ 8, summing their per cents (10, 33, 6, 14, 20, 12, 10, 5, 3 and 10).
The sum times `D`, truncated, times the items' leech's difficulty's factor (80, 70, 60 or 50 times 0.01 above bronze), of `min(H, d)` over 100, times the same distance's factor as the items' 841, raises health at most to its most, with a beam and a sound as the items' (docs/re/fight.md, "The rare effects").
But its entry passes only where the struck one's health is not above 0 (`0x56FF2E`), after the strike has taken it down (`0x56F8B9`–`0x56F9AA`: to 0 where the damage reaches it), so `H` is 0, the leech truncates to 0 and the block skips its heal (`0x57048F`): no set's leech ever heals (**confirmed** by code; the test reads as inverted).
Its beam (`0x604030` at `0x5705E1`) and its network's copy lie after the same skip, which leads to the block's end (`0x570663`), so the block lays no beam either: a kill by a hero of these sets shows no red chain (**confirmed** by code).

**The effect 63** (M9's; **confirmed** by code and **seen**, docs/re/evidence/sets.md, "Set 26's effect 63 on a Dark Elf").
The update's block (`0x5396DB`–`0x53976C`) is the effect's one adder: `0x582D50(63, 0, 0, 0, 0, …)`, of no value, no art and 0 seconds, where the Dark Elf's list holds none.
The adder has no case for it and the recomputation's switch none either, so it changes no stat; no lookup by id (`0x5539D0`) asks for it.
Its one reader is the creature's draw (`cCreature_render`, `0x599952`–`0x59997B`): a creature whose list holds an effect 63 is drawn with its overlay's state (`+0x60`) set to 1 for that draw, the state it had put back at the draw's end (`0x59A3C7`).
The overlay's state 1 is the water form's look (docs/re/effects.md, "The light strikes"): the model drawn by `0x40BD70` in `GRN_SHADETEXTURE02`, a faint translucent figure, its outlines brightest.
The items in its slots are drawn after it by their own draws (the draw's loop of the 19 slots, `0x59A1E0`–`0x59A341`), and showed as faint as the body (docs/re/evidence/sets.md, "Set 26's effect 63 on a Dark Elf").
With 0 seconds the effect lasts one update: the stats' update (`0x562730`, called at `0x5395D2`) takes off an effect whose seconds have run out, and the block after it gives it again while its tests hold.
So the Dark Elf of seven pieces of set 26 shows as that figure while it stands, walks or runs (the action 0, 1 or 2) out of a fight (the AI's state not 4, 6, 8 or 11), and plain from the update at which it attacks, shoots or casts; the same tests make it pass unseen (`0x54A71D`), so the look tells the player when the creatures do not see it.
A creature in the water form itself is drawn so by its own state; the effect's draw forces the state 1 over any other the Dark Elf holds (a skin's, **hypothesis**: not seen).
**Seen**: docs/re/evidence/sets.md, "Set 26's effect 63 on a Dark Elf".

## 5. The flags of `+0x148` and `+0x1FC` the sets set, and their readers

| bit | sets ≥ pieces | key of the line | readers |
|---|---|---|---|
| `0x1` | 46 ≥ 5 | `GEGNERTELEPORT` | `0x52278F`, the teleport's act: the bearer's teleport at a creature teleports that creature along the line from him instead (below, "Set 46's teleport") |
| `0x2` | 39 ≥ 6 | `SET_SNOWEVER`, `FROSTSCHADEN` | the 0x7C2 group: the strike's whole damage × D (`0x56D0C9`) and the damage's two numbers (`0x5321AD`), the second blue (`0x532237`; below, "The damage's two numbers"); the weather event on change (`0x57D21B`–`0x57D362`), and snow 100 on sector change while query `0x4E` answers (`0x5FCB70`; docs/re/weather.md) |
| `0x10` | 56 ≥ 7 | `NOPOISEN` | `0x582DA6`, the effects' adder `0x582D50`: the effect 30, the poison, is refused unless its whole value and its value are both 0, its clear (docs/re/arts.md, "The effects"), so that the bearer is never poisoned |
| `0x40` | 44 ≥ 5 | `BLUTSCHADEN` | 0x7C2 group; the second number red (`0x5322C1`) |
| `0x80` | 49 ≥ 6 | `GOTTSCHADEN` | 0x7C2 group; the second number pale yellow (`0x53234B`) |
| `0x100` | 47 ≥ 5 | `SEELESCHADEN` | 0x7C2 group; the second number green (`0x5323D5`) |
| `0x200` | 45 ≥ 5 | `GEHEIMSCHADEN` | 0x7C2 group; the second number near white (`0x532460`) |
| `0x400` | 41 ≥ 6 | `DUNKELSCHADEN` | 0x7C2 group; the second number grey (`0x5324EB`) |
| `0x800` | 52 ≥ 6 | `NOROOT` | the creature's query `0x4F` (`0x55D260` at `0x55DADC`), which five of the creatures' orders of a hold ask of their target (`0x4D53F9`, `0x4D619C`, `0x4D7BD5`, `0x4DA6AF`, `0x4D3536`): four of them turn the stone 25 or the plant cage 40, in one cast of three, onto the caster itself or onto the first creature of the hero's list of hostiles (`0xAD3CE0`) by a coin, and the mark 8's chooser's turn is lost (below, "The holds turned by set 52") |
| `0x1000` | 55 ≥ 8 | `NOSTUNN` | the creature's query `0x50` (`0x55D260` at `0x55DB27`), which the knockback's event 3 asks (`0x531AE8`): with the bit, two knockbacks of three are refused (`rand() % 3` not 0; docs/re/arts.md, "The kicks") |
| `0x2000` | 40 ≥ 4 | `TIERSCHRECK` | `0x543E4D`, the idle take-up, on the creature that weighs a Wood Elf, not on her (docs/re/fight.md, "Who fights: the test of the levels") |
| `0x4000` | 58 ≥ 6 | `UI_SET_FLUCHT` | `0x4E1052` (the melee's flight, docs/re/fight.md) |
| `0x8000` | 59 ≥ 6 | `UI_SET_FLIEGEN` | `0x519A5E` (the Daemon's 1094: its time `min(29 + L, 180)` times `1 + 0.4·D`, docs/re/arts.md, "The Daemon's"; its tooltip leaves the factor out), the bit's only reader |
| `0x10000` | 51 ≥ 6 | T1098 | `0x57D153` (the recomputation's caps of the three speeds, docs/re/fight.md, "The speeds' bounds") |
| `0x20000` | 43 ≥ 6 | T8220 | `0x57B025` (the Gladiator's effect 40 with 1015 and its rings 842), `0x57C48F`, `0x586EC5`: 1015's bonus to `A` and `D` and its rings for good (below, "Set 43's 1015") |
| `0x80000` | 40 ≥ 6 | T1073 | `0x565B51` (the most health `⌊104·m/100⌋` after the boss's or champion's factor, docs/re/fight.md, "Health") |
| `0x100000` | 41 ≥ 5, 44 ≥ 3, 59 ≥ 3, 65 ≥ 3 | `MAGIEABWEHR` | `0x5618A1` (M17) |
| `0x200000` | 42 ≥ 5, 49 ≥ 4, 50 ≥ 6, 64 ≥ 3 | `UI_RARE_SCHOCK` | `0x56D4D6` (M18) |
| `0x400000` | 42 ≥ 6 | T8225 | `0x5128D6` (1022's effect 22, its seconds times `1.4·D`, the float 1.4 at `0x8910AC` and `D` of `0x51CEF0`), `0x58DE2B` (1022's tooltip, its time times `1 + 0.4·D`, as the set's line tells: a text that disagrees with the code above bronze; docs/re/arts.md, "The Vampiress's") |
| `0x800000` | 43 ≥ 5, 64 ≥ 4 | T1128 | `0x57DC05` (a kill's experience: the base times `0.06·D` among the killer's bonuses, docs/re/fight.md, "The hero's levels") |
| `0x1000000` | 60 ≥ 4 with `+0x190` = 7 | `UI_SET_ROOTEN` | `0x4E0713` (the melee's sub-state 0's cages, docs/re/fight.md); `0x526367`, the plant cage's act (the spell 40, `0x52634B`): the bearer's own cage takes the level `max(1, ⌊ℓ/3⌋)`, `ℓ` its level (the stats' `+0x56`), in place of its level of the spell (`0x526373` to `0x5263A9`), for its cages' count and seconds |
| `0x2000000` | 61 ≥ 4 | `UI_RARE_EXORZIST` | `0x532D77` (M20) |
| `0x4000000` | 61 ≥ 4 with `+0x191` = 7 | T778 | `0x53533D`: a fireball from the bearer's hand at the struck creature on `⌊15·D⌋` of 100 of the bearer's hits, his blows, arts, objects and effects' ticks alike, the set's own fireballs among them (below, "The blows' fireball and bolts") |
| `0x8000000` | 62 ≥ 4 with `+0x192` = 7 | `UI_STAT_REDUCE_ENEMY_PHY_RES` | `0x56C825` (the defender's physical resistance × max(0, 1 − 0.4·D), docs/re/fight.md, "What the difficulty changes") |
| `0x10000000` | 63 ≥ 4 | `UI_SET_DURCHBOHREN` | `0x5BBD87` (the arrows pass through, docs/re/fight.md, "The archers") |
| `0x20000000` | 64 ≥ 4 with `+0x194` = 7 | T861 | `0x535560`: 1103's bolts at the bearer's right hand on `⌊15·D⌋` of 100 of the bearer's hits of every kind, which neither fly nor strike (below, "The blows' fireball and bolts") |
| `0x40000000` | 55 ≥ 10 | T8299 | `0x563C29`: the Daemon's form 1097 for good (below, "Set 55's form"); the recomputation that clears the bit takes the form's effects and its 1014 off (`0x57C1B3` to `0x57C265`) |
| `0x80000000` | 3 ≥ 4 | `UI_KNOW_ENEMY` | `0x62737F`, `0x62759D`, `0x6279E8`: the values of the foe that the mouse picks on its label while Alt is held (docs/re/interface.md, "The labels on Alt") |
| creature `+0x1FC` 1 | 23 = 6 | — | `0x63918C`, the step's small fires (M8); `0x57AEE4` is the writer's own test |
| creature `+0x1FC` 4 | 27 ≥ 6, 31 ≥ 5 | T788 | `0x56E087`–`0x56E158`: gives effect 38 (`0x26`) on fire strikes (`+0x18` ≠ 17, 18) whose fire exceeds fire resistance; burns in `0x560DAD`–`0x561045` (below, "Sets 27 and 31's burn (effect 38)"; docs/re/arts.md, "The Daemon's", 1102) |
| creature `+0x1FC` 8 | 32 ≥ 7 | T835 | `0x57AF1E` (the Mage's effect 40), `0x586EBC` (below, "Set 32's spring") |

`0x4E1058` and `0x519A64` test the second byte (`test ch, 0x40`, `test ah, 0x80`) and read `0x4000` and `0x8000`, the rows of sets 58 and 59, not `0x40` and `0x80` (**confirmed** by code).

### Sets 27 and 31's burn (effect 38)

- **Creation (`0x56E087`–`0x56E158` in `0x56B130`)**: skipped when the strike record's second word (`+0x18`) is `17` (`0x11`: bleeding 23, poison 30, effect 38, Daemon 55) or `18` (`0x12`: burn 62).
  Fires when the attacker creature exists, holds `+0x1FC` bit `4` (set 27 at 6 or set 31 at 5), and its pre-resistance fire damage `fire_rolled` (`[esp + 0xD8]`) is strictly greater than the defender's fire resistance `fire_res` (`[esp + 0x158]`, `0x56E0A4`–`0x56E0C4`, comparison at `0x56E0B1`).
  Let `r = fire_rolled / fire_res` (computed on x87, stored as `f32` for `seconds`, full x87 `r` kept for `whole` and `art`):
  - `seconds`: `r` as `f32`; if `> 10.0_f32` (`0x89076C`), replaced by `s · 0.5_f32 + 10.0_f32` (`0x890670`, `0x89076C`); then capped at `20.0_f32` (`0x890798`, `0x41A00000`).
  - `value`: `(fire_after_res · 0.1_f32)` as `f32` (`[esp + 0x1C] · [0x890D9C]`), where `fire_after_res` is the strike's fire damage after resistance, M1 and survival scaling.
  - `whole`: `⌊r · 5.0_f32⌋` (`__ftol` of unclamped `r · [0x890754]`).
  - `art` (`+0x1C`, initial accumulator): `⌊r⌋` (unclamped `r`, clamped by `0x582D6F`–`0x582D91` to `0xFFFF`/`0xEFFF` above `0xFFFF`).
  Calls `0x582D50(38, whole, value, seconds, art, 1, attacker_id, 0)` on the defender's stats (`0x56E158`).
- **Adder (`0x582D50` case 38, `0x583173`–`0x583480`)**: walks existing effect-38 entries on the defender.
  An existing entry with the same source (`words[0] == attacker_id`, `0x58320C`) discards the new call without refreshing seconds, value or flames.
  An existing entry with a different source merges doses as poison 30 does: let `new_dose = new_seconds · new_value`, replacing `existing.words[0]` with `attacker_id` if `existing.seconds · existing.value < new_dose`.
  If `new_seconds > existing.seconds`, `existing.value` scales by `existing.seconds / new_seconds` and `existing.seconds` becomes `new_seconds`; then `existing.value += new_dose / existing.seconds`, pushing no second entry.
  Sets defender `+0x1F4 |= 0x4000000` (enabling `0x560340` in `0x537F07`) and `+0xB0 |= 0x20000000` (`0x58335E`–`0x583378`).
  Spawns `FX_BURNING_BONE` (object 788, `0x314`) on every existing bone `0..49` of the defender's model (`0x583379`–`0x58346E`, with no `rand()` roll unlike burn 62), via FX event `0x14` with bone `i + 1`, `+0x34 = 100.0_f32` and `+0x3C = ⌊seconds · 10.0_f32⌋`.
  When not merged, appends the entry at `0x584F66` and recomputes stats (`0x5796A0`).
- **Burn tick (`0x560DAD`–`0x561045` in `0x560340`, `dt` capped at `0.3 s`)**: runs only on the bearer's owning client (`bearer + 0x39 == local_player_id`, `0x560DBD`–`0x560DCF`).
  When bearer health (`0x549460(2)`) `≤ 0`, sets `entry.seconds = 0.001_f32` (`0x3A83126F`, `0x560DE6`) and skips sending the strike (`0x560FA4` tests `0x549080`).
  Accumulates into `entry + 0x1C` (`art`, u32): `acc = ⌊dt · entry.value · 100.0_f32 + acc⌋` (`0x560DFB`–`0x560E26`, `100.0_f32` at `0x890998`).
  Fires only when `acc >= 100` (unsigned, `0x560E23`) and `acc > entry.value · 99.0_f32` (`0x560E40`–`0x560E58`, `99.0_f32` at `0x891258`).
  Sends event 5 directly to the bearer's vtable `+0x18` (`0x560E5E`–`0x561016`): source = `entry.words[0]` else bearer's id (`+0xC`), fixed fire damage (`+0x0E`) = `max(1, acc / 100)` when `acc != 0` (`0x560F77`–`0x560F92`), hit kind (`+0x14`) = `0`, second word (`+0x18`) = `17` (`0x11`, `0x560F9C`, bypassing resistances at `0x56B6AA` and effect 38 at `0x56E08A`), factor = `1.0`.
  Stores remainder `entry + 0x1C = acc % 100` (`0x561023`–`0x561041`).
- **Expiry (`0x586D80` at `0x58796C`–`0x587998`)**: clears bearer `+0x1F4 &= ~0x4000000` and `+0xB0 &= ~0x20000000` and returns `0`.
- **Seen**: strikes of a Daemon in set 27 gave effect 38 with `whole` 18–21, `value` 2.0–2.5 and 3.7–4.3 s (docs/re/evidence/arts.md, "The Daemon's strikes under set 27 give the effect 38").

**Set 46's teleport** (**confirmed** by code; **seen** where marked):

- The teleport's act (the spell 1, `0x522742`; docs/re/arts.md, "The Mage's other spells") looks at its bearer's order's target where it is an object of an id above 16 (`0x522784`) and his stats' `+0x148` bit `0x1` is set (`0x52278F`).
  **Seen**: the five pieces (the types 7664 to 7668) set the bit, read at the act (docs/re/evidence/sets.md, "Set 46's teleport at a champion, a boss and an ogre").
- Such a target must be a creature (`0x5227B3`, a cast to `cCreature`), no boss (`+0x1F4` bit `0x80000`), no champion (`+0x2B8` bit `0x40`) and of no big type (`0x426CB0`).
  A target that fails ends the act at once (`0x522CC1`): nothing moves and no sight is made, and the bearer's regeneration of the spell, started at the act's head (`0x5225E0`–`0x5225F5`), runs on.
  **Seen** at a champion and a boss of the goblin warriors (76) and at an ogre (39): the act went from `0x5227C5` to `0x522CC1` in its frame, neither the bearer nor the target moved, no sight of the teleport showed, and the spell had 19.3 to 19.5 s of its 20 s to run 0.6 s after the order, then ran down (docs/re/evidence/sets.md, "Set 46's teleport at a champion, a boss and an ogre").
- What a refused order shows is the cast's alone, which comes before the act: the bearer's clip, the ring at his feet and the sound `MAGE_TELEPORT` 2023 at him (the cast `0x51E110`; docs/re/sound.md, "Spells and arts").
  **Seen**: 2023 played 0.2 s before the act, as at a teleport to a point of the ground, and nothing more of the bearer's or of the act's in the next 5 s (docs/re/evidence/sets.md, "Set 46's teleport at a champion, a boss and an ogre").
- The act's head adds the spell's time to every spell of the bearer, each held to its own time (docs/re/arts.md, "The regeneration"), so that his other spells wait as after any cast.
  **Seen**: the fireball (5) had 4.3 to 4.5 s of its 5 s to run 0.6 s after a refused order (docs/re/evidence/sets.md, "Set 46's teleport at a champion, a boss and an ogre").
- For an admitted creature the act gives the order to that creature, its `+0x10` the bearer's id and its target 0, and runs again as that creature's (`0x5227F9` to `0x522808`); the bearer does not move.
- That run reads the creature's level of the spell 1 (`0x580A10` at `0x5225DB`): its entry's level and bonus where it holds the spell, else `⌊level/5⌋ + 1` (docs/re/arts.md, "A creature's arts"); so `v₀` is `80 + 10·L` at most 200 of that `L`.
  **Seen**: two goblin warriors of level 5 holding no art (`L` 2, so at most 990 units, 18.4 cells), 6 cells from the bearer, landed 17 and 18 cells from him along the line, short of the 20.3 cells that the bearer's level 3 of the spell would give even without its bonus; he did not move (docs/re/evidence/sets.md, "Set 46's teleport at a champion, a boss and an ogre").
  It starts the creature's own regeneration of the spell (`0x582850`, `0x562470` on its stats), and its sights' clocks run at the creature's cast rate (its `+0x3E6` times 0.01).
- Its steps start at the bearer's place (`0x5228F0` to `0x522929`), along the line from the bearer to the order's point (`0x522868` to `0x522892`), for a caster above 16 whose order's `+0x10` is a player's hero.
  The order's point is the cell under the cursor near the creature (docs/re/arts.md, "The right button"); a caster that is no player is not stopped there (`0x522A7E`).
  So the creature lands on the last point, of at most `v₀` points 10 apart that pass `0x636A60`, on which it may stand (`0x636DB0` with its id): up to `10·(v₀ − 1)` from the bearer, whatever its own distance from him, so that one beyond that reach is drawn toward him.
- Its sights are the teleport's: 775 at the destination and 774 at the creature, following it, whose event 8 puts it there some 3.35 s over the rate after the act (docs/re/arts.md, "The Mage's other spells"); the run sets no action and plays no clip on the creature.
- The local player's triggers' message `0x45` goes out at each point only for a caster that is the local player (`0x5229B2`), never for such a creature.
- An order with no target or at a player's hero, or a bearer without the bit, teleports the bearer as ever.

**The damage's two numbers** (the handler's number of a blow, `0x5321AD` to `0x532571`; **confirmed** by code; not seen):

- Where the attacker holds a bit of `0x7C2` and the damage `x` is 10 or more, the handler sends two numbers in place of the one of docs/re/fight.md, "A strike's resolution": `⌊9x/10⌋` in `0xFFFFFF00`, yellow whoever is struck, then `⌊x/10⌋` in the colour of the first bit held in the order `0x2`, `0x40`, `0x80`, `0x100`, `0x200`, `0x400`, both at the struck creature's place.
- Below 10, or without the bits, the one number of that section.
- The second number's colours and the struck creature's overlay state (`+0x60`) that it sets with the timer 0.3 (`+0x68`) where that state is 0:

| Bit | Colour | Overlay state |
|---|---|---|
| `0x2` | `0xFF3030FF`, blue | 16 |
| `0x40` | `0xFFFF3030`, red | 17 |
| `0x80` | `0xFFF0F080`, pale yellow | 18 |
| `0x100` | `0xFF80FF80`, green | 21 |
| `0x200` | `0xFFF0F0F0`, near white | 20 |
| `0x400` | `0xFF808080`, grey | 19 |

- The overlay's draw (`0x44A9D0`, its table `0x44B1B8` indexed by the state) draws in each of the states 16 to 21 the model as ever (`0x44A8C0`), then again by `0x40CA20` in a texture of the state's own (**confirmed** by code; not seen).
  That second pass is the stone skin's (docs/re/effects.md, "The light strikes", the state 7): by the model's own coordinates scrolled by 0.05 a second, unlit, its depth tested and not written, added whole.
- The clock (`0x44A520`) counts each of the six down by the update's time and sets the state 0 once its timer is below 0, so that each look lasts 0.3 s, with no blink.
- The items the creature holds wear its state with it (docs/re/effects.md, "The overlay on what a creature holds").

| State | Its case | Texture | Its look (the converted texture, 128 × 128 texels but the noise's 256 × 256; **confirmed** by the data) |
|---|---|---|---|
| 16 | `0x44AC76` | `fx_multiTexBase02.TGA` | blue cells edged in bright cyan |
| 17 | `0x44AC42` | `fx_multiTexBase03.tga` | dark red cells edged in bright red |
| 18 | `0x44AC0E` | `fx_multiTexBase06.tga` | amber cells edged in bright yellow |
| 19 | `0x44AB72` | `fx_multiTexGlow01.tga`, the stone skin's | black cells edged in white |
| 20 | `0x44ABA6` | `fx_multiTexGlow02.tga` | grey blots on white |
| 21 | `0x44ABDA` | `Fx_Noise.tga` | a grey speckle of noise |

- So a blow of such a flag lights its struck creature for 0.3 s with a web of light added over its body, blue, red, yellow or white, or a pale wash; the green flag's (`0x100`, the state 21) is a grey speckle, not green.

**Set 43's 1015** (**confirmed** by code; **seen** where marked):

- At each recomputation of a Gladiator's stats (the type 2, `0x57B010` to `0x57B085`): with the bit and no effect 40 he takes `0x582D50(40, 0, 0, 1.5, 1015, …)`; without it, holding an effect 40, `0x582D50(40, 0, 0, 0, 1015, …)`, which sets that entry's seconds to 0 (`0x583636`).
- The adder's case 40 (`0x58353B` to `0x5836F7`), where he holds no effect 40 and the seconds are 1.0 or more, makes an object at his place (`0x5FBA40(type, +0x18, 0, 1, 0)`), its id the entry's whole value: 842 for the art 1015 (`0x5835B1`), else 835, or 836 for the art 32.
- It sends that 842 the FX event `0x42` with his id, the direction (2.5, 0, 0), the art 1015 at `+0x3C` and the bone 0: 1015's rings under him for 2.5 s (docs/re/effects.md, "The hit sparks").
- The effects' taker's case 40, as that entry runs out with the bit held, makes no new object for 1015 (`0x586FB4`), puts the 842 at his place (`0x5FCCB0`) and sends it the event `0x42` with the direction (2.5, 1.0, 0) (`0x5871A1` to `0x5872A0`).
  It leaves his effect 11 alone for 1015, sets the entry's seconds to 1.0 and answers 2 ("Set 32's spring" below).
- An 842 of the value 1015 that takes an event whose `+0x30` is 1.0 adds the event's `+0x2C` to its seconds (`0x78F192` to `0x78F1B7`): each renewal adds 2.5 s to the rings' time, while their clock runs on by 1 s.
  **Seen**: the sixth piece's recomputation made one 842 and the effect 40 of 1.5 s keyed by 1015, its whole value the 842's id; the taker renewed it every second, and the 842's seconds read 2.5, 5, 7.5 and on to 177.5 over 68 s (docs/re/evidence/sets.md, "Set 43's rings on a Gladiator").
- **Seen**: the rings are a pale blue and white disc of rings flat under him, pulsing outward, which follows him as he walks, at his place at every sample a tenth of a second apart (docs/re/evidence/sets.md, "Set 43's rings on a Gladiator").
- Without the bit the taker destroys the entry's object and sets his first effect 11's seconds to 0 ("Set 32's spring" below).
  **Seen**: taking the sixth piece off, the recomputation's `0x582D50(40, 0, 0, 0, 1015, …)` came in the same frame, the taker 0.12 s later, and the 842 and the effect 40 were gone within 0.35 s (docs/re/evidence/sets.md, "Set 43's rings on a Gladiator").
- The recomputation's case 40 (`0x57C481` to `0x57C522`) adds 1015's `[+0x50] + [+0x54]·L`, `0.5 + 0.2·L`, to `A`'s and `D`'s multipliers (`+0xE6`, `+0xEA`), `L` his level of 1015 (`0x580A10`) held from 1 to 100; `D`'s is then held at 0.01 or more (the float 0.01 at `0x890C08`).
  A hero who has not learnt 1015 holds no entry of it, whose bonus the items could raise (docs/re/arts.md, "A creature's arts"), so that `L` is then 1 whatever his items give.
  **Seen**: before 1015 was learnt the sixth piece raised `A`'s multiplier from 1 to 1.7 and `D`'s from 1.15 to 1.85 (`L` 1); with 1015 learnt at the level 1 and the items' bonus of 8 (`L` 9), to 3.3 and 3.45 (docs/re/evidence/sets.md, "Set 43's rings on a Gladiator").
- So the six pieces give a Gladiator 1015's bonus to `A` and `D` and its rings under him for as long as he wears them, whether he uses 1015 or not.
- The order's test refuses 1015 while an effect keyed by 1015 holds (`0x51D9F5` to `0x51DA7D`, `0x582B00`), the set's effect 40 among them.
  **Seen**: with the six pieces his order of 1015 on himself made nothing, neither an effect nor an object; with five it cast 1015, an 803 and then the effects 1 and 2 of 2.3, the effect 34 and an 842, for 44 s (docs/re/evidence/sets.md, "Set 43's rings on a Gladiator").
- A cast of 1015 made before the set is whole is not refused, and the set's effect 40 comes beside it with its own 842.
  **Seen**: the sixth piece put on while that cast held added the effect 40 and a second 842, and both bonuses counted, `A`'s multiplier 5.6 and `D`'s 5.75 (docs/re/evidence/sets.md, "Set 43's rings on a Gladiator").

**Set 55's form** (**confirmed** by code; **seen** where marked):

- At each update of the bearer's stats (`0x562730`, `0x563C29` to `0x563E95`), where it is not in the AI's state 11 and holds no effect keyed `0x4321`: an object 1014 (`FX_DEMONFORM`) at its place (`0x563CC2`), started by the FX event `0x8F` of the variant 3 and the seconds 1,000,000, and the effects of the form 1097 at its level of 1097 (`0x580A10`, 1 where it lacks it) for 1,000,000 s.
- They are the effect 3 of `([+0x60] + [+0x64]·L)·0.01` and the effect 1 of `([+0x68] + [+0x6C]·L)·0.01`, keyed by `0x4321`, and the effect 7 of `[+0x58] + [+0x5C]·L`, keyed by 1097, its whole value the object's id and its values' first word `0x1234`; a cast of 1097 gives the same and the effect 60 besides (docs/re/arts.md, "The Daemon's").
  **Seen**: the tenth piece's next update made one 1014 and gave the effects 3 and 1 of 0.35 and the effect 7 of 90 for 1,000,000 s, at her level 1 of 1097 and the items' bonus of 3 (`L` 4), and no effect 60 (docs/re/evidence/sets.md, "Set 55's form on a Daemon").
  Her `A` multiplier rose from 1.74 to 2.09 and her physical resistance by 90.
- **Seen**: the 1014 is the form 1097's look, a white crest of rays over her head and white ribbons winding about her (docs/re/evidence/sets.md, "Set 55's form on a Daemon"; docs/re/effects.md, "The Daemon's forms").
- The recomputation that clears the bit (`0x57C1B3` to `0x57C265`) looks for the effect keyed by 1097 whose values' first word is `0x1234` (`0x57C237`); where it finds one it takes off every effect keyed by 1097 and by `0x4321` (`0x5888F0`), which destroys the 1014 whose id that entry keeps.
  So taking a piece off ends the set's form at once, and a cast form, whose entry lacks that word, is left to run its time.
  **Seen**: emptying a slot of the ten took off the effects keyed by 1097 and `0x4321` in the same frame; the 1014 had its `+0x14` bit `0x10` within 0.15 s, and she showed plain (docs/re/evidence/sets.md, "Set 55's form on a Daemon").
  **Seen**: the piece put back gave the form again within a second, with a new 1014 (docs/re/evidence/sets.md, "Set 55's form on a Daemon").
- A form that she casts takes off the set's effects, and with them its 1014, at its first run, where each form's clip block goes on to the take-off of the keys 1100, 1099, 1098, 1097, 1094 and `0x4321` (`0x51C5F0` to `0x51C639`), and gives its own at its act (docs/re/arts.md, "The Daemon's").
  While its effects keyed by `0x4321` hold the set's form does not come back, and at the first update after they end it does.
  **Seen**: her cast of 1098 (`L` 4) took the set's effects and its 1014 off at the order, 2.3 s before its act gave its orange 1014, the effects 53 and 60 keyed by `0x4321` and the effect 8 of 90 keyed by 1098, for 48 s (docs/re/evidence/sets.md, "Set 55's form on a Daemon").
  **Seen**: the set's form was not given during the cast, and came back 0.2 s after the cast's effects ended, with a new 1014 (docs/re/evidence/sets.md, "Set 55's form on a Daemon").
- While the set's effect keyed by 1097 holds, `0x552370` gives her right button's 1097 as 1092, as for a cast form (docs/re/arts.md, "The right button"; not seen).
- So the ten pieces keep the Daemon in the form 1097 whenever she holds no other, from the update after the tenth piece until a piece comes off.

**The blows' fireball and bolts**, sets 61 and 64 (**confirmed** by code; **seen** where marked):

- Both are in the struck creature's handler of an event 5 that leaves it alive (`0x534FAB` on; docs/re/fight.md, "The struck creature's hit clip"), after M15's blocks, for a sender that is a creature holding the bit.
- The sender is the event's `+0x08`, which the part looks up (`0x5FE000`) and casts to `cCreature` (`0x53514F`–`0x53517B`); a sender that is no creature skips M15's blocks and these two.
- Nothing from `0x534FB8` to `0x535883` reads the strike's record, its weapon, the weapon's category, its kind or its second word, nor whether the strike did damage: every event 5 that a holder of the bit sends rolls.
- So his blows roll, those that miss or are parried among them, and so do his arts' strikes, his arrows, his objects' strikes and the ticks of the effects whose source he is.
- An object's strike names its caster (`+0x54`) as the sender: the fireball 778's event, built at `0x5AC09F`–`0x5AC0FD`, and the bolt 1159's, by `0x51CB00` at `0x5B0AB0` with a record of the type 1103 and the caster (`0x5B79A0`).
- An effect's tick names the entry's first source, else the bearer (the bleeding's at `0x5604F5`–`0x5605A2`; docs/re/fight.md, "The strikes' kinds").
- **Seen** with set 61 at a held goblin: 134 hits of 1103's bolts, 35 bursts of the set's own fireballs, 114 of the bearer's blows and 29 ticks of open wounds of her source each reached the set's roll with the bearer as the sender, the record telling which (docs/re/evidence/sets.md, "Set 61's roll at every kind of the bearer's hit").
  Each roll was drawn against 15, and each of the 35 that passed made a 778 in its hit's frame, 4 of them at blows that took nothing of the goblin's health.
- Each rolls `R(0, 99)` (`0x443B20(0, 99)`) of its own against `⌊15·D⌋` (the float 15.0 at `0x890948`), and acts where the roll is below it: `⌊15·D⌋` hits of 100.
- Both make their objects at the struck creature's place, its `+0x18`, which the handler keeps at `[esp+0x2C]` from the blow's start (`0x53207D`), and take its level `ℓ` (its stats' `+0x56`) for theirs: `max(1, ⌊ℓ/3⌋)`.
- Their FX events name the attacker as the caster, and the FX handler starts each system at his hand: the fireball's (the kind 1) at his bone 1, the left, the emperor's (`0x91`) at his bone 2, the right (docs/re/effects.md, "Their flight").
- Set 61 (`0x53533D` to `0x535555`): an object 778 (`FX_FIRESTRIKE`, `0x5FBA40(778, place, 0, 1, 0)`), started by the FX event of kind 1 with the attacker as its caster and the unit line from the attacker's position to the struck one's as its direction.
  The event carries a record of the spell 5 at that level and the damage's multipliers summed from the struck one's stats (`+0x96` to `+0xA2` with `+0xB6` to `+0xC2`).
  So a fireball of the spell 5 (docs/re/arts.md, "The Mage's spells") leaves the bearer's hand toward the creature he struck and bursts on it.
  **Seen**: six fireballs in some hundred blows at a goblin three cells off, each made in its blow's frame with the direction from the bearer to the goblin; each left the bearer's raised hand, flew to the goblin and burst on it (docs/re/evidence/sets.md, "Set 64's bolts and set 61's fireball at a held goblin").
  **Seen**: the fireball's hit (`0x5AC015`) came 0.235 to 0.385 s after its making, with its own strike on the goblin, its sender the bearer, in the same frame (docs/re/evidence/sets.md, "Set 64's bolts and set 61's fireball at a held goblin"; "Set 61's roll at every kind of the bearer's hit").
- So the set's fireball, bursting on a creature that it leaves alive, rolls the set again, and on `⌊15·D⌋` of 100 of its bursts makes another, which rolls in turn as it bursts: a chain that each roll may end.
  **Seen**: a bolt's hit made a fireball whose burst made a second, whose burst made a third, each burst some 0.27 s after its making, the third's roll ending it; a blow's fireball made one more, which ended it; 3 of 33 bursts' rolls passed (docs/re/evidence/sets.md, "Set 61's roll at every kind of the bearer's hit").
- Set 64 (`0x535560` to `0x535883`): `2n + 1` objects 1159 (`FX_EMPEROR`), each started by the FX event `0x91` with the attacker as its caster, `n` 1103's count at that level (`0x5537B0`), their damages 1103's at that level times the struck one's magic multiplier (`0x4D22B0`, 1.0 but for the Daemon's type).
- They are fanned as the Daemon's 1103 (docs/re/arts.md, "The Daemon's") about the line from the struck one's position to its place on the ground, its length `d` held from 50 to 300 (`0x5356F9`).
  For a creature on the ground that line is of length 0, and the normalise (`0x529660`) leaves it (0, 0, 0), so that every bolt's direction is nought.
  **Seen**: seven makings in 41 blows at a goblin three cells off, three bolts each, the length 0 and the direction (0, 0, 0) at each (docs/re/evidence/sets.md, "Set 64's bolts and set 61's fireball at a held goblin").
- So the bolts do not fly: each stays where the FX handler started it, at the bearer's right hand, and ends after its 1.14 s of rays and their 0.21 s, striking nothing (docs/re/effects.md, "The emperor (1159)").
  **Seen**: the bolts lived some 1.3 s about the bearer's place, the bolt's hit `0x5B097E` was never reached and nothing struck the goblin but the bearer's blows (docs/re/evidence/sets.md, "Set 64's bolts and set 61's fireball at a held goblin").
  **Seen**: the frames show a large white crackling ball of lightning at the bearer's right hand that follows the swing and is gone within the second and a half (docs/re/evidence/sets.md, "Set 64's bolts and set 61's fireball at a held goblin").
- A struck creature whose position stands off its ground place, a flyer, gives a line up or down, so that its bolts would fly upright from the hand (**hypothesis**, not seen).
- A bolt of the set's that struck a creature would send the event 5 with the bearer as its sender, as 1103's do, and so roll both sets again; whether any such bolt strikes is the hypothesis above.

No case of `0x571710` or any other code sets bits 4 and 8 of `+0x148` (`+0x4F0`), which the arts' regeneration reads (`0x562470`: taking an art's added time down to 0.8 of it, docs/re/arts.md, "The regeneration") (**confirmed** by code).
The only writes to `+0x148`/`+0x4F0` on the stats are the stats' maker `0x55E29E`, the recomputation's clearing `0x57978C`, the serialiser `0x586695`, `0x586878` and `0x586A1C`, and the cases' `or`s of the bits above (**seen** with set 27's six pieces, the word 0 at each art's start and its time whole, docs/re/arts.md, "The regeneration").
**Set 32's spring** (**confirmed** by code; **seen** where marked): the Mage's seventh piece gives no regeneration of its own, but holds the mana's spring's (the spell 31, `AUE`, docs/re/arts.md, "The Mage's spells"; its effect 11 of `(95 + 5·L)/100` to both regeneration speeds for `70 + 2·L` s, at most 180).

- At each recomputation of the local hero's stats, a Mage (type 3) of the creature's `+0x1FC` bit 8 (the value `0x8`) takes an effect 40 keyed by 31 for 1.5 s, its whole value and value 0 (`0x582D50(40, 0, 0, 1.5, 31, …)` at `0x57AF53`), where it holds none.
  The effects' adder's case 40 makes at him an 835 (`FX_MANAREGEN`, the spring's sight) of 7.5 s as it takes it anew (docs/re/effects.md, "The mana's spring and the regeneration"), the entry's whole value the 835's id (**seen**, docs/re/evidence/sets.md, "Set 32's spring on a Mage").
  At every recomputation the first effect 11 that he holds, whatever its source, has its seconds set to 10.0 (`0x57AF9B`), shortening any longer running spring to 10 s.
- That 835 gives him the spring as a cast's own object does: an effect 11 of the spring's value at his level of the spell, the items' bonus counted, for the spring's seconds, keyed by 31, without the cast's effect `0x22` (**seen**, docs/re/evidence/sets.md, "Set 32's spring on a Mage").
- Without the bit, a Mage holding the effect 40 takes `0x582D50(40, 0, 0, 0, 31, …)` (`0x57AFCC`) and his first effect 11's seconds are set to 0 (`0x57B009`): taking a piece off ends a running spring at once.
- The effect 40 keyed by 31 adds nothing to his stats: the recomputation's case 40 reads only the art 1015 with the set 43's bit (`0x57C481` to `0x57C522`, docs/re/arts.md, "The effects").
- The effects' taker's case 40 (`0x586EAF`), as an effect 40 runs out: where neither the bit 8 (set 32) nor the stats' `+0x148` bit `0x20000` (set 43) holds, the object whose id the entry keeps (its whole value) is taken out of the world and destroyed, and the first effect 11's seconds set to 0 (`0x586F37`); the taker answers 0 and the stats' update removes the entry (`0x562DEF`).
- Where one holds: an entry whose id names no object has its seconds set to 0 and is removed, the answer 0 (`0x58738A`).
  Where the object is not a live 835, 836 or 842 of the local player (another type or owner, or its `+0x14` bit `0x10`), an object 835 (836 for the art 32, the regeneration) is made at him and its id kept in the entry (`0x586F3F` to `0x587161`), but for the art 1015, for which nothing is made (`0x586FB4`).
  The object is then put at his place (`0x5FCCB0`) and sent the event `0x3A` (`0x3B` for the art 32) with his id (**hypothesis**: what keeps the sight going), or for the art 1015 the event `0x42` that adds 2.5 s to the rings' time (above, "Set 43's 1015").
  Then the first effect 11's seconds are set to 10.0 (`0x58736A`, but for 1015), the entry's own to 1.0 (`0x587378`), and the taker answers 2 (`0x587380`), by which the stats' update keeps the entry and recomputes nothing (`0x562DE9`); any other answer removes the entry, 1 also asking for a recomputation.
- So the whole set keeps the spring going for good, whatever the recomputations: the effect 40 runs out a second after each renewal and is renewed, and each renewal sets the first effect 11 back to 10 s.
- The order's test (`0x51D840`) refuses spell 31 (as the other arts of its list: 2, 17 to 22, 24, 25, 27, 28, 30 to 32, 37) while any effect keyed by 31 holds (`0x582B00`, the effects' art `+0x1C`; docs/re/arts.md, "The special weapon arts"), including the set's effects 40 and 11 (**confirmed** by code; **seen**, docs/re/evidence/sets.md, "Set 32's spring on a Mage").
- Completing set 32 while a cast spring holds leaves two effects 11 active — the cast's shortened to 10 s and renewed each second, and the set's 835's own effect 11 — both counted in his regeneration speeds (**seen**, docs/re/evidence/sets.md, "Set 32's spring on a Mage").
  When the cast's effect `0x22` expires, its removal swaps the list's last entry (the second effect 11) into its slot (`0x562E05` to `0x562E4A`), so the second becomes first and is renewed while the cast's expires 10 s later (**seen**, docs/re/evidence/sets.md, "Set 32's spring on a Mage").
- Thus the whole set gives the Mage the spring, its regeneration and its sight, for as long as he wears it, from the moment it is complete and whether he casts it or not, and a cast of it meanwhile does nothing (**seen**, docs/re/evidence/sets.md, "Set 32's spring on a Mage").
  A Mage who has not learnt spell 31 holds no art entry for items to raise, so `0x580A10` leaves the level at 0.
  Both the adder's case 40 (`0x58370E`–`0x58373F`) and the taker's renewal case 40 (`0x58703D`–`0x58705E`) clamp that level to `1..=100` before storing it in object 835's `+0xE4`, so object 835's action 6 (`0x5B5ADE`–`0x5B5B3F`) grants the spring at level 1 (`value = 1.00`, `72 s`).
  Not seen: a cast spring's effect 11 standing second in the list as the seventh piece is taken off, which the removal leaves to run out.

The creature's query handler (`0x55D260`) reads three bits more as answers: the query `0x4E` the bit `0x2`, which `0x5FCB70` (`0x5FCC0F`) asks of the local hero to send snow 100 on sector change (docs/re/weather.md), the query `0x4F` the bit `0x800` and the query `0x50` the bit `0x1000` (the table above).

**The holds turned by set 52** (**confirmed** by code).
The five askers of the query `0x4F` are all in the fight's specials (`0x4D4E50`, docs/re/ai.md, "The creatures' spells"), each where it orders a hold of the spell 25 (the flesh to stone) or 40 (the plant cage), and each asks it of the creature that the order is at, the fight's target (the order block's `+0x104` as the specials read it before they write the order).

| asker | mark (types) | spell | what a yes does |
|---|---|---|---|
| `0x4D53F9` | 1, the hold on the hero (`0x4D51ED`: the mummies 44, 64 to 66, the magic skeletons 48 and 80, the orc shaman 67) | 25 | turned (`0x4D540A` to `0x4D544E`) |
| `0x4D619C` | 8, the hold on the hero (`0x4D5F54`: the mark's casters but Anducar 182 and his demon 183) | 40 | turned (`0x4D61B1` to `0x4D61E8`, `0x4D5449`) |
| `0x4D7BD5` | `0x209` (`0x4D79E0`: the ice druid 141) | 40 | turned, its rolls by `0x443B20` (`0x4D7BE6` to `0x4D7C1D`) |
| `0x4DA6AF` | `0x218` (`0x4DA3CE`: the prince's guards) | 40 | turned (`0x4DA6C4` to `0x4DA6FB`, `0x4D5449`) |
| `0x4D3536` | 8, the chooser (`0x4D31C0`) where its choice is 40 | 40 | lost (below) |

- The order of the draws: the query first; the roll of three only where the target answers yes (in the chooser also only where the spell chosen is 40 and the target lives); the coin only where that roll gives 0.
  A target without the bit costs no `rand()`.
- The roll is `rand() % 3`, 0 turning the cast (the ice druid's `0x443B20(0, 2)`, the same `rand() % 3`).
- The coin is `rand() % 2` (`and 0x80000001`; the ice druid's `0x443B20(0, 1)`): an odd `rand()` makes the order's target (`+0x100`) the caster's own id (`+0xC`), an even one the id at the head of the hero's list of hostiles (`0xAD3CE0`), the creature hostile to the hero nearest him (docs/re/motions.md, "The fight stance").
- Nothing else of the order changes: the spell, its caster, the state 6, the deadline `+0x24D`, whom it fights after (`+0x110`) and the order's point, sector's word and floor (`+0x104` to `+0x114`), all written from the first target before the query, stay.
  The cast (`0x51E110`) runs `0x51D840(order, 1)` on the local client for both spells (`0x51E177`–`0x51E1C5`) and turns the caster to the kept point, the hero's place (`0x520352`, `0x4DBC10` or `0x44DD90`).
  In `0x51D840`, an NPC caster (`id > 16`) skips the hostility check `0x549000`, so self-targeting and allied-creature targeting pass `case 1` (`0x51DD38`–`0x51DE18`).
  That check still requires the target to exist, live (`0x549080`), stand on the caster's floor (`0x449930`), have LOS (`0x4FCC80`) or a path (`0x4F7710`), lack an effect keyed by the spell (`0x51DA71`, `0x582B00`), and pass the levels' test `target_eff ≤ 0.4·l + 5·L` (`0x51D905`–`0x51D9E3`).
  There `target_eff` is `⌊1.3 · target_level⌋` for a boss (`+0x1F4 & 0x80000`) else `target_level`, and `L` is `0x580A10`'s `⌊l/5⌋ + 1` scaled by `SpellFakBoss` (`1.4` at `0xAD56A0`) or `SpellFakChamp` (`1.2` at `0xAD56A4`).
  The levels' test always passes when the caster targets itself (common, champion or boss at every level `l ≥ 1`), and can refuse the hero's nearest hostile when its effective level exceeds `0.4·l + 5·L`.
  At the act (`0x522480`), both plant cage 40 (`0x52634B`) and flesh to stone 25 (`0x52494F`–`0x524A68`, which also refuses big types via `0x426CB0`) read the creature id at action block `+0x154` (copied from order `+0x100` at `0x51CFD0`) and apply the hold to that creature.
- The list empty: `0x547070` writes `[0xAD3CE0 + 8·i]` only when it finds a hostile and never zeroes `0xAD3CE0` when the count is 0, and hero save and load (`0x54B615`, `0x54BB5F`) keep `0xAD3CE0` as-is (docs/re/motions.md, "The fight stance").
  An empty scan therefore leaves 0 (before any hostile has been seen) or the stale id from the last non-empty scan.
  `0x51D840` `case 1` refuses 0 or any missing, dead, other-floor or unreachable creature (ending the cast without a hold), and accepts a stale living creature on the same floor with LOS or a path that passes the levels' and already-held tests.
  The list is seldom empty here: the hold's caster stands within 1,500 of the hero, and the look lists the hero's hostiles within its range of him, at most about 2,625 (docs/re/motions.md, "The fight stance"), the caster usually among them.
- In the chooser (`0x4D3524` to `0x4D3573`) the coin's write is lost: the chooser's end looks up its target again from `+0x104` (`0x4D38FB`), which the coin left alone, and writes the order's target, point, sector's word and floor from it (`0x4D3A8F` to `0x4D3B62`).
  The cage it chooses therefore goes at its first target whatever the coin gave, and the turn costs only its `rand()`s; the four other paths write their order before the query and leave the turn standing.
- The bit comes from the sets alone (above), so that the turned holds are those at a hero wearing set 52's six pieces (**hypothesis**: no creature but a hero wears a set).

The flags `+0x148` are cleared at the start of each recomputation for the local hero only; another player's are not (a network game's).

## 6. Where the text and the code disagree

- Thresholds: set 4 (skill 2 shown at 2, applied at 3), 6 (a3 shown at 3, applied at 4), 7 (effect 859 shown at 8, applied at 7), 50 (shown at 5, applied at 4), 53 (luck shown at 6, applied at 7), 54 (shown at 4, applied at 5), 18 and 21 (applied only at a count above their pieces: never).
- Values: the stun's sets (42: `+5` shown, `0.05·D` applied; 49 and 50: `+15%`, `0.15·D`; 64: `+9`, `0.9·D`), set 1 (fire vs kind 5: 50 % shown, 60 % applied), 3 (luck 25 % shown, 20 % applied), 12 and 13 (skills ⌊3·D⌋ shown, ⌊2·D⌋ applied), 51 (attack speed +⌊15·D⌋ shown, the pace × 1.15·D applied), and 60 (open wounds 9 % shown, 10 % applied).
  Also set 40 (health 4 %·D shown, ×1.04 applied), 39/41/44/45/47/49 (a 6 %·D damage of a kind shown, all damage × D applied), and sets 26 at 6 and 62 at 4 (M10: `+10%` and `+20%` `T1135` shown, `0.1·D` and `0.2·D` added to effect 867, 100× smaller; docs/re/fight.md, "The rare effects").
- Kinds: set 18 at 5 (skill 5 shown, skill 3 applied); set 54 (fire shown, poison applied); set 2 (a life leech shown, skill 10 raised); set 51 at 4 (attack speed shown, pace applied).
- Shown and applied nowhere: every life leech line (sets 2, 8, 9, 15, 17, 19, 21, 53, 57, 60; their reader's dead block, §4), set 3's T1143 at 6, 12's T1138, 14's and 43's all arts, 30's luck, 32's T1138, 45's T1138, and 59's T1138.
  Also set 40 at 4 (`TIERSCHRECK`, `0x2000`: `0x543E4D` tests the animal creature rather than the Wood Elf, never taking effect) and set 64 at 4 (`15% {T861}`: its bolts fan about a zero vector on the ground and strike nothing).
- Applied and shown nowhere: set 6's arts at 9, set 22's potion drop (M7, no text in the game), set 23 at 6 (M8 fiery steps: header only in `0x571710`, no string in `global.res`), and set 58 at 6 (`UI_SET_FLUCHT` key absent from `global.res`).
- Shown as a per cent or skill, applied otherwise: open wounds' `10·D` or `6·D` % (M15), applied as `(⌊10·D⌋ + 1)/101` or `(⌊6·D⌋ + 1)/101`; set 41 at 4's `⌊20·D⌋` % (M16), applied as `⌊20·D⌋` of 101; and the critical-hit sets' `%` (M3: 10 sets), applied as a value added to effect 859.
  Magic defence's `15·D` % or `10·D` % (M17), applied as `15·D` or `10·D` added to effect 858; exorcism's `15·D` % or `30·D` % (M20), applied as `0.15·D` or `0.3·D` added to effect 863; and wounds' `+10%` or `+20%` (M10: sets 26 at 6 and 62 at 4), applied as `0.1·D` or `0.2·D` added to effect 867.
  Set 42's night form at 6 (`0.4·D` more shown, `1.4·D` times as long applied), and sets 46 at 4 and 48 at 6 (shown as skill `+max(1, ⌊level/4⌋)` or `+max(1, ⌊level/3⌋)`, applied as level-scaled curves; set 48's text omits its ranged-weapon gate).

## 7. Not read

- Set 64's bolts at a struck flyer, whose line to its ground place is not nought (section 5, "The blows' fireball and bolts").
- Set 43's rings where their 842 ends by another way than the set's loss (a change of the world, a load): the taker makes none anew for 1015 while the entry's object is a dead one (section 5, "Set 43's 1015").
- Whether set 46's teleport, which starts the creature's regeneration of the spell 1, delays that creature's own spells (section 5, "Set 46's teleport").
- Whether the text's first line break shows an empty line over the first set in the set icon's list (not seen).
