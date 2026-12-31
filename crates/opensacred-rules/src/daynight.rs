//! Day and night (docs/re/daynight.md): the game's clock, its phases, the night's darkness level,
//! and the clock's day/night rates. [`Clock`] advances the seconds of the day
//! (docs/decisions/saves.md, "Calendar date omitted from clock and saves"), [`phase`] and
//! [`level`] classify each minute (`0x41A4F0`, `0x41C2D0`; docs/decisions/drawing.md, "Night
//! level and hero light radius in floats"), [`parse_time`] reads `HH:MM`, and [`Rates`] selects
//! the day or night speed multiplier (`0x4176C0`).

use std::ops::Range;

/// Seconds of the day that a second of the frames' time adds (the clock's `+0x0C`).
pub const SPEED: f64 = 24.0;
/// Seconds in one game day.
pub const DAY_SECONDS: f64 = 86_400.0;
/// The renderer's times, in minutes of the day: the dawn's start, the day's, the dusk's, and
/// the night's (`0x41A4F0`).
pub const DAWN: f64 = 200.0;
pub const DAY: f64 = 320.0;
pub const DUSK: f64 = 1220.0;
pub const NIGHT: f64 = 1340.0;
/// The night's level per minute of the dusk and of the dawn (255 over 120 minutes, `0x41C2D0`).
const PER_MINUTE: f64 = 2.125;
/// The day's hours of the clock's rates, from 07:00 to 19:59, in minutes (`0x4176C0`).
const DAYS_RATE: Range<f64> = 420.0..1200.0;
/// The lit torches' types, `TORCH_SMALL_ON` and `TORCH_LARGE_ON` (`0x1600`, `0x1601`, `0x54A7B0`;
/// docs/re/daynight.md, "The light").
pub const TORCHES: [u32; 2] = [0x1600, 0x1601];
/// The multiplier that holding a lit torch applies to the hero's light radius outdoors at night
/// and in dungeons (`0x54A7B0`, `r + (r >> 1)` and `200 -> 300`; docs/re/daynight.md, "The
/// light").
pub const TORCH_LIGHT_FACTOR: f32 = 1.5;

/// Whether `item` is a lit torch ([`TORCHES`]).
pub fn is_lit_torch(item: u32) -> bool {
    TORCHES.contains(&item)
}

/// The percentage by which holding a lit torch increases hero light radius at night and in
/// dungeons (`(TORCH_LIGHT_FACTOR - 1) * 100`, `50%`).
pub fn torch_light_bonus_percent() -> f64 {
    (f64::from(TORCH_LIGHT_FACTOR) - 1.0) * 100.0
}

/// The phase of the day, as the renderer tells the sound manager (`+0xA34`: 0 to 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Day,
    Dusk,
    Night,
    Dawn,
}

/// The game's clock: the seconds of the day (docs/decisions/saves.md, "Calendar date omitted from
/// clock and saves").
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Clock {
    seconds: f64,
}

impl Clock {
    /// A clock at `hours:minutes`.
    pub fn at(hours: u32, minutes: u32) -> Self {
        Self {
            seconds: (f64::from(hours) * 3600.0 + f64::from(minutes) * 60.0)
                .rem_euclid(DAY_SECONDS),
        }
    }

    /// The minutes of the day, whole, as the original counts them (`hours · 60 + minutes`).
    pub fn minutes(&self) -> f64 {
        (self.seconds / 60.0).floor()
    }

    /// The minute of the day, 0 to 1439 (`minutes`).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the minutes of a day are whole, from 0 to 1439"
    )]
    pub fn minute(&self) -> u16 {
        self.minutes() as u16
    }

    /// The renderer's wind at this minute, in the models' frame (`0x41A4F0`,
    /// [`crate::particles::renderer_wind`]), which the particle systems that copy it drift by.
    pub fn wind(&self) -> [f32; 3] {
        crate::particles::renderer_wind(self.minute())
    }

    /// The current [`Phase`] of the day.
    pub fn phase(&self) -> Phase {
        phase(self.minutes())
    }

    /// Whether the clock stands in the day (`0x41BA60`: strictly between [`DAY`] and [`DUSK`] in
    /// whole minutes).
    pub fn is_day(&self) -> bool {
        self.phase() == Phase::Day
    }

    /// Advances the clock by a frame's time of `seconds` at [`SPEED`].
    pub fn advance(&mut self, seconds: f64) {
        self.seconds = (self.seconds + seconds * SPEED).rem_euclid(DAY_SECONDS);
    }
}

impl Default for Clock {
    /// 08:00, the original's start.
    fn default() -> Self {
        Self::at(8, 0)
    }
}

/// The phase at a minute of the day (`0x41A4F0`).
pub fn phase(minutes: f64) -> Phase {
    if DAY < minutes && minutes < DUSK {
        Phase::Day
    } else if (DUSK..=NIGHT).contains(&minutes) {
        Phase::Dusk
    } else if !(DAWN..=NIGHT).contains(&minutes) {
        Phase::Night
    } else {
        Phase::Dawn
    }
}

/// The night's level at a minute of the day, 0 to 255 in floats (`0x41C2D0`;
/// docs/decisions/drawing.md, "Night level and hero light radius in floats").
pub fn level(minutes: f64) -> f64 {
    match phase(minutes) {
        Phase::Day => 0.0,
        Phase::Dusk => (minutes - DUSK) * PER_MINUTE,
        Phase::Night => 255.0,
        Phase::Dawn => (DAY - minutes) * PER_MINUTE,
    }
}

/// Parses `HH:MM` into a [`Clock`].
pub fn parse_time(text: &str) -> Result<Clock, String> {
    let (h, m) = text.split_once(':').ok_or("expected HH:MM")?;
    let number = |s: &str| s.trim().parse::<u32>().map_err(|e| format!("{s}: {e}"));
    let (hours, minutes) = (number(h)?, number(m)?);
    if hours > 23 || minutes > 59 {
        return Err(format!("{text}: not a time of day"));
    }
    Ok(Clock::at(hours, minutes))
}

/// The clock's rates of the day, from 07:00 to 19:59, and of the night, the rest (`+0x10`,
/// `+0x14`), which the local hero's items' effects 851 and 850 slow at each recomputation of its
/// stats ([`crate::fight::clock_rates`], docs/re/daynight.md, "The clock", #3496); 1.0 each
/// without them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rates(pub [f32; 2]);

impl Default for Rates {
    fn default() -> Self {
        Self([1.0; 2])
    }
}

impl Rates {
    /// The rate at the minute `minutes` of the day (`0x4176C0`): the day's from 07:00 to 19:59,
    /// else the night's.
    pub fn at(&self, minutes: f64) -> f32 {
        if DAYS_RATE.contains(&minutes) {
            self.0[0]
        } else {
            self.0[1]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_and_level_follow_exact_renderer_boundaries() {
        assert_eq!(phase(199.0), Phase::Night);
        assert_eq!(phase(200.0), Phase::Dawn);
        assert_eq!(phase(320.0), Phase::Dawn);
        assert_eq!(phase(321.0), Phase::Day);
        assert_eq!(phase(1219.0), Phase::Day);
        assert_eq!(phase(1220.0), Phase::Dusk);
        assert_eq!(phase(1340.0), Phase::Dusk);
        assert_eq!(phase(1341.0), Phase::Night);

        assert_eq!(level(0.0), 255.0);
        assert_eq!(level(200.0), 255.0);
        assert_eq!(level(260.0), 127.5);
        assert_eq!(level(320.0), 0.0);
        assert_eq!(level(720.0), 0.0);
        assert_eq!(level(1220.0), 0.0);
        assert_eq!(level(1280.0), 127.5);
        assert_eq!(level(1340.0), 255.0);
    }

    #[test]
    fn clock_defaults_wraps_advances_and_reports_minute_day_and_wind() {
        let mut clock = Clock::default();
        assert_eq!(clock.minutes(), 480.0);
        assert_eq!(clock.minute(), 480);
        assert!(clock.is_day());
        assert_eq!(clock.wind(), crate::particles::renderer_wind(480));

        // 2.5 real seconds * 24 = 60 game seconds = +1 minute; 1.25 real seconds = +30s floors.
        clock.advance(1.25);
        assert_eq!(clock.minutes(), 480.0);
        clock.advance(1.25);
        assert_eq!(clock.minutes(), 481.0);

        // Full day wrap (3600 real seconds = 86400 game seconds).
        let mut full = Clock::default();
        full.advance(1800.0);
        assert_eq!(full.minutes(), 480.0 + 720.0);
        full.advance(1800.0);
        assert_eq!(full.minutes(), 480.0);

        // Wrap past 24 hours in `Clock::at`.
        assert_eq!(Clock::at(25, 30), Clock::at(1, 30));
        assert_eq!(Clock::at(23, 59).minute(), 1439);
        assert_eq!(Clock::at(22, 30).phase(), Phase::Night);
        assert!(!Clock::at(5, 20).is_day());
        assert!(Clock::at(5, 21).is_day());
        assert!(Clock::at(20, 19).is_day());
        assert!(!Clock::at(20, 20).is_day());
    }

    #[test]
    fn parse_time_checks_format_and_bounds() {
        assert_eq!(parse_time("00:00"), Ok(Clock::at(0, 0)));
        assert_eq!(parse_time("23:59"), Ok(Clock::at(23, 59)));
        assert_eq!(parse_time(" 08 : 30 "), Ok(Clock::at(8, 30)));
        assert!(parse_time("24:00").is_err());
        assert!(parse_time("23:60").is_err());
        assert!(parse_time("12").is_err());
        assert!(parse_time("aa:00").is_err());
        assert!(parse_time("12:bb").is_err());
    }

    #[test]
    fn rates_select_day_from_0700_through_1959_and_night_otherwise() {
        assert_eq!(Rates::default(), Rates([1.0, 1.0]));
        let rates = Rates([0.5, 0.25]);
        assert_eq!(rates.at(419.0), 0.25);
        assert_eq!(rates.at(420.0), 0.5);
        assert_eq!(rates.at(1199.0), 0.5);
        assert_eq!(rates.at(1200.0), 0.25);
    }

    #[test]
    fn lit_torches_match_small_and_large_types_and_report_fifty_percent_light_bonus() {
        assert!(is_lit_torch(0x1600));
        assert!(is_lit_torch(0x1601));
        assert!(!is_lit_torch(0x15FF));
        assert!(!is_lit_torch(0x1602));
        assert!(!is_lit_torch(0));
        assert_eq!(torch_light_bonus_percent(), 50.0);
    }
}
