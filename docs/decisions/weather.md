# Weather

The rain, the fog and the snow (docs/re/weather.md).

| Decision | Ours, against the original | Why | Kind | Issues |
|---|---|---|---|---|
| Daemon's charge lands with its blast's quake alone | The Daemon's charge 1091 shakes the screen by its blast's 30 as she lands (`poison_rings`), where the original's executor sends a quake of 45 as she lands (`0x519EF0`–`0x519F06`) and the blast 1168 that it makes in the same run sends its 30 at its first run, which sets the amplitude anew (docs/re/arts.md, "The Daemon's"; docs/re/weather.md, "`cEventWeather` and its kinds"). | The 45 stands a frame at most before the 30 replaces it, a jolt of 15 pixels against 10 that no eye tells apart. | simpler | #4690 |
| Fliers share the real-time clock with weather | Ambient fliers over the camera run on `Time<Real>` alongside the weather's timers (`weather::choose`, `opensacred_rules::weather::Weather::fliers`, `opensacred_rules::weather::Weather::rebase`), where the original's `0x625290` compares and sets the flier timer `0xAD77BC` against the game's clock `m_SimSec` (`0xCD7A60`), which pauses with the game (docs/re/weather.md, "The butterflies and the birds"). | Sharing one clock keeps weather and flier timing and save rebasing uniform, and fliers change ambient visuals and calls alone, never the play. | simpler | #6350 |
| Weather times span their range | A weather time is `shortest + (longest − shortest) · b / 255` and the snow goes on and off by its own flag, where the original's `/ b` nearly always gives the shortest, never ends for a byte of 0, and its snow never stops. | Both read as slips that no sector's entries ask for, and no rule of the play reads the weather; the maintainer's choice (#1083). | repair | #1083 |
