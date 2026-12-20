# Motions

The creatures' clips: which one plays and how one gives way to another (docs/re/motions.md).

| Decision | Ours, against the original | Why | Kind | Issues |
|---|---|---|---|---|
| Gaits' and stances' clips blended over 0.15 s | Every change between the clips of standing, the stance, walking, running and the Daemon's form blends over 0.15 s, the hero's and the NPCs' alike (`hero::run`, `npcs::walking::stance`, each module's `BLEND`), but the standing clip that a knock's stop lays on an NPC at once, as the original's stop does (`making::stop`, `0x54E778`), where the original's player blends a walk's or a run's start over 0.125 s and a standing clip's over 0.15 s (`0x593320`), and its mover, at each leg of a way whose gait's slot is neither the clip in play nor the one blending in, starts that slot's clip at once, with no blend (`0x4F695B`–`0x4F69A2`, `0x5930B0`): so the Daemon who walks as her form comes or goes jumps from one pose to the other at her next leg (docs/re/motions.md, "The Daemon's form"). | A pose that jumps between two clips shows as a jerk, which the original's own player avoids at every other change; the 0.025 s between its 0.125 and the game's 0.15 hardly shows. | better | #5113 |
