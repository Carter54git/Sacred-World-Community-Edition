//! The clips that the arts play (docs/re/arts.md, "The arts' clips"): what an art of each style
//! plays and at what rate ([`action`], [`ArtAction`]), its hit points ([`hit_points`]), the blends
//! of its clip and of the stance after it ([`clip_blend`], [`stance_blend`]), the end after the
//! stance ([`ends_after_stance`]), and the hit clips of the creatures it strikes
//! ([`hit_clip_weight`]).

use super::*;

/// The clip of an art's action (`0x593320` from the executors): a motion slot of the creature's
/// model, or one of its attack's clips (the action 4, `0x5467A0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtClip {
    Slot(u16),
    Attack,
}

/// What a creature's art plays: its clip, and the rate it plays at as a factor of its attack's
/// clip speed (the attack speed over 100, `0x584FE0`), or, `fixed`, the rate itself (the kicks',
/// the Dwarf's and the Daemon's), or, `cast` too, a factor of its casts' rate ([`cast_rate`]; the
/// spells' and the Dwarf's guns'), the slot it falls back to where the model lacks the clip's
/// (the Dwarf's), and the blend its executor gives the player (`0x593320`), which
/// [`clip_blend`] makes seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArtAction {
    /// The clip it plays.
    pub clip: ArtClip,
    /// The factor of its clip's rate.
    pub rate: f32,
    /// Whether that factor is not of the attack's clip speed.
    pub fixed: bool,
    /// Whether that factor is of the casts' rate.
    pub cast: bool,
    /// The slot it plays where the model lacks the clip's.
    pub fallback: Option<u16>,
    /// The blend its executor gives the clip.
    pub blend: f32,
}

/// The Seraphim's `Attacke`'s rate with a weapon of the classes it plays the slot 211 for
/// (`0x891080`).
pub(super) const SERAPHIMS_ATTACKE: f32 = 0.73;

/// What the art of `style` of a creature of type `kind` plays, holding what is of `class`
/// (`motions::class`, `0x546F80`), on foot (the Gladiator's `0x4FF0B0`, the Seraphim's
/// `0x5038F0`, the Dark Elf's `0x506770`, the Wood Elf's `0x50AC00`, the Vampiress's
/// `0x50E6C0`, the Dwarf's `0x514790`, the Daemon's `0x5192E0`; docs/re/arts.md, "The arts'
/// clips" and "The other classes' clips"), and the generic `Attacke` 1002 and `Hardhit`
/// 1001 of the type 3's `0x50CD10`: none with a bow or a crossbow (the classes 7 and 12, whose
/// arts are shots, not here), nor for the Daemon's `Rundum` (she has none; the second table holds
/// no 1090) or the generic `Rundum` 1000 (no hero class and no creature special orders it;
/// [`style`] gives `None` for 1000). The Vampiress by night (7) plays her claws' column
/// (**hypothesis**: her night form is the one of the flag `+0x14` bit `0x2000`).
pub fn action(kind: u32, style: Style, class: u8) -> Option<ArtAction> {
    // A spell's clip is its slot's whatever the class and the hand, at the rate of the casts'
    // speed (`0x51E110`).
    if let Style::Cast(slot) = style {
        // At the blend 0.2, on foot and from the saddle (`0x521BD2` to `0x521C0F`).
        return Some(ArtAction {
            fixed: true,
            cast: true,
            blend: RIDER_BLEND,
            ..slot_of(slot)
        });
    }
    if matches!(class, 7 | 12) {
        return None;
    }
    let slot = slot_of;
    let kick = |slot| ArtAction {
        fixed: true,
        ..slot_of(slot)
    };
    // The Dwarf's and the Daemon's play at the rate 1.0, the Dwarf's falling back to `back`.
    let plain = |slot| ArtAction {
        fixed: true,
        ..slot_of(slot)
    };
    let dwarfs = |slot, back| ArtAction {
        fallback: Some(back),
        ..plain(slot)
    };
    let attack = ArtAction {
        clip: ArtClip::Attack,
        ..slot_of(0)
    };
    // The Wood Elf's `Attacke`, `Hardhit` and `Rundum` at the blend 0.25 (`0x50C232` to
    // `0x50C4D5`).
    let elfs = |slot| ArtAction {
        blend: WOOD_ELFS_BLEND,
        ..slot_of(slot)
    };
    match (kind, style) {
        (1, Style::Attacke) => Some(match class {
            2 => slot(212),
            4 => slot(214),
            8 => slot(216),
            _ => ArtAction {
                rate: SERAPHIMS_ATTACKE,
                ..slot(211)
            },
        }),
        (1, Style::Rundum) => Some(slot(153)),
        (1, Style::Hardhit) => Some(attack),
        (1, Style::Kick) => Some(kick(81)),
        (2, Style::Kick) => Some(kick(148)),
        // The other classes' kicks (docs/re/arts.md, "The other classes' clips"): the
        // Dark Elf's 1068 its 144, the Wood Elf's 1064 and the generic 1009 147 with a weapon of
        // the classes 2 and 3, else 146, the Vampiress's 1076 and 1041 151.
        (4, Style::Kick) => Some(kick(144)),
        (3 | 5, Style::Kick) => Some(kick(if matches!(class, 2 | 3) { 147 } else { 146 })),
        (6 | 7, Style::Kick) => Some(kick(151)),
        (2, Style::Attacke) => Some(slot(match class {
            0 => 210,
            2 => 212,
            3 => 213,
            8 => 216,
            _ => 211,
        })),
        (2, Style::Rundum) => Some(slot(match class {
            2 => 221,
            3 => 222,
            _ => 220,
        })),
        (2, Style::Hardhit) => Some(slot(match class {
            0 => 201,
            2 => 203,
            3 => 204,
            8 => 207,
            _ => 202,
        })),
        // The hurled weapon 1013 the slot 147 at the blend 0.5 and the rate 1.0 (`0x50325C`),
        // which need an item in a hand (`0x5031C6`; **hypothesis**: the class 0 holds none).
        (2, Style::Throw) if class != 0 => Some(plain(147)),
        // The backbreaker: the slot 202 at the rate 1.0, whatever he holds (`0x50317E` to
        // `0x50318D`; seen with a one-handed weapon).
        (2, Style::Backbreaker) => Some(plain(202)),
        (4, Style::Attacke) => Some(slot(match class {
            0 => 210,
            2 => 212,
            8 => 216,
            _ => 211,
        })),
        (4, Style::Hardhit) => Some(match class {
            0 => slot(145),
            1 => slot(202),
            2 => slot(203),
            4 => slot(205),
            8 => slot(207),
            _ => attack,
        }),
        (4, Style::Rundum) => Some(slot(match class {
            0 => 219,
            2 => 221,
            4 => 223,
            8 => 225,
            _ => 220,
        })),
        (5, Style::Attacke) => Some(elfs(match class {
            0 => 210,
            4 => 214,
            5 => 215,
            _ => 211,
        })),
        (5, Style::Hardhit) => Some(elfs(match class {
            0 => 201,
            4 => 205,
            5 => 206,
            _ => 202,
        })),
        (5, Style::Rundum) => Some(elfs(match class {
            0 => 219,
            4 => 223,
            5 => 224,
            _ => 220,
        })),
        // The generic executor's `Attacke` 1002 at the rate 1.0, its `Hardhit` 1001 the action
        // 4's clip at the rate 1.0 (`0x50CD10`).
        (3, Style::Attacke) => Some(ArtAction {
            blend: GENERIC_ATTACKE_BLEND,
            ..plain(match class {
                0 => 210,
                4 => 214,
                5 => 215,
                _ => 211,
            })
        }),
        (3, Style::Hardhit) => Some(ArtAction {
            fixed: true,
            ..attack
        }),
        (7, Style::Attacke) => Some(slot(210)),
        (7, Style::Hardhit) => Some(slot(201)),
        (7, Style::Rundum) => Some(slot(219)),
        (6, Style::Attacke) => Some(slot(match class {
            2 => 212,
            8 => 216,
            _ => 211,
        })),
        (6, Style::Hardhit) => Some(attack),
        // The boons, on foot, at the blend 0.5 and the rate 1.0: the Dark Elf's the slot 180
        // (`0x506770` at `0x50A09F`; mounted, 194 at 0.2, `saddle_clip`'s), the Dwarf's 1089 the
        // slot 154 (`0x514790`).
        (4, Style::Boon) => Some(plain(180)),
        // The Gladiator's 1012 the slot 146 at the blend 0.5 and the rate 1.0 (`0x4FF0B0` at
        // `0x502C10`).
        (2, Style::Smite) => Some(plain(146)),
        // The Seraphim's 1020 the slot 149 at the blend 0.5 and the rate 1.0 (`0x5038F0` at
        // `0x50619A`).
        (1, Style::Whirl) => Some(plain(149)),
        // The Seraphim's 1017 the slot 147 at the blend 0.15 (`0x5038F0` at `0x505C99`), its
        // rate by its distance ([`jump_rate`]).
        (1, Style::Jump) => Some(ArtAction {
            blend: JUMP_BLEND,
            ..plain(147)
        }),
        // The Gladiator's 1003 the slot 144 at the blend 0.15 (`0x4FF0B0` at `0x502619`), at the
        // same rate.
        (2, Style::Jump) => Some(ArtAction {
            blend: JUMP_BLEND,
            ..plain(144)
        }),
        // The Vampiress's claw jump by night: the slot 153 at the blend 0.5 (`0x5137FD`; seen at
        // the rate 3).
        (7, Style::Jump) => Some(plain(153)),
        // Her blood bite by night: the slot 144 at the rate 1.0 (seen).
        (7, Style::Bite) => Some(plain(144)),
        // Her domination: the slot 149 at the rate 1.0 (seen by day; by night a **hypothesis**).
        (6 | 7, Style::Dominate) => Some(plain(149)),
        // Her call of the wolf: the slot 147 at the blend 0.5 and the rate 1.0, by day and by
        // night alike (`0x513C6D`; **hypothesis**: the night's model has its own 147).
        (6 | 7, Style::Summon) => Some(plain(147)),
        // Her awakening by night: the slot 150 at the blend 0.5 and the rate 1.0 (`0x513868`).
        (7, Style::Raise) => Some(plain(150)),
        // Her master's bite by night: the slot 154 at the rate 1.0 (seen).
        (7, Style::MasterBite) => Some(plain(154)),
        // Her bats by night: the slot 145 at the blend 0.5 and the rate 1.0 (seen, 1036).
        (7, Style::Bats) => Some(plain(145)),
        // Her death's kiss by night: the slot 148 at the rate 1.0 (seen).
        (7, Style::Kiss) => Some(plain(148)),
        // The Gladiator's 1014 the slot 149 at the blend 0.5 and the rate 1.0 (`0x4FF0B0` at
        // `0x502C2F`; 169 mounted).
        (2, Style::Roar) => Some(plain(149)),
        // The Dark Elf's 1042 the slot 148 at the blend 0.5 and the rate 1.0 (`0x506770` at
        // `0x509DEE`).
        (4, Style::Viper) => Some(plain(148)),
        // The Dark Elf's 1043 the slot 182 at the blend 0.5 (`0x506770` at `0x50A04D`), its rate
        // by its reach ([`panther_rate`]).
        (4, Style::Panther) => Some(plain(182)),
        // The changeling in either form: the slot 144 at the blend 0.25 and the rate 0.7
        // (`0x513D10`, `0x513DB0`; seen).
        (6 | 7, Style::Changeling) => Some(ArtAction {
            rate: CHANGELING_RATE,
            blend: CHANGELING_BLEND,
            ..plain(144)
        }),
        // The dash: the slot 144 at the rate 5 (seen by day).
        (6 | 7, Style::Dash) => Some(ArtAction {
            rate: DASH_RATE,
            ..plain(144)
        }),
        // The Dark Elf's 1045 the slot 146 at the blend 0.5 and the rate 1.0 (`0x506770` at
        // `0x509E28`; 194 at the blend 0.2 mounted).
        (4, Style::Ward) => Some(plain(146)),
        // His spellproof 1046 the slot 147 at the blend 0.5 and the rate 1.0 (`0x509E62`).
        (4, Style::WardSpells) => Some(plain(147)),
        // His traps the first of the slots 109, 84 and 79 that his model has, at the blend 0.5 and
        // the rate 1.0 (`0x50A0FC`); 79 is never asked, the Dark Elf's model holding 109.
        (4, Style::Trap) => Some(ArtAction {
            fallback: Some(84),
            ..plain(109)
        }),
        // The Seraphim's 1054 the slot 148 at the blend 0.5 and the rate 1.6 (`0x5038F0` at
        // `0x505D44`).
        (1, Style::Blades) => Some(ArtAction {
            rate: 1.6,
            ..plain(148)
        }),
        (8, Style::Boon) => Some(plain(154)),
        // His guns the slots 147 (1085), 145 (1086) and 146 (1087) at the blend 0.5 and the
        // casts' rate (`0x518CF6`, `0x518C65`, `0x518D87`).
        (8, Style::Flamer) => Some(ArtAction {
            cast: true,
            ..plain(147)
        }),
        (8, Style::Mortar) => Some(ArtAction {
            cast: true,
            ..plain(145)
        }),
        (8, Style::Cannon) => Some(ArtAction {
            cast: true,
            ..plain(146)
        }),
        // His 1084 the slot 144 at the blend 0.5 and the rate 1.0 (`0x518BF5`), which the order
        // refuses unless what his right hand holds is of the class 2 or 3 (`0x51D840`).
        (8, Style::Sweep) if matches!(class, 2 | 3) => Some(plain(144)),
        // His 1083 the slot 201 so (`0x518E07`), refused so too.
        (8, Style::Hurl) if matches!(class, 2 | 3) => Some(plain(201)),
        // His 1082 the slot 157 at the rate 1.0 (`0x514790` at `0x518600`).
        (8, Style::Frenzy) => Some(plain(157)),
        // The Daemon's 1094 the slot 150 at the blend 0.5 and the rate 1.0 (`0x5192E0` at
        // `0x51BC63`), and her charge 1091 the slot 148 so (seen), where the game finds no running
        // clip of her: the charge plays her running clip (`0x5467A0(2)` at `0x51B68A`), her form's
        // 148 or 149 while it holds (`making`).
        (9, Style::Boon) => Some(plain(150)),
        (9, Style::Charge) => Some(plain(148)),
        // Her 1101 the slot 155 and her 1103 the slot 144 so (`0x51B46E`).
        (9, Style::Ring) => Some(plain(155)),
        (9, Style::Fan) => Some(plain(144)),
        // Her 1102 the slot 157 so; its flags forbid the saddle.
        (9, Style::Breath) => Some(plain(157)),
        // The Daemon's forms the slot 160 at the blend 0.2 and the rate 1.0 on herself
        // (`0x5192E0` at `0x51BEF5`; from the saddle 197, `saddle_clip`'s).
        (9, Style::Form) => Some(ArtAction {
            blend: RIDER_BLEND,
            ..plain(160)
        }),
        // The Gladiator's 1015 the slot 151 (`0x4FF0B0` at `0x502C5A`; 169 mounted), and his
        // 1016 the slot 150 (at `0x502C85`).
        (2, Style::Boon) => Some(plain(151)),
        (2, Style::Glance) => Some(plain(150)),
        // The Seraphim's 1018 the slot 149 at the blend 0.5 and the rate 1.0 (`0x5038F0` at
        // `0x506017`), and her 1019 the slot 152 so (at `0x506137`); the ice druid's both 154
        // (`casts::ice_druids_slot`).
        (1, Style::Boon) => Some(plain(149)),
        (1, Style::Bolts) => Some(plain(152)),
        (6, Style::Rundum) => Some(slot(if class == 8 { 225 } else { 221 })),
        (8, Style::Attacke) => Some(dwarfs(
            match class {
                0 => 210,
                2 => 212,
                3 => 213,
                8 => 216,
                PISTOL | MUSKET => 248,
                _ => 211,
            },
            211,
        )),
        (8, Style::Hardhit) => Some(dwarfs(
            match class {
                0 => 201,
                2 => 203,
                3 => 204,
                8 => 207,
                PISTOL => 247,
                MUSKET => 148,
                _ => 202,
            },
            202,
        )),
        (8, Style::Rundum) => Some(dwarfs(
            match class {
                0 => 219,
                2 => 221,
                3 => 222,
                PISTOL | MUSKET => 248,
                _ => 220,
            },
            220,
        )),
        (9, Style::Attacke) => Some(plain(match class {
            0 => 210,
            2 => 212,
            3 => 213,
            8 => 216,
            _ => 211,
        })),
        _ => None,
    }
}

/// The hit points of an art's clip, the fractions of it at which its strikes are due: its
/// motion's floats from `MotionDesc +0xA0` (`floats_62[1..]` of `tables/motions.ron`), the
/// `n`-th read for the `n`-th strike (`0x4135D0` at `8 + n`), up to the first that is not above
/// 0, which ends an `Attacke`.
pub fn hit_points(floats: &[f32]) -> Vec<f32> {
    floats
        .iter()
        .copied()
        .take_while(|&point| point > 0.0)
        .collect()
}

/// The point of a `Hardhit`'s one strike: its clip's first hit point, half the clip where that is
/// not within (0, 1] (`0x4FF0B0`, `0x5038F0`).
pub fn hardhit_point(points: &[f32]) -> f32 {
    points
        .first()
        .copied()
        .filter(|&point| point > 0.0 && point <= 1.0)
        .unwrap_or(0.5)
}

/// The clip of the slot `slot` at its attack's rate.
pub(super) fn slot_of(slot: u16) -> ArtAction {
    ArtAction {
        clip: ArtClip::Slot(slot),
        rate: 1.0,
        fixed: false,
        cast: false,
        fallback: None,
        blend: CLIP_BLEND,
    }
}

/// The blend that most executors give an art's clip (`0x593320`'s 0.5), and the standing clip
/// that some play at its end ([`attacke_end_blend`], the Daemon's charge as it lands at
/// `0x519E6E`); her rage's form's 0.5 at `0x519B89` is the game's `making::FORM_BLEND`.
pub const CLIP_BLEND: f32 = 0.5;
/// The blend of the jumps' clips, the Seraphim's 1017 and the Gladiator's 1003, and the 0.15 of
/// the standing clip that [`attacke_end_blend`] and [`act_cut`] give.
pub(super) const JUMP_BLEND: f32 = 0.15;
/// The blend of the Wood Elf's `Attacke`, `Hardhit` and `Rundum`.
pub(super) const WOOD_ELFS_BLEND: f32 = 0.25;
/// The blend of the generic `Attacke` 1002 (`0x50CD10`).
pub(super) const GENERIC_ATTACKE_BLEND: f32 = 0.25;
/// The blend of the Vampiress's changeling 1022 and 1023.
pub(super) const CHANGELING_BLEND: f32 = 0.25;
/// The blend of a rider's clip of an art (194, 197, 199), of a spell's cast and of the Daemon's
/// forms' 160.
pub const RIDER_BLEND: f32 = 0.2;
/// The Gladiator's rider's clip of 1014 to 1016, which takes the blend 0.5 (`0x502C35`,
/// `0x502C60`, `0x502C8B`).
pub(super) const GLADIATORS_SADDLE: u16 = 169;

/// The blend that an executor gives the rider's clip `slot` that an art plays from the saddle
/// ([`saddle_clip`], a `Hardhit`'s 194): the Gladiator's 169 at 0.5, the others at 0.2
/// (docs/re/arts.md, "The blends of the arts' clips").
pub fn saddle_blend(slot: u16) -> f32 {
    if slot == GLADIATORS_SADDLE {
        CLIP_BLEND
    } else {
        RIDER_BLEND
    }
}

/// The blend of the standing clip that the art `art` plays over its own at its act, ending at
/// the next tick ([`stance_at_act`]), if it does: the Dwarf's 1083 at its throw (`0x5183B4`,
/// `0x5183C8`), at 0.15; every other (including the Dwarf's `Hardhit` 1079, `0x515500`,
/// `0x515507`) plays its clip on (docs/re/arts.md, "Which arts end at their act").
pub fn act_cut(art: u16) -> Option<f32> {
    (art == HURL).then_some(JUMP_BLEND)
}

/// The ticks counted toward the art's end ([`ends_after_stance`]) that the art `art` takes at its
/// act where it ends before its stance (docs/re/arts.md, "Which arts end at their act"): 1, so
/// that it ends at the next tick, for the sub-state 2 set at the act, the Dwarf's `Hardhit` 1079,
/// 1083 and 1084 (`0x515507`, `0x5183C8`, `0x517BE4`); 0, so that it ends two ticks after, for a
/// clip played at the act that empties the queued stance, the Daemon's 1094 at its point
/// (`0x519B6B`–`0x519BBE`); none for every other, which plays on to its stance.
pub fn stance_at_act(art: u16) -> Option<u8> {
    match art {
        DWARF_HARDHIT | HURL | SWEEP => Some(1),
        FORM => Some(0),
        _ => None,
    }
}

/// A struck or knocked creature's first hit clip (`HIT_A`), its slot, and how fast it plays: at
/// three times the rate (`0x593770`, **seen**: over the clip in play).
pub const HIT_CLIP: u16 = 175;
pub const HIT_CLIP_RATE: f32 = 3.0;

/// A hit clip's weight at its start (`0x593770`'s blend, Granny's weights at the control's start
/// and end; docs/re/motions.md, "A clip over the clip in play"): 0.25, and 0.1 for a creature of
/// the heroes' class struck by a blow (the event 5's handler, `0x535950`–`0x535981`; docs/re/
/// fight.md, "The struck creature's hit clip"); a knock's is 0.25 whatever the creature.
pub const HIT_CLIP_WEIGHT: f32 = 0.25;
pub const HEROES_HIT_CLIP_WEIGHT: f32 = 0.1;

/// The seconds over which a hit clip's weight eases in from its start to 1 (`0x593770`'s 10.0),
/// so that it rises in a straight line over the clip's short life and never fades out.
pub const HIT_CLIP_EASE: f32 = 10.0;

/// A hit clip's weight `seconds` after its start, its weight at its start `start`:
/// `w0 + (1 − w0)·e/10`, 1 at most (`0x10001A30`, the envelope of `0x593770`'s control): 0.25 to
/// some 0.286 over a goblin's 0.483 s, the control's parameters **seen**.
pub fn hit_clip_weight(start: f32, seconds: f32) -> f32 {
    (start + (1.0 - start) * seconds.max(0.0) / HIT_CLIP_EASE).min(1.0)
}
/// A creature's dying clip, which one that a thrown creature bowls over plays (`0x44DFE0`'s
/// blows).
pub const BOWLED_CLIP: u16 = 173;

/// Whether a knock of the strength `strength` (`+0x24D`) plays its creature's hit clip: above 10,
/// as `0x4FF0B0`'s kicks and the blast 1091 test it; the roar 1014 and the cannon 1087 play it
/// with no test, their strengths (`52 + 4·L`, 100) always above 10 (docs/re/arts.md, "The
/// kicks").
pub fn knock_plays_hit_clip(strength: f32) -> bool {
    strength > 10.0
}

/// How fast a knocked-back creature slides away from its kicker, in units a second, and the most
/// of a frame's time that one step takes (`0x594D12`: `0x890D5C`, `0x8907E4`).
pub const KNOCKBACK_SPEED: f32 = 400.0;
pub const KNOCKBACK_STEP: f32 = 0.3;

/// How long a clip blends in, in seconds, `blend` the blend its caller gives the player and
/// `rate` the rate it plays at times the creature's effect-15 time factor (`+0x2C9`), with
/// neither the game's speed nor its motion's own factor in it (neither divides the blend): the
/// blend over the rate, at most 0.2 s, on the clock of the clips (`0x593320`; docs/re/motions.md,
/// "The player"); 0.0375 s for the Gladiator's 1003 at 0.15 and the rate 4.
pub fn clip_blend(blend: f32, rate: f32) -> f32 {
    (blend / rate.max(f32::EPSILON)).min(LONGEST_BLEND)
}

/// The longest blend of a clip that the player starts (`0x593320`, the float at `0x8907D8`).
pub(super) const LONGEST_BLEND: f32 = 0.2;

/// How long the stance queued after the clip of an art of the style `style` of a hero of the
/// kind `kind` blends in, in seconds, at the maker's attack speed `speed` (in hundredths,
/// quickened): the slot's 0.1 over the speed's rate, 0.065 for the Seraphim's 154 and 0.071 for
/// the Gladiator's 140 (`0x5467A0(0)`, `0x5491F0`; docs/re/arts.md, "The art's end and the
/// stance after it"); none after the Seraphim's and the Gladiator's jumps, whose stance comes
/// whole at the clip's end (`0x505CCD`, `0x50263B`; docs/re/arts.md, "The art's later clips").
pub fn stance_blend(kind: u32, style: Style, speed: f32) -> f32 {
    if matches!(kind, 1 | 2) && style == Style::Jump {
        0.0
    } else {
        STANCE_BLEND * 100.0 / speed.max(1.0)
    }
}

/// The queued stance's own blend, before the attack speed's rate.
pub(super) const STANCE_BLEND: f32 = 0.1;

/// Whether the stance queued after an art's clip starts, `left` the seconds of the clip still to
/// play and `blend` the stance's ([`stance_blend`]): once at most its blend is left, so that the
/// stance stands whole as the clip ends (the animation step's `0x5948FA`).
pub fn stance_starts(left: f32, blend: f32) -> bool {
    left <= blend
}

/// Whether an art ends at this tick of the world, `ticks` the ticks since its queued stance started
/// (none before): at the second, the first finding the stance gone and setting the sub-state 2, the
/// second ending the action, for every class's art (the Seraphim's `0x503B20`–`0x503B52` and
/// `0x503AA4`–`0x503B04`, the Gladiator's `0x4FF2A0`–`0x4FF82E` and `0x4FF257`–`0x4FF281`, the
/// Vampiress's `0x50E891`–`0x50E8CD`; docs/re/arts.md, "Her arts' ends").
pub fn ends_after_stance(ticks: Option<u8>) -> bool {
    ticks.is_some_and(|ticks| ticks >= 2)
}

/// Whether a left click on a hostile creature, given while an art plays, is taken at this tick of
/// the world, `ticks` the ticks since the art's last act (none before it): at the second, the
/// executor's run at the first having set `+0x2B8` bit 8 (docs/re/arts.md, "The click after the
/// act").
pub fn click_taken(ticks: Option<u8>) -> bool {
    ticks.is_some_and(|ticks| ticks >= 2)
}

/// What is left of its clip, as a part of it, below which a [`Style::Jump`] of a hero of the
/// kind `kind` flies to its target, and below which it lands: the Seraphim's 0.75 and 0.4
/// (`0x5038F0` at `0x504570`), the Gladiator's 0.8 and 0.6 (`0x4FF0B0` at `0x50057C`), the
/// Vampiress's by night 0.8 and 0.35 (`0x50E6C0`; seen: her flight 0.2 of her clip in).
pub fn jump_points(kind: u32) -> [f32; 2] {
    match kind {
        2 => [0.8, 0.6],
        7 => [0.8, 0.35],
        _ => [0.75, 0.4],
    }
}
