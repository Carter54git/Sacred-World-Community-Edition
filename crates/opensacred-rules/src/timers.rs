//! Whether a creature stands off the timer by where its sector lies from the hero's ([`stands`],
//! [`RUNS_TO`]): its own update stands, and the time away is lost (docs/re/movement.md, "The
//! active sectors").

/// How far from the hero, in world units, a creature that ticks outside the 3 × 3 sectors about
/// the hero's runs on before it takes itself off the timer (`0x53793C`, its `0x1AF4`).
pub const RUNS_TO: u16 = 6_900;

/// Whether a creature stands off the timer now, `stood` whether it stood so before:
/// - never while its sector is within the 3 × 3 about the hero's (`near`; `0x6261A0` puts that
///   sector's objects back on the timer);
/// - outside them, from the moment its sector leaves the 3 × 3 (`left`; `0x6262A0`), the moment
///   it is made there (`made`; `0x5FBB8A`), or once it is farther from the hero than [`RUNS_TO`]
///   by the rounded integer root of its offset `(dx, dz)` on the ground (`0x53793C`–`0x537AB7`,
///   by `0x4B2710`);
/// - else as it stood.
pub fn stands(stood: bool, near: bool, left: bool, made: bool, (dx, dz): (f32, f32)) -> bool {
    if near {
        return false;
    }
    let root = f64::from(dx).hypot(f64::from(dz)).round();
    stood || left || made || root > f64::from(RUNS_TO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_creature_stands_as_its_sector_leaves_or_it_is_made_or_runs_far_and_runs_within_the_3_by_3()
    {
        // docs/re/movement.md, "The active sectors".
        let near = (100.0, 100.0);
        // Within the 3 × 3 it runs, whatever came before.
        assert!(!stands(true, true, true, true, (9_000.0, 0.0)));
        // Outside, its sector's leave, its making, or the hero beyond 6,900 stand it.
        assert!(stands(false, false, true, false, near));
        assert!(stands(false, false, false, true, near));
        assert!(stands(false, false, false, false, (6_901.0, 0.0)));
        assert!(stands(false, false, false, false, (0.0, -6_901.0)));
        assert!(stands(false, false, false, false, (4_880.0, 4_880.0)));
        // Rounded integer root (`0x4B2710`): sqrt(4879² + 4880²) = 6900.655 -> 6901 stands;
        // sqrt(4879² + 4879²) = 6899.948 -> 6900 and 6900.4 -> 6900 run on; 6900.9 -> 6901 stands.
        assert!(stands(false, false, false, false, (4_879.0, 4_880.0)));
        assert!(!stands(false, false, false, false, (4_879.0, 4_879.0)));
        assert!(stands(false, false, false, false, (6_900.9, 0.0)));
        assert!(!stands(false, false, false, false, (6_900.4, 0.0)));
        // At 6,900 by the rounded root it runs on, and one that stood stands on.
        assert!(!stands(false, false, false, false, (6_900.0, 0.0)));
        assert!(!stands(false, false, false, false, (4_870.0, 4_870.0)));
        assert!(!stands(false, false, false, false, near));
        assert!(stands(true, false, false, false, near));
    }
}
