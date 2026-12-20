# Horses

The heroes' horses (docs/re/horses.md).

| Decision | Ours, against the original | Why | Kind | Issues |
|---|---|---|---|---|
| The old horse's bridle thrown by its own slot | When a hero takes a second horse, the horse let go throws its bridle on the ground wherever it wears one, whatever the hero wears (`riding::own`). The original throws it only where the hero's own slot 0 holds an item (docs/re/horses.md, "The types and the links"), so that a bareheaded Gladiator, Wood Elf, Dark Elf or Daemon leaves the bridle on the horse let go, while the Seraphim, the Battle Mage, the Vampiress by day and the Dwarf, whose slot 0 is never bare, and every helmeted hero always throw it. | The test of the owner's slot 0 where the horse's own was meant looks like a defect, and it makes a bridle's fate hang on the hero's helmet; the maintainer's choice (#5091). | `repair` | #5091 |
