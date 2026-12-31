//! A creature's combat arts (docs/re/arts.md): the list its stats hold, an art's level in play,
//! each entry's regeneration time by its record and its skills, the runes that teach the arts,
//! the hero's arts at a new game, and their regeneration: a use that starts it for every art of
//! its kind and the frames that run it down; and how the weapon arts `Attacke`, `Rundum` and
//! `Hardhit` strike, their factors and their targets, whose chance and damage
//! `fight::art_strike` resolves; and how every other art is made ([`Style`]): the kicks, each
//! class's special arts and the spells' casts, the clips they play ([`action`]), the parts of
//! their clips at which they act and what their records give at a level. `opensacred-game` keeps
//! the hero's list; the combos are not here. Each class's own arts lie in a module of its own
//! ([`vampiress`], [`dark_elf`], [`dwarf`], [`daemon`], [`gladiator`], [`wood_elf`]), the clips in
//! [`clips`].

use std::ops::RangeInclusive;

use opensacred_data::heroes::HeroArt;
use opensacred_data::tables::{Arts as Tables, Balance, Spell, WeaponArt};

use crate::fight::{Effect, curve};
use crate::spawning::Dice;

pub use attacke::{
    TargetGone, attacke_end_blend, attacke_end_counted, attacke_target, attacke_target_gone,
};
pub use bolts::{
    BFG_BEYOND, Bolt, SECOND_BOLT_LEFT, bolt_damages, bolt_damages_by, second_bolt_due,
};
pub use choices::{
    Aim, BARE_ATTACKE_HOLD, Sting, Under, aim, attacke_holds, backbreaker_flight, cannon_reach,
    glance_damages, glance_target, knocks_back, line_strikes, rundum_points, shell_strikes,
    thrown_meets, told_times, viper_stung,
};
pub use clips::*;
pub use daemon::*;
pub use dark_elf::*;
pub use dwarf::*;
pub use gladiator::*;
pub use vampiress::*;
pub use wood_elf::*;

/// The bit of an entry's flags that marks an art new to the spells page: the adder sets it on
/// every art it adds (`0x580750`), a rune's and a new game's first alike, and a rune on every art
/// it raises for good (`0x581F80`); the spells page's hide clears it on every art (`0x5809B0`).
pub const TAUGHT: u16 = 1;
/// The Vampiress's arts by day and by night, in pairs (`0x580750`, `0x552370`).
const VAMPIRESS: [(u16, u16); 8] = [
    (1022, 1023),
    (1024, 1025),
    (1026, 1027),
    (1028, 1029),
    (1073, 1038),
    (1074, 1039),
    (1075, 1040),
    (1076, 1041),
];
/// The Daemon's arts in pairs (`0x891154`, read by `0x552370`).
const DAEMON: [(u16, u16); 5] = [
    (1094, 1091),
    (1097, 1092),
    (1099, 1101),
    (1098, 1102),
    (1100, 1103),
];
/// The arts that `0x581F80` raises with an art, where the creature holds them.
const RAISED_WITH: [(u16, u16); 19] = [
    (1022, 1023),
    (1024, 1025),
    (1026, 1027),
    (1028, 1029),
    (1000, 1038),
    (1001, 1039),
    (1002, 1040),
    (1009, 1041),
    (1073, 1038),
    (1074, 1039),
    (1075, 1040),
    (1076, 1041),
    (1025, 1024),
    (1027, 1026),
    (1029, 1028),
    (1038, 1073),
    (1039, 1074),
    (1040, 1075),
    (1041, 1076),
];
/// The skills that shorten the times of arts (`0x566070` through `0x565DC0`): each skill, the
/// balance's keys of its curve (`…off`, `…__s`, `…__w`) and the arts it shortens.
const SHORTENING: [(u8, &str, &[u16]); 14] = [
    (1, "HM", &[13, 15, 17, 18, 19, 20, 21, 22, 1019]),
    (15, "FM", &[5, 11, 23, 24]),
    (16, "WM", &[27, 4, 34, 35]),
    (17, "EM", &[2, 16, 25, 26]),
    (18, "LM", &[1, 28, 29, 33]),
    (19, "MM", &[3, 7, 36, 37, 38, 39, 40, 41, 42]),
    (
        20,
        "KO",
        &[
            1023, 1025, 1027, 1029, 1038, 1039, 1040, 1041, 1032, 43, 1030, 1031, 1033, 1034, 1035,
            1036, 1037,
        ],
    ),
    (
        25,
        "KO",
        &[
            1000, 1001, 1002, 1003, 1004, 1005, 1006, 1007, 1008, 1009, 1010, 1011, 1012, 1013,
            1014, 1015, 1016, 1017, 1018, 1020, 1057, 1058, 1059, 1060, 1061, 1062, 1063, 1064,
            1065, 1066, 1067, 1068, 1069, 1070, 1071, 1072, 1073, 1074, 1075, 1076, 1054, 1022,
            1024, 1026, 1028, 1042, 1043, 1044, 1045, 1046, 1091, 1094, 1092, 1097, 1102, 1098,
            1101, 1099, 1103, 1100, 1078, 1079, 1080, 1082, 1083, 1084, 1089,
        ],
    ),
    (26, "BA", &[1047, 1048, 1049, 1050, 1051, 1052, 1053]),
    (27, "KO", &[1047, 1048, 1049, 1050, 1051, 1052, 1053]),
    (
        28,
        "BL",
        &[1022, 43, 1032, 1030, 1031, 1033, 1034, 1035, 1036, 1037],
    ),
    (29, "WT", &[1087, 1086, 1085, 55, 56, 57, 58, 59]),
    (31, "KO", &[1087, 1086, 1085, 55, 56, 57, 58, 59]),
    (32, "HOM", &[60, 61, 62, 63, 64, 65, 66, 67]),
];
/// The skills of [`SHORTENING`] that `0x566070` passes the flag 1, by which they raise the casts'
/// rate of their art in the bar's right selected slot ([`raises_casts`]).
const RAISES_CASTS: [u8; 9] = [1, 15, 16, 17, 18, 19, 26, 28, 29];

/// Whether the skill `skill` raises the casts' rate of the art `art` in its creature's bar's right
/// selected slot by the ranged combat's speed curve: one of [`RAISES_CASTS`] whose list of
/// [`SHORTENING`] holds the art (`0x565E48`–`0x565E70`, `0x565FEE`–`0x566035`; docs/re/arts.md,
/// "The regeneration").
pub fn raises_casts(skill: u8, art: u32) -> bool {
    RAISES_CASTS.contains(&skill)
        && SHORTENING.iter().any(|&(of, _, arts)| {
            of == skill && arts.iter().any(|&listed| u32::from(listed) == art)
        })
}

/// The original's curves of the skills that shorten the arts' times: `KO`'s, and every other's.
const KO: [f32; 3] = [12.0, 50.0, 300.0];
const SHORTENS: [f32; 3] = [6.0, 50.0, 100.0];
/// The groups of arts whose uses start the regeneration of their own (`0x562390`): the Dark Elf's
/// traps and the Vampiress's bites and bats.
const GROUPS: [&[u16]; 2] = [
    &[1051, 1052, 1053, 1048, 1049, 1047, 1050],
    &[1030, 1031, 1032, 1033, 1034, 1035, 1036, 1037],
];
/// What is still to run of an art that is ready, at most (`0x580DF0`).
const READY: f32 = 0.01;
/// The arts that `0x581D40` finds for the generic `Rundum`, `Hardhit`, `Attacke` and `Kick`
/// (1000, 1001, 1002, 1009): every class's own.
const OWN: [(u16, &[u16]); 4] = [
    (1000, &[1078, 1090, 1057, 1069, 1065, 1061, 1073, 1038]),
    (1001, &[1079, 1091, 1058, 1062, 1066, 1070, 1074, 1039]),
    (1002, &[1080, 1092, 1059, 1063, 1067, 1071, 1075, 1040]),
    (1009, &[1093, 1060, 1064, 1068, 1072, 1076, 1041]),
];

/// The generic art of a class's own `Rundum`, `Hardhit`, `Attacke` and `Kick` (`0x52DA80`), by
/// which an item's bonus finds the hero's own: 1000, 1001, 1002 or 1009; any other art itself.
pub fn generic(art: u16) -> u16 {
    match art {
        1057 | 1061 | 1065 | 1069 | 1073 | 1078 | 1090 | 1038 => 1000,
        1058 | 1062 | 1066 | 1070 | 1074 | 1079 | 1091 | 1094 | 1039 => 1001,
        1059 | 1063 | 1067 | 1071 | 1075 | 1080 | 1092 | 1097 | 1040 => 1002,
        1060 | 1064 | 1068 | 1072 | 1076 | 1093 | 1041 => 1009,
        other => other,
    }
}

/// The class-specific art ID that a generic weapon-art bonus (`1000`, `1001`, `1002` or `1009`)
/// raises for a hero of creature type `kind` (`1..=9`; `0x581D40`, docs/re/arts.md, "The runes";
/// docs/decisions/interface.md, "Generic art bonuses named by the hero's class"), or `None` when
/// that hero class has no playable art in that family (Battle Mage on all four, Wood Elf and
/// Dwarf on `1009`, Daemon on `1000` and `1009`); any non-generic art ID is returned unchanged.
pub fn for_class(art: u16, kind: u32) -> Option<u16> {
    match art {
        1000 => match kind {
            1 => Some(1069),
            2 => Some(1057),
            4 => Some(1065),
            5 => Some(1061),
            6 => Some(1073),
            7 => Some(1038),
            8 => Some(1078),
            _ => None,
        },
        1001 => match kind {
            1 => Some(1070),
            2 => Some(1058),
            4 => Some(1066),
            5 => Some(1062),
            6 => Some(1074),
            7 => Some(1039),
            8 => Some(1079),
            9 => Some(1091),
            _ => None,
        },
        1002 => match kind {
            1 => Some(1071),
            2 => Some(1059),
            4 => Some(1067),
            5 => Some(1063),
            6 => Some(1075),
            7 => Some(1040),
            8 => Some(1080),
            9 => Some(1092),
            _ => None,
        },
        1009 => match kind {
            1 => Some(1072),
            2 => Some(1060),
            4 => Some(1068),
            6 => Some(1076),
            7 => Some(1041),
            _ => None,
        },
        other => Some(other),
    }
}

/// Whether a hero of creature type `kind` uses the spells regeneration speed (`Speeds::spells`,
/// item effect `813` and set `Bonus::ArtsSpeed`; docs/decisions/interface.md, "Bonus lines of
/// what the code applies"): Dwarf (`8`) copies `weapon_arts` onto `spells` in [`Speeds::of`], so
/// `kind != 8` and `tables` must hold at least one spell (or Seraphim's `1019`, which regenerates
/// at spell speed) playable by `kind`.
pub fn uses_spell_regeneration(kind: u32, tables: &Tables) -> bool {
    if kind == 8 {
        return false;
    }
    let mask = class_mask(kind);
    mask != 0
        && (tables.spells.iter().any(|s| s.classes & mask != 0)
            || tables
                .weapon_arts
                .iter()
                .any(|w| w.id == 1019 && w.classes & mask != 0))
}

/// Whether a hero of creature type `kind` has any playable art whose damage reads `Combat::spells`
/// (item effects `805..=808` with condition bit `0x2000` and set `Bonus::Multiplier(Array::Spells,
/// ..)`; docs/decisions/interface.md, "Bonus lines of what the code applies"): a spell other than
/// Dwarf Mines (`56`, which uses weapon multipliers) with non-zero damage words, or a weapon art
/// other than BFG (`1018`, which uses weapon multipliers) whose [`cast_spell`] deals damage (such
/// as Seraphim `1019` and Dark Elf traps `1049`, `1050`, `1052`).
pub fn uses_spell_damage(kind: u32, tables: &Tables) -> bool {
    let mask = class_mask(kind);
    if mask == 0 {
        return false;
    }
    let deals_damage = |spell: &Spell| {
        spell.effects[..4]
            .iter()
            .any(|&[base, step]| base != 0 || step != 0)
    };
    tables
        .spells
        .iter()
        .any(|s| s.id != 56 && s.classes & mask != 0 && deals_damage(s))
        || tables.weapon_arts.iter().any(|w| {
            w.id != 1018
                && w.classes & mask != 0
                && cast_spell(w.id)
                    .and_then(|id| tables.spells.iter().find(|s| s.id == id))
                    .is_some_and(deals_damage)
        })
}

/// Whether a hero of creature type `kind` has any playable weapon art in `tables` (item effects
/// `814` and `845`; docs/decisions/interface.md, "Bonus lines of what the code applies").
pub fn uses_weapon_arts(kind: u32, tables: &Tables) -> bool {
    let mask = class_mask(kind);
    mask != 0 && tables.weapon_arts.iter().any(|w| w.classes & mask != 0)
}

/// Whether `art` (already resolved through [`for_class`] if generic) is playable by a hero of
/// creature type `kind` in `tables` (`classes & class_mask(kind) != 0`;
/// docs/decisions/interface.md, "Bonus lines of what the code applies").
pub fn class_admits_art(art: u16, kind: u32, tables: &Tables) -> bool {
    let mask = class_mask(kind);
    mask != 0
        && (tables
            .spells
            .iter()
            .any(|s| s.id == art && s.classes & mask != 0)
            || tables
                .weapon_arts
                .iter()
                .any(|w| w.id == art && w.classes & mask != 0))
}

/// How far beyond the two creatures' reach an `Attacke` strikes (`0x4FF0B0`, `0x5038F0`).
pub const ATTACKE_BEYOND: u32 = 45;
/// What is left of its clip, as a part of it, below which the Gladiator's `Rundum` looks for
/// its creatures (`0x4FF0B0` at `0x500CCC`, the double at `0x891068`): from 0.3 of the clip to
/// its end.
const RUNDUM_LEFT: f32 = 0.7;
/// How near a bone a `Rundum`'s creature must be, whatever its radius (`0x4FF0B0`).
const RUNDUM_MOST: u32 = 1000;

/// How a weapon art strikes, by its executor (docs/re/arts.md, "An art in a strike").
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Style {
    /// A strike at each hit point of its clip on its target, or on the next hostile creature,
    /// within the reach and [`ATTACKE_BEYOND`].
    Attacke,
    /// Strikes, while it looks ([`rundum_looks`]), the creatures nearest its weapons' and hands'
    /// bones within its radius ([`rundum_radius`]).
    Rundum,
    /// One strike on its target at its clip's hit point.
    Hardhit,
    /// One strike on its target at its class's point of its clip ([`kick_point`]), which may
    /// knock it back ([`knockback_chance`], [`knockback`]).
    Kick,
    /// At each of its runs, a strike on the creature that the point of its socket of the item in
    /// its hand touches first ([`blade_touches`]), unless that is the one it struck last: the
    /// Seraphim's 1054 (`GUI_MOVE_SCHLEUDERKLINGEN`, `0x5038F0`).
    Blades,
    /// The Gladiator's 1013 (`GUI_MOVE_SCHLEUDERKLINGEN`, `0x4FF0B0` at `0x501CF5`): below
    /// [`THROW_LEFT`] of its clip the item in his hand leaves it and flies on an arc to beyond
    /// his target ([`throw_end`], [`throw_height`], [`throw_time`], [`throw_point`]), strikes the
    /// first creature it touches with its own damages and the art's factor, and falls there, or
    /// at its end, an item to pick up again; the art ends at the throw.
    Throw,
    /// Her `Rundum`'s strikes, each creature struck knocked back by a kick's roll
    /// ([`knockback_chance`], [`whirl_knockback`]): the Seraphim's 1020
    /// (`GUI_MOVE_WIRBELSCHLAG`, `0x5038F0`, which runs it as her 1069).
    Whirl,
    /// A flight to its target and a landing ([`jump_landing`], [`jump_height`],
    /// [`jump_points`]), made where its maker stands ([`order_distance`]) at a rate by its
    /// distance ([`jump_rate`]): the Seraphim's 1017 (`GUI_MOVE_KAMPFSPRUNG`, `0x5038F0`) strikes
    /// its target as she lands, the Gladiator's 1003 (`0x4FF0B0`) every hostile about him and
    /// stuns some ([`jump_quake`], [`jump_stun`]), the Vampiress's claw jump 1032 by night
    /// (`GUI_MOVE_KLAUENSPRUNG`, `0x50E6C0`), at [`CLAW_JUMP_RATE`], every hostile about her and
    /// holds some ([`claw_quake`], [`CLAW_HOLD`]).
    Jump,
    /// As its clip starts, every hostile creature about its maker within its radius
    /// ([`roar_radius`]) knocked back by a kick's roll ([`roar_knockback`]) and held
    /// ([`roar_hold`]): the Gladiator's 1014 (`GUI_MOVE_EHRFURCHT`, `0x4FF0B0`), of the launch
    /// type 2, made on himself.
    Roar,
    /// Once what is left of its clip is below [`VIPER_LEFT`], its target and every hostile of
    /// its maker's list near it ([`viper`]) stunned by a kick's roll, each with the effect 35:
    /// the Dark Elf's 1042 (`GUI_MOVE_NATTER`, `0x506770`).
    Viper,
    /// Its effect on its maker at a part of its clip ([`ward`]): the Dark Elf's arrowproof 1045
    /// (`GUI_MOVE_ARROWPROOF`, `0x506770`), of the launch type 2, made on himself.
    Ward,
    /// As [`Self::Ward`], its effect the spells' deflection (`0x1A`) at its own clip: the Dark
    /// Elf's spellproof 1046 (`GUI_MOVE_SPELLPROOF`, `0x506770`), of the launch type 2.
    WardSpells,
    /// The Dark Elf's traps 1049 (`GUI_MOVE_BOMB`), 1050 (`GUI_MOVE_HELL`), 1051
    /// (`GUI_MOVE_CONFUSION`), 1052 (`GUI_MOVE_VENOM`) and 1053 (`GUI_MOVE_FOG`), of the launch type
    /// 0 (`0x506770`): once what is left of its clip is below [`TRAPS`] he throws a ball to the
    /// order's point ([`ball_rise`]), which makes its trap where it lands, of its spell's record
    /// ([`trap_spell`]).
    Trap,
    /// Its effects on its maker at a part of its clip, those of her other forms taken off first
    /// ([`form`]): the Daemon's forms 1097 to 1100 (`0x5192E0`), of the launch type 2, made on
    /// herself.
    Form,
    /// At once, without a clip: the effect of the multi-shot on its maker ([`volley`]), the Wood
    /// Elf's 1005 (`GUI_MOVE_MULTIPFEIL`, `0x50AC00`), of the launch type 0.
    Volley,
    /// With a bow or a crossbow, a shot at its target of the art's own arrows
    /// (`arrows::projectile`), its regeneration started; without one, nothing: the Wood Elf's
    /// dumdum 1004 (`GUI_MOVE_DUMDUM`), its strike of the art's factor ([`factor`]), spider arrow
    /// 1006 (`GUI_MOVE_SPINNENPFEIL`), which makes spiders at its first hit ([`spiders`]), club
    /// arrow 1007 (`GUI_MOVE_KEULEN`), which may knock its target back by [`club_knockback`]
    /// (`arrows::club_knocks`), and blades 1008 (`GUI_MOVE_KLINGEN`), which home on their target
    /// for a time by its level and strike what they pass through ([`blades`],
    /// `arrows::Arrow::home`; `0x50AC00`, `0x5BD2D0`, `0x5BB010`).
    Arrow,
    /// A leap to a point on the ground at most its reach away ([`panther_reach`],
    /// [`panther_point`]), the Dark Elf's 1043 (`GUI_MOVE_PANTHER`, `0x506770`), of the launch
    /// type 3, at a rate by its reach ([`panther_rate`]).
    Panther,
    /// The Vampiress's change of form once what is left of its clip is below [`CHANGES`]: 1022
    /// (`GUI_MOVE_CHANGELING_DAY`) into her night's form for the effect 22's time
    /// ([`changeling_seconds`]), 1023 (`GUI_MOVE_CHANGELING`) back to her day's (`0x50E6C0`), of
    /// the launch type 0, made where she stands.
    Changeling,
    /// The Vampiress's dash, 1028 (`GUI_MOVE_SPEED_DAY`) and 1029 (`GUI_MOVE_SPEED`), of the
    /// launch type 0: once what is left of its clip is below [`DASHES`] she is put at its point,
    /// the action's at most its reach away ([`dash_reach`]) where she may stand (`0x50E6C0`).
    Dash,
    /// The Gladiator's backbreaker 1010 (`GUI_MOVE_RUECKENBRECHER`, `0x4FF0B0`): its target taken
    /// up and held ([`backbreaker_hold`]), let go at its point ([`backbreaker_lets_go`]) with a
    /// strike of [`backbreaker_factor`], and held on by a roll ([`backbreaker_holds`]).
    Backbreaker,
    /// The Vampiress's blood bite 1030 (`GUI_MOVE_BLUTBISS`, `0x50E6C0`), by night: once what is
    /// left of its clip is below [`BITES`] its target is held for [`BITE_HOLD`] with the effect
    /// 15, struck with a fixed physical damage of [`bite_drain`], and she takes as much health.
    Bite,
    /// The Vampiress's domination, 1024 (`GUI_MOVE_BEHERRSCHUNG_DAY`) and 1025
    /// (`GUI_MOVE_BEHERRSCHUNG`), `0x50E6C0`: once what is left of its clip is below
    /// [`DOMINATES`] its target, no boss nor champion, takes the effect [`DOMINATED`] for
    /// [`domination_seconds`], and does not fight her while it holds (seen).
    Dominate,
    /// The Vampiress's call of the wolf, 1026 (`GUI_MOVE_WOLFSRUF_DAY`) and 1027
    /// (`GUI_MOVE_WOLFSRUF`), of the launch type 3 (`0x50E6C0`): once what is left of its clip is
    /// below [`SUMMONS`] a summoning near its point ([`summoning_point`]) that makes her a wolf
    /// of [`wolf_level`] for her follower.
    Summon,
    /// The Vampiress's awakening 1034 (`GUI_MOVE_ERWECKUNG`), by night, of the launch type 4 (a
    /// dead creature, `0x50E6C0`): once what is left of its clip is below [`RAISES`] the dead
    /// creature rises as her follower for [`raised_seconds`], at [`raised_level`].
    Raise,
    /// The Vampiress's master's bite 1031 (`GUI_MOVE_MEISTERBISS`, `0x50E6C0`), by night: once
    /// what is left of its clip is below [`MASTER_BITES`] its target, if [`master_bites`] takes
    /// it, takes the effect 14, which turns its sides over, for [`master_bite_seconds`] (seen).
    MasterBite,
    /// The Vampiress's bats, 1035 (`GUI_MOVE_BAT_ATTACK`), 1036 (`GUI_MOVE_BAT_CONFUSE`) and 1037
    /// (`GUI_MOVE_BAT_DEFEND`), by night, of the launch type 0 (`0x50E6C0`): once what is left of
    /// its clip is below [`BATS`] a bat of its type ([`bat`]) beside her as her follower, of its
    /// mark ([`bat_mark`]) and at [`bat_level`], sent at no target, her older bats of that type
    /// beyond [`bats_most`] killed.
    Bats,
    /// The Vampiress's death's kiss 1033 (`GUI_MOVE_TODESKUSS`, `0x50E6C0`), by night: once what is
    /// left of its clip is below [`KISSES`] a skull leaves her neck and homes on its target
    /// ([`SKULL_SPEED`], [`skull_life`]); each hostile creature it touches is cursed, its attack's
    /// and defence's multipliers lowered by [`curse`] and bleeding ([`bleed_value`], [`bleed`]),
    /// for [`CURSE_SECONDS`] (the effects 1, 2 and 23; seen).
    Kiss,
    /// One strike on its target and the same on every hostile creature nearer that target than
    /// the reach of it and the maker, at a part of its clip ([`SMITE_LEFT`], [`smitten`]): the
    /// Gladiator's 1012 (`GUI_MOVE_HANDGOTTES`, `0x4FF0B0`).
    Smite,
    /// Effects on its maker at a part of its clip, made where it stands ([`boon`]): the Dark
    /// Elf's 1047 and 1048 and his 1044 ([`soulcatcher`]), the Dwarf's 1089, the Daemon's 1094
    /// and the Seraphim's 1018, of the launch type 5 (`ECF_ONMEMYSELFANDI`, whose target
    /// `0x51D840` makes the maker itself), and the Gladiator's 1015, of the type 2
    /// (`ECF_ONFRIENDLY`), on a friend or on himself, whom the right button on him makes its
    /// target (seen).
    Boon,
    /// As a boon, at its own clip: the Dwarf's 1082 (`gui_moves_abschlag`, `0x514790`), the effect
    /// [`FRENZY`] on himself ([`boon`]), with which his strikes quicken his attack
    /// ([`frenzy_rises`], [`frenzy_falls`], [`quickened`]).
    Frenzy,
    /// As a boon, at its own clip: the Seraphim's 1019 (`GUI_SPELL_ENERGIEBLITZE`, `0x5038F0`),
    /// the effect [`RAILGUN`] on herself ([`boon`]), with which her shots are bolts ([`Bolt`]).
    Bolts,
    /// As a boon, at its own clip: the Gladiator's 1016 (`GUI_MOVE_KLINGENBLICK`, `0x4FF0B0`),
    /// the effect [`GLANCE`] on a friend or himself ([`glance`]), with which he strikes a
    /// hostile creature about him about once a second ([`glance_due`]).
    Glance,
    /// The Daemon's charge 1091 (`gui_moves_hardhit_demon`, `0x5192E0` at `0x519BD0`): at its
    /// run after its first she flies to her target ([`charge_flight`], [`jump_landing`]), and once
    /// landed she strikes it within the reach, makes her blast about her ([`Blast`]) and plays on
    /// through her stance's loop to its end.
    Charge,
    /// The Daemon's 1101 (`gui_moves_giftring`, `0x5192E0` at `0x51A9B7`): below 0.3 of its clip
    /// her ring of poison burns every hostile creature within [`RING_ITEM`]'s `items.pak +0x14`
    /// size of her ([`Burn`], [`ring_poison`], [`daemon_ratio`]).
    Ring,
    /// The Daemon's 1103 (`0x5192E0` at `0x51AD88`): below 0.3 of its clip a fan of bolts toward
    /// her target ([`fan`], [`fan_magic`], [`EMPEROR_COURSE`]).
    Fan,
    /// The Dwarf's flamethrower 1085 (`gui_spells_flammenwerfer`, `0x514790` at `0x516D45`):
    /// while what is left of its clip lies within [`FLAMES`], every hostile creature along the
    /// [`FLAMES_LENGTH`] before him burns ([`Burn`], [`gun_damage`]).
    Flamer,
    /// His mortar 1086 (`gui_spells_moerser`): at its clip's first hit point a shell to his
    /// target's place at least [`MORTAR_LEAST`] off, which strikes about it [`MORTAR_DELAY`]
    /// later ([`mortar_point`]).
    Mortar,
    /// His cannon 1087 (`gui_spells_kanone`): a shot along the line to his target once what is
    /// left of its clip falls below [`cannon_left`], striking every hostile creature on it.
    Cannon,
    /// The Daemon's 1102 (`gui_moves_feuerhauch`, `0x5192E0` at `0x51AD2B`): below 0.3 of its
    /// clip her breath of fire leaves her toward her point, burning what it meets, and lays a
    /// wall of fire where it stops ([`crate::breath`]).
    Breath,
    /// The Dwarf's 1084 (`gui_moves_kriegsrausch`, `0x514790` at `0x517BB5`), with a two-handed
    /// weapon alone: once, at its clip's first hit point, its target and every hostile creature
    /// about it ([`sweep_reaches`]), those at a part of its factor ([`sweep_factor`]).
    Sweep,
    /// The Dwarf's 1083 (`gui_moves_wucht`, `0x514790` at `0x517EE2`), with a two-handed weapon
    /// alone: once, at its clip's first hit point, its target thrown along the line from him
    /// ([`hurl_speed`], [`Flight`]), held ([`hurl_hold`]) and struck ([`hurl_factor`]); as it
    /// flies it knocks over the creatures it meets ([`bowled`]).
    Hurl,
    /// A spell of the first table cast with the clip of its slot (`0x51D150`, `0x522030`;
    /// [`crate::spells`]): it acts once the share of its clip still to play falls below its own
    /// ([`crate::spells::share`]).
    Cast(u16),
}

/// The arts that give their maker effects ([`Style::Boon`]).
const BOONS: [u16; 7] = [1015, 1018, 1044, 1047, 1048, 1089, 1094];

/// The Seraphim's effect of 1018 (`GUI_MOVE_BFG`, `0x10`): while it holds, her hands hold the
/// item [`BFG_ITEM`] alone, her own put away (the adder `0x582D50`), which the weapon set's
/// change in the taker's call puts back as it ends (`0x586D80`, `0x6E1923`–`0x6E19E9`;
/// docs/re/arts.md, "The Seraphim's"; seen).
pub const BFG: u32 = 16;

/// The item that [`BFG`] puts in the Seraphim's right hand (`SeraBFG.GRN`, a fixed item of
/// `Weapon.pak`).
pub const BFG_ITEM: u32 = 3809;

/// The Seraphim's effect of 1019 (`GUI_SPELL_ENERGIEBLITZE`, `0x11`): while it holds, each of her
/// shots makes two bolts [`Bolt::Railgun`] (the adder `0x582D50`'s bit `0x400000`; docs/re/arts.md,
/// "The Seraphim's", her shots with 1018's and 1019's effects).
pub const RAILGUN: u32 = 17;

/// The key of the Daemon's forms' effects of attack speed and defence (`0x4321`), beside the
/// arts' own keys.
pub const DAEMON_FORM: u32 = 0x4321;

/// The Dwarf's `Rundum` 1078 (the family 1000), firing a gun he holds (`0x515E27`).
pub const DWARF_RUNDUM: u16 = 1078;

/// What is left of its clip, as a part of it, below which the Dwarf's `Rundum` starts its
/// regeneration, once, with the group 0 (`0x514790` at `0x51556D`).
pub const DWARF_RUNDUM_STARTS: f32 = 0.6;

/// The share of its time that a `Rundum` adds to its regeneration again for each new creature
/// its bones strike (the float 0.2 at `0x890DA0`).
pub const RUNDUM_HOP: f32 = 0.2;

/// Whether the `Rundum` `art` adds [`RUNDUM_HOP`] of its time for each new creature it strikes:
/// the Seraphim's (1069, and the whirling blow 1020 of her case), the Wood Elf's (1061), the
/// Dark Elf's (1065) and the Vampiress's (1038, 1073); not the Gladiator's, the Dwarf's nor the
/// Daemon's (`0x5038F0`, `0x50AC00`, `0x506770`, `0x50E6C0`).
pub fn rundum_hops(art: u16) -> bool {
    matches!(art, 1020 | 1038 | 1061 | 1065 | 1069 | 1073)
}

/// How far a creature slides that a `Rundum` knocks back by a kick's roll after each strike: the
/// event of kind 3 of the whole value 200, whatever the creature's level, with no hit clip
/// (docs/re/arts.md, "The Dark Elf's `Rundum` knocks back").
pub const RUNDUM_KNOCKBACK: f32 = 200.0;

/// How far the `Rundum` `art` knocks back a creature it strikes, where a kick's roll lets it: the
/// Dark Elf's 1065 (`0x506770` at `0x5073CF` and `0x507882`) [`RUNDUM_KNOCKBACK`]; none for the
/// others, the Seraphim's whirling blow knocking by its own value ([`whirl_knockback`]).
pub fn rundum_knockback(art: u16) -> Option<f32> {
    (art == 1065).then_some(RUNDUM_KNOCKBACK)
}

/// How a `Rundum`'s first frame starts its regeneration: the Gladiator's, the Dwarf's, and the
/// Seraphim's 1020 and 1069 none (the Gladiator's and the Dwarf's at [`rundum_starts_late`], the
/// Seraphim's 1020 and 1069 at the first sub-state-1 tick, `0x504F37`–`0x504F61`), the Dark Elf's
/// 1065 its own id the group (`0x5070E8`), every other with the group 0 (`None`: the Vampiress's
/// 1038 and 1073 so its time to her bites and bats 1030 to 1037 too, `0x50EF94`); `Some(None)` a
/// start of no group, `None` no start.
pub fn rundum_starts(art: u16) -> Option<Option<u16>> {
    match art {
        GLADIATOR_RUNDUM | DWARF_RUNDUM | 1020 | 1069 => None,
        1065 => Some(Some(art)),
        _ => Some(None),
    }
}

/// The Gladiator's `Rundum` (`GUI_MOVE_RUNDUMSCHLAG` of his executor `0x4FF0B0`).
pub const GLADIATOR_RUNDUM: u16 = 1057;

/// What is left of its clip, as a part of it, below which the `Rundum` `art` starts its
/// regeneration, once, with the group 0, where its first frame starts none ([`rundum_starts`]):
/// the Gladiator's [`RUNDUM_LEFT`], at the run at which his bones first strike (`0x500CCC`–
/// `0x500D0C`), and the Dwarf's without a gun [`DWARF_RUNDUM_STARTS`] (`0x51556D`).
pub fn rundum_starts_late(art: u16) -> Option<f32> {
    match art {
        GLADIATOR_RUNDUM => Some(RUNDUM_LEFT),
        DWARF_RUNDUM => Some(DWARF_RUNDUM_STARTS),
        _ => None,
    }
}
/// The arts that `0x51D840` refuses while an effect of theirs holds on their maker (`0x582B00`):
/// 1005, 1015 and 1016 (`0x51DA48`, `0x51D9F5`), 1031, 1042, 1044 to 1048, 1082 and 1089 (the
/// byte table `0x51E0A0`), and 1018 and 1019 while either's does (`0x51DA8F`); for a spell (an
/// id below 1000), the keys of [`crate::spells::locked_by`].
pub fn refused_while(art: u16) -> &'static [u16] {
    if art < 1000 {
        return crate::spells::locked_by(art);
    }
    match art {
        1005 => &[1005],
        1015 => &[1015],
        1016 => &[1016],
        1018 | 1019 => &[1018, 1019],
        1031 => &[1031],
        1042 => &[1042],
        1044 => &[1044],
        1045 => &[1045],
        1046 => &[1046],
        1047 => &[1047],
        1048 => &[1048],
        1082 => &[1082],
        1089 => &[1089],
        _ => &[],
    }
}

/// Whether the effects whose keys refuse `art` of the launch type `launch` ([`refused_while`]) are
/// those of its target, where that is a creature (`0x51D840` at `0x51DA76`): a spell's, but of the
/// launch types 0 and 5; else, and for a weapon art always, its maker's.
pub fn locked_on_target(art: u16, launch: u8) -> bool {
    art < 1000 && !matches!(launch, 0 | 5)
}

/// Whether an art of the flags `flags` (the spell's `+0x90`, the weapon art's `+0x74`) may be made
/// on horseback, its rider holding a ranged weapon (a bow, a crossbow or a gun) where `bow`
/// (`0x4D25A0`, `0x4D1BE0`): with the bit 1 (on horseback only with a bow) and no bow, never; else
/// where the bit 0 (not on horseback) is clear.
pub fn on_horseback(flags: u8, bow: bool) -> bool {
    if flags & 2 == 0 || bow {
        flags & 1 == 0
    } else {
        false
    }
}

/// How fast an art's clip from the saddle plays ([`saddle_clip`]): at the rider's attack speed
/// over 100 (`0x584FE0`), or at the rate 1.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaddleRate {
    Attack,
    One,
}

/// The clip that the art `art` plays from the saddle in place of its own, where the executor's flag
/// of a rider (`+0x14` bit 2 and a mount at `+0x1EC`) gives it one, and its rate (docs/re/arts.md,
/// "The Gladiator's", "The Dark Elf's", "The Vampiress's" and "The Daemon's", "The blends of
/// the arts' clips"): the Gladiator's 1014, 1015 and 1016 the slot 169 (`0x502C35`,
/// `0x502C60`, `0x502C8B`) at their rate 1.0; the Dark Elf's arts 1044 to 1053 (of the launch types
/// 0, 2 and 5), the rider's 194 at his attack speed (`0x509DE7`'s cases, `0x50A0B8`); the
/// Vampiress's changeling 1022 and 1023, 1030 and 1031 the slot 197 at her attack speed
/// (`0x513CFA`, `0x513D9A`, `0x5136CA`, `0x513661`), her wolves 1026 and 1027, her awakening 1034
/// and her bats 1035 to 1037 the slot 199 so (`0x513C73`, `0x5138E3`, `0x513BEC`, `0x513B86`,
/// `0x513B1D`); the Daemon's forms 1097 to 1100 the rider's 197 at the rate 1.0 (`0x51BEA1` and its
/// like, the first call of each form's pair). A `Hardhit` plays the rider's attack of its class,
/// the spells their riding slots ([`crate::spells::riding_slot`]). The arts whose flags forbid
/// horseback never come to theirs.
pub fn saddle_clip(art: u16) -> Option<(u16, SaddleRate)> {
    Some(match art {
        1014..=1016 => (169, SaddleRate::One),
        1044..=1053 => (194, SaddleRate::Attack),
        1022 | 1023 | 1030 | 1031 => (197, SaddleRate::Attack),
        1026 | 1027 | 1034..=1037 => (199, SaddleRate::Attack),
        1097..=1100 => (197, SaddleRate::One),
        _ => return None,
    })
}

/// How the art `art` strikes: a spell that the game makes its cast ([`Style::Cast`], of its
/// clip's slot), each special art its own style, and the classes' own `Rundum`, `Hardhit`,
/// `Attacke` and `Kick`, which `0x581D40` finds for the generic 1000, 1001, 1002 and 1009 (the
/// Gladiator's 1057 to 1060 and the Seraphim's 1069 to 1072 read in their executors, the others'
/// `Attacke` by the same test of the reach; **hypothesis** for the other classes' `Rundum`,
/// `Hardhit` and `Kick`), and the generic `Hardhit` 1001 and `Attacke` 1002 themselves, which
/// their executor `0x50CD10` makes as its own; none for another.
pub fn style(art: u16) -> Option<Style> {
    if crate::spells::made(art) {
        return Some(Style::Cast(crate::spells::slot(art)));
    }
    if BOONS.contains(&art) {
        return Some(Style::Boon);
    }
    if art == 1082 {
        return Some(Style::Frenzy);
    }
    if art == 1019 {
        return Some(Style::Bolts);
    }
    if art == 1016 {
        return Some(Style::Glance);
    }
    if art == 1091 {
        return Some(Style::Charge);
    }
    if art == 1101 {
        return Some(Style::Ring);
    }
    if art == 1085 {
        return Some(Style::Flamer);
    }
    if art == 1086 {
        return Some(Style::Mortar);
    }
    if art == 1087 {
        return Some(Style::Cannon);
    }
    if art == 1103 {
        return Some(Style::Fan);
    }
    if art == 1102 {
        return Some(Style::Breath);
    }
    if art == SWEEP {
        return Some(Style::Sweep);
    }
    if art == HURL {
        return Some(Style::Hurl);
    }
    if art == 1012 {
        return Some(Style::Smite);
    }
    if art == 1054 {
        return Some(Style::Blades);
    }
    if art == 1013 {
        return Some(Style::Throw);
    }
    if art == 1020 {
        return Some(Style::Whirl);
    }
    if JUMPS.contains(&art) {
        return Some(Style::Jump);
    }
    if art == 1014 {
        return Some(Style::Roar);
    }
    if art == 1042 {
        return Some(Style::Viper);
    }
    if art == 1045 {
        return Some(Style::Ward);
    }
    if art == 1046 {
        return Some(Style::WardSpells);
    }
    if (1049..=1053).contains(&art) {
        return Some(Style::Trap);
    }
    if (1097..=1100).contains(&art) {
        return Some(Style::Form);
    }
    if art == 1005 {
        return Some(Style::Volley);
    }
    if matches!(art, 1004 | 1006 | 1007 | 1008) {
        return Some(Style::Arrow);
    }
    if art == 1043 {
        return Some(Style::Panther);
    }
    if art == 1022 || art == 1023 {
        return Some(Style::Changeling);
    }
    if art == 1028 || art == 1029 {
        return Some(Style::Dash);
    }
    if art == 1010 {
        return Some(Style::Backbreaker);
    }
    if art == 1030 {
        return Some(Style::Bite);
    }
    if art == 1024 || art == 1025 {
        return Some(Style::Dominate);
    }
    if art == 1026 || art == 1027 {
        return Some(Style::Summon);
    }
    if art == 1034 {
        return Some(Style::Raise);
    }
    if art == 1031 {
        return Some(Style::MasterBite);
    }
    if (1035..=1037).contains(&art) {
        return Some(Style::Bats);
    }
    if art == 1033 {
        return Some(Style::Kiss);
    }
    if art == 1001 {
        return Some(Style::Hardhit);
    }
    if art == 1002 {
        return Some(Style::Attacke);
    }
    OWN.iter()
        .zip([Style::Rundum, Style::Hardhit, Style::Attacke, Style::Kick])
        .find(|((_, own), _)| own.contains(&art))
        .map(|(_, style)| style)
}

/// The factor of a strike of the weapon art `record` at its level in play `level`, which its
/// executor sends with the strike: `L·[+0x54] + [+0x50]` at 53 bits, stored as a float.
pub fn factor(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    narrow(f64::from(level).mul_add(step, base))
}

/// The factor that a creature's strike event carries (`0x4EA3F0`): halved where it holds two
/// weapons or a weapon of kind 8, 0.5 for a factor of 0 or below.
pub fn held_factor(factor: f32, halved: bool) -> f32 {
    match (halved, factor <= 0.0) {
        (false, _) => factor,
        (true, true) => 0.5,
        (true, false) => factor * 0.5,
    }
}

/// The factor that each strike of the weapon art of `record` of a hero of the kind `kind` carries
/// at the level in play `level`, `halved` where he holds two weapons or a weapon of kind 8: the
/// strike's event's ([`held_factor`]) of its [`factor`], of the Gladiator's jump 1003's landing
/// factor ([`jump_quake`]); his hurled item 1013's whole, the event that its flight's step sends
/// itself taking it (`0x56BE95`; docs/re/arts.md, "The Gladiator's").
pub fn strike_factor(kind: u32, record: &WeaponArt, level: u32, halved: bool) -> f32 {
    match (kind, record.id) {
        (2, 1013) => factor(record, level),
        (2, 1003) => held_factor(jump_quake(record, level).1, halved),
        _ => held_factor(factor(record, level), halved),
    }
}

/// The damage multiplier of a weapon art `id` at level in play `level` for the statistics window
/// (`0x4D1EB0`, `0x6A6550`, `0x563FD0`; docs/re/character.md, "The hovered lines and their
/// panels"), with `halved` applied where dual-wielding halves strikes ([`held_factor`]):
/// [`factor`] halved for the regular weapon arts, [`jump_quake`]'s landing factor halved for
/// `1003`, [`hurl_factor`] for `1083`, `√L/W5C + W58` for `1024` and `1025`,
/// [`backbreaker_factor`] for `1010`, and `0.0` for any other id.
pub fn window_level_factor(id: u16, level: u32, weapon: &WeaponArt, halved: bool) -> f64 {
    match id {
        1000..=1002
        | 1012
        | 1013
        | 1015..=1017
        | 1020
        | 1031
        | 1033
        | 1038..=1040
        | 1054
        | 1057..=1059
        | 1061..=1063
        | 1065..=1067
        | 1069..=1071
        | 1073..=1075
        | 1078..=1080
        | 1084
        | 1090..=1092 => f64::from(held_factor(factor(weapon, level), halved)),
        1003 => f64::from(held_factor(jump_quake(weapon, level).1, halved)),
        1083 => f64::from(hurl_factor(weapon, level)),
        1024 | 1025 => {
            let step = f64::from(weapon.value_58[1]);
            let root = if step == 0.0 {
                0.0
            } else {
                f64::from(level).sqrt() / step
            };
            root + f64::from(weapon.value_58[0])
        }
        1010 => f64::from(backbreaker_factor(level)),
        _ => 0.0,
    }
}

/// A creature that an art may strike, as its executor finds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub id: u32,
    /// Its distance from the striker, or from the bone, in world units (`0x5370B0`).
    pub distance: u32,
    /// The reach of the striker and of it (`0x4DBC60`).
    pub reach: u32,
    /// Whether it lives and the striker may strike it (`0x549080`, `0x548F60`): [`attacke_target`]
    /// asks it of the others than its target, [`smitten`] does not, a strike at a dead one
    /// dropped as it resolves.
    pub hostile: bool,
    /// Whether it lives (`0x549080`): [`attacke_target`] keeps its target so, its hostility not
    /// asked.
    pub alive: bool,
}

/// Whether the blade of a [`Style::Blades`], its point `distance` from a creature of the size
/// `size` (`items.pak +0x14`, `arrows::size`), touches it, the item in the hand of the size
/// `blade` (`0x600340`: nearer than the sum of the two types' sizes, `0x428CE0`).
pub fn blade_touches(distance: f32, size: f32, blade: f32) -> bool {
    distance < size + blade
}

/// What is left of its clip, as a part of it, below which a [`Style::Smite`] strikes
/// (`0x4FF0B0`).
pub const SMITE_LEFT: f32 = 0.35;

/// The creatures that a [`Style::Smite`] strikes, by their ids: its target, if any, wherever it
/// stands, and every other of the hero's list of hostiles (`0xAD3CE0`, `others`, each its
/// distance from the target) nearer the target than the reach of its maker and the target,
/// `reach` (`0x5370B0` and `0x4DBC60` of the target).
pub fn smitten(target: Option<u32>, others: &[Candidate], reach: u32) -> Vec<u32> {
    target
        .into_iter()
        .chain(
            others
                .iter()
                .filter(|c| Some(c.id) != target && c.distance < reach)
                .map(|c| c.id),
        )
        .collect()
}

/// Whether the `Rundum` `art`, `done` of its clip played, looks for the creatures about its
/// bones: those that start their regeneration late ([`rundum_starts_late`]) from there on, the
/// Gladiator's while what is left of its clip is less than [`RUNDUM_LEFT`] of it (`0x4FF0B0` at
/// `0x500CCC`) and the Dwarf's without a gun less than [`DWARF_RUNDUM_STARTS`] (`0x515536`,
/// #4083); the Seraphim's (`0x5038F0` at `0x504F37`), the Dark Elf's and the Wood Elf's
/// throughout (docs/re/arts.md, "A `Rundum`'s run").
pub fn rundum_looks(art: u16, done: f32) -> bool {
    rundum_starts_late(art).is_none_or(|left| 1.0 - done < left)
}

/// The radius about a bone within which a `Rundum` of `record` at its level in play `level`
/// strikes (`0x4FF0B0`): `[+0x60] + [+0x64]·L` per cent of the reach `reach`.
pub fn rundum_radius(record: &WeaponArt, level: u32, reach: u32) -> f32 {
    let [base, step] = record.value_60.map(i64::from);
    let percent = base + step * i64::from(level);
    #[expect(
        clippy::cast_precision_loss,
        reason = "a radius in per cent of a reach, a few hundred, as the original's float"
    )]
    let (reach, percent) = (reach as f32, percent as f32);
    reach * percent * 0.01
}

/// The creature that a `Rundum` strikes by a bone of a weapon or a hand (`0x4FF0B0`): the nearest
/// of `candidates` (their distances from the bone) within 1,000 and its radius by its reach with
/// the striker (`radius`, [`rundum_radius`], as `0x4DBC60` gives it for each), unless it is the
/// one it struck last (`+0x190`) or may not be struck; candidates of the same distance keep the
/// first.
pub fn rundum_target(
    candidates: &[Candidate],
    radius: impl Fn(u32) -> f32,
    last: Option<u32>,
) -> Option<u32> {
    let mut nearest: Option<&Candidate> = None;
    for c in candidates {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a distance in world units, as the original's float"
        )]
        let within = (c.distance as f32) < radius(c.reach);
        if c.distance < RUNDUM_MOST && within && nearest.is_none_or(|n| c.distance < n.distance) {
            nearest = Some(c);
        }
    }
    nearest
        .filter(|c| c.hostile && Some(c.id) != last)
        .map(|c| c.id)
}

/// What a boon art gives its maker ([`Style::Boon`]): the part of its clip at which it gives
/// it, and each effect with its seconds; and as it starts, the keys whose effects it takes off
/// (`0x5888F0`) and the effects it gives then.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Boon {
    pub point: f32,
    pub effects: Vec<(Effect, f32)>,
    pub clears: Vec<u32>,
    pub starts: Vec<(Effect, f32)>,
    /// The keys whose effects it takes off at its point, before it gives its own.
    pub replaces: Vec<u32>,
    /// Whether it ends as it gives them, the rest of its clip cut (the Daemon's 1094).
    pub ends: bool,
}

/// What is left of the Seraphim's 1018's and 1019's clips, as a part of them, below which their
/// effects come (`0x5038F0`; docs/re/arts.md, "The Seraphim's").
const BFG_LEFT: f32 = 0.5;
const RAILGUN_LEFT: f32 = 0.35;

/// The boon of the art `record` at its level in play `level` (docs/re/arts.md, "The special
/// weapon arts"), each effect keyed by the art, the values `L·[+0x54] + [+0x50]` (`a`) and
/// `L·[+0x5C] + [+0x58]` (`b`):
///
/// - the Dark Elf's 1047 once what is left of its clip is below 0.3, the effects 1 (`A`'s
///   multiplier) of `a` and 6 (the poison damage's) of `b`, and 1048 below 0.2 the effects 2
///   (`D`'s multiplier) of `a` and 12 (the regeneration) of `b`, each for `L·[+0x64] + [+0x60]`
///   seconds (`0x506770`);
/// - the Gladiator's 1015 below 0.3 the effects 1 and 2 of `a` for `b` seconds (`0x4FF0B0`);
/// - the Seraphim's 1018 below 0.5 the effect [`BFG`] of the whole value `L` for `b` seconds,
///   its clip playing on to its end (`0x5038F0`, `0x503B52`; seen: 30 s at the level 1),
///   and her 1019 below 0.35 the effect [`RAILGUN`] so (its object 844 left out);
/// - the Dwarf's 1089 below 0.2 the effects 1 of `a` and 2 of `b` for `L·[+0x64] + [+0x60]`
///   hundredths of a second (`0x514790`; to the hero, whom `0x51D840` refuses it while they
///   hold, and to each of his followers with half the second value for both, its own of them
///   raised by `0x5904E0` where they hold: `war_cry_signs::share` of the game);
/// - the Dwarf's 1082 below 0.9 the effect [`FRENZY`] of the whole value `b` and the value
///   `[+0x60]` for `a` seconds (`0x514790` at `0x516040`);
/// - the Daemon's 1094 (`0x5192E0`): as it starts, the effects keyed by 1094, 1097 to 1100 and
///   [`DAEMON_FORM`] off and the effect 50 for 10 s keyed by 1094 (`0x51BBC5`); below 0.3 the
///   effect 50 keyed by 1094, and the effects 2 of `b` and 52 (the attack speed and the pace) of
///   `(L·[+0x64] + [+0x60]) / 100` keyed by [`DAEMON_FORM`], each for `a` seconds at most 180,
///   times `flight` (set 59's, `crate::set_bonuses::Stats::flight_times`, `0x519A5E`);
///
/// none for another.
pub fn boon(record: &WeaponArt, level: u32, flight: f32) -> Option<Boon> {
    let l = f64::from(level);
    let by_level = |[base, step]: [f32; 2]| narrow(l.mul_add(f64::from(step), f64::from(base)));
    let whole = |[base, step]: [i32; 2]| l.mul_add(f64::from(step), f64::from(base));
    let (a, b) = (by_level(record.factor), by_level(record.value_58));
    let keyed = |id, value, art| Effect {
        id,
        whole: 0,
        value,
        art,
        level: 0,
    };
    if record.id == 1094 {
        let art = u32::from(record.id);
        let seconds = a.min(FORM_SECONDS_MOST) * flight;
        let quickens = narrow(whole(record.value_60) * 0.01);
        return Some(Boon {
            point: 0.7,
            effects: vec![
                (keyed(FORMED, 0.0, art), seconds),
                (
                    keyed(crate::fight::effects::DEFENCE, b, DAEMON_FORM),
                    seconds,
                ),
                (
                    keyed(crate::fight::effects::QUICKENS, quickens, DAEMON_FORM),
                    seconds,
                ),
            ],
            clears: vec![1094, 1097, 1098, 1099, 1100, DAEMON_FORM],
            starts: vec![(keyed(FORMED, 0.0, art), 10.0)],
            replaces: Vec::new(),
            // Its second run plays her standing slot, her form's, over the clip 150 before its
            // end (`0x593320`; seen).
            ends: true,
        });
    }
    // The Seraphim's 1018 and 1019 their effects of the whole value `L`, their clips playing on
    // to their ends, which lift her and raise the staff (`0x5038F0`, `0x503B52`).
    if let Some((id, point)) = match record.id {
        1018 => Some((BFG, 1.0 - BFG_LEFT)),
        1019 => Some((RAILGUN, 1.0 - RAILGUN_LEFT)),
        _ => None,
    } {
        let given = Effect {
            id,
            whole: i32::try_from(level).unwrap_or(i32::MAX),
            value: 0.0,
            art: u32::from(record.id),
            level: 0,
        };
        return Some(Boon {
            point,
            effects: vec![(given, b)],
            clears: Vec::new(),
            starts: Vec::new(),
            replaces: Vec::new(),
            ends: false,
        });
    }
    // The Dwarf's 1082 below 0.9 its effect 47 of the whole value `b`, the value `[+0x60]` and
    // the list word of its berserk's per cent for `a` seconds, keyed by it (`0x514790` at
    // `0x516040`).
    if record.id == 1082 {
        let frenzy = Effect {
            id: FRENZY,
            whole: i32::try_from(whole_units(f64::from(b))).unwrap_or(0),
            value: narrow(f64::from(record.value_60[0])),
            art: u32::from(record.id),
            level: berserk(record, level),
        };
        return Some(Boon {
            point: 0.1,
            effects: vec![(frenzy, a)],
            clears: Vec::new(),
            starts: Vec::new(),
            replaces: Vec::new(),
            ends: false,
        });
    }
    let (point, effects, seconds) = match record.id {
        1047 => (0.7, [(1, a), (6, b)], narrow(whole(record.value_60))),
        1048 => (0.8, [(2, a), (12, b)], narrow(whole(record.value_60))),
        1015 => (0.7, [(1, a), (2, a)], b),
        1089 => (0.8, [(1, a), (2, b)], narrow(whole(record.value_60) * 0.01)),
        _ => return None,
    };
    let effect = |(id, value)| (keyed(id, value, u32::from(record.id)), seconds);
    Some(Boon {
        point,
        effects: effects.into_iter().map(effect).collect(),
        clears: Vec::new(),
        starts: Vec::new(),
        replaces: Vec::new(),
        ends: false,
    })
}

/// The Daemon's battle form art whose key (`0x449`) applies `Kampfdaemonbremse` to her attack
/// speed (`0x584FE0`; docs/re/arts.md, "The effects").
pub const BATTLE_FORM: u16 = 1097;

/// The attack speed brake for a creature of type `kind`, holding an effect keyed by [`BATTLE_FORM`]
/// (`0x449`), with the balance's `Kampfdaemonbremse` `factor` (`0x584FE0`): `Some(factor)` for the
/// Daemon (type 9) while the effect holds, `None` otherwise.
pub fn daemon_brake(kind: u32, holds_form: bool, factor: f32) -> Option<f32> {
    (kind == 9 && holds_form).then_some(factor)
}

/// The attack speed of a creature whose stats give `speed`, its frenzy `frenzy`, and whose Daemon
/// battle-form brake is `brake` (`Kampfdaemonbremse`, `Balance.bin +0x1270`, applied only for the
/// Daemon while an effect keyed by `0x449` holds, [`daemon_brake`]) (`0x584FE0`): their sum
/// truncated, times `brake` where given, then at most [`crate::fight::SPEED_MOST`].
pub fn quickened(speed: f32, frenzy: f32, brake: Option<f32>) -> f32 {
    let base = (speed + frenzy).trunc();
    let scaled = match brake {
        Some(factor) => base * factor,
        None => base,
    };
    scaled.min(crate::fight::SPEED_MOST)
}

/// What is left of a kick's clip, as a part of it, below which it strikes (docs/re/arts.md, "The
/// kicks"): the Gladiator's (`0x4FF0B0` at `0x5019D6`) and his with a weapon of class 2 or 3, the
/// Seraphim's (`0x5038F0` at `0x50408E`), the Dark Elf's 1068 (`0x506770` at `0x507A6A`) and the
/// Vampiress's 1076 and 1041 (`0x50E6C0` at `0x5125AE`).
const GLADIATOR_KICK_LEFT: f32 = 0.4;
const GLADIATOR_HEAVY_KICK_LEFT: f32 = 0.45;
const SERAPHIM_KICK_LEFT: f32 = 0.6;
const DARK_ELF_KICK_LEFT: f32 = 0.65;
const VAMPIRESS_KICK_LEFT: f32 = 0.45;

/// The share of its clip played at which a kick strikes, of a creature of type `kind` holding
/// what is of `class` (docs/re/arts.md, "The kicks"): once what is left of the clip is less than
/// its class's part ([`GLADIATOR_KICK_LEFT`], [`GLADIATOR_HEAVY_KICK_LEFT`],
/// [`SERAPHIM_KICK_LEFT`], [`DARK_ELF_KICK_LEFT`], [`VAMPIRESS_KICK_LEFT`]); none for the Wood
/// Elf's 1064 and the generic 1009, whose executors hold no case for them after their first run,
/// so that they strike nothing.
pub fn kick_point(kind: u32, class: u8) -> Option<f32> {
    let left = match (kind, class) {
        (1, _) => SERAPHIM_KICK_LEFT,
        (2, 2 | 3) => GLADIATOR_HEAVY_KICK_LEFT,
        (2, _) => GLADIATOR_KICK_LEFT,
        (4, _) => DARK_ELF_KICK_LEFT,
        (6 | 7, _) => VAMPIRESS_KICK_LEFT,
        _ => return None,
    };
    Some(1.0 - left)
}

/// A kick's knockback chance's factors for a boss and for a big type (`0x4FC9D0`).
const KNOCKBACK_BOSS: f32 = 0.769_230_8;
const KNOCKBACK_BIG: f32 = 0.833_333_3;

/// The chance in per cent that a kick of the level in play `level` knocks back its target of
/// type `creature` and level `target` (`0x4FC9D0`): `100 · 5L/M`, 0 for a target of level 0 and
/// for the types that no kick moves, times 1/1.3 for a boss (`+0x1F4` bit `0x80000`) and 1/1.2
/// for a big type (`Creature.pak` flags bit `0x02`, `0x426CB0`); a roll of 0 to 99 below it
/// knocks the target back. `M` is the target's level as it stands for a creature (`+0x3FE`), the
/// difficulty's for a player's (`0x552230`, not here).
pub fn knockback_chance(level: u32, (creature, target): (u32, u32), boss: bool, big: bool) -> f32 {
    const UNMOVED: [u32; 28] = [
        52, 53, 55, 74, 88, 100, 101, 102, 103, 136, 137, 141, 144, 182, 183, 185, 237, 250, 251,
        252, 336, 348, 360, 363, 365, 367, 701, 1249,
    ];
    if target == 0 || UNMOVED.contains(&creature) {
        return 0.0;
    }
    let mut chance = narrow(f64::from(5 * level) / f64::from(target));
    if boss {
        chance *= KNOCKBACK_BOSS;
    }
    if big {
        chance *= KNOCKBACK_BIG;
    }
    chance * 100.0
}

/// The spell of the first table that the weapon art `art` casts (`0x4D1E10`): 1018 (8), 1019
/// (51), 1044 (47) and the Dark Elf's traps 1049 to 1053 ([`trap_spell`]); none for another.
pub fn cast_spell(art: u16) -> Option<u16> {
    match art {
        1018 => Some(8),
        1019 => Some(51),
        1044 => Some(47),
        1049..=1053 => Some(trap_spell(art)),
        _ => None,
    }
}

/// The ratio `min(1, 5·L/M)` of a kick's reach and knockback (`0x4FF0B0`, `0x5893B0`), 1 for a
/// target level of 0.
pub fn kick_ratio(level: u32, target: u32) -> f64 {
    if target == 0 {
        1.0
    } else {
        (f64::from(5 * level) / f64::from(target)).min(1.0)
    }
}

/// How far a kick of `record` at the level in play `level` knocks back its target of level
/// `target` (`0x4FF0B0`): `[+0x60] · min(1, 5L/M)` in whole units, none at 10 or less; the
/// target slides away from the kicker at [`KNOCKBACK_SPEED`] until it has gone that far
/// (`0x594D12`).
pub fn knockback(record: &WeaponArt, level: u32, target: u32) -> Option<u32> {
    let ratio = kick_ratio(level, target);
    let distance = whole_units(f64::from(record.value_60[0]) * ratio);
    u32::try_from(distance)
        .ok()
        .filter(|&distance| distance > 10)
}

/// How far a creature that a [`Style::Whirl`] of `record` at the level in play `level` knocks
/// back slides (`0x5038F0` at `0x50522A`): the event of kind 3 with the whole value
/// `[+0x58] + [+0x5C]·L`, 170 + 5·L for 1020, whatever the target's level.
pub fn whirl_knockback(record: &WeaponArt, level: u32) -> u32 {
    let [base, step] = record.value_58.map(f64::from);
    u32::try_from(whole_units(f64::from(level).mul_add(step, base))).unwrap_or(0)
}

/// A whole number of units, as the original's `_ftol` truncates it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a distance of a few thousand units at most, truncated as the original's _ftol"
)]
fn whole_units(value: f64) -> i64 {
    value
        .trunc()
        .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i64
}

/// Whether a strike of an art at the hit point `point` is due, `done` of its clip played: past
/// the point (the executors wait while what is left of the clip is at least `1 − point` of it).
pub fn due(point: f32, done: f32) -> bool {
    done > point
}

/// How far from its target a creature makes an art of the record's distance `distance`, and how
/// near that it must stand at the order (`0x4FD0F0`, `0x4FD420`): 100 to 250 the reach of the two
/// creatures `reach`, within 10 of it; 1 to 99 the distance itself, within 10 of it (1010's 80,
/// the one such record); 0 where it stands; none for another, the jumps' below 0 among them (not
/// here). A rider's is 120 ([`RIDER_WITHIN`]).
pub fn made_from(distance: i32, reach: f32) -> Option<(f32, f32)> {
    match distance {
        0 => Some((0.0, f32::INFINITY)),
        1..=99 => Some((narrow(f64::from(distance)), MADE_WITHIN)),
        100..=250 => Some((reach, MADE_WITHIN)),
        _ => None,
    }
}

/// How near the distance an art is made from its creature must stand at the order (`0x4FD0F0`).
const MADE_WITHIN: f32 = 10.0;

/// How near it a rider must stand (`0x4FE630`).
pub const RIDER_WITHIN: f32 = 120.0;

/// How far short of an art's distance, and beyond it, a creature that walks to it or steps back
/// from its target makes the art at a tick of the world (`0x4FDB3F`, `0x4FDB8A`, `0x4FDE34`).
const MOVING_SHORT: f32 = 35.0;
const MOVING_BEYOND: f32 = 30.0;

/// What a creature does about an art it is to make from `at` of its target (docs/re/arts.md,
/// "The order's distance").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// It makes it where it stands.
    Make,
    /// It walks to its target.
    Approach,
    /// It steps back from its target, too near, walking backwards.
    StepBack,
}

/// What the order does about an art made from `at` within `within` of its target
/// ([`made_from`]), its creature `distance` from the target (`0x4FD0F0`'s state 0, `0x4FE630`):
/// makes it at once where it needs no distance or within `within` of it on either side, else
/// walks to the target, or steps back from one too near.
pub fn at_order(at: f32, within: f32, distance: f32) -> Reach {
    if at <= 0.0 || (distance - at).abs() <= within {
        Reach::Make
    } else if distance > at {
        Reach::Approach
    } else {
        Reach::StepBack
    }
}

/// What a creature walking to the distance `at` of an art does at a tick of the world, `distance`
/// from its target (`0x4FD0F0`'s state 1): more than 30 beyond it, walks to the target again
/// (`0x4FDB3F`); more than 35 short of it, steps back again (`0x4FDB8A`); else makes it at once
/// (`0x4FDE34`).
pub fn on_the_way(at: f32, distance: f32) -> Reach {
    if distance > at + MOVING_BEYOND {
        Reach::Approach
    } else if distance < at - MOVING_SHORT {
        Reach::StepBack
    } else {
        Reach::Make
    }
}

/// The points, in order, that a creature at `maker` tries to step back to from its target at
/// `target`, to make an art from `at` (`0x4FE630`): `at` from the target on the line from it
/// through the maker (on the target where the two share their place), then that offset turned
/// about the target by `i · 22.5` for `i` from 1 to 15, the float handed to the cosine and the
/// sine as radians (**hypothesis**: degrees were meant). The world's `x` and `z`.
pub fn step_back_points(maker: [f32; 2], target: [f32; 2], at: f32) -> Vec<[f32; 2]> {
    turned(maker, target, at, (0..16).map(|i| f64::from(i) * 22.5))
}

/// The points that a creature stepping back tries again at a tick of the world, more than 35
/// short of the distance (`0x4FDB8A`–`0x4FDD98`): as [`step_back_points`]' first, then that offset
/// turned by `±k · 45` for `k` from 1 to 7, + for an odd `k`, as radians.
pub fn step_back_again(maker: [f32; 2], target: [f32; 2], at: f32) -> Vec<[f32; 2]> {
    let angles = (0..8).map(|k: i32| {
        let sign = if k % 2 == 1 { 1.0 } else { -1.0 };
        sign * f64::from(k) * 45.0
    });
    turned(maker, target, at, angles)
}

/// The target less `at` times the unit vector from `maker` to it, turned about the target by
/// each of `angles` in radians (`x cos a − y sin a`, `x sin a + y cos a`).
fn turned(
    maker: [f32; 2],
    target: [f32; 2],
    at: f32,
    angles: impl Iterator<Item = f64>,
) -> Vec<[f32; 2]> {
    let [dx, dy] = [
        f64::from(target[0] - maker[0]),
        f64::from(target[1] - maker[1]),
    ];
    let length = dx.hypot(dy);
    let (ux, uy) = if length > 0.0 {
        (dx / length, dy / length)
    } else {
        (0.0, 0.0)
    };
    let (ox, oy) = (-f64::from(at) * ux, -f64::from(at) * uy);
    angles
        .map(|a| {
            let (sin, cos) = a.sin_cos();
            [
                target[0] + narrow(ox * cos - oy * sin),
                target[1] + narrow(ox * sin + oy * cos),
            ]
        })
        .collect()
}

/// The jumps, the Gladiator's 1003, the Seraphim's 1017 and the Vampiress's 1032, of the style
/// [`Style::Jump`], which the order makes where their creature stands, whatever their record's
/// distance, once a straight way leads to the target (`0x4FD0F0`, `0x4FCC80`; [`order_distance`]),
/// and to which a combo's step gives another creature always (`0x4FE870`, #3433).
pub const JUMPS: [u16; 3] = [1003, 1017, 1032];

/// The `Rundum` with a bow (1061; docs/re/arts.md, "The Wood Elf's"): every class's own
/// `Rundum` (1057, 1061, 1065, 1069, 1073, 1078) made with a bow or a crossbow in hand is a shot
/// made where the hero stands (each class's executor at its first run, the Wood Elf's
/// `0x50AC00` at its case `0x425`): of [`bow_rundum_arrows`] arrows of the type 3069, each
/// striking by 1061's own factor at the class's own art's level. The Daemon's 1090, which the
/// tooltip's map turns too (docs/re/arts.md, "The art's tooltip"), has no record.
pub const BOW_RUNDUM: u16 = 1061;

/// Whether the art `art`, made through the executor of the hero's type `executor`
/// (`crate::casts::executor`) with what is of the executor's class `class` in hand
/// ([`executors_class`]), is refused at its first run: the Seraphim's (1) hurled weapon 1013,
/// whirling blow 1020 and hurled blades 1054 with a bow or a crossbow (the classes 7 and 12),
/// which play no clip and start no regeneration, their streaks laid on the clip in play all the
/// same (`0x50619A`–`0x5061A4`, `0x5061F1`; docs/re/arts.md, "The hurled blades, 1054
/// (`GUI_MOVE_SCHLEUDERKLINGEN`) and 1013 here", "A refused art's later runs").
pub fn refused_with_bow(executor: u32, art: u16, class: u8) -> bool {
    executor == 1 && matches!(art, 1013 | 1020 | 1054) && matches!(class, 7 | 12)
}

/// Whether the art `art` is a class's own `Rundum`, which a bow makes [`BOW_RUNDUM`].
pub fn bow_rundum(art: u16) -> bool {
    matches!(art, 1057 | 1061 | 1065 | 1069 | 1073 | 1078)
}

/// The leaps and the Wood Elf's special arrows, whose launch test Ctrl held skips whatever the
/// hand holds (`0x4FD21E`–`0x4FD22B`, `0x4FD320`–`0x4FD348`).
const CTRL_SKIPS: [u16; 7] = [1003, 1004, 1006, 1007, 1008, 1017, 1032];

/// The bow arts of the heroes' types, whose launch test Ctrl held skips with a bow or a crossbow
/// in the right hand (the table `0x4FE840`, `0x4FD23E`–`0x4FD317`): the Seraphim's (1), the
/// Gladiator's (2), the Dark Elf's (4), the Wood Elf's (5), the Vampiress's (6), the Dwarf's (8)
/// and the Daemon's (9); the types 3 and 7 none.
const CTRL_BOW_ARTS: [(u32, RangeInclusive<u16>); 7] = [
    (1, 1069..=1071),
    (2, 1057..=1059),
    (4, 1065..=1067),
    (5, 1061..=1063),
    (6, 1073..=1075),
    (8, 1078..=1080),
    (9, 1092..=1092),
];

/// Whether Ctrl held as the order of `art` runs skips its launch test, the hero of the type
/// `kind` with what is of the class `class` in its right hand (`0x546F80(0)`), so that the art
/// is made at the point clicked (`0x4FD462`; docs/re/arts.md, "An art in a strike"): the leaps
/// and the special arrows whatever it holds ([`CTRL_SKIPS`]), its type's bow arts with a bow or
/// a crossbow, the classes 7 and 12 ([`CTRL_BOW_ARTS`]).
pub fn launch_skipped(art: u16, kind: u32, class: u8) -> bool {
    CTRL_SKIPS.contains(&art)
        || (matches!(class, 7 | 12)
            && CTRL_BOW_ARTS
                .iter()
                .any(|(of, arts)| *of == kind && arts.contains(&art)))
}

/// How many arrows the `Rundum` or the `Attacke` with a bow at the level in play `level` looses
/// (`+0x261`): `min(L + 1, 5)`, which the multi-shot multiplies.
pub fn bow_rundum_arrows(level: u32) -> u32 {
    (level + 1).min(5)
}

/// The `Hardhit` with a bow (1062; docs/re/arts.md, "The Wood Elf's"): every class's own
/// `Hardhit` (1058, 1062, 1066, 1070, 1074, 1079) made with a bow or a crossbow in hand is a shot
/// made where the hero stands, its regeneration started at the order, of one arrow of the type
/// 3068, a ray (`crate::arrows::Arrow::ray`), striking by 1062's own factor at the class's own
/// art's level (`0x580A10` takes 1062 for it; `0x4D1AF0(0x426)` at `0x5BCC45`).
pub const BOW_HARDHIT: u16 = 1062;

/// The `Attacke` with a bow (1063): every class's own `Attacke` (1059, 1063, 1067, 1071,
/// 1075, 1080, and the Daemon's 1092, `0x51B475`) made with a bow or a crossbow in hand is a shot
/// made where the hero stands, its regeneration started at the order, of [`bow_rundum_arrows`]
/// arrows of the class's own art's level, of the type 3079, fanned by 0.01 rad, each striking by
/// 1063's own factor at the level in play of 1063 itself (`0x4D1AF0(0x427)` at `0x5BCB5E`),
/// which `0x580A10` does not take for a class's own: a hero that does not hold 1063, every one
/// but the Wood Elf, strikes at its level 0 (a quirk).
pub const BOW_ATTACKE: u16 = 1063;

/// Whether the art `art` is a class's own `Hardhit`, which a bow makes [`BOW_HARDHIT`].
pub fn bow_hardhit(art: u16) -> bool {
    matches!(art, 1058 | 1062 | 1066 | 1070 | 1074 | 1079)
}

/// Whether the art `art` is a class's own `Attacke`, which a bow makes [`BOW_ATTACKE`].
pub fn bow_attacke(art: u16) -> bool {
    matches!(art, 1059 | 1063 | 1067 | 1071 | 1075 | 1080 | 1092)
}

/// The distance the order makes the art `art` of the record's distance `distance` from
/// ([`made_from`]): 0 for the [`JUMPS`], else the record's.
pub fn order_distance(art: u16, distance: i32) -> i32 {
    if JUMPS.contains(&art) { 0 } else { distance }
}

/// Whether an art's first run wants a straight way to its target before it turns its maker: one
/// of the launch type `launch` 1 made from the record's distance `distance` above 0 (`+0x4C`,
/// `+0x48`), its shots with a bow among them; without the way the maker stands with no turn and
/// the art ends (the executors' first runs, `0x502348`, `0x5059EF`, `0x509B6B`, `0x50BF36`,
/// `0x50DFE3`, `0x51317C`, `0x51852B`, `0x51B38A`; docs/re/arts.md, "The maker's turn").
pub fn first_run_tests_way(launch: u8, distance: i32) -> bool {
    launch == 1 && distance > 0
}

/// Whether the maker of `art` holds `+0x200` bit `0x10`, `acts` the acts the art has made (the
/// game's count of them, a jump's flight 1 and its landing 2, the flamethrower's flames 1 and
/// their end 2): the bit by which a walk's event is dropped (`0x52EE6B`; docs/re/arts.md, "A walk
/// while an art plays") and a strike's event 5 returns before what follows its damage
/// (`0x534FB2`; docs/re/fight.md, "A strike at a holder of the bit `0x10`"), the event `0x100`
/// too (`0x52FA63`).
/// The jumps 1003 and 1017 hold it from their first run to their landing, the Vampiress's 1022
/// and 1023 until her change, the backbreaker 1010 until its let-go (`0x5019BD`) and the Daemon's
/// 1094 until its point (`0x519B6B`); the Seraphim's 1018 and 1019 and the Daemon's charge 1091
/// to their end; the Vampiress's bite 1030 from its act to its end, and the Dwarf's flamethrower
/// 1085 from its flames to their end (`0x517212`). No other art sets it.
pub fn holds_bit(art: u16, acts: usize) -> bool {
    match art {
        1003 | 1017 => acts < 2,
        1010 | 1022 | 1023 | 1094 => acts == 0,
        1018 | 1019 | 1091 => true,
        1030 => acts > 0,
        1085 => acts == 1,
        _ => false,
    }
}

/// How high a jump of the length `distance` flies at the part `t` of its flight, in units of the
/// models' height (`0x44DED0`, `0x44DFE0`): the distance over [`JUMP_PARTS`] at its middle
/// ([`arc`]).
pub fn jump_height(distance: f32, t: f32) -> f32 {
    arc(distance / JUMP_PARTS, t)
}

/// The parts of a jump's length that its middle flies high (the float 1/12 at `0x891070`).
const JUMP_PARTS: f32 = 12.0;

/// How high a flight whose middle is `peak` high flies at the part `t` of it, in units of the
/// models' height (`0x44DFE0`): on a parabola from the ground to the ground.
pub fn arc(peak: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    peak * (1.0 - 4.0 * (t - 0.5) * (t - 0.5))
}

/// The parts of its line at which a flight's step at the part `t` of its time tests the cells of
/// its way (`0x44DFE0`, its arc's branch at `0x44E149`): from `t/15` on by `t/5` while below
/// `1.1·t`, six for any `t` above 0, the last some 7% beyond `t`.
pub fn flight_samples(t: f32) -> impl Iterator<Item = f32> {
    (0..=6_u8)
        .map(move |k| t / 15.0 + t * 0.2 * f32::from(k))
        .take_while(move |&part| part < 1.1 * t)
}

/// The part of its velocity by which a thrown object moves, and by which its velocity falls, each
/// second (`0x44DFE0`).
pub const THROW_DRAG: f32 = 0.1;
/// How fast a thrown object falls faster each second (`0x44DFE0`).
pub const THROW_GRAVITY: f32 = 290.81;
/// How fast the Dwarf's 1083 throws its target up (`0x44DED0`'s third argument).
pub const THROW_RISE: f32 = 80.0;
/// The part of a flyer's speed that a creature it knocks over flies on at, and that it keeps
/// (`0x44DFE0`'s blows).
pub const BOWL_KEEPS: f32 = 0.9;
/// How long a creature that a flyer knocks over is held, in seconds.
pub const BOWL_HOLD: f32 = 2.0;

/// The flight of a thrown object (`0x44DED0` in its throw mode, its step `0x44DFE0`): its
/// velocity on the ground, its rise and its height over the ground.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the drops' flight, which the game's saves' layout test traces by name; RON
// writes no struct names.
#[serde(rename = "ArtFlight")]
pub struct Flight {
    pub velocity: [f32; 2],
    pub rise: f32,
    pub height: f32,
}

impl Flight {
    /// A flight of the velocity `velocity` on the ground and the rise `rise`, from the ground.
    pub fn new(velocity: [f32; 2], rise: f32) -> Self {
        Self {
            velocity,
            rise,
            height: 0.0,
        }
    }

    /// Moves it on by `dt` seconds: its place on the ground by [`THROW_DRAG`] of its velocity, its
    /// height by its rise; its velocity falls by that part of itself, its rise by
    /// [`THROW_GRAVITY`]; the step on the ground it took.
    pub fn step(&mut self, dt: f32) -> [f32; 2] {
        let moved = self.velocity.map(|v| THROW_DRAG * v * dt);
        self.velocity = self.velocity.map(|v| v - THROW_DRAG * v * dt);
        self.height += self.rise * dt;
        self.rise -= THROW_GRAVITY * dt;
        moved
    }

    /// Whether it has come down to the ground, its flight over.
    pub fn landed(&self) -> bool {
        self.height <= 0.0 && self.rise < 0.0
    }

    /// Its speed on the ground.
    pub fn speed(&self) -> f32 {
        self.velocity[0].hypot(self.velocity[1])
    }
}

/// A damage's whole hundredths, truncated, none below 0.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a hurled item's damage, a few hundred at most, in hundredths"
)]
fn hundredths(damage: f64) -> i32 {
    (damage.max(0.0) * 100.0).floor() as i32
}

/// The flight of a creature that a flyer of the velocity `velocity` knocks over, the line from the
/// flyer to it `to_it` (`0x44DFE0`'s blows): along the sum of the flyer's heading and that line,
/// made a unit, at [`BOWL_KEEPS`] of the flyer's speed, its rise `0.9·|v|·90/3500`.
pub fn bowled(velocity: [f32; 2], to_it: [f32; 2]) -> Flight {
    let unit = |[x, y]: [f32; 2]| {
        let length = x.hypot(y);
        if length > f32::EPSILON {
            [x / length, y / length]
        } else {
            [0.0, 0.0]
        }
    };
    let speed = velocity[0].hypot(velocity[1]);
    let [hx, hy] = unit(velocity);
    let [lx, ly] = unit(to_it);
    let [dx, dy] = unit([hx + lx, hy + ly]);
    let keeps = BOWL_KEEPS * speed;
    Flight::new([dx * keeps, dy * keeps], keeps * 90.0 / 3500.0)
}

/// The table an art is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Table {
    /// The first, the spells.
    Spells,
    /// The second, the weapon arts.
    WeaponArts,
}

impl Table {
    /// The stats' number of the table: 1 or 2.
    pub fn number(self) -> u32 {
        match self {
            Self::Spells => 1,
            Self::WeaponArts => 2,
        }
    }

    /// The table of the stats' number `number`.
    pub fn of_number(number: u32) -> Option<Self> {
        match number {
            1 => Some(Self::Spells),
            2 => Some(Self::WeaponArts),
            _ => None,
        }
    }
}

/// An entry of a creature's list of arts (the stats' `+0x102`, 22 bytes each).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Entry {
    pub table: Table,
    pub art: u16,
    pub level: u8,
    /// A bonus to the level, of the items and the sets (`0x571710`).
    pub bonus: u8,
    /// [`TAUGHT`], and the shortcut's slot in the high byte (`0x580C80`, `0x580D00`).
    pub flags: u16,
    /// The regeneration time, in seconds.
    pub time: f32,
    /// The regeneration's factor, 1.0 (`0x571080`).
    pub factor: f32,
    /// The regeneration still to run, in seconds.
    pub remaining: f32,
}

impl Entry {
    /// A template's or hero file's entry, as the hero's disk loader reads it (`0x585260`); none
    /// of a table but the two.
    pub fn of_template(art: &HeroArt) -> Option<Self> {
        Some(Self {
            table: Table::of_number(art.table)?,
            art: art.id,
            level: art.level,
            bonus: art.bonus,
            flags: art.flags,
            time: art.time,
            factor: art.factor,
            remaining: art.remaining,
        })
    }

    /// Whether it is new to the spells page ([`TAUGHT`]).
    pub fn taught(&self) -> bool {
        self.flags & TAUGHT != 0
    }

    /// The shortcut's slot, 0 for none.
    pub fn slot(&self) -> u8 {
        self.flags.to_be_bytes()[0]
    }

    /// The level in play: the level and the bonus.
    pub fn in_play(&self) -> u32 {
        u32::from(self.level) + u32::from(self.bonus)
    }

    /// The kind whose uses start its regeneration ([`kind_of`]).
    pub fn kind(&self) -> Table {
        kind_of(self.art, self.table)
    }

    /// Whether it regenerates at the spells' speed (`0x562730`): an art of the first table, and
    /// 1019; 1085 to 1087, which start as spells, run at the weapon arts'.
    fn at_spells_speed(&self) -> bool {
        self.table == Table::Spells || self.art == 1019
    }
}

/// The table an art of id `art` belongs to by id: spells below 1000, weapon arts from 1000 up.
pub fn table_of(art: u16) -> Table {
    if art < 1000 {
        Table::Spells
    } else {
        Table::WeaponArts
    }
}

/// The kind whose uses start the regeneration of `art` of `table` (`0x562470`): its table's, the
/// spells' for 1019 and 1085 to 1087.
pub fn kind_of(art: u16, table: Table) -> Table {
    if matches!(art, 1019 | 1085..=1087) {
        Table::Spells
    } else {
        table
    }
}

/// The kind whose uses start the regeneration of `art` by its id alone ([`table_of`], [`kind_of`]).
pub fn art_kind(art: u16) -> Table {
    kind_of(art, table_of(art))
}

/// A creature as its arts take it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Creature {
    /// Its type (`+0x10`): a hero's is its class, 1 the Seraphim to 9 the Daemon (6 and 7 the
    /// Vampiress by day and by night).
    pub kind: u32,
    /// Its level (the stats' `+0x56`).
    pub level: u32,
    /// Whether it is a player's.
    pub player: bool,
}

/// Whether the executor of the hero of the creature type `kind` turns him as `art` starts, at once
/// and before its clip, where the order names no living creature for its target: to the dead one
/// it names, else to the order's point (docs/re/arts.md, "The maker's turn"). The Seraphim's (1),
/// the Gladiator's (2), the Dark Elf's (4) and the Vampiress's (6, 7) do for every art, in the
/// block that each art passes before the switch of its clips; the Dwarf's (8) for his cannon's
/// 1085 to 1087 and the Daemon's (9) for 1091, 1094, her forms 1097 to 1100, 1102 and 1103, in
/// their own cases; the Mage's, the Wood Elf's and the others' never, which turn him only to a
/// living target.
pub fn turns_to_point(kind: u32, art: u16) -> bool {
    match kind {
        1 | 2 | 4 | 6 | 7 => true,
        8 => matches!(art, 1085..=1087),
        9 => matches!(art, 1091 | 1094 | 1097..=1100 | 1102 | 1103),
        _ => false,
    }
}

/// How the executor of the hero of the creature type `kind` turns his mount as `art` starts from
/// the saddle, to the order's target where it is `targeted`, else to its point
/// (docs/re/horses.md, "The mount's turns"); none where it turns no mount. Every class's
/// `Hardhit` and every art of the Seraphim (1), the Gladiator (2), the Dark Elf (4) and the
/// Vampiress (6, 7) turn it as a strike does; the Wood Elf's (5) arts with a target as a shot
/// does; the Daemon's (9) forms 1097 to 1100 with a target as a strike, and her breath 1102
/// straight, which its flags never let her make from the saddle. A shot of a bow, the art's own
/// or not, turns it as a shot whatever the art, and a spell straight (`crate::spells::turn`).
pub fn mount_turn(kind: u32, art: u16, targeted: bool) -> Option<crate::horses::MountTurn> {
    use crate::horses::MountTurn;
    if style(art) == Some(Style::Hardhit) {
        return Some(MountTurn::Strike);
    }
    match kind {
        1 | 2 | 4 | 6 | 7 => Some(MountTurn::Strike),
        5 => targeted.then_some(MountTurn::Shot),
        9 if art == 1102 => Some(MountTurn::Straight),
        9 if matches!(art, 1097..=1100) && targeted => Some(MountTurn::Strike),
        _ => None,
    }
}

/// The bit of a creature's class in the tables' masks (`0x4D1B20`, `0x4D24C0`); 0 for a creature
/// that is no hero.
pub fn class_mask(kind: u32) -> u32 {
    match kind {
        1 => 0x1,
        2 => 0x2,
        3 => 0x4,
        4 => 0x8,
        5 => 0x10,
        6 | 7 => 0x20,
        8 => 0x0040_0000,
        9 => 0x0080_0000,
        _ => 0,
    }
}

/// The class's own `Rundum` and `Hardhit` for the generic 1061 and 1062 (`0x580A10`): the Mage's
/// and the Wood Elf's stay 1061 and 1062, the Wood Elf's own.
pub fn own(art: u16, kind: u32) -> u16 {
    match (art, kind) {
        (1061, 1) => 1069,
        (1061, 2) => 1057,
        (1061, 4) => 1065,
        (1061, 6 | 7) => 1073,
        (1061, 8) => 1078,
        (1061, 9) => 1090,
        (1062, 1) => 1070,
        (1062, 2) => 1058,
        (1062, 4) => 1066,
        (1062, 6 | 7) => 1074,
        (1062, 8) => 1079,
        (1062, 9) => 1091,
        _ => art,
    }
}

/// An art's counterpart in the creature's other form, as a rune takes it (`0x552370` with its
/// flag set): the Daemon's pairs both ways, the Vampiress's night art for her day art by day (6)
/// and her day art for her night art by night (7); the art itself for any other.
pub fn counterpart(art: u16, kind: u32) -> u16 {
    match kind {
        9 => DAEMON
            .iter()
            .find_map(|&(a, b)| {
                if a == art {
                    Some(b)
                } else if b == art {
                    Some(a)
                } else {
                    None
                }
            })
            .unwrap_or(art),
        6 => VAMPIRESS
            .iter()
            .find(|&&(_, night)| night == art)
            .map_or(art, |&(day, _)| day),
        7 => VAMPIRESS
            .iter()
            .find(|&&(day, _)| day == art)
            .map_or(art, |&(_, night)| night),
        _ => art,
    }
}

/// What the hero's press of the right button with an art orders (the handler of its event, about
/// `0x52FE40`; docs/re/arts.md, "The right button").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    /// A walk to its target's place: the art is not ready.
    Walks,
    /// Nothing: the art is not ready and Ctrl is held (`0x52FE92`).
    Nothing,
    /// The hero stops where he stands: the launch test refuses it (`0x4FE81A`, `0x51E1B7`).
    Stops,
    /// The art is made.
    Makes,
}

/// What the right button orders with an art `ready` or not, Ctrl held (`ctrl`) or not: one not
/// ready walks to its target's place, or under Ctrl does nothing, before the launch test asks
/// anything; a ready one is made where the launch test admits it (`admitted`), which the weapon
/// arts' state asks at `0x4FD47F` and a spell's cast at `0x51E1B7`, else the hero stops.
pub fn click(ready: bool, ctrl: bool, admitted: impl FnOnce() -> bool) -> Click {
    match (ready, ctrl) {
        (false, true) => Click::Nothing,
        (false, false) => Click::Walks,
        (true, _) if admitted() => Click::Makes,
        (true, _) => Click::Stops,
    }
}

/// Whether the launch test refuses an art or a spell of the launch type `launch` made from the
/// level `maker` at a target on the level `target` (`0x51D840`; docs/re/fight.md, "Across a
/// building's levels"): on an enemy (1), on a friend (2) and on the dead (4) its target's layer
/// must be the maker's (`0x51DD2A`, `0x51DDEE`–`0x51DE7F`, from `0x51DF69`), and at a point (3) the
/// point's floor (`0x51DEF3`); a target that is the maker itself or none (`None`) passes, as the
/// types 5 and 0 do.
pub fn launch_refused<L: PartialEq>(launch: u8, maker: L, target: Option<L>) -> bool {
    matches!(launch, 1..=4) && target.is_some_and(|target| target != maker)
}

/// The art that the right button makes for the selected `art` of a hero of type `kind`
/// (`0x552370` with its flag clear, as the mouse's handler `0x6172C0` asks it): the Vampiress's of
/// her form ([`counterpart`]); the Daemon's second art of a pair of `0x891154` while an effect
/// keyed by its first holds (`holds`, `0x582B00`), and its first otherwise (seen: 1091 selected
/// made 1094); the art itself for any other.
pub fn right_button(art: u16, kind: u32, holds: impl Fn(u16) -> bool) -> u16 {
    if kind != 9 {
        return counterpart(art, kind);
    }
    for (first, second) in DAEMON {
        if art == first && holds(first) {
            return second;
        }
        if art == second && !holds(first) {
            return first;
        }
    }
    art
}

/// An art's regeneration time at the level `level`, from its record: a spell's `base + step·L`
/// in whole seconds (`0x4D25C0`), a weapon art's in floats (`0x4D1C00`); the first table is
/// searched first (`0x571080`), and none holds an art of neither.
pub fn time(tables: &Tables, art: u16, level: u32) -> Option<f64> {
    if let Some(spell) = tables.spells.iter().find(|s| s.id == art) {
        let [base, step] = spell.regeneration.map(u32::from);
        return Some(f64::from(base + step * level));
    }
    let record = tables.weapon_arts.iter().find(|a| a.id == art)?;
    let [base, step] = record.regeneration.map(f64::from);
    Some(f64::from(level).mul_add(step, base))
}

/// The record's regeneration time at base `level` with `bonus` (docs/re/arts.md, "The art's
/// block"): [`time`] at `level`, and where `time(level + bonus)` is greater, half of what `bonus`
/// adds, `t(l) + (t(l + b) − t(l))/2`.
pub fn time_with_bonus(tables: &Tables, art: u16, level: u32, bonus: u32) -> Option<f64> {
    let base = time(tables, art, level)?;
    let with_bonus = time(tables, art, level + bonus)?;
    Some((with_bonus - base).max(0.0).mul_add(0.5, base))
}

/// A float of the original's stores to an `f32`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a regeneration time, a few hundred seconds, rounded to the f32 the original stores"
)]
fn narrow(value: f64) -> f32 {
    value as f32
}

/// The speeds the arts regenerate at: the stats' `+0xEE` for the spells and `+0xF2` for the
/// weapon arts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speeds {
    pub spells: f32,
    pub weapon_arts: f32,
}

impl Default for Speeds {
    fn default() -> Self {
        Self {
            spells: 1.0,
            weapon_arts: 1.0,
        }
    }
}

impl Speeds {
    /// The speeds of a creature of type `kind` (`0x5796A0`, `0x57C65D`–`0x57D1F3`;
    /// docs/re/arts.md, "The regeneration"): scales the pre-attribute bases `[spells, weapon_arts]`
    /// (`+0xEE`, `+0xF2`, built from 1.0, items 813/814, set bonuses, effects `0xB` and skill 12)
    /// by `1 + magic · 0.01f` and `1 + physical · 0.01f`, holds both at 0 and above, and copies
    /// the weapon arts' speed to the Dwarf's spells (type 8).
    pub fn of(bases: [f32; 2], magic: f32, physical: f32, kind: u32) -> Self {
        let speed = |base: f32, attribute: f32| {
            narrow((f64::from(attribute) * f64::from(0.01_f32) + 1.0) * f64::from(base)).max(0.0)
        };
        let weapon_arts = speed(bases[1], physical);
        let spells = if kind == 8 {
            weapon_arts
        } else {
            speed(bases[0], magic)
        };
        Self {
            spells,
            weapon_arts,
        }
    }

    /// The speed of an entry's kind.
    fn of_entry(self, entry: &Entry) -> f32 {
        if entry.at_spells_speed() {
            self.spells
        } else {
            self.weapon_arts
        }
    }
}

/// The curves of the skills that shorten the arts' times, the balance's `HM`, `FM`, `WM`, `EM`,
/// `LM`, `MM`, `KO`, `BA`, `BL`, `WT` and `HOM` (`0x566070`).
#[derive(Clone, Debug, PartialEq)]
pub struct Shortening {
    curves: Vec<(u8, [f32; 3], &'static [u16])>,
}

impl Default for Shortening {
    /// The original's curves.
    fn default() -> Self {
        Self {
            curves: SHORTENING
                .iter()
                .map(|&(skill, keys, arts)| (skill, if keys == "KO" { KO } else { SHORTENS }, arts))
                .collect(),
        }
    }
}

impl Shortening {
    /// The curves of `balance`, the original's where it lacks them.
    pub fn of(balance: &Balance) -> Self {
        let mut shortening = Self::default();
        for ((_, triple, _), &(_, keys, _)) in shortening.curves.iter_mut().zip(&SHORTENING) {
            for (value, suffix) in triple.iter_mut().zip(["off", "__s", "__w"]) {
                *value = balance.f32(&format!("{keys}{suffix}")).unwrap_or(*value);
            }
        }
        shortening
    }
}

/// What the stats' recomputation (`0x5796A0`) makes the arts' times of: the arts' tables, the
/// creature's type, its skills with their levels in their slots' order, and the curves of the
/// skills that shorten the times.
#[derive(Clone, Copy, Debug)]
pub struct Context<'a> {
    pub tables: &'a Tables,
    pub kind: u32,
    pub skills: &'a [(u8, u32)],
    pub shortening: &'a Shortening,
}

/// Whether a use of the art `group` starts the regeneration of `art` (`0x562390`): the art
/// itself, and else where both or neither are of the groups ([`GROUPS`]), whichever.
fn shares(art: u16, group: u16) -> bool {
    if art == group {
        return true;
    }
    let count = GROUPS
        .iter()
        .flat_map(|arts| arts.iter())
        .filter(|&&a| a == art || a == group)
        .count();
    count == 0 || count == 2
}

/// Why a rune does not teach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It names the art 0.
    NoArt,
    /// Neither table holds its art for the reader's class.
    NotForClass,
    /// Its art's level is at 255 already.
    Highest,
}

/// A creature's list of arts.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Arts {
    pub entries: Vec<Entry>,
}

/// The weapon art that the items' bonus of every weapon art leaves out (`0x57AA18`: 1019).
const CONCENTRATION_SPARED: u16 = 1019;

/// One art-bonus step applied during stat recomputation (`0x5796A0` at `0x57A9E3`, `0x57ACD3`
/// and `0x57AE80` through `0x571710`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtBonus {
    /// One art's bonus (`0x57ACD3`, `0x571710`), resolved through [`generic`] and [`Arts::index`]
    /// and applied with its linked form (`0x581F80(index, v, 0, 0)`).
    Single(u16, u16),
    /// An item's [`crate::fight::CONCENTRATION`] (845) slot (`0x57A9E3`), applied to every
    /// weapon-art entry except [`CONCENTRATION_SPARED`] (1019), leaving linked forms
    /// (`0x581F80(index, v, 0, 1)`).
    WeaponArts(u16),
    /// A set's all-arts loop (`0x574560`, `0x576481`, `0x576E49`: sets 19, 42 by night and 47),
    /// applied to every held entry and its linked form (`0x581F80(index, v, 0, 0)`).
    All(u16),
}

impl Arts {
    /// The hero's arts at a new game, of its template's: the entries not marked [`TAUGHT`], which
    /// are those the original's new game adds of its code's table (`0x55FE20`), their times
    /// recomputed ([`Self::recompute`]) (docs/re/saves.md, "A new game's hero";
    /// docs/decisions/interface.md, "A new game's hero of its class's template").
    pub fn new_game(template: &[HeroArt], context: &Context<'_>) -> Self {
        let mut arts = Self {
            entries: template
                .iter()
                .filter_map(Entry::of_template)
                .filter(|entry| !entry.taught())
                .collect(),
        };
        arts.recompute(context);
        arts
    }

    /// A saved hero file's arts (`0x6058A0` → `0x54B3D0` → `0x585260`; docs/re/saves.md, "What a
    /// template holds beside it"): retains every entry regardless of [`TAUGHT`] (bit 0) and
    /// recomputes their times ([`Self::recompute`]).
    pub fn of_hero(arts: &[HeroArt], context: &Context<'_>) -> Self {
        let mut loaded = Self {
            entries: arts.iter().filter_map(Entry::of_template).collect(),
        };
        loaded.recompute(context);
        loaded
    }

    /// The arts' part of the stats' recomputation (`0x5796A0`): every time by its record
    /// ([`Self::times`]), then shortened by the skills ([`Self::shorten`]).
    pub fn recompute(&mut self, context: &Context<'_>) {
        self.times(context.tables);
        self.shorten(context.skills, context.shortening);
    }

    /// The skills' shortening of the times (`0x566070` through `0x565DC0`): for each skill in its
    /// slot's order that shortens arts, each art of its list that the creature holds has its time
    /// divided by `1 + v/100`, `v` the skill's curve at its level, held at 1 s at least, and what
    /// is still to run held to it.
    pub fn shorten(&mut self, skills: &[(u8, u32)], shortening: &Shortening) {
        for &(skill, level) in skills.iter().filter(|&&(_, level)| level > 0) {
            for (_, triple, arts) in shortening.curves.iter().filter(|(s, ..)| *s == skill) {
                let v = curve(*triple, level);
                for entry in self.entries.iter_mut().filter(|e| arts.contains(&e.art)) {
                    let time = narrow(f64::from(entry.time) / (f64::from(v) * 0.01 + 1.0));
                    entry.time = time.max(1.0);
                    entry.remaining = entry.remaining.min(entry.time);
                }
            }
        }
    }

    /// Gives the entries of a creature of the type `kind` their bonuses of `bonuses`
    /// ([`crate::fight::art_bonuses`]), the old ones cleared (`0x5796A0` at `0x57A9E3`, `0x57ACD3`
    /// and `0x57AE80`): each [`ArtBonus::Single`] taken to its generic one (`0x52DA80`,
    /// [`generic`]) and found as `0x581D40` finds it ([`Arts::index`]), its value added to that
    /// entry's bonus not for good and to its linked form's ([`Arts::linked`]) (`0x581F80(index, v,
    /// 0, 0)`), refused where the bonus would pass 255; each [`ArtBonus::WeaponArts`] applied in
    /// turn to each entry of the second table except [`CONCENTRATION_SPARED`], the linked forms
    /// left (`0x57A9E3`: `0x581F80(index, v, 0, 1)`); each [`ArtBonus::All`] (sets 19 at 5, 42 at
    /// 4 by night and 47 at 4, `0x574560`, `0x576481`, `0x576E49`) applied to every entry with its
    /// linked form (`0x581F80(index, v, 0, 0)`), raising mutually linked pairs twice.
    pub fn set_bonuses(&mut self, bonuses: &[ArtBonus], kind: u32) {
        for entry in &mut self.entries {
            entry.bonus = 0;
        }
        let raise = |entry: &mut Entry, value: u16| {
            let raised = u32::from(entry.bonus) + u32::from(value);
            let bonus = u8::try_from(raised).ok();
            if let Some(bonus) = bonus {
                entry.bonus = bonus;
            }
            bonus.is_some()
        };
        for &step in bonuses {
            match step {
                ArtBonus::Single(art, value) => {
                    let Some(index) = self.index(generic(art)) else {
                        continue;
                    };
                    if raise(&mut self.entries[index], value)
                        && let Some(with) = self.linked(self.entries[index].art, kind)
                    {
                        raise(&mut self.entries[with], value);
                    }
                }
                ArtBonus::WeaponArts(value) => {
                    for entry in &mut self.entries {
                        if entry.table == Table::WeaponArts && entry.art != CONCENTRATION_SPARED {
                            raise(entry, value);
                        }
                    }
                }
                ArtBonus::All(value) => {
                    for index in 0..self.entries.len() {
                        if raise(&mut self.entries[index], value)
                            && let Some(with) = self.linked(self.entries[index].art, kind)
                        {
                            raise(&mut self.entries[with], value);
                        }
                    }
                }
            }
        }
    }

    /// The index of the entry of `art` (`0x581D40`): for the generic `Rundum`, `Hardhit`,
    /// `Attacke` and `Kick` (1000, 1001, 1002, 1009) the first entry of any class's own, or of the
    /// art itself.
    pub fn index(&self, art: u16) -> Option<usize> {
        let own = OWN
            .iter()
            .find(|&&(generic, _)| generic == art)
            .map_or(&[][..], |&(_, own)| own);
        self.entries
            .iter()
            .position(|e| e.art == art || own.contains(&e.art))
    }

    /// The entry of `art` itself.
    pub fn get(&self, art: u16) -> Option<&Entry> {
        self.entries.iter().find(|e| e.art == art)
    }

    /// Binds the shortcut's slot `slot` (the key F1 to F6 by its number) to `art` (`0x580D00`):
    /// every entry of that slot keeps only the four low bits of its word, and the art's word
    /// becomes the slot alone in its high byte, its mark of [`TAUGHT`] cleared with the rest.
    pub fn bind(&mut self, art: u16, slot: u8) {
        for entry in &mut self.entries {
            if entry.slot() == slot {
                entry.flags &= 0xF;
            }
            if entry.art == art {
                entry.flags = u16::from(slot) << 8;
            }
        }
    }

    /// Takes the art `art`'s shortcut off, as [`Self::bind`] takes one off the other entries of
    /// its slot: its word keeps only its four low bits. The original's spells page takes the key
    /// off its list alone and keeps the entry's, which its next showing puts back
    /// (docs/decisions/arts.md, "Spells page's key cleared with its binding").
    pub fn unbind(&mut self, art: u16) {
        for entry in self.entries.iter_mut().filter(|entry| entry.art == art) {
            entry.flags &= 0xF;
        }
    }

    /// The level that `creature` makes `art` at (`0x580A10`): its entry's level and bonus, the
    /// class's own for the generic 1061 and 1062; a creature that is no player's and lacks the
    /// art makes it at `⌊its level / 5⌋ + 1`, a player's not at all.
    pub fn level_in_play(&self, art: u16, creature: Creature) -> Option<u32> {
        match self.get(own(art, creature.kind)) {
            Some(entry) => Some(entry.in_play()),
            None if !creature.player => Some(crate::fight::creature_spell_base(creature.level)),
            None => None,
        }
    }

    /// The sum of the levels of the arts without their bonuses, the drops' `a` for a rune
    /// (`0x5598B0`, docs/re/items.md).
    pub fn levels(&self) -> u32 {
        self.entries.iter().map(|e| u32::from(e.level)).sum()
    }

    /// Every entry's time by its record (`0x571080`): the time at its level, and with its bonus
    /// half of what the bonus adds where that is more, `v(L) + (v(L + b) − v(L))/2`; the factor
    /// 1.0. An art that neither table holds keeps its time.
    pub fn times(&mut self, tables: &Tables) {
        for entry in &mut self.entries {
            entry.factor = 1.0;
            let Some(at_level) = time(tables, entry.art, u32::from(entry.level)) else {
                continue;
            };
            entry.time = narrow(at_level);
            if let Some(with_bonus) = time(tables, entry.art, entry.in_play()) {
                let stored = f64::from(entry.time);
                if stored < with_bonus {
                    entry.time = narrow((with_bonus - stored).mul_add(0.5, stored));
                }
            }
        }
    }

    /// Adds `art` of `table` at level 0, marked [`TAUGHT`], unless the creature holds it
    /// (`0x580750`): with the Vampiress's other art of its pair, and with the art's counterpart
    /// ([`counterpart`]) where it is another, whether held or not; then every time
    /// ([`Self::recompute`]).
    pub fn add(&mut self, table: Table, art: u16, context: &Context<'_>) {
        let kind = context.kind;
        if self.get(art).is_some() {
            return;
        }
        let entry = |art| Entry {
            table,
            art,
            level: 0,
            bonus: 0,
            flags: TAUGHT,
            time: 0.0,
            factor: 0.0,
            remaining: 0.0,
        };
        self.entries.push(entry(art));
        if matches!(kind, 6 | 7)
            && let Some(&(_, night)) = VAMPIRESS.iter().find(|&&(day, _)| day == art)
        {
            self.entries.push(entry(night));
        }
        let other = counterpart(art, kind);
        if other != 0 && other != art {
            self.entries.push(entry(other));
        }
        self.recompute(context);
    }

    /// Raises the entry at `index` by `levels` (`0x581F80`): for good its level, marked
    /// [`TAUGHT`], with every time recomputed, else its bonus; refused where that passes 255. A
    /// time that grows adds as much to the regeneration still to run. With `linked`, the arts
    /// raised with it (`RAISED_WITH`) that the creature holds rise too, or else its
    /// [`counterpart`]. Whether it rose.
    pub fn raise(
        &mut self,
        index: usize,
        levels: u8,
        for_good: bool,
        linked: bool,
        context: &Context<'_>,
    ) -> bool {
        let Some(entry) = self.entries.get_mut(index) else {
            return false;
        };
        let value = if for_good {
            &mut entry.level
        } else {
            &mut entry.bonus
        };
        // At most 255.
        let Ok(raised) = u8::try_from(u32::from(*value) + u32::from(levels)) else {
            return false;
        };
        *value = raised;
        if for_good {
            entry.flags |= TAUGHT;
        }
        let (art, before) = (entry.art, entry.time);
        if for_good {
            self.recompute(context);
        }
        if let Some(entry) = self.entries.get_mut(index)
            && before < entry.time
        {
            entry.remaining += entry.time - before;
        }
        if linked && let Some(with) = self.linked(art, context.kind) {
            self.raise(with, levels, for_good, false, context);
        }
        true
    }

    /// The index of the entry that `0x581F80` raises with `art` of a creature of the type `kind`,
    /// unless told to leave it: the art raised with it (`RAISED_WITH`) where the creature holds
    /// it, else its [`counterpart`] where that is another that it holds.
    fn linked(&self, art: u16, kind: u32) -> Option<usize> {
        let with = RAISED_WITH
            .iter()
            .find(|&&(raised, _)| raised == art)
            .and_then(|&(_, with)| self.index(with));
        with.or_else(|| {
            let other = counterpart(art, kind);
            (other != art).then(|| self.index(other)).flatten()
        })
    }

    /// Teaches `art` of `table` by `levels`, as that many runes would (`0x580750`, `0x581D40`,
    /// `0x581F80` for good with the linked arts), whatever the creature's class; whether it rose.
    pub fn teach(&mut self, table: Table, art: u16, levels: u8, context: &Context<'_>) -> bool {
        self.add(table, art, context);
        self.index(art)
            .is_some_and(|index| self.raise(index, levels, true, true, context))
    }

    /// A rune of `art` read by a creature of the type of `context` (`cItemUpgrade`, `0x5CD100`),
    /// its requirements met (`0x54ABE0`, the caller's): the art of the second table where that
    /// holds it for the class, else of the first, else refused; added at level 0 if lacking and
    /// raised by 1 for good. A refused rune is kept, a read one used up (its flag `0x8000000`).
    pub fn read_rune(&mut self, art: u16, context: &Context<'_>) -> Result<(), Refusal> {
        if art == 0 {
            return Err(Refusal::NoArt);
        }
        let tables = context.tables;
        let class = class_mask(context.kind);
        let table = if tables
            .weapon_arts
            .iter()
            .any(|a| a.id == art && a.classes & class != 0)
        {
            Table::WeaponArts
        } else if tables
            .spells
            .iter()
            .any(|s| s.id == art && s.classes & class != 0)
        {
            Table::Spells
        } else {
            return Err(Refusal::NotForClass);
        };
        if self.teach(table, art, 1, context) {
            Ok(())
        } else {
            Err(Refusal::Highest)
        }
    }

    /// Whether `art` is ready (`0x580DF0`): at most 0.01 s of its regeneration still to run; an
    /// art the creature lacks is.
    pub fn ready(&self, art: u16) -> bool {
        self.get(art).is_none_or(|entry| entry.remaining <= READY)
    }

    /// The time that a use of `art` adds (`0x582850`): its entry's, else its record's at level 0
    /// (`0x582A20`).
    pub fn time_of(&self, art: u16, tables: &Tables) -> f32 {
        match self.get(art) {
            Some(entry) => entry.time,
            None => time(tables, art, 0).map_or(0.0, narrow),
        }
    }

    /// A use of an art of `kind` (`0x562470`, which its executor calls once, at its first strike
    /// or its cast): `time` is added to what is still to run of every art of the kind
    /// ([`Entry::kind`]), each held within 0 and its time; with `group`, an art its executor
    /// names, only the arts that share its start ([`shares`]). While a combo runs the original
    /// runs the combos' instead, which are not here.
    pub fn start(&mut self, time: f32, kind: Table, group: Option<u16>) {
        for entry in &mut self.entries {
            if entry.kind() != kind || group.is_some_and(|group| !shares(entry.art, group)) {
                continue;
            }
            entry.remaining = (entry.remaining + time).min(entry.time).max(0.0);
        }
    }

    /// `seconds` of the regeneration (`0x562730`, which the original runs on its world's tick of
    /// about 0.1 s, `0x5375C0`; the local player's hero's alone, not
    /// while its `+0x200` has the bit `0x1000000`): each art with time still to run loses
    /// `seconds · factor · speed`, the spells' speed for an art of the first table and 1019 and
    /// the weapon arts' for the others, held within 0 and its time.
    pub fn regenerate(&mut self, seconds: f32, speeds: Speeds) {
        for entry in &mut self.entries {
            if entry.remaining <= 0.0 {
                continue;
            }
            let rate = entry.factor * speeds.of_entry(entry);
            let left = f64::from(entry.remaining) - f64::from(rate) * f64::from(seconds);
            entry.remaining = narrow(left).max(0.0).min(entry.time);
        }
    }
}

mod attacke;
mod bolts;
mod choices;
mod clips;
mod daemon;
mod dark_elf;
mod dwarf;
mod gladiator;
#[cfg(test)]
pub(crate) mod tests;
mod vampiress;
mod wood_elf;
