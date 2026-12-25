//! Quick-travel waypoint portals (docs/re/netscript.md, "Quick-travel portals (`Teleporter`,
//! `EE_USEPORTAL`)"; docs/re/menus.md, "Portal selection (modes 5 and 6)"): the 13 Ancaria
//! ([`ANCARIA`]) and 7 Underworld ([`UNDERWORLD`]) waypoint portals, `Teleporter` (record 130)
//! bitmask unlocking ([`unlock_bit`]) and dialog mode choice ([`mode_for`]), single-player mask
//! filtering ([`single_player_mask`], [`unlocked`]), and `EE_USEPORTAL` destination lookup
//! ([`destination`]).

use crate::Cell;

/// Bitmask clearing the multiplayer-only portal bits 13, 27, and 31 in single-player mode
/// (`cUI_BusyDlg::receiveEvent`, `0x721380`).
pub const SINGLE_PLAYER_MASK: u32 = 0x77FF_DFFF;

/// First portal index belonging to the Underworld portal menu (`cInterpretSQW::Teleporter`,
/// `0x4AE040`).
pub const UNDERWORLD_FIRST: i32 = 14;

/// Destination cell of multiplayer island portal ids 13 and 27 (`UI_PORTAL_ISLE`, `0x618090`).
pub const ISLE_DESTINATION: Cell = (3251, 2857);

/// Portal selection dialog mode (`DEFAULT_BUSYDLG` modes 5 and 6, `0x4AE040`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Ancaria campaign portals (`0..=12`, mode 5).
    Ancaria,
    /// Underworld campaign portals (`14..=20`, mode 6).
    Underworld,
}

/// Static definition of one single-player waypoint portal (`0x618090`, `0x721B10`, `StartCode.bin`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Portal {
    /// Portal bit index in the hero's `+0x578` bitmask and `EE_USEPORTAL` parameter.
    pub id: u8,
    /// `global.res` text key displayed in `DEFAULT_BUSYDLG`.
    pub key: &'static str,
    /// Ground cell of the `Wegpunkte_*` base trigger and `FX_STARGATE` / `FX_STARGATE_UW` object.
    pub trigger: Cell,
    /// Ground arrival cell used by `EE_USEPORTAL` (`0x618090`) and `UI_WND_MEGAMAP` (`0x6C92C0`).
    pub destination: Cell,
}

/// The 13 Ancaria single-player waypoint portals (`0..=12`, `0x618090`, `0x17EA420`).
pub const ANCARIA: [Portal; 13] = [
    Portal {
        id: 0,
        key: "UI_PORTAL_SCHOENBLICK",
        trigger: (3355, 2457),
        destination: (3357, 2459),
    },
    Portal {
        id: 1,
        key: "UI_PORTAL_KERNLAND",
        trigger: (2642, 3057),
        destination: (2642, 3057),
    },
    Portal {
        id: 2,
        key: "UI_PORTAL_NGRENZEN",
        trigger: (1343, 2239),
        destination: (1343, 2239),
    },
    Portal {
        id: 3,
        key: "UI_PORTAL_LINDWURM",
        trigger: (2383, 4160),
        destination: (2383, 4160),
    },
    Portal {
        id: 4,
        key: "UI_PORTAL_WWALDER",
        trigger: (1393, 2832),
        destination: (1393, 2832),
    },
    Portal {
        id: 5,
        key: "UI_PORTAL_WKERNLAND",
        trigger: (1860, 3496),
        destination: (1860, 3496),
    },
    Portal {
        id: 6,
        key: "UI_PORTAL_CAPITAL_ORC",
        trigger: (3500, 3590),
        destination: (3500, 3590),
    },
    Portal {
        id: 7,
        key: "UI_PORTAL_CAPITAL_KING",
        trigger: (2455, 2010),
        destination: (2455, 2010),
    },
    Portal {
        id: 8,
        key: "UI_PORTAL_SERAKLOSTER",
        trigger: (1395, 1508),
        destination: (1395, 1508),
    },
    Portal {
        id: 9,
        key: "UI_PORTAL_OKERNLAND",
        trigger: (3132, 2220),
        destination: (3132, 2220),
    },
    Portal {
        id: 10,
        key: "UI_PORTAL_OMOOR",
        trigger: (3291, 1397),
        destination: (3291, 1397),
    },
    Portal {
        id: 11,
        key: "UI_PORTAL_MAGIERENKLAVE",
        trigger: (4062, 2508),
        destination: (4062, 2508),
    },
    Portal {
        id: 12,
        key: "UI_PORTAL_SHADDARNUR",
        trigger: (4625, 2488),
        destination: (4625, 2489),
    },
];

/// The 7 Underworld single-player waypoint portals (`14..=20`, `0x618090`, `0x17EA458`).
pub const UNDERWORLD: [Portal; 7] = [
    Portal {
        id: 14,
        key: "UI_PORTAL_UW_01",
        trigger: (1778, 1463),
        destination: (1778, 1463),
    },
    Portal {
        id: 15,
        key: "UI_PORTAL_UW_02",
        trigger: (1027, 996),
        destination: (1027, 996),
    },
    Portal {
        id: 16,
        key: "UI_PORTAL_UW_03",
        trigger: (578, 904),
        destination: (578, 904),
    },
    Portal {
        id: 17,
        key: "UI_PORTAL_UW_04",
        trigger: (3188, 4537),
        destination: (3188, 4537),
    },
    Portal {
        id: 18,
        key: "UI_PORTAL_UW_05",
        trigger: (2098, 552),
        destination: (2098, 552),
    },
    Portal {
        id: 19,
        key: "UI_PORTAL_UW_06",
        trigger: (1234, 263),
        destination: (1234, 263),
    },
    Portal {
        id: 20,
        key: "UI_PORTAL_UW_07",
        trigger: (142, 2257),
        destination: (142, 2257),
    },
];

/// Every single-player waypoint portal (13 Ancaria followed by 7 Underworld).
pub fn all() -> impl Iterator<Item = &'static Portal> {
    ANCARIA.iter().chain(&UNDERWORLD)
}

/// The portal rows shown in `DEFAULT_BUSYDLG` for `mode` in single-player play (`0x721B10`).
pub fn rows(mode: Mode) -> &'static [Portal] {
    match mode {
        Mode::Ancaria => &ANCARIA,
        Mode::Underworld => &UNDERWORLD,
    }
}

/// Bitmask bit set by a `Teleporter` `0x0B` index (`1u << (idx & 0x1F)`, `0x4AE040`, `0x55D0C0`).
pub fn unlock_bit(idx: i32) -> u32 {
    1_u32 << idx.rem_euclid(32)
}

/// Dialog mode opened by a `Teleporter` record whose last `0x0B` index is `idx`, or `None` when
/// `idx < 0` (`0x4AE040`).
pub fn mode_for(idx: i32) -> Option<Mode> {
    if idx < 0 {
        None
    } else if idx < UNDERWORLD_FIRST {
        Some(Mode::Ancaria)
    } else {
        Some(Mode::Underworld)
    }
}

/// Filters `mask` for single-player mode, clearing multiplayer-only bits (`0x721380`).
pub fn single_player_mask(mask: u32) -> u32 {
    mask & SINGLE_PLAYER_MASK
}

/// Whether portal `id` is unlocked in `mask` for single-player mode (`0x721380`).
pub fn unlocked(mask: u32, id: u8) -> bool {
    id < 32 && (single_player_mask(mask) & (1_u32 << id)) != 0
}

/// Ground arrival cell for `EE_USEPORTAL` portal `id`, or `None` for unassigned ids (`0x618090`).
pub fn destination(id: u8) -> Option<Cell> {
    if id == 13 || id == 27 {
        return Some(ISLE_DESTINATION);
    }
    all()
        .find(|portal| portal.id == id)
        .map(|portal| portal.destination)
}

/// Single-player portal whose `Wegpunkte_*` trigger and stargate stand at `cell`, if any.
pub fn at_trigger(cell: Cell) -> Option<&'static Portal> {
    all().find(|portal| portal.trigger == cell)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlock_bit_masks_index_mod_32() {
        assert_eq!(unlock_bit(0), 1);
        assert_eq!(unlock_bit(12), 1 << 12);
        assert_eq!(unlock_bit(14), 1 << 14);
        assert_eq!(unlock_bit(20), 1 << 20);
        assert_eq!(unlock_bit(31), 1 << 31);
        assert_eq!(unlock_bit(32), 1);
        assert_eq!(unlock_bit(-1), 1 << 31);
        assert_eq!(unlock_bit(-32), 1);
    }

    #[test]
    fn mode_for_splits_negative_ancaria_and_underworld() {
        assert_eq!(mode_for(-1), None);
        assert_eq!(mode_for(-100), None);
        assert_eq!(mode_for(0), Some(Mode::Ancaria));
        assert_eq!(mode_for(12), Some(Mode::Ancaria));
        assert_eq!(mode_for(13), Some(Mode::Ancaria));
        assert_eq!(mode_for(14), Some(Mode::Underworld));
        assert_eq!(mode_for(20), Some(Mode::Underworld));
    }

    #[test]
    fn single_player_mask_clears_multiplayer_bits() {
        assert_eq!(single_player_mask(u32::MAX), SINGLE_PLAYER_MASK);
        assert!(!unlocked(u32::MAX, 13));
        assert!(!unlocked(u32::MAX, 27));
        assert!(!unlocked(u32::MAX, 31));
        assert!(!unlocked(u32::MAX, 32));
        assert!(unlocked(1 << 0, 0));
        assert!(!unlocked(1 << 0, 1));
        assert!(unlocked(1 << 12, 12));
        assert!(unlocked(1 << 14, 14));
        assert!(unlocked(1 << 20, 20));
    }

    #[test]
    fn tables_and_lookups_match_all_20_portals_and_isles() {
        assert_eq!(rows(Mode::Ancaria).len(), 13);
        assert_eq!(rows(Mode::Underworld).len(), 7);
        assert_eq!(all().count(), 20);

        for (i, portal) in ANCARIA.iter().enumerate() {
            assert_eq!(usize::from(portal.id), i);
            assert_eq!(destination(portal.id), Some(portal.destination));
            assert_eq!(at_trigger(portal.trigger), Some(portal));
        }
        for (i, portal) in UNDERWORLD.iter().enumerate() {
            assert_eq!(usize::from(portal.id), 14 + i);
            assert_eq!(destination(portal.id), Some(portal.destination));
            assert_eq!(at_trigger(portal.trigger), Some(portal));
        }
        assert_eq!(destination(0), Some((3357, 2459)));
        assert_eq!(destination(12), Some((4625, 2489)));
        assert_eq!(destination(13), Some((3251, 2857)));
        assert_eq!(destination(27), Some((3251, 2857)));
        assert_eq!(destination(14), Some((1778, 1463)));
        assert_eq!(destination(20), Some((142, 2257)));
        for id in 21..=26 {
            assert_eq!(destination(id), None);
        }
        assert_eq!(destination(28), None);
        assert_eq!(at_trigger((3355, 2457)).map(|p| p.id), Some(0));
        assert_eq!(at_trigger((4625, 2488)).map(|p| p.id), Some(12));
        assert_eq!(at_trigger((1778, 1463)).map(|p| p.id), Some(14));
        assert_eq!(at_trigger((0, 0)), None);
    }
}
