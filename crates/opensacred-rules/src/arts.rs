//! A creature's combat arts (docs/re/arts.md): the list its stats hold, an art's level in play,
//! each entry's regeneration time by its record and its skills, the runes that teach the arts,
//! the hero's arts at a new game, and their regeneration: a use that starts it for every art of
//! its kind and the frames that run it down; and how the weapon arts `Attacke`, `Rundum` and
//! `Hardhit` strike, their factors and their targets, whose chance and damage
//! `fight::art_strike` resolves; and how every other art is made ([`Style`]): the kicks, each
//! class's special arts and the spells' casts, the clips they play ([`action`]), the parts of
//! their clips at which they act and what their records give at a level. `opensacred-game` keeps
//! the hero's list; the combos are not here.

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
/// The bits of the stats' `+0x148` that would take the time a use adds to 0.8 of it (`0x562470`):
/// for the spells and for the weapon arts; nothing of the original sets either (docs/re/arts.md,
/// "The regeneration").
pub const QUICKER_SPELLS: u32 = 8;
pub const QUICKER_WEAPON_ARTS: u32 = 4;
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
    /// her ring of poison burns every hostile creature within [`RING_REACH`] of her ([`Burn`],
    /// [`ring_poison`], [`daemon_ratio`]).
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

/// The Gladiator's effect of 1016 (`GUI_MOVE_KLINGENBLICK`, `0x12`): while it holds on the
/// local player's creature, it strikes a creature of the hero's list of hostiles near it about
/// once a second with its whole value ([`glance_due`], [`glance_reach`]; docs/re/arts.md, "The
/// Gladiator's"). Its bit `0x800000` of `+0x200` has no reader.
pub const GLANCE: u32 = 18;

/// The milliseconds of [`GLANCE`]'s count above which its bearer strikes, at which a new effect
/// starts it (`0x562730` at `0x5630CE`; the adder `0x582D50`).
pub const GLANCE_EVERY: u32 = 1000;

/// Whether a bearer of [`GLANCE`] of the count `count` strikes at a frame of `seconds`, the hero's
/// list of hostiles holding any, `hostiles` (`0x562730` at `0x563048`): above [`GLANCE_EVERY`]
/// with hostiles the count starts again from 0 and it strikes; then the count takes the frame's
/// milliseconds, taken whole (`0x5633ED`).
pub fn glance_due(count: &mut u32, seconds: f32, hostiles: bool) -> bool {
    let due = *count > GLANCE_EVERY && hostiles;
    if due {
        *count = 0;
    }
    let milliseconds = u32::try_from(whole_units(f64::from(seconds) * 1000.0)).unwrap_or(0);
    *count = count.saturating_add(milliseconds.min(u32::from(u16::MAX)));
    due
}

/// How near its bearer of level `level` a creature is struck by [`GLANCE`]: `(l + 20)·10`
/// (`0x5370B0`).
pub fn glance_reach(level: u32) -> f32 {
    narrow((f64::from(level) + 20.0) * 10.0)
}

/// What the Gladiator's 1016 gives (`0x4FF0B0` at `0x500186`, [`Style::Glance`]): below 0.3 of
/// its clip the effect [`GLANCE`] of the whole value `L·[+0x54] + [+0x50]` (3 + 7·L) times
/// `factor` ([`crate::fight::Rules::glance_factor`]), taken whole, for `L·[+0x5C] + [+0x58]`
/// seconds (39.5 + 0.5·L), keyed by it (seen: 12 and 39 at the levels 1 and 4 of a Gladiator of
/// `a0` 33); the effect 34 of its time is left out, as 1015's. None for another art.
pub fn glance(record: &WeaponArt, level: u32, factor: f64) -> Option<Boon> {
    if record.id != 1016 {
        return None;
    }
    let l = f64::from(level);
    let by_level = |[base, step]: [f32; 2]| narrow(l.mul_add(f64::from(step), f64::from(base)));
    let whole = whole_units(f64::from(by_level(record.factor)) * factor);
    let effect = Effect {
        id: GLANCE,
        whole: i32::try_from(whole).unwrap_or(i32::MAX),
        value: 0.0,
        art: u32::from(record.id),
        level: 0,
    };
    Some(Boon {
        point: 0.7,
        effects: vec![(effect, by_level(record.value_58))],
        clears: Vec::new(),
        starts: Vec::new(),
        replaces: Vec::new(),
        ends: false,
    })
}

/// The Dark Elf's effect of 1044 (`GUI_MOVE_SOULCATCHER`, `0x23`), which his object 869 gives
/// him for its life: while it holds, each body that vanishes within [`SOUL_REACH`] of him sends
/// him a soul that heals him ([`soul_speed`], [`soul_heals`]; docs/re/arts.md, "The Dark Elf's").
pub const SOULCATCHER: u32 = 35;

/// How near the Dark Elf a creature dies whose soul his 1044 catches: the sum of the sizes of the
/// objects 869 and 780, 500 and 50 (`0x5FF7C0`).
pub const SOUL_REACH: f32 = 550.0;

/// How much nearer than his size a soul reaches the Dark Elf (`0x5ABD80`'s case `0x30C`): its
/// own size, 50.
pub const SOUL_SIZE: f32 = 50.0;

/// The speed of a soul of the age `age` in seconds toward the Dark Elf, in units a second
/// (`0x5A7BB2`, `0x76C9D0`): `⌊10·t⌋`.
pub fn soul_speed(age: f32) -> f32 {
    (10.0 * age).floor()
}

/// What the Dark Elf's 1044 gives him (`0x506770` at `0x507E82`, the object 869's start
/// `0x76AA40`): at once the effect [`SOULCATCHER`] for the first table's record 47's value 0 at
/// the level `level`, `39 + L` at most 90 taken whole (`spell`), keyed by 1044; and the effect
/// `0x22` keyed by 1044 for 0.8 of his shown time of the art, `shown`, its time over his weapon
/// arts' speed (`0x539E70` given no seconds, `0x5828E0`; docs/re/arts.md, "The first table: the spells",
/// #3439), by which the art is refused while it holds; and its clip plays on to its end, the
/// action's ending flag set (`0x507E94`).
pub fn soulcatcher(spell: &Spell, level: u32, shown: f32) -> Boon {
    let [base, step] = spell.values[0].map(u32::from);
    let mut seconds = base + step * level;
    if spell.caps[0] > 0 {
        seconds = seconds.min(u32::from(spell.caps[0]));
    }
    let effect = Effect {
        id: SOULCATCHER,
        whole: 0,
        value: 0.0,
        art: 1044,
        level: 0,
    };
    let lasts = Effect {
        id: crate::spells::LASTS,
        ..effect
    };
    Boon {
        point: 0.0,
        effects: vec![(effect, narrow(f64::from(seconds))), (lasts, 0.8 * shown)],
        clears: Vec::new(),
        starts: Vec::new(),
        replaces: Vec::new(),
        ends: false,
    }
}

/// The health a soul of the Dark Elf's 1044 gives him (`0x5ABD80`'s case `0x30C`, the event 6):
/// the record 47's value 1 at his art's level in play `level`, `10 + 30·L` (`spell`).
pub fn soul_heals(spell: &Spell, level: u32) -> u32 {
    let [base, step] = spell.values[1].map(u32::from);
    base + step * level
}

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
/// Dark Elf's (1065), the Vampiress's (1038, 1073) and the generic executor's 1000; not the
/// Gladiator's, the Dwarf's nor the Daemon's (`0x5038F0`, `0x50AC00`, `0x506770`, `0x50E6C0`,
/// `0x50CD10`).
pub fn rundum_hops(art: u16) -> bool {
    matches!(art, 1000 | 1020 | 1038 | 1061 | 1065 | 1069 | 1073)
}

/// How far a creature slides that a `Rundum` knocks back by a kick's roll after each strike: the
/// event of kind 3 of the whole value 200, whatever the creature's level, with no hit clip
/// (docs/re/arts.md, "The Dark Elf's `Rundum` knocks back").
pub const RUNDUM_KNOCKBACK: f32 = 200.0;

/// How far the `Rundum` `art` knocks back a creature it strikes, where a kick's roll lets it: the
/// Dark Elf's 1065 (`0x506770` at `0x5073CF` and `0x507882`) and the generic executor's 1000
/// (`0x50CD10` at `0x50D8CE` and `0x50DD5A`) [`RUNDUM_KNOCKBACK`]; none for the others, the
/// Seraphim's whirling blow knocking by its own value ([`whirl_knockback`]).
pub fn rundum_knockback(art: u16) -> Option<f32> {
    matches!(art, 1000 | 1065).then_some(RUNDUM_KNOCKBACK)
}

/// How a `Rundum`'s first frame starts its regeneration: the generic executor's 1000
/// none, the Gladiator's and the Dwarf's none ([`rundum_starts_late`]), the Dark Elf's 1065 its
/// own id the group (`0x5070E8`), every other with the group 0 (`None`: the Vampiress's 1038 and
/// 1073 so its time to her bites and bats 1030 to 1037 too, `0x50EF94`); `Some(None)` a start of
/// no group, `None` no start.
pub fn rundum_starts(art: u16) -> Option<Option<u16>> {
    match art {
        1000 | GLADIATOR_RUNDUM | DWARF_RUNDUM => None,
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
/// The Dwarf's `Hardhit` 1079 (the family 1001), firing a gun he holds (`0x515298`).
pub const DWARF_HARDHIT: u16 = 1079;
/// The Dwarf's 1083, which throws its target ([`Style::Hurl`]).
pub const HURL: u16 = 1083;
/// The Dwarf's 1084, which strikes its target and those about it ([`Style::Sweep`]).
pub const SWEEP: u16 = 1084;
/// The Dwarf's `Attacke` 1080 (the family 1002), firing a gun he holds (`0x514E8F`).
pub const DWARF_ATTACKE: u16 = 1080;

/// The Dwarf's guns' classes of what he holds (`0x546F80` with the flag 1; docs/re/arts.md, "The
/// Dwarf's"): his pistols' 13 and his muskets' 14, which the order's call reads as 12 (a
/// crossbow's) without the flag.
pub const PISTOL: u8 = 13;
pub const MUSKET: u8 = 14;

/// The class of what the Dwarf holds as his executor and the order of his gun arts read it
/// (`0x546F80` with the flag 1, `0x51847F`, `0x51551D`), of the class without the flag `class`
/// (`motions::class`) and whether he holds a gun (`gun`): a musket's [`MUSKET`], which the
/// class without the flag gives as 12, a crossbow's; any other as it is.
pub fn executors_class(class: u8, gun: bool) -> u8 {
    if gun && class == 12 { MUSKET } else { class }
}

/// Whether the art `art` is one of the Dwarf's own three that his gun fires ([`DWARF_RUNDUM`],
/// [`DWARF_HARDHIT`], [`DWARF_ATTACKE`]).
pub fn dwarf_gun_art(art: u16) -> bool {
    matches!(art, DWARF_RUNDUM | DWARF_HARDHIT | DWARF_ATTACKE)
}

/// The distance from which the order makes one of the Dwarf's gun arts ([`dwarf_gun_art`]) with a
/// gun of the class `class` in hand (`0x4FD0F0`, the case 8 of its switch on the type; `0x4FD40D`,
/// `0x4FD773`): a musket's 0, where he stands; a pistol's 0 where a line of sight or flight leads
/// from him to the target (`sight`, the straight way of the flyer's flag), else none, the record's
/// own; and none for what is no gun. The order asks it again as he walks, so that the line, once
/// it opens, makes the art where he is (its sub-state 1).
pub fn gun_order_distance(class: u8, sight: impl FnOnce() -> bool) -> Option<i32> {
    match class {
        MUSKET => Some(0),
        PISTOL if sight() => Some(0),
        _ => None,
    }
}

/// How near the Dwarf his `Rundum` with a gun gathers its other creatures, in whole world units
/// (the float 1,000 at `0x890B54`, against `0x5370B0`'s distance rounded).
pub const GUN_RUNDUM_WITHIN: u32 = 1_000;

/// How many creatures beside its target his `Rundum` with a gun gathers (the state's `+0x180`,
/// `+0x184` and `+0x188`).
pub const GUN_RUNDUM_GATHERS: usize = 3;

/// The creatures that the Dwarf's `Rundum` with a gun gathers before its clip (`0x518760` to
/// `0x518894`): of the hero's list of hostiles in its order, nearest first (`hostiles`), up to
/// [`GUN_RUNDUM_GATHERS`] other than its target (`target`), each hostile to him and alive
/// (`0x548F60`), nearer him than [`GUN_RUNDUM_WITHIN`] and in his line of sight (`sees`, the
/// straight way of the flyer's flag from him, `0x4FCC80`), in that order.
pub fn gun_rundum_gathers(
    target: Option<u32>,
    hostiles: &[Candidate],
    mut sees: impl FnMut(&Candidate) -> bool,
) -> Vec<u32> {
    hostiles
        .iter()
        .filter(|c| Some(c.id) != target && c.hostile && c.distance < GUN_RUNDUM_WITHIN)
        .filter(|c| sees(c))
        .take(GUN_RUNDUM_GATHERS)
        .map(|c| c.id)
        .collect()
}

/// Whom the shot `shot` (from 0) of the Dwarf's `Rundum` with a gun strikes (`0x515C95`): the
/// order's target (`target`) for the first, the creatures gathered (`gathered`,
/// [`gun_rundum_gathers`]) for the next three in turn, and none for a slot the gathering left
/// unfilled (its word the order's copy's, **seen** 0) nor for the fifth and later, whose word
/// is the count of the shots itself; with none he turns to the order's point and strikes
/// nothing.
pub fn gun_rundum_shot<T: Copy>(shot: usize, target: Option<T>, gathered: &[T]) -> Option<T> {
    match shot {
        0 => target,
        _ => gathered.get(shot - 1).copied(),
    }
}

/// The Daemon's art of her form, 1094, and its effect, keyed by it (`0x584B16`, docs/re/arts.md,
/// "The effects", 50).
pub const FORM: u16 = 1094;
pub const FORMED: u32 = 50;

/// The Daemon's clips while an effect [`FORMED`] lies in her list, whatever its key and its
/// seconds, and she does not ride (`0x5467A0` at `0x5469F2`–`0x546A69`, docs/re/motions.md, "The
/// Daemon's form"): standing and in her stance, moving at either gait, and every plain strike and
/// shot. Their top bone raises her off the ground: she soars by her clips alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormedSlots {
    pub stand: u16,
    pub moving: u16,
    pub strike: u16,
}

/// The [`FormedSlots`] of the Daemon holding what is of `class`: 145 standing, 148 moving and 147
/// striking, and holding the class 2 alone 146 and 149, the other two-handed classes taking the
/// first two.
pub fn formed_slots(class: u8) -> FormedSlots {
    let two = class == 2;
    FormedSlots {
        stand: if two { 146 } else { 145 },
        moving: if two { 149 } else { 148 },
        strike: 147,
    }
}

/// Whether the order's test refuses `art` where its maker stands (`0x51D840`; docs/re/arts.md, "The
/// Daemon's"), `town` where its cell is a building's footprint (the ground's bit 0,
/// `0x635240`; seen: a settlement's ground alone refuses nothing), `walkable` where it may be
/// walked on (`0x636890`), `wading` while an effect keyed by [`FORM`] holds: her 1094 on a town's
/// cell (its case `0x446`), which would take the form off her at once; and her forms 1097 to 1100
/// wading where she may not walk (its cases `0x449` to `0x44C`, `0x51DAC7`–`0x51DAFF`), over the
/// water or the fence that 1094's form lets her onto.
pub fn refused_where(art: u16, (town, walkable): (bool, bool), wading: bool) -> bool {
    match art {
        FORM => town,
        1097..=1100 => wading && !walkable,
        _ => false,
    }
}

/// Whether `art` is one of the Daemon's forms, 1094 and 1097 to 1100, which the launch's test
/// passes for a maker of the type 9 (`0x51D840`) and which change her own form alone, never a
/// friend's (docs/re/arts.md, "The special weapon arts").
pub fn forms(art: u16) -> bool {
    art == FORM || (1097..=1100).contains(&art)
}

/// The effect that strikes the Daemon whose form ends where she may not stand, keyed by
/// [`DAEMON_FORM`] (`0x5881A0`): 55.
pub const DROWNS: u32 = 55;

/// Whether the Daemon in her form of 1094 may step onto a cell of the ground that the client's test
/// of a cell refuses, by its ground byte (`+0x1F`) and its first corner heights (`+0x10` to
/// `+0x13`), as `0x4EBCA0` lets a creature of an effect keyed by 1094 (at `0x4EBD62`) or a flyer
/// aloft (`+0x1F4` `0x200000`): a cell of the low nibble 2, those an arrow flies over, the ponds,
/// the fences and the walls, with a corner below 2, signed (**hypothesis**: the shallow water and
/// the low fences).
pub fn wades(ground: u8, heights: [i8; 4]) -> bool {
    ground & 0xF == 2 && heights.iter().any(|&height| height < 2)
}

/// The seconds of her form within which a number counts them down over the Daemon (`0x5635BB`).
pub const COUNTS_DOWN: f32 = 5.5;

/// The number that counts the Daemon's form down over her at a tick that took its seconds from
/// `before` to `after`, and its colour (ARGB), where she stands on a cell she may walk on or not
/// (`walkable`): at each whole second crossed below 5.5 s, the seconds rounded (`0x5635BB`, the
/// engine's event 6, as the townsfolk's lines), in [`countdown_colour`].
pub fn countdown(before: f32, after: f32, walkable: bool) -> Option<(u32, u32)> {
    let crossed = f64::from(before).trunc() > f64::from(after);
    if !crossed || after >= COUNTS_DOWN || after < 0.0 {
        return None;
    }
    let shown = u32::try_from(crate::fight::truncated(f64::from(after) + 0.5)).ok()?;
    Some((shown, countdown_colour(after, walkable)))
}

/// The countdown's colour at `left` seconds of the form (ARGB, `0x5635BB`): yellow, `0xFFF2FF00`,
/// where he may walk on his cell; else red, `0xFFFF0000`, from 1 s, and above it orange, its red
/// `0xF2` and `⌊13/s⌋`, its green `0xFF` less `⌊255/s⌋`, toward red as the seconds go.
pub fn countdown_colour(left: f32, walkable: bool) -> u32 {
    if walkable {
        return 0xFFF2_FF00;
    }
    if left <= 1.0 {
        return 0xFFFF_0000;
    }
    let left = f64::from(left);
    let red = crate::fight::truncated(-13.0 / left);
    let green = crate::fight::truncated(-255.0 / left);
    let rgb = 0xFF_F2FF + green - (red << 8);
    u32::try_from((rgb << 8) & 0xFFFF_FFFF).unwrap_or(0xFFFF_0000)
}

/// How far about the Daemon, in cells, her form's end on a cell she may not stand on looks for one
/// she may (`0x5881A0`).
pub const LANDS_WITHIN: i32 = 5;

/// The cell the Daemon is put on as her form ends on `at`, a cell she may not stand on: one at
/// random of the first ring about her, 1 to 5 cells off, that holds one she may (`walkable`,
/// `0x636C10`, `0x5FC8B0` in `0x5881A0`; the rings square, `0x58813B`–`0x588223`);
/// none where none does, and she drowns ([`drowning`]).
pub fn landing(
    (x, y): (i32, i32),
    walkable: impl Fn((i32, i32)) -> bool,
    dice: &mut impl crate::spawning::Dice,
) -> Option<(i32, i32)> {
    (1..=LANDS_WITHIN).find_map(|ring| {
        let cells: Vec<(i32, i32)> = (-ring..=ring)
            .flat_map(|dy| (-ring..=ring).map(move |dx| (dx, dy)))
            .filter(|&(dx, dy)| dx.abs().max(dy.abs()) == ring)
            .map(|(dx, dy)| (x + dx, y + dy))
            .filter(|&cell| walkable(cell))
            .collect();
        let count = u32::try_from(cells.len()).ok().filter(|&n| n > 0)?;
        cells.get(usize::try_from(dice.below(count)).ok()?).copied()
    })
}

/// How long the drowning's effect 55 holds, renewed while the Daemon lives, and how often it
/// strikes her (`0x5881A0`).
pub const DROWNING_SECONDS: f32 = 5.0;
pub const DROWNING_EVERY: f32 = 0.5;

/// The strike of the drowning's effect 55 that the Daemon's form gives her as it ends where she
/// may not stand and none can take her, by her health: a tenth of it and 1, its whole value, which
/// strikes her from herself every 0.5 s (`0x5881A0`, the hit's kind `0x11`).
pub fn drowning(health: u32) -> u32 {
    health / 10 + 1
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
    if art == 1017 || art == 1003 || art == 1032 {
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
const SERAPHIMS_ATTACKE: f32 = 0.73;

/// What the art of `style` of a creature of type `kind` plays, holding what is of `class`
/// (`motions::class`, `0x546F80`), on foot (the Gladiator's `0x4FF0B0`, the Seraphim's
/// `0x5038F0`, the Dark Elf's `0x506770`, the Wood Elf's `0x50AC00`, the Vampiress's
/// `0x50E6C0`, the Dwarf's `0x514790`, the Daemon's `0x5192E0`; docs/re/arts.md, "The arts'
/// clips" and "The other classes' clips"), and the generic `Attacke` 1002 and `Hardhit`
/// 1001 of the type 3's `0x50CD10`: none with a bow or a crossbow (the classes 7 and 12, whose
/// arts are shots, not here), nor for the Daemon's `Rundum` and the generic `Rundum` 1000. The Vampiress by night (7) plays her claws' column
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
                13 | 14 => 248,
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
                13 => 247,
                14 => 148,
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
fn slot_of(slot: u16) -> ArtAction {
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
const JUMP_BLEND: f32 = 0.15;
/// The blend of the Wood Elf's `Attacke`, `Hardhit` and `Rundum`.
const WOOD_ELFS_BLEND: f32 = 0.25;
/// The blend of the generic `Attacke` 1002 (`0x50CD10`).
const GENERIC_ATTACKE_BLEND: f32 = 0.25;
/// The blend of the Vampiress's changeling 1022 and 1023.
const CHANGELING_BLEND: f32 = 0.25;
/// The blend of a rider's clip of an art (194, 197, 199), of a spell's cast and of the Daemon's
/// forms' 160.
pub const RIDER_BLEND: f32 = 0.2;
/// The Gladiator's rider's clip of 1014 to 1016, which takes the blend 0.5 (`0x502C35`,
/// `0x502C60`, `0x502C8B`).
const GLADIATORS_SADDLE: u16 = 169;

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
/// the next tick ([`stance_at_act`]), if it does: the Dwarf's `Hardhit` 1079 at its strike
/// (`0x515500`, `0x515507`) and his 1083 at its throw (`0x5183B4`, `0x5183C8`), at 0.15; every
/// other plays its clip on (docs/re/arts.md, "Which arts end at their act").
pub fn act_cut(art: u16) -> Option<f32> {
    matches!(art, DWARF_HARDHIT | HURL).then_some(JUMP_BLEND)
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
        let seconds = a.min(180.0) * flight;
        let quickens = narrow(whole(record.value_60) * 0.01);
        return Some(Boon {
            point: 0.7,
            effects: vec![
                (keyed(50, 0.0, art), seconds),
                (keyed(2, b, DAEMON_FORM), seconds),
                (keyed(52, quickens, DAEMON_FORM), seconds),
            ],
            clears: vec![1094, 1097, 1098, 1099, 1100, DAEMON_FORM],
            starts: vec![(keyed(50, 0.0, art), 10.0)],
            replaces: Vec::new(),
            // Its second run plays her standing slot, her form's, over the clip 150 before its
            // end (`0x593320`; seen).
            ends: true,
        });
    }
    // The Seraphim's 1018 and 1019 their effects of the whole value `L`, their clips playing on
    // to their ends, which lift her and raise the staff (`0x5038F0`, `0x503B52`).
    if let Some((id, point)) = match record.id {
        1018 => Some((BFG, 0.5)),
        1019 => Some((RAILGUN, 0.65)),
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

/// The effect of the Dwarf's 1082 (`0x2F`): while it holds, his attack speed is his stats' and
/// his frenzy's (the creature's float `+0x584`; [`quickened`], `0x584FE0`), which his strikes
/// raise toward its whole value ([`frenzy_rises`]) and which falls by its value a second
/// ([`frenzy_falls`]).
pub const FRENZY: u32 = 47;

/// The Dwarf's berserk's per cent of the art `record` at the level `level`, his effect
/// [`FRENZY`]'s list word: `[+0x68]·L + [+0x64]` (27 + 3·L on file; `0x51604A`), which the
/// strike's resolution adds to his wounds' per cent (`0x56E165`) and the art's tooltip tells.
pub fn berserk(record: &WeaponArt, level: u32) -> u16 {
    let word = i64::from(record.value_68[0]) * i64::from(level) + i64::from(record.value_60[1]);
    u16::try_from(word.max(0)).unwrap_or(u16::MAX)
}

/// The Dwarf's frenzy `frenzy` after a strike of his lands, his effect [`FRENZY`] of the whole
/// value `whole` holding (`0x56B130` at `0x56DC09`): a third of the way to the whole value, held
/// at it.
pub fn frenzy_rises(frenzy: f32, whole: i32) -> f32 {
    let whole = narrow(f64::from(whole));
    if frenzy < whole {
        frenzy + (whole - frenzy) * 0.333_333_34
    } else {
        whole
    }
}

/// The Dwarf's frenzy `frenzy` after a frame of `dt` seconds, his effect [`FRENZY`] of the value
/// `value` holding (`0x537E57`): less the value a second, a fifth of it while he fights a foe
/// (his query `0x11`, seen: 1 a second while he struck a goblin, 5 once it was dead), and 0 once
/// it comes to about 0 (`0x890C9C`).
pub fn frenzy_falls(frenzy: f32, value: f32, dt: f32, fighting: bool) -> f32 {
    let value = if fighting { value * 0.2 } else { value };
    let frenzy = frenzy - value * dt;
    if frenzy <= 1.192_092_9e-7 {
        0.0
    } else {
        frenzy
    }
}

/// The Vampiress's bloodlust `lust` (the creature's float `+0x584`, as the Dwarf's frenzy) after
/// a strike of hers lands in her night form (`+0x14` bit `0x2000`; `0x56B130` at `0x56DB08`):
/// `(lust + 10) · 1.1` while it is at most 90, else as it is.
pub fn bloodlust_rises(lust: f32) -> f32 {
    if lust <= 90.0 {
        narrow((f64::from(lust) + 10.0) * f64::from(1.1_f32))
    } else {
        lust
    }
}

/// The health that a strike of the Vampiress in her night form takes, `damage` before her
/// bloodlust `lust` (risen by the strike, [`bloodlust_rises`]) adds to it (`0x56DB80`): with a
/// bloodlust above 0 and below 150, `⌊lust · damage⌋ / 65` more, the division truncated.
pub fn bloodlust_damage(damage: u32, lust: f32) -> u32 {
    if lust > 0.0 && lust < 150.0 {
        let more = (f64::from(lust) * f64::from(damage)).trunc();
        damage.saturating_add(u32::try_from(whole_units(more) / 65).unwrap_or(0))
    } else {
        damage
    }
}

/// How fast the Vampiress's bloodlust falls, a second (`0x537DEC`: 5, or 1 while she fights a
/// foe, as [`frenzy_falls`] of this value).
pub const BLOODLUST_FALLS: f32 = 5.0;

/// The attack speed of a creature whose stats give `speed`, its frenzy `frenzy` (`0x584FE0`): their
/// sum truncated, at most 220.
pub fn quickened(speed: f32, frenzy: f32) -> f32 {
    // Not followed (#5413): the Daemon's attack speed times Kampfdaemonbremse (`Balance.bin`
    // `+0x1270`) while an effect keyed by `0x449` holds.
    (speed + frenzy).trunc().min(220.0)
}

/// The share of its clip played at which a kick strikes, of a creature of type `kind` holding
/// what is of `class` (docs/re/arts.md, "The kicks"): the Gladiator's (`0x4FF0B0`
/// at `0x5019D6`) once what is left of the clip is less than 0.4 of it, 0.45 with a weapon of
/// class 2 or 3; the Seraphim's (`0x5038F0` at `0x50408E`) less than 0.6; the Dark Elf's 1068
/// (`0x506770` at `0x507A6A`) less than 0.65; the Vampiress's 1076 and 1041 (`0x50E6C0` at
/// `0x5125AE`) less than 0.45; none for the Wood Elf's 1064 and the generic 1009, whose executors
/// hold no case for them after their first run, so that they strike nothing.
pub fn kick_point(kind: u32, class: u8) -> Option<f32> {
    match (kind, class) {
        (1, _) => Some(0.4),
        (2, 2 | 3) => Some(0.55),
        (2, _) => Some(0.6),
        (4, _) => Some(0.35),
        (6 | 7, _) => Some(0.55),
        _ => None,
    }
}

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
        chance *= 0.769_230_8;
    }
    if big {
        chance *= 0.833_333_3;
    }
    chance * 100.0
}

/// How far a kick of `record` at the level in play `level` knocks back its target of level
/// `target` (`0x4FF0B0`): `[+0x60] · min(1, 5L/M)` in whole units, none at 10 or less; the
/// target slides away from the kicker at [`KNOCKBACK_SPEED`] until it has gone that far
/// (`0x594D12`).
pub fn knockback(record: &WeaponArt, level: u32, target: u32) -> Option<u32> {
    let ratio = if target == 0 {
        1.0
    } else {
        (f64::from(5 * level) / f64::from(target)).min(1.0)
    };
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

/// The arts that the order makes where their creature stands, whatever their record's distance,
/// once a straight way leads to the target (`0x4FD0F0`, `0x4FCC80`): the jumps 1003 and 1017,
/// and 1032.
const MADE_WHERE_IT_STANDS: [u16; 3] = [1003, 1017, 1032];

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
/// ([`made_from`]): 0 for [`MADE_WHERE_IT_STANDS`], else the record's.
pub fn order_distance(art: u16, distance: i32) -> i32 {
    if MADE_WHERE_IT_STANDS.contains(&art) {
        0
    } else {
        distance
    }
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

/// How long an art's clip blends in, in seconds, `blend` the blend its executor gives the
/// player and `rate` the rate it plays at, neither the game's speed nor its motion's own factor
/// in it (neither divides the blend):
/// the blend over the rate, at most 0.2 s, on the clock of the clips (`0x593320`; docs/re/motions.md,
/// "The player"); 0.0375 s for the Gladiator's 1003 at 0.15 and the rate 4.
pub fn clip_blend(blend: f32, rate: f32) -> f32 {
    (blend / rate.max(f32::EPSILON)).min(LONGEST_BLEND)
}

/// The longest blend of a clip that the player starts (`0x593320`, the float at `0x8907D8`).
const LONGEST_BLEND: f32 = 0.2;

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
const STANCE_BLEND: f32 = 0.1;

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

/// What is left of its clip, as a part of it, below which the death's kiss's skull leaves her
/// (seen: its curse on a goblin two cells off 1.84 s into the 3.17 s of the slot 148), and how
/// long the curse holds (seen: 5 s at the levels 1 and 9).
pub const KISSES: f32 = 0.6;
pub const CURSE_SECONDS: f32 = 5.0;
/// The kiss's skull 905 (`FX_FLYINGSKULL`, `0x7A6370`, `0x5A6680`): its speed, how fast it turns
/// toward its aim in radians a second, how near it touches a creature with the creature's size,
/// how far it looks for a creature to home on (a squared 100,000) and for its next one (a squared
/// 1,000,000).
pub const SKULL_SPEED: f32 = 150.0;
pub const SKULL_TURNS: f32 = 3.0;
pub const SKULL_REACH: f32 = 20.0;
pub const SKULL_LOOKS: f32 = 316.2;
pub const SKULL_NEXT: f32 = 1_000.0;
/// The effect of the kiss's bleeding (`0x560340`).
pub const BLEEDS: u32 = 23;

/// How long the kiss of `record` at the level in play `level` keeps its skull flying
/// (`0x7A6370`): `[+0x58] + [+0x5C]·L` seconds, 8 + 0.5·L.
pub fn skull_life(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.value_58.map(f64::from);
    narrow(f64::from(level).mul_add(step, base))
}

/// The value of the effect 23 that the kiss of `record` at the level in play `level` gives
/// (`0x5ABD80` at `0x5AF091`): ten times its factor, `10·(1 + 0.1·L)`, 10 + L (seen: 11 at the
/// level 1, 19 at 9).
pub fn bleed_value(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    narrow(10.0 * f64::from(level).mul_add(step, base))
}

/// The Vampiress's death's kiss, whose bleeding alone strikes as a plain strike.
pub const KISS: u32 = 1033;

/// Whether a bleeding keyed by the art `art` strikes as an effect's tick, of the second word 17,
/// which meets no resistance and leeches nothing: every one but the kiss's [`KISS`]
/// (`0x560528`–`0x560538`; docs/re/fight.md, "The rare effects").
pub fn bleed_ticks(art: u32) -> bool {
    art != KISS
}

/// A step of `dt` seconds of the bleeding of the value `value` whose gathered whole is `whole`
/// (`0x560340`): `whole` grows by `⌊100·v·dt⌋`, and once it is 100 or more and above `99·v` it
/// strikes for `⌊whole/100⌋` physical and keeps the rest of 100; the new whole and the strike.
pub fn bleed(whole: i32, value: f32, dt: f32) -> (i32, Option<u32>) {
    let grown = f64::from(whole) + (100.0 * f64::from(value) * f64::from(dt)).trunc();
    let whole = i32::try_from(whole_units(grown)).unwrap_or(i32::MAX);
    if whole >= 100 && f64::from(whole) > 99.0 * f64::from(value) {
        (whole % 100, u32::try_from(whole / 100).ok())
    } else {
        (whole, None)
    }
}

/// The value of the effects 1 and 2 that the death's kiss of `record` at the level in play
/// `level` gives its target (`0x50E6C0`): `−1/(L·[+0x54] + [+0x50])`, `−1/(1 + 0.1·L)` (seen:
/// −0.909 at level 1 and −0.526 at level 9), its attack and defence multiplied by
/// `1 − 1/(1 + 0.1·L)`.
pub fn curse(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    narrow(-1.0 / f64::from(level).mul_add(step, base).max(f64::EPSILON))
}

/// What is left of its clip, as a part of it, below which the domination takes its target
/// (`0x50E6C0`; seen: 1.77 s into the 4.29 s of the slot 149), and the effect it gives it, which
/// sets its `+0x1F4` bit `0x20000` (`0x582D50`): while it holds the target does not fight her.
pub const DOMINATES: f32 = 0.6;
pub const DOMINATED: u32 = 13;

/// The group of the regeneration that both dominations start at their point, 1024 for 1024 and
/// 1025 (the group `0x400` at `0x51259E`).
pub const DOMINATION: u16 = 1024;

/// How long the domination of `record` at the level in play `level` holds a target of the level
/// `target` (`0x50E6C0`): its factor `L·[+0x54] + [+0x50]` in seconds, 17 + 3·L by day and
/// 21 + 4·L by night, times `5L/M` where the target's level `M` is above `5L` (seen: 20 s on a
/// goblin warrior of level 1 at level 1).
pub fn domination_seconds(record: &WeaponArt, level: u32, target: u32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    let seconds = f64::from(level).mul_add(step, base);
    let most = 5 * level;
    if target > most {
        narrow(seconds * f64::from(most) / f64::from(target))
    } else {
        narrow(seconds)
    }
}

/// What is left of its clip, as a part of it, below which a trap is thrown (`0x506770`).
pub const TRAPS: f32 = 0.7;
/// The trap's ball (867, `0x5A55B2`, `0x5A706C`): how high its arc rises at its middle, in the
/// models' frame (`+0xAC`), and how fast its course's part grows a second (`+0xB0`), so that it
/// flies 2/3 s at any distance; it leaves its thrower's right hand (the bone 2, `+0x70`).
pub const BALL_RISE: f32 = 60.0;
pub const BALL_RATE: f32 = 1.5;
/// The traps' objects' reaches, their sizes in `items.pak` (`0x5AB490`): the explosion 794 (a
/// Dwarf's mine's too), the pentagram 782 (its size 0 counting 50), the confusion 871 and the ground's poison 792; the
/// pentagram's time unarmed (`0x772C40`); the fog's sights 868 about its centre along each axis.
pub const EXPLOSION_REACH: f32 = 80.0;
pub const PENTAGRAM_REACH: f32 = 50.0;
pub const PENTAGRAM_ARMS: f32 = 2.0;
pub const CONFUSION_REACH: f32 = 160.0;
pub const POISON_REACH: f32 = 80.0;
pub const FOG_FROM: f32 = 60.0;

/// The spell whose record the trap `art` makes its trap of (`0x506770`, `0x4D2310`): 45 for the
/// bomb 1049, 6 for the pentagram 1050, 48 for the confusion 1051, 12 for the poison 1052 and 46
/// for the fog 1053.
pub fn trap_spell(art: u16) -> u16 {
    match art {
        1049 => 45,
        1050 => 6,
        1051 => 48,
        1052 => 12,
        _ => 46,
    }
}

/// How high over its straight course the trap's ball flies at the part `s` of it, in the models'
/// frame (`0x5A706C`): `60·(1 − 4(s − 0.5)²)`.
pub fn ball_rise(s: f32) -> f32 {
    BALL_RISE * (1.0 - 4.0 * (s - 0.5) * (s - 0.5))
}

/// How long the confusion at the level `level` holds a creature of the level `creature`
/// (`0x5AD8D0`): `3·min(1, 5·L/M)` seconds.
pub fn confusion_seconds(level: u32, creature: u32) -> f32 {
    let ratio = 5.0 * crate::fight::to_f32(level) / crate::fight::to_f32(creature.max(1));
    3.0 * ratio.min(1.0)
}

/// Whether the fog at the level `level` takes a creature of the level `creature`, a boss or a
/// champion (`proof`) or not (the zone's kind 4, `0x59F960` at `0x59FDDD`): neither, its level at
/// most `5·L + 3`, as the banishing circle's.
pub fn fog_takes(level: u32, creature: u32, proof: bool) -> bool {
    crate::spells::banishes(level, creature, proof)
}

/// What is left of its clip, as a part of it, below which the bats come (`0x50E6C0`), and their
/// flags word's bits of a critter that passes through the creatures (`0x1200000`); no level of the
/// art caps theirs.
pub const BATS: f32 = 0.87;
pub const BATS_FLAGS: u32 = 0x120_0000;

/// The type of the bat that `art` calls (`0x50E6C0`): 594 for 1035, 595 for 1036, 596 for 1037.
pub fn bat(art: u16) -> u32 {
    match art {
        1035 => 594,
        1036 => 595,
        _ => 596,
    }
}

/// How many bats of its type each of the Vampiress's 1035, 1036 and 1037 keeps at the level in
/// play `level` (`0x50E6C0`): `⌊(34·L + 8)/(7·L + 35)⌋` of the floats compiled in, at least 1,
/// whatever their records' factors (1035's `0x51CC30`, 1036's and 1037's inline at `0x5113C3` and
/// `0x51065A`): 1 at the levels 1 to 3, 2 at 4 to 7, 3 at 8 to 21 and 4 from 22 on.
pub fn bats_most(level: u32) -> u32 {
    let most = BATS_KEPT
        .0
        .saturating_mul(level)
        .saturating_add(BATS_KEPT.1)
        / BATS_KEPT
            .2
            .saturating_mul(level)
            .saturating_add(BATS_KEPT.3);
    most.max(1)
}

/// The four numbers of the bats' count kept, `⌊(34·L + 8)/(7·L + 35)⌋` (the floats at
/// `0x8910B4`, `0x890918`, `0x8909EC` and `0x8910B0`).
const BATS_KEPT: (u32, u32, u32, u32) = (34, 8, 7, 35);

/// The level of a bat that the Vampiress of level `hero` calls in a sector whose range's middle
/// is `middle` (`sdk_HIRE` at `0x510B38`, `0x5118B9`, `0x5120BE`): the greater of hers and the
/// middle, the art's own `min(5·L, l)` set before it by `0x564D60` undone by the hire (seen 37 at
/// 64,41 for her of level 1 with the art at 1).
pub fn bat_level(hero: u32, middle: u32) -> u32 {
    hero.max(middle).max(1)
}

/// The mark's bit of her blood bat 594 (`+0x25F`, `0x511FB4`), by which each of its strikes feeds
/// her ([`feed`]); it swoops (`opensacred_rules::minds`' swoops' marks).
pub const BAT_FEEDS: u16 = 0x100;
/// The mark's bit of her distracting bat 595 (`0x5116A0`), by which it swoops.
pub const BAT_DISTRACTS: u16 = 0x80;
/// The mark's bit of her guarding bat 596 (`0x51092F`), by which it takes her damage on itself
/// ([`guard`]) and the alert of a creature coming at her passes it over (`0x4E0183`).
pub const BAT_GUARDS: u16 = 0x200;

/// The mark's bit that the bat of type `bat` takes as her art makes it, over the mask of `0xF000`
/// and its own bit (`(mark & (0xF000 | bit)) | bit`): 594's [`BAT_FEEDS`], 595's
/// [`BAT_DISTRACTS`], 596's [`BAT_GUARDS`].
pub fn bat_mark(bat: u32) -> u16 {
    match bat {
        594 => BAT_FEEDS,
        595 => BAT_DISTRACTS,
        _ => BAT_GUARDS,
    }
}

/// How much of a strike's whole damage `damage` an attacker of the flags' bit `0x100` and the
/// mark's bit `0x100` that has a master gives the master's health, at most what it lacks: half,
/// truncated, of a damage above 1 (`0x56F9B0`–`0x56FB0B`; docs/re/fight.md, "The health's
/// transfers"), her blood bat's feeding.
pub fn feed(damage: u32) -> u32 {
    damage / 2
}

/// What her guarding bats of the healths `bats`, in her list's order, take of a strike's damage
/// `damage` at her (`0x54E350`, docs/re/arts.md, "The Vampiress's"), each health left in place,
/// and how many of them the guard passed and what it gives her back: a bat whose health passes
/// what is left takes it all from its health, the taken set to it, not added (`0x54E618`, so
/// that a second bat forgets the first's part), and the guard stops; else it lifts its health's
/// worth, which it keeps (its strike for the rest dropped, its master no foe of it), and the
/// guard goes on.
pub fn guard(damage: u32, bats: &mut [u32]) -> (usize, u32) {
    let mut left = damage;
    let mut taken = 0;
    for (passed, health) in bats.iter_mut().enumerate() {
        if left < *health {
            *health -= left;
            return (passed + 1, left);
        }
        left -= *health;
        taken += *health;
    }
    (bats.len(), taken)
}

/// What is left of its clip, as a part of it, below which the master's bite takes its target
/// (`0x50E6C0`; seen: 0.85 s into the slot 154), and a boss's level's factor in its test.
pub const MASTER_BITES: f32 = 0.6;
const MASTER_BITE_BOSS: f64 = 1.3;

/// Whether the master's bite at the level in play `level` of the Vampiress of level `hero` takes
/// a creature of a big type or not, of the level `creature`, a boss or not (`0x50E6C0` at
/// `0x50FBB3`): of no big type (`0x426CB0`; its tests of the classes 10 and 9, `0x426B70` and
/// `0x426B20`, both lead to that one), its level, a boss's times 1.3, below `0.4·l + 5·L`.
pub fn master_bites(big: bool, creature: u32, boss: bool, hero: u32, level: u32) -> bool {
    let creature = if boss {
        f64::from(creature) * MASTER_BITE_BOSS
    } else {
        f64::from(creature)
    };
    !big && creature < 0.4f64.mul_add(f64::from(hero), 5.0 * f64::from(level))
}

/// How long the master's bite of `record` at the level in play `level` turns its target over:
/// `[+0x58] + [+0x5C]·L` seconds, 12 + 3·L (seen: 15 s at level 1, the effect 14 of the whole
/// value 1 keyed by 1031 on the target).
pub fn master_bite_seconds(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.value_58.map(f64::from);
    narrow(f64::from(level).mul_add(step, base))
}

/// What is left of its clip, as a part of it, below which the awakening raises its target
/// (`0x511088`), and how far from her a target may lie, with a straight way to it (`0x513868`).
pub const RAISES: f32 = 0.6;
pub const RAISES_WITHIN: f32 = 400.0;

/// Whether the awakening takes a dead creature of `Creature.pak` class `class` and type
/// `creature`, with a dialogue or not, a follower or not (`0x51D840`, case 4): no follower, no
/// dialogue, not of the class 10 nor of the type 55.
pub fn raises(class: u8, creature: u32, dialogue: bool, follower: bool) -> bool {
    !follower && !dialogue && class != 10 && creature != 55
}

/// The level of the creature that the Vampiress of level `hero` raises at the level in play
/// `level` (`0x511088`): `⌊3·L + 0.4·l⌋`.
pub fn raised_level(hero: u32, level: u32) -> u32 {
    u32::try_from(whole_units(
        0.4f64.mul_add(f64::from(hero), 3.0 * f64::from(level)),
    ))
    .unwrap_or(0)
}

/// How long the creature that the awakening of `record` raises at the level in play `level`
/// lives, the effect 29's time (`0x511088`): twice its factor, `2·(27 + 3·L)`.
pub fn raised_seconds(record: &WeaponArt, level: u32) -> f32 {
    2.0 * factor(record, level)
}

/// The spiders that the spider arrow 1006 makes at its first hit (`0x5BB010`): their type, their
/// side, a friend of the heroes', their flags word, the guards' (`0x4000`, docs/re/ai.md), and how
/// long they live, the effect 29's time.
pub const SPIDER: u32 = 71;
pub const SPIDERS_SIDE: u8 = 7;
pub const SPIDERS_FLAGS: u32 = 0x4000;
pub const SPIDERS_LIVE: f32 = 15.0;

/// How many spiders the spider arrow of `record` at the level in play `level` makes, and their
/// level, the local hero of the level `hero` (`0x5BB010`): `⌊([+0x60] + [+0x64]·L) / ([+0x68] +
/// [+0x6C]·L)⌋`, `⌊(10 + 130·L) / (50 + 20·L)⌋` in GOG 2.28, at least 1, each of the level
/// `min(5·L, M)` (`0x564D60`).
pub fn spiders(record: &WeaponArt, level: u32, hero: u32) -> (u32, u32) {
    let value = |[base, step]: [i32; 2]| i64::from(base) + i64::from(step) * i64::from(level);
    let below = value(record.value_68).max(1);
    let count = u32::try_from(value(record.value_60) / below)
        .unwrap_or(0)
        .max(1);
    (count, (5 * level).min(hero).max(1))
}

/// What is left of its clip, as a part of it, below which the call of the wolf makes its
/// summoning, and its regeneration starts whether it does or not (`0x512A13`, `0x512AEC`).
pub const SUMMONS: f32 = 0.6;
/// The wolf's level's factors of the call's level in play, by day and by night (`0x8910A8`,
/// `0x890768`).
const WOLF_BY_DAY: f64 = 2.5;
const WOLF_BY_NIGHT: f64 = 3.0;
/// The steps of the radius about the call's point that its summoning is tried at (`0x512A13`).
const SUMMONING_STEP: u32 = 20;
const SUMMONING_MOST: u32 = 200;

/// The level of the wolf that the Vampiress of level `hero` calls at the level in play `level`
/// (`0x512A13`): `⌊0.4·l + ⌊k·L⌋⌋`, `k` 2.5 by day and 3.0 by night (the renderer's day test
/// `0x41BA60`, not her form).
pub fn wolf_level(hero: u32, level: u32, night: bool) -> u32 {
    let k = if night { WOLF_BY_NIGHT } else { WOLF_BY_DAY };
    let level = (k * f64::from(level)).floor();
    u32::try_from(whole_units(0.4f64.mul_add(f64::from(hero), level))).unwrap_or(0)
}

/// Where the call of the wolf at `point` makes its summoning (`0x512A13`): for `r` 20, 40, … 200
/// one point `(x − r/2 + U[0, r], y − r/2 + U[0, r])`, the first that a straight way from her
/// reaches (`reaches`, `0x4FCC80`); none where none does.
pub fn summoning_point(
    [x, y]: [f32; 2],
    rng: &mut impl Dice,
    mut reaches: impl FnMut([f32; 2]) -> bool,
) -> Option<[f32; 2]> {
    (1..=SUMMONING_MOST / SUMMONING_STEP)
        .map(|i| i * SUMMONING_STEP)
        .map(|r| {
            let mut off = || {
                let u = rng.below(r + 1);
                crate::fight::to_f32(u) - crate::fight::to_f32(r) / 2.0
            };
            [x + off(), y + off()]
        })
        .find(|&at| reaches(at))
}

/// What is left of its clip, as a part of it, below which the blood bite bites (`0x50E6C0`), and
/// how long its target is held, with the effect 15 keyed by 1030 (seen: 0.44 s into the clip, and
/// the target frozen about 4.4 s).
pub const BITES: f32 = 0.9;
pub const BITE_HOLD: f32 = 4.4;

/// What the blood bite of `record` at the level in play `level` drains (`0x50E6C0`): its factor
/// `L·[+0x54] + [+0x50]`, 10 + 20·L, whole and at most 65,534, a fixed physical damage to its
/// target (the event `0x406`) and as much health to her (seen: at level 1 a goblin warrior lost
/// 25 of it through its resistance, and she took 30).
pub fn bite_drain(record: &WeaponArt, level: u32) -> u32 {
    let [base, step] = record.factor.map(f64::from);
    let drain = whole_units(f64::from(level).mul_add(step, base)).clamp(0, 65_534);
    u32::try_from(drain).unwrap_or(0)
}

/// The rate of the Vampiress's claw jump's clip (seen: 3, where the others' rule by the distance
/// gives 4; how she takes it, not read).
pub const CLAW_JUMP_RATE: f32 = 3.0;

/// How long the claw jump holds a creature that its roll takes as she lands (`0x50E6C0`, its
/// landing at `0x512F6F`: stopped, its timer set back by the float at `0x890768`; seen: about
/// 3 s).
pub const CLAW_HOLD: f32 = 3.0;

/// The radius about the Vampiress beyond the reach of the two and the fixed physical damage of the
/// strike her claw jump of `record` sends each creature in it as she lands, at the level in play
/// `level` (`0x50E6C0` at `0x512F6F`, the event 5 with the damage in its record's first fixed
/// damage): `L·[+0x54] + [+0x50]`, 190 + 10·L, and `L·[+0x5C] + [+0x58]`, 5 + 10·L, whole and at
/// most 65,534 (seen: each goblin warrior of level 1 about her lost 10 of it).
pub fn claw_quake(record: &WeaponArt, level: u32) -> (f32, f32) {
    let radius = {
        let [base, step] = record.factor.map(f64::from);
        narrow(f64::from(level).mul_add(step, base))
    };
    let damage = {
        let [base, step] = record.value_58.map(f64::from);
        whole_units(f64::from(level).mul_add(step, base)).clamp(0, 65_534)
    };
    (
        radius,
        narrow(f64::from(u32::try_from(damage).unwrap_or(0))),
    )
}

/// The screen's quake that the Gladiator's jump sends as he lands, an event of the weather of the
/// kind 7 (`0x4FF0B0` at `0x500765`; docs/re/weather.md): a shake of 15 pixels for 1.5 s.
pub const JUMP_SHAKES: u32 = 45;

/// The radius about the Gladiator and the factor of the strikes of his jump of `record` as he
/// lands, at the level in play `level` (`0x4FF0B0` at `0x500824`): `L·[+0x54] + [+0x50]`,
/// 190 + 10·L for 1003, a creature of the hero's list nearer him than that struck with
/// `L·[+0x5C] + [+0x58]`, 1.8 + 0.2·L.
pub fn jump_quake(record: &WeaponArt, level: u32) -> (f32, f32) {
    let radius = {
        let [base, step] = record.factor.map(f64::from);
        narrow(f64::from(level).mul_add(step, base))
    };
    let factor = {
        let [base, step] = record.value_58.map(f64::from);
        narrow(f64::from(level).mul_add(step, base))
    };
    (radius, factor)
}

/// How long the Gladiator's jump stuns a creature of the level `target` that its roll takes
/// (`0x4FF0B0` at `0x50097D`): its level and 3 seconds, at least 2.
pub fn jump_stun(target: u32) -> f32 {
    (f32::from(u16::try_from(target).unwrap_or(u16::MAX)) + 3.0).max(2.0)
}
/// The part of its clip's time that a jump's flight takes (`0x44DED0`'s time, the clip's times
/// the float 0.25 at `0x8907C4`).
pub const JUMP_FLIGHT: f32 = 0.25;

/// The rate of a jump's clip, its maker `distance` from its target (`0x5038F0` at `0x505C4C`):
/// 5 within 10, 1 beyond 500, else `5 − ⌊d/99⌋`, at least 1, where the original's falls to 0
/// from 495 to 500 and holds its clip (docs/decisions/arts.md, "Seraphim's jump rate at least 1").
pub fn jump_rate(distance: u32) -> f32 {
    let rate = match distance {
        0..10 => 5,
        10..=500 => 5_u32.saturating_sub(distance / 99).max(1),
        _ => 1,
    };
    f32::from(u8::try_from(rate).unwrap_or(1))
}

/// Where a jump from `from` to its target at `to` lands (`0x5038F0` at `0x504570`): the target's
/// place brought nearer by half the reach of the two (`reach`, `0x4DBC60`, halved as a whole
/// number), along the line from the jumper; its point itself without a target (`None`).
pub fn jump_landing(from: [f32; 2], to: [f32; 2], reach: Option<u32>) -> [f32; 2] {
    let Some(reach) = reach else {
        return to;
    };
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let distance = dx.hypot(dy);
    if distance <= f32::EPSILON {
        return to;
    }
    let half = f32::from(u16::try_from(reach / 2).unwrap_or(u16::MAX));
    [to[0] - half * dx / distance, to[1] - half * dy / distance]
}

/// What a form of the Daemon's `record` gives at the level in play `level` ([`Style::Form`],
/// `0x5192E0`), as a [`Boon`]: as it starts, the effects keyed by 1094, 1097 to 1100 and
/// [`DAEMON_FORM`] taken off her (`0x51C5F0`, `0x5888F0`), and again below 0.3 left of its clip on
/// its target of a hero's class (`0x51A3D8`), a form made on herself passing that over; then
/// for `[+0x50] + [+0x54]·L` seconds (44 + L) at most 180:
///
/// - 1097: the effects 3 (the physical damage's multiplier) of `([+0x60] + [+0x64]·L) / 100`
///   and 1 (`A`'s) of `([+0x68] + [+0x6C]·L) / 100`, 0.15 + 0.05·L each, keyed by
///   [`DAEMON_FORM`], and 7 (the first resistance) of `[+0x58] + [+0x5C]·L` (10 + 20·L), keyed by
///   the art (`0x51A6C9`);
/// - 1098, 1099 and 1100: the effect 53 (`fight::effects::TURNS`) of the whole value `L`, the
///   value `[+0x6C] / 1000` (0.871) and the level `0x100`, `0x300` or `0x200`, keyed by
///   [`DAEMON_FORM`], turning `1 − 0.871^L` of the physical damage into fire, poison or magic
///   ([`crate::fight::turned`]); and the effect 8, 10 or 9 (that kind's resistance) of 10 + 20·L,
///   keyed by the art (`0x51A77E`), its whole value `L`: while it holds, the recompute raises a
///   kind's second multiplier by `0.02·L` ([`crate::fight::form_rise`]);
///
/// each with the effect 60 keyed by [`DAEMON_FORM`] (its whole value, an id, not kept).
pub fn form(record: &WeaponArt, level: u32) -> Option<Boon> {
    let l = f64::from(level);
    let by_level = |[base, step]: [f32; 2]| narrow(l.mul_add(f64::from(step), f64::from(base)));
    let whole = |[base, step]: [i32; 2]| l.mul_add(f64::from(step), f64::from(base));
    let art = u32::from(record.id);
    let keyed = |id, whole, value, art| Effect {
        id,
        whole,
        value,
        art,
        level: 0,
    };
    let seconds = by_level(record.factor).min(180.0);
    let resistance = by_level(record.value_58);
    let aura = narrow(f64::from(record.value_68[1]) / 1000.0);
    // The effect 53 of the whole value `L` and the kinds from the physical to the form's.
    let turns = |kinds| Effect {
        level: kinds,
        ..keyed(
            53,
            i32::try_from(level).unwrap_or(i32::MAX),
            aura,
            DAEMON_FORM,
        )
    };
    // The form's resistance, its whole value its level, which its rise takes.
    let resists = |id| {
        keyed(
            id,
            i32::try_from(level).unwrap_or(i32::MAX),
            resistance,
            art,
        )
    };
    let mut effects = match record.id {
        1097 => vec![
            keyed(3, 0, narrow(whole(record.value_60) * 0.01), DAEMON_FORM),
            keyed(1, 0, narrow(whole(record.value_68) * 0.01), DAEMON_FORM),
            keyed(7, 0, resistance, art),
        ],
        1098 => vec![turns(0x100), resists(8)],
        1099 => vec![turns(0x300), resists(10)],
        1100 => vec![turns(0x200), resists(9)],
        _ => return None,
    };
    effects.push(keyed(60, 0, 0.0, DAEMON_FORM));
    let off = vec![1094, 1097, 1098, 1099, 1100, DAEMON_FORM];
    Some(Boon {
        point: 0.7,
        effects: effects
            .into_iter()
            .map(|effect| (effect, seconds))
            .collect(),
        clears: off.clone(),
        starts: Vec::new(),
        replaces: off,
        ends: false,
    })
}

/// What the Wood Elf's multi-shot `record` gives her at the level in play `level` as it starts
/// ([`Style::Volley`], `0x50AC00` at `0x50C585`): the effect `0x15` (`arrows::MULTI_SHOT`) of
/// the whole value `⌊(L·[+0x54] + [+0x50]) / (L·[+0x5C] + [+0x58])⌋` arrows,
/// `⌊(50 + 144·L) / (77 + 20·L)⌋`, for `L·[+0x64] + [+0x60]` seconds (20), keyed by 1005.
pub fn volley(record: &WeaponArt, level: u32) -> (Effect, f32) {
    let l = f64::from(level);
    let by_level = |[base, step]: [f32; 2]| l.mul_add(f64::from(step), f64::from(base));
    let whole = by_level(record.factor) / by_level(record.value_58);
    let arrows = i32::try_from(whole_units(whole)).unwrap_or(1);
    let seconds = l.mul_add(f64::from(record.value_60[1]), f64::from(record.value_60[0]));
    let effect = Effect {
        id: crate::arrows::MULTI_SHOT,
        whole: arrows,
        value: 0.0,
        art: u32::from(record.id),
        level: 0,
    };
    (effect, narrow(seconds))
}

/// How long the blades of the Wood Elf's 1008 `record` at the level in play `level` fly, in
/// seconds, and the factor of their strikes (`0x5BD2D0`): `[+0x50] + [+0x54]·L`, 5.66 + 0.35·L,
/// and `[+0x58] + [+0x5C]·L`, 0.7 + 0.05·L.
pub fn blades(record: &WeaponArt, level: u32) -> (f32, f32) {
    let l = f64::from(level);
    let by_level = |[base, step]: [f32; 2]| narrow(l.mul_add(f64::from(step), f64::from(base)));
    (by_level(record.factor), by_level(record.value_58))
}

/// How far the Wood Elf's club arrow `record` at the level in play `level` knocks back the
/// creature it knocks (`0x5BB010`): the event 3 of the whole value `[+0x60] + [+0x64]·L`, 15.
pub fn club_knockback(record: &WeaponArt, level: u32) -> u32 {
    let [base, step] = record.value_60;
    u32::try_from(base.saturating_add(step.saturating_mul(i32::try_from(level).unwrap_or(0))))
        .unwrap_or(0)
}

/// The Vampiress's types by day and by night (docs/02 §6.2), and the effect that her night's form
/// lasts for (`0x50E6C0`, the adder `0x582D50` with no art's key).
pub const VAMPIRESS_BY_DAY: u32 = 6;
pub const VAMPIRESS_BY_NIGHT: u32 = 7;
pub const NIGHT_FORM: u32 = 22;
/// The Vampiress's changeling into her night's form (`GUI_MOVE_CHANGELING_DAY`), whose level in
/// play the sun's burn of that form takes ([`sunburn`]).
pub const NIGHT_CHANGELING: u16 = 1022;

/// What is left of its clip, as a part of it, below which a [`Style::Changeling`] changes its
/// maker's form, and the rate of its clip (seen: the slot 144 at 0.7 in either form).
pub const CHANGES: f32 = 0.5;
pub const CHANGELING_RATE: f32 = 0.7;

/// How long the night's form of the changeling `record` at the level in play `level` lasts
/// (`0x50E6C0`, `0x51CC20`): `[+0x50] + [+0x54]·L` seconds, 24 + 6·L, doubled but by day (`day`,
/// `0x41BA60`, from 05:20 to 20:20), and `times` as long by set 42
/// (`crate::set_bonuses::Stats::night_form_times`, `0x5128D6`).
pub fn changeling_seconds(record: &WeaponArt, level: u32, day: bool, times: f32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    let seconds = narrow(f64::from(level).mul_add(step, base));
    let seconds = if day { seconds } else { 2.0 * seconds };
    seconds * times
}

/// What the effect 22's gatherer gathers a second (the float at `0x8910D0`,
/// `0x560A26`–`0x560A56`), and what it takes for a mark of the sun's test (`0x560D8B`–`0x560DA7`):
/// a mark every 4 s of the world's ticks.
const SUN_GATHERS: f64 = 500.0;
const SUN_MARK: u32 = 2_000;
/// The factor of the sun's burn at or below which her night form does not burn (the float at
/// `0x891254`).
const SUN_BURNS_ABOVE: f32 = 0.03;
/// The skill whose level shrinks the sun's burn of her night form (`0x560A60`–`0x560B60`, the
/// stats' `+0x24`, `+0x2C`, `+0x34`).
pub const SUN_SKILL: u8 = 20;

/// A step of `dt` seconds of the gatherer `gathered` of an effect 22 (its entry's `+0x1C`, 0 as
/// 1022 adds it; `0x560340`, `dt` held at 0.3 s by its caller): `⌊500·dt + gathered⌋`, less 2,000
/// and a mark of the sun's test where it reaches 2,000, whether she burns at it or not; the new
/// gathered and whether it marked.
pub fn sun_tick(gathered: u32, dt: f32) -> (u32, bool) {
    let grown = whole_units(SUN_GATHERS.mul_add(f64::from(dt), f64::from(gathered)));
    let grown = u32::try_from(grown).unwrap_or(0);
    if grown >= SUN_MARK {
        (grown - SUN_MARK, true)
    } else {
        (grown, false)
    }
}

/// The health that the sun takes off her night form of the health `health` at a mark where she
/// stands by day in the open (`0x560A60`–`0x560BBE`; docs/re/arts.md, "The Vampiress's", "Her
/// night form under the sun"): `⌊⌊H/5⌋·f²⌋`, at least 1 and at most `H − 1`, taken straight off
/// her health, `f = L/(L + S)` of her level in play `level` of 1022 and her skill
/// [`SUN_SKILL`]'s `skill` (`0x43EEE0` of the exponent 1, [`crate::fight::hit_chance`]). None,
/// neither the burn nor its smoke, where her health is 0 or `f` is at most 0.03.
pub fn sunburn(health: u32, level: u32, skill: u32) -> Option<u32> {
    if health == 0 || level == 0 {
        return None;
    }
    let factor = crate::fight::hit_chance(1.0, narrow(f64::from(skill) / f64::from(level)));
    if factor <= SUN_BURNS_ABOVE {
        return None;
    }
    let burn = f64::from(health / 5) * f64::from(factor) * f64::from(factor);
    let burn = u32::try_from(whole_units(burn)).unwrap_or(0);
    Some(burn.max(1).min(health - 1))
}

/// What is left of its clip, as a part of it, below which the backbreaker lets its target go: 0.7
/// with a weapon of the classes 2 and 3, else 0.5 (`0x4FF0B0`; seen: 0.88 s into the 1.98 s of
/// `GLAD_SPECIAL_HHIT_1H` at 1.25 with a one-handed weapon).
pub fn backbreaker_lets_go(class: u8) -> f32 {
    if matches!(class, 2 | 3) { 0.7 } else { 0.5 }
}

/// The `Creature.pak` classes whose creatures the backbreaker takes up (`0x4FF0B0` at `0x502D06`):
/// the undead, the hirelings, the goblins, the elves and the class 14.
const BACKBREAKER_CLASSES: [u8; 5] = [5, 7, 8, 12, 14];

/// The tallest box (`crate::pick::creature_size`) of a creature that the backbreaker takes up
/// (`0x502D85`).
const BACKBREAKER_TALLEST: u16 = 260;

/// Whether the backbreaker takes up a creature of the type `creature`, of the `Creature.pak` class
/// `class` and big where `big` (`Creature.pak` flags bit `0x02`), as its first run asks
/// (`0x4FF0B0` at `0x502D01` to `0x502D8D`): one of [`BACKBREAKER_CLASSES`], not big (`0x426CB0`)
/// and no taller than [`BACKBREAKER_TALLEST`] (`0x428850`); for any other the art ends at once,
/// its regeneration not started (seen).
pub fn backbreaker_takes(creature: u32, class: u8, big: bool) -> bool {
    BACKBREAKER_CLASSES.contains(&class)
        && !big
        && crate::pick::creature_size(creature).1 <= BACKBREAKER_TALLEST
}

/// How long the backbreaker holds its target of the level `target` that a Gladiator of the level
/// `maker` takes up (`0x4FF0B0`): `2·L' + 3 − M` seconds, from 5 to 10 (seen: about 5.4 s on a
/// goblin warrior of level 1 by the Gladiator of level 1).
pub fn backbreaker_hold(maker: u32, target: u32) -> f32 {
    let seconds = (2 * i64::from(maker) + 3 - i64::from(target)).clamp(5, 10);
    f32::from(u8::try_from(seconds).unwrap_or(10))
}

/// How fast the backbreaker throws its target up as it lets it go (`0x44DED0`'s third argument,
/// the float 10 at `0x89076C`).
pub const BACKBREAKER_RISE: f32 = 10.0;

/// The speed on the ground of the backbreaker's throw of its target as it lets it go, `record`
/// at the level in play `level` by its maker of level `maker` and its target of level `target`
/// (`0x5014C7`–`0x501769`, `0x44DED0`; docs/re/arts.md, "The Gladiator's"): ten times
/// `v = max(r₅₀, r₅₀ + L·r₅₄ + G·r₅₈ − M·r₅C)` of the record's `+0x50` to `+0x5C` (70, 6, 0 and 1
/// for 1010), the throw's step moving it a tenth of that a second.
pub fn backbreaker_throw(record: &WeaponArt, level: u32, maker: u32, target: u32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    let [by_maker, by_target] = record.value_58.map(f64::from);
    let v = (base + f64::from(level) * step + f64::from(maker) * by_maker
        - f64::from(target) * by_target)
        .max(base);
    narrow(10.0 * v)
}

/// The factor of the backbreaker's strike at its level in play `level` (`0x4FF0B0`; `0x4D1EB0`
/// gives the same): `1 + 0.1·L`, its record's `[+0x50]` and `[+0x54]` not read.
pub fn backbreaker_factor(level: u32) -> f32 {
    narrow(f64::from(level).mul_add(0.1, 1.0))
}

/// Whether the backbreaker's target of the level `target` stays held once let go, by a roll
/// `roll` of 0 to 99 (`0x4FF0B0`): at most `100·L/M`, its level in play `L` and `M` the target's,
/// times 0.769 for a boss, only a roll above it letting it go (`0x50182A`); else its timer
/// comes back within [`LET_GO`].
pub fn backbreaker_holds(level: u32, target: u32, boss: bool, roll: u32) -> bool {
    let mut chance = 100.0 * f64::from(level) / f64::from(target.max(1));
    if boss {
        chance *= 0.769;
    }
    f64::from(roll) <= chance
}
pub const LET_GO: f32 = 0.5;

/// What is left of its clip, as a part of it, below which a [`Style::Dash`] puts its maker at its
/// point, and the rate of its clip (seen: the slot 144 at 5, and the Vampiress at her point 0.36 s
/// after the click).
pub const DASHES: f32 = 0.8;
pub const DASH_RATE: f32 = 5.0;

/// The Vampiress's reach for her dash `record` at the level in play `level` (`0x50E6C0`):
/// `[+0x60] + [+0x64]·L`, 400 + 25·L by day (1028), 500 + 50·L by night (1029), counted along the
/// line's longer axis ([`dash`]); seen: at level 1 a dash along the screen's horizontal ended 450
/// units off along each axis, 8 cells along each (11.9 cells away).
pub fn dash_reach(record: &WeaponArt, level: u32) -> u32 {
    let [base, step] = record.value_60.map(i64::from);
    u32::try_from(base + step * i64::from(level)).unwrap_or(0)
}

/// The steps of the dash's line at which she is put on it (`0x50F6AD`): every thirtieth.
pub const DASH_STEP: u32 = 30;

/// The Vampiress's dash ([`dash`]): where it ends, and the points at which a figure of her in red
/// sparks is made (`0x50F857`, the 856 of the variant 0 in [`DASH_SPARKS`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Dash {
    pub end: [f32; 2],
    pub figures: Vec<[f32; 2]>,
}

/// The Vampiress's dash from `from` to the action's point `to` (`0x50F6AD`, the loop `0x50F74F` to
/// `0x50F90E`; docs/re/arts.md, "The Vampiress's", 1028): along the line a step of a whole
/// unit along its longer axis at a time, the other axis following, the count of the steps from 0
/// to one below the line's longer extent, each count's point the one after one step more; at every
/// [`DASH_STEP`]th count the line ends on its point where the count is above her reach `reach`
/// and she may stand there (`stands`, `0x4EBC40`), else a figure stands there; a line that runs
/// whole ends at `to`. So her reach is counted along the longer axis, a dash along the world's
/// diagonal goes √2 farther than one along a cell's side, the first figure stands a step off her
/// start, none where the reach ends the line, and one at her landing where the line runs whole
/// and its extent is one more than a multiple of 30.
pub fn dash(from: [f32; 2], to: [f32; 2], reach: u32, stands: impl Fn([f32; 2]) -> bool) -> Dash {
    let delta = [0, 1].map(|i| f64::from(to[i] - from[i]).trunc());
    let steps = delta[0].abs().max(delta[1].abs());
    let mut figures = Vec::new();
    for count in (0_u32..)
        .map(|k| k * DASH_STEP)
        .take_while(|&count| f64::from(count) < steps)
    {
        let after = f64::from(count) + 1.0;
        let point = [0, 1].map(|i| narrow(f64::from(from[i]) + (delta[i] * after / steps).trunc()));
        if count > reach && stands(point) {
            return Dash {
                end: point,
                figures,
            };
        }
        figures.push(point);
    }
    Dash { end: to, figures }
}

/// The colour of the dash's figures in sparks (`0xFF842222`, a red).
pub const DASH_SPARKS: u32 = 0xFF84_2222;

/// The equipment's slot of the Dwarf's cannon (`+0x1DC`, the category 33's).
pub const CANNON_SLOT: u8 = 14;

/// Whether `art` wants a cannon worn (`0x51D840`): the Dwarf's flamethrower, mortar and cannon
/// (1085 to 1087) are refused while the equipment's slot 14 is empty (`0x51DB68`, `0x51DB82`).
pub fn wants_cannon(art: u16) -> bool {
    matches!(art, 1085..=1087)
}

/// The flag of an art's record (the spell's `+0x90`, the weapon art's `+0x74`) that it is made
/// with a two-handed weapon only (`UI_STAT_2H_ONLY`), the Dwarf's [`HURL`] and [`SWEEP`]'s.
pub const TWO_HANDED_ONLY: u8 = 4;

/// The classes of what a creature holds (`0x546F80(0)`) that an art of [`TWO_HANDED_ONLY`] is
/// made with (`0x51D840`).
const TWO_HANDED: [u8; 2] = [2, 3];

/// Whether the launch test refuses an art of the record's flags `flags` to a hero holding what is
/// of the class `class` (`0x546F80(0)`): one of [`TWO_HANDED_ONLY`] unless the class is 2 or 3
/// (`0x51D840`; docs/re/arts.md, "The Dwarf's").
pub fn refused_one_handed(flags: u8, class: u8) -> bool {
    flags & TWO_HANDED_ONLY != 0 && !TWO_HANDED.contains(&class)
}

/// Whether a Vampiress of type `kind` may make `art` in her form (`0x51D840`): by day none of her
/// night arts ([`night_art`]), by night none of her day arts ([`day_art`]), any other art in
/// either, 1023 too.
pub fn in_form(art: u16, kind: u32) -> bool {
    match kind {
        VAMPIRESS_BY_DAY => !night_art(art),
        VAMPIRESS_BY_NIGHT => !day_art(art),
        _ => true,
    }
}

/// Whether `art` is one of the Vampiress's night arts, refused by day (`0x4D1D60`, its table's
/// bytes at `0x4D1D8C`): 1025, 1027 and 1029 to 1041.
pub fn night_art(art: u16) -> bool {
    matches!(art, 1025 | 1027 | 1029..=1041)
}

/// Whether `art` is one of the Vampiress's day arts, refused by night (`0x4D1DA0`, its table's
/// bytes at `0x4D1DCC`): 1022, 1024, 1026, 1028 and 1073 to 1076.
pub fn day_art(art: u16) -> bool {
    matches!(art, 1022 | 1024 | 1026 | 1028 | 1073..=1076)
}

/// What is left of its clip, as a part of it, below which a [`Style::Panther`] leaps, and the
/// part of its clip's time that its flight takes (`0x506770` at `0x507DAA`: the double 0.7 at
/// `0x891068`, the float 0.5 at `0x890670`).
pub const PANTHER_LEAPS: f32 = 0.7;
pub const PANTHER_FLIGHT: f32 = 0.5;

/// How far the panther `record` leaps at most at the level in play `level` (`0x509F0F`):
/// `L·[+0x54] + [+0x50]` truncated, 400 + 50·L.
pub fn panther_reach(record: &WeaponArt, level: u32) -> u32 {
    let [base, step] = record.factor.map(f64::from);
    u32::try_from(whole_units(f64::from(level).mul_add(step, base))).unwrap_or(0)
}

/// The rate of the panther's clip by its reach `reach` (`0x509FF5`): 5 within 10, 1 beyond 500,
/// else `6 − 0.0101·reach` (the floats at `0x890954` and `0x891090`).
pub fn panther_rate(reach: u32) -> f32 {
    match reach {
        0..10 => 5.0,
        10..=500 => {
            let reach = f64::from(reach) * f64::from(f32::from_bits(0x3C25_7EB5));
            narrow(6.0 - reach)
        }
        _ => 1.0,
    }
}

/// Where the panther from `from`, aimed at the point `to` on the ground, leaps (`0x509E7B`): `to`
/// itself within its reach `reach`, else the point at that reach along the line, and at that reach
/// too where the middle button is held (`far`), moved by `(to − from) · reach / d` in whole units,
/// `d` the whole distance, 1 at least.
pub fn panther_point(from: [f32; 2], to: [f32; 2], reach: u32, far: bool) -> [f32; 2] {
    let delta = [0, 1].map(|i| f64::from(to[i] - from[i]).trunc());
    let d = delta[0].hypot(delta[1]).trunc().max(1.0);
    let reach = f64::from(reach);
    if reach >= d && !far {
        return to;
    }
    [0, 1].map(|i| narrow(f64::from(from[i]) + (delta[i] * reach / d).trunc()))
}

/// What is left of its clip, as a part of it, below which a [`Style::Ward`] gives its effect
/// (`0x506770` at `0x508561`: the double 0.2 at `0x890DB0`).
pub const WARD_LEFT: f32 = 0.2;

/// What the arrowproof or the spellproof `record` gives at the level in play `level`
/// ([`Style::Ward`], [`Style::WardSpells`], `0x506770` at `0x508561`), as a [`Boon`]: below
/// [`WARD_LEFT`] of its clip, on its target where it is a creature (`0x426610`), else on
/// its maker, the effect `0x19`, the arrows' deflection (`arrows::deflection_chance`), or for
/// 1046 the effect `0x1A`, the spells' (`crate::spells::TURNS_SPELLS`), of
/// `[+0x58] + [+0x5C]·L` (1 + 0.05·L) for `[+0x50] + [+0x54]·L` seconds (44 + L), keyed by the
/// art and with its level; its whole value, the object 883 or 870 it makes, is left out.
pub fn ward(record: &WeaponArt, level: u32) -> Option<Boon> {
    let id = match record.id {
        1045 => crate::arrows::DEFLECTION,
        1046 => crate::spells::TURNS_SPELLS,
        _ => return None,
    };
    let l = f64::from(level);
    let by_level = |[base, step]: [f32; 2]| narrow(l.mul_add(f64::from(step), f64::from(base)));
    let effect = Effect {
        id,
        whole: 0,
        value: by_level(record.value_58),
        art: u32::from(record.id),
        level: u16::try_from(level).unwrap_or(u16::MAX),
    };
    Some(Boon {
        point: 1.0 - WARD_LEFT,
        effects: vec![(effect, by_level(record.factor))],
        clears: Vec::new(),
        starts: Vec::new(),
        replaces: Vec::new(),
        ends: false,
    })
}

/// What is left of its clip, as a part of it, below which a [`Style::Viper`] stuns
/// (`0x506770` at `0x508C3B`: the double 0.2 at `0x890DB0`).
pub const VIPER_LEFT: f32 = 0.2;

/// The radius about its target and the seconds of a [`Style::Viper`] of `record` at the level in
/// play `level` (`0x506770` at `0x508E5B`): `[+0x50] + [+0x54]·L`, 148 + 2·L for 1042, a creature
/// of the hero's list nearer the target than that stunned too; each stunned for
/// `[+0x58] + [+0x5C]·L` seconds, 19.5 + 0.5·L, its timer set back so far and the effect 35 for
/// that time.
pub fn viper(record: &WeaponArt, level: u32) -> (f32, f32) {
    let radius = {
        let [base, step] = record.factor.map(f64::from);
        narrow(f64::from(level).mul_add(step, base))
    };
    let seconds = {
        let [base, step] = record.value_58.map(f64::from);
        narrow(f64::from(level).mul_add(step, base))
    };
    (radius, seconds)
}

/// The radius of a [`Style::Roar`] of `record` at the level in play `level` (`0x4FF0B0` at
/// `0x4FFC15`): `L·[+0x54] + [+0x50]` truncated, 150 + 10·L for 1014; a creature nearer than
/// that to its target, where `0x5490B0` admits it as a friend, else to its maker, is roared at.
pub fn roar_radius(record: &WeaponArt, level: u32) -> u32 {
    let [base, step] = record.factor.map(f64::from);
    u32::try_from(whole_units(f64::from(level).mul_add(step, base))).unwrap_or(0)
}

/// How far a [`Style::Roar`] of `record` at the level in play `level` knocks a creature back
/// (`0x4FF0B0` at `0x4FFCA2`): `[+0x60] + [+0x68] − [+0x6C] + ([+0x64] + 1)·L`, 52 + 4·L for
/// 1014, at least 10, taken by the creature's `+0x24D` and sent with the event of kind 3.
pub fn roar_knockback(record: &WeaponArt, level: u32) -> u32 {
    let level = i64::from(level);
    let [base, step] = record.value_60.map(i64::from);
    let [plus, minus] = record.value_68.map(i64::from);
    let distance = base + plus - minus + (step + 1) * level;
    u32::try_from(distance.max(10)).unwrap_or(10)
}

/// How long a creature that a [`Style::Roar`] of `record` at the level in play `level` knocks
/// back is held at least, in seconds (`0x4FF0B0` at `0x4FFDCA`): `[+0x58] + [+0x5C]·L`,
/// 3 + 0.35·L for 1014, its timer set back to fire no sooner.
pub fn roar_hold(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.value_58.map(f64::from);
    narrow(f64::from(level).mul_add(step, base))
}

/// How high a jump of the length `distance` flies at the part `t` of its flight, in units of the
/// models' height (`0x44DED0`, `0x44DFE0`): `distance / 12` at its middle ([`arc`]).
pub fn jump_height(distance: f32, t: f32) -> f32 {
    arc(distance / 12.0, t)
}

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

/// Whether the flight of a creature of the type `creature` ends at the first cell of its way that
/// it may not pass (`0x636A60`), where the last it passed put it (`0x44DFE0` at `0x44E3E6`): the
/// types up to 8, the heroes' but the Daemon's (9), whose flights and every other creature's go
/// over whatever lies under them.
pub fn flight_stops(creature: u32) -> bool {
    creature <= 8
}

/// The flight of the Daemon's charge to a target `distance` away (`0x5192E0` at `0x519CA6`): its
/// time in seconds, the distance times the float 1/1400 (`0x8910DC`), and how high its middle
/// flies ([`arc`]), a tenth of it (`0x890D9C`; seen: 0.096 s and 13.4 for 134).
pub fn charge_flight(distance: f32) -> (f32, f32) {
    (distance * f32::from_bits(0x3A3B_3EE7), distance * 0.1)
}

/// Whether a creature `offset` from the target of the Dwarf's 1084 `record` lies within its sweep
/// (`0x600730`): its squared whole distance at most `⌊[+0x58]⌋` (26,000, a radius of about 161).
pub fn sweep_reaches(record: &WeaponArt, [dx, dy]: [f32; 2]) -> bool {
    let [dx, dy] = [dx, dy].map(|d| f64::from(d.trunc()));
    dx.mul_add(dx, dy * dy) <= f64::from(record.value_58[0]).trunc()
}

/// The factor of the Dwarf's 1084's strikes at the creatures about its target, of `record` at
/// the level in play `level`: its own factor ([`factor`]) times `[+0x5C]` (0.6).
pub fn sweep_factor(record: &WeaponArt, level: u32) -> f32 {
    narrow(f64::from(factor(record, level)) * f64::from(record.value_58[1]))
}

/// A burn of the effect 62, which the caster keeps keyed by its target (the adder `0x584DDB`;
/// docs/re/arts.md, "The Daemon's"): its damage in its kind for its seconds, a blow whenever its
/// count of seconds passes 1.0, at once at its first update ([`Burn::step`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burn {
    pub damage: f32,
    pub kind: usize,
    pub left: f32,
    count: f32,
}

impl Burn {
    /// A burn of `damage` in the damage kind `kind` (1 fire, 3 poison) for `seconds`.
    pub fn new(damage: f32, kind: usize, seconds: f32) -> Self {
        Self {
            damage,
            kind,
            left: seconds,
            count: 1.0,
        }
    }

    /// Steps it by `dt` seconds (`0x562730` at `0x563786`): its count takes them, and above 1.0 it
    /// strikes and starts again from 0; whether it strikes now.
    pub fn step(&mut self, dt: f32) -> bool {
        self.left -= dt;
        self.count += dt;
        let due = self.count > 1.0;
        if due {
            self.count = 0.0;
        }
        due
    }

    /// Whether its seconds are out.
    pub fn over(&self) -> bool {
        self.left <= 0.0
    }

    /// Its damages by kind, for the blow it strikes (held at 65,534).
    pub fn damages(&self) -> [f32; 4] {
        let mut damages = [0.0; 4];
        if let Some(damage) = damages.get_mut(self.kind) {
            *damage = self.damage.min(65_534.0);
        }
        damages
    }
}

/// What is left of the clip of the Daemon's 1101, 1102 and 1103 below which each acts
/// (`0x8907E4`).
pub const DAEMON_ACTS: f32 = 0.3;

/// How far from the Daemon her ring of poison reaches, besides a creature's size: its type's size
/// (`items.pak +0x14` of 1008).
pub const RING_REACH: f32 = 350.0;

/// The Daemon's 1101's, 1102's and 1103's ratio `⌊([+0x60] + [+0x64]·L)/([+0x68] + [+0x6C]·L)⌋`
/// of `record` at the level in play `level`, 0 for a divisor not above 2⁻²³ (`0x5537B0`, the
/// float `0x890C9C`): the seconds of the burns of 1101 and 1102 (3 at the level 1), the count of
/// 1103's bolts on each side of its aim.
pub fn daemon_ratio(record: &WeaponArt, level: u32) -> u32 {
    let l = f64::from(level);
    let [a, b] = record.value_60.map(f64::from);
    let [c, d] = record.value_68.map(f64::from);
    let divisor = l.mul_add(d, c);
    if divisor <= f64::from(f32::EPSILON) {
        return 0;
    }
    u32::try_from(whole_units(l.mul_add(b, a) / divisor)).unwrap_or(0)
}

/// The poison of each blow of the Daemon's 1101 (and the fire of 1102's) of `record` at the
/// level in play `level`, her multiplier of the kind `multiplier` (1.0 for another caster):
/// `m·([+0x50] + [+0x54]·L)` taken whole (10 + 10·L).
pub fn ring_poison(record: &WeaponArt, level: u32, multiplier: f32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    let value = f64::from(level).mul_add(step, base) * f64::from(multiplier);
    narrow(f64::from(i32::try_from(whole_units(value)).unwrap_or(0)))
}

/// The magic of each bolt of the Daemon's 1103 of `record` at the level in play `level`, her
/// magic multiplier `multiplier`: `m·([+0x58] + [+0x5C]·L)` taken whole (10 + 10·L).
pub fn fan_magic(record: &WeaponArt, level: u32, multiplier: f32) -> f32 {
    let [base, step] = record.value_58.map(f64::from);
    let value = f64::from(level).mul_add(step, base) * f64::from(multiplier);
    narrow(f64::from(i32::try_from(whole_units(value)).unwrap_or(0)))
}

/// The directions of the `2n + 1` bolts of the Daemon's 1103 toward `aim`, the line to its target
/// or point (`0x51AF2B` to `0x51B0BC`, `0x51B170`): over `(2n + 1)·25/d` radians about it, `d` its
/// length held to 50 to 300, in even steps, so that neighbours lie about 25 apart at `d`. The
/// original takes the line, `d` and the turns in the effects' frame, which the bolts' flight
/// brings to the ground (docs/re/effects.md, "The frames of the offsets about a point"): `aim`
/// and the directions are the frame's, `aim` with its height, which counts in `d` and not in the
/// turns about the line on the ground.
pub fn fan(aim: [f32; 3], n: u32) -> Vec<[f32; 2]> {
    let length = aim[0].hypot(aim[1]).hypot(aim[2]);
    let d = f64::from(length.clamp(50.0, 300.0));
    let base = f64::from(aim[1]).atan2(f64::from(aim[0]));
    let count = 2 * n + 1;
    let total = f64::from(count) * 25.0 / d;
    let step = if n == 0 {
        0.0
    } else {
        total / f64::from(2 * n)
    };
    (0..count)
        .map(|i| {
            let angle = base - total / 2.0 + step * f64::from(i);
            let angle = if n == 0 { base } else { angle };
            [narrow(angle.cos()), narrow(angle.sin())]
        })
        .collect()
}

/// The course of a bolt of the Daemon's 1103 (`cParticleSystem_emperor`): its speed, 500, less 300
/// a second, for the 1.14 s of its rays, some 375 units, and on while the last of them lives
/// ([`crate::particles::EMPEROR_RAYS_LIVE`]).
pub const EMPEROR_COURSE: (f32, f32, f32) = (500.0, 300.0, 1.14);

/// The casts' rate of a maker of the casts' speed `cast` in per cent, the stats' `+0x3E`: the rate
/// of its spells' clips (`0x51E110`) and of the Dwarf's guns' clips and their fires' sights
/// (`0x518CF6`, `0x518C65`, `0x518D87`; docs/re/arts.md, "The Dwarf's").
pub fn cast_rate(cast: f32) -> f32 {
    cast / 100.0
}

/// The damage of a kind of the Dwarf's guns, its record's pair `[base, step]` at the level in play
/// `level`, his multiplier of the kind `multiplier` and the gun's factor `gun` (`0x4D21C0`,
/// [`crate::fight::Rules::glance_factor`] of his `a2`): `⌊⌊(base + step·L)·m⌋·g⌋`.
pub fn gun_damage([base, step]: [f32; 2], level: u32, multiplier: f32, gun: f64) -> f32 {
    let value = f64::from(level).mul_add(f64::from(step), f64::from(base));
    let first = whole_units(value * f64::from(multiplier));
    narrow(f64::from(
        i32::try_from(whole_units(
            f64::from(i32::try_from(first).unwrap_or(0)) * gun,
        ))
        .unwrap_or(0),
    ))
}

/// What is left of the flamethrower's clip within which it burns (`0x516D45`): from 0.65 to 0.2.
pub const FLAMES: [f32; 2] = [0.65, 0.2];
/// How far before the Dwarf his flames reach (`0x44CDF0`).
pub const FLAMES_LENGTH: f32 = 300.0;

/// The seconds of the flamethrower's burns, of `record` at the level in play `level`:
/// `max(2, ⌊([+0x60] + [+0x64]·L)/([+0x68] + [+0x6C]·L)⌋)` (3 at the level 1).
pub fn flame_seconds(record: &WeaponArt, level: u32) -> u32 {
    daemon_ratio(record, level).max(2)
}

/// How near the Dwarf a mortar's shell lands at least, how long after it leaves it strikes, and
/// how far about its point (`0x5B40CD`, `0x5B05E3`; the impact 1020's size).
pub const MORTAR_LEAST: f32 = 200.0;
pub const MORTAR_DELAY: f32 = 0.775;
pub const MORTAR_REACH: f32 = 150.0;

/// Where the Dwarf's mortar shell lands, from `here` toward the point `aim` (his target's place,
/// else the action's point): the point itself, or where it lies nearer than [`MORTAR_LEAST`],
/// that far along the line to it, truncated; along `facing` where the point is within 20, where
/// the original's line is random (docs/decisions/arts.md, "Mortar's shell from his own feet
/// along his facing").
pub fn mortar_point(here: [f32; 2], aim: [f32; 2], facing: [f32; 2]) -> [f32; 2] {
    let [dx, dy] = [aim[0] - here[0], aim[1] - here[1]];
    let distance = dx.hypot(dy);
    if distance >= MORTAR_LEAST {
        return aim;
    }
    let [ux, uy] = if distance > 20.0 {
        [dx / distance, dy / distance]
    } else {
        facing
    };
    [
        (here[0] + ux * MORTAR_LEAST).trunc(),
        (here[1] + uy * MORTAR_LEAST).trunc(),
    ]
}

/// What is left of the cannon's clip below which it shoots, its target `distance` off
/// (`0x5174E7`): `0.5 − 0.0002·d`, `d` held to 100 to 1,000, later the farther.
pub fn cannon_left(distance: f32) -> f32 {
    0.5 - 0.0002 * distance.clamp(100.0, 1000.0)
}

/// The cannon's line: steps of 40 to the first cell that stops it, at most 25.
pub const CANNON_STEP: f32 = 40.0;
pub const CANNON_STEPS: u32 = 25;
/// The part of each damage that the cannon's shot deals a creature other than its target, at
/// least 1 each; and how far its knockback slides a creature.
pub const CANNON_OTHERS: f32 = 0.1;
pub const CANNON_KNOCK: f32 = 100.0;

/// The damages of the cannon's shot of `record` at the level in play `level`, the Dwarf's
/// multipliers `multipliers` and gun factor `gun`, on its target (`target`) or another: the
/// physical of `[+0x50] + [+0x54]·L` times his fire multiplier, the fire of `[+0x58] +
/// [+0x5C]·L` times his physical one (**hypothesis**: swapped by a defect, as the code reads),
/// another creature a tenth of each, at least 1 each.
pub fn cannon_damages(
    record: &WeaponArt,
    level: u32,
    multipliers: [f32; 4],
    gun: f64,
    target: bool,
) -> [f32; 4] {
    let physical = gun_damage(record.factor, level, multipliers[1], gun);
    let fire = gun_damage(record.value_58, level, multipliers[0], gun);
    let part = |d: f32| {
        if target {
            d
        } else {
            (d * CANNON_OTHERS).trunc().max(1.0)
        }
    };
    [part(physical), part(fire), 0.0, 0.0]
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
// Named apart from the drops' flight, which the game's saves' layout test traces by name; postcard
// writes no names.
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

/// The speed at which the Dwarf's 1083 `record` at the level in play `level` throws a creature of
/// type `creature` and level `target` (`0x514790`, `0x4D2160`): `35·s`, `s` its `[+0x50]` (400)
/// times `min(1, L/M)`, `[+0x50]·[+0x54]` (120) for a big type (`big`, `0x426CB0`) and 0 for the
/// type 52.
pub fn hurl_speed(
    record: &WeaponArt,
    level: u32,
    (creature, target): (u32, u32),
    big: bool,
) -> f32 {
    let strength = f64::from(record.factor[0]);
    let s = if creature == 52 {
        0.0
    } else if big {
        strength * f64::from(record.factor[1])
    } else {
        strength * (f64::from(level) / f64::from(target.max(1))).min(1.0)
    };
    narrow(35.0 * s)
}

/// How long the Dwarf's 1083 at the level in play `level` holds its target of level `target`, in
/// seconds: `max(2, 2·L + 3 − M)`.
pub fn hurl_hold(level: u32, target: u32) -> f32 {
    narrow((2.0 * f64::from(level) + 3.0 - f64::from(target)).max(2.0))
}

/// The factor of the Dwarf's 1083's strike at its target, `record` at the level in play
/// `level`: `L·[+0x5C] + [+0x58]` (0.9 + 0.1·L).
pub fn hurl_factor(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.value_58.map(f64::from);
    narrow(f64::from(level).mul_add(step, base))
}

/// What is left of the Gladiator's 1013's clip as the item leaves his hand (`0x501D39`).
pub const THROW_LEFT: f32 = 0.6;

/// How far beyond its target a hurled item flies, and how far one of a creature that is no player
/// flies in all (`0x501D39`).
const THROWN_BEYOND: f32 = 200.0;
const THROWN_FAR: f32 = 750.0;

/// Where an item that a thrower at `from` hurls at a target at `to` ends (`0x501D39`): `d + 200`
/// along the line from it, `d` the ground distance (at least 1), or 750 for a thrower that is no
/// player; and `d`.
pub fn throw_end(from: [f32; 2], to: [f32; 2], player: bool) -> ([f32; 2], f32) {
    let line = [to[0] - from[0], to[1] - from[1]];
    let d = line[0].hypot(line[1]).max(1.0);
    let far = if player {
        d + THROWN_BEYOND
    } else {
        THROWN_FAR
    };
    let end = [from[0] + line[0] / d * far, from[1] + line[1] / d * far];
    (end, d)
}

/// The height of a hurled item's arc: 80 for a player's (an id up to 16), 55 for another's
/// (`0x501F7F`).
pub fn throw_height(player: bool) -> f32 {
    if player { 80.0 } else { 55.0 }
}

/// The seconds a hurled item flies, the ground distance `d` to its target over 1,000
/// (`0x501D39`).
pub fn throw_time(d: f32) -> f32 {
    d / 1000.0
}

/// The point of a hurled item's arc from `from` to `to` at the share `s` of its flight
/// (`0x44DFE0`'s arc branch): along the line, and its height above the ground,
/// `height·(1 − 4(s − 0.5)²)`.
pub fn throw_point(from: [f32; 2], to: [f32; 2], s: f32, height: f32) -> ([f32; 2], f32) {
    let s = s.clamp(0.0, 1.0);
    let at = [
        from[0] + (to[0] - from[0]) * s,
        from[1] + (to[1] - from[1]) * s,
    ];
    let rise = (s - 0.5).powi(2).mul_add(-4.0, 1.0) * height;
    (at, rise)
}

/// The damages of an item that the Gladiator's 1013 hurls (`0x56B130` at `0x56BCE2`,
/// `0x56ACD0`): each kind's least and most (`damage`, its own and its slots',
/// `crate::fight::ItemValues::hurled_damage`) times `times`,
/// `1 + c(s₂)/100 + (a0 + e0)/BalanceGeschick`, 1016's of `a0` and the points spent on it, which
/// `a0` holds already (`crate::fight::Rules::glance_factor`, the stats' byte `+0x1C`), then rolled
/// at the hundredth between the two, `R(⌊100·least⌋, ⌊100·most⌋)/100`.
pub fn thrown_damage(
    damage: &[[f32; 2]; crate::fight::KINDS],
    times: f64,
    dice: &mut impl crate::spawning::Dice,
) -> [f32; crate::fight::KINDS] {
    damage.map(|[least, most]| {
        let [least, most] = [least, most].map(|end| hundredths(f64::from(end) * times));
        let rolled = crate::drops::between(least.into(), most.into(), dice);
        narrow(f64::from(i32::try_from(rolled).unwrap_or(0)) / 100.0)
    })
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

/// How long the Daemon's blast lives, in seconds, and until when its radius grows (its system's
/// `0x7C1790` and `0x7C1890`).
pub const BLAST_LIFE: f32 = 3.0;
pub const BLAST_GROWS: f32 = crate::particles::RING_SPREADS;

/// The Daemon's blast as her charge lands, the object 1168 (`FX_KAMIKAZE`; docs/re/arts.md, "The
/// Daemon's", the objects 1168 and 842): its most radius `R`, `[+0x58] + [+0x5C]·L` at most
/// `[+0x60]` taken whole (150 + 2·L at most 400), the factor of its strikes,
/// `[+0x50] + [+0x54]·L` ([`factor`], 1.35 + 0.15·L), and its knockback's strength `[+0x64]`
/// (20; the FX event `0x92`, `0x51A231`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Blast {
    pub most: f32,
    pub factor: f32,
    pub strength: f32,
}

impl Blast {
    /// The blast of the charge `record` at the level in play `level`.
    pub fn of(record: &WeaponArt, level: u32) -> Self {
        let [base, step] = record.value_58.map(f64::from);
        let most = f64::from(level)
            .mul_add(step, base)
            .min(f64::from(record.value_60[0]));
        Self {
            most: narrow(f64::from(
                i32::try_from(whole_units(most)).unwrap_or(i32::MAX),
            )),
            factor: factor(record, level),
            strength: narrow(f64::from(record.value_60[1])),
        }
    }

    /// Its radius at its time `t` in seconds, its last `last` (set as it is drawn, `0x7C1890`):
    /// `R·t` taken whole below [`BLAST_GROWS`], then three quarters of the last taken whole, so
    /// that it falls to nothing within a few frames.
    pub fn radius(&self, t: f32, last: f32) -> f32 {
        let radius = if t < BLAST_GROWS {
            f64::from(self.most) * f64::from(t)
        } else {
            f64::from(last) * 0.75
        };
        narrow(f64::from(i32::try_from(whole_units(radius)).unwrap_or(0)))
    }

    /// The share of the Daemon's strike at a creature `distance` from her (`0x5ABD80` at
    /// `0x5B1EB1`): `(R − d)/R · max(1, f/2)`; none beyond `R`, where the original takes `R − d`
    /// as an unsigned number (**hypothesis**), a factor of some four thousand million over `R`
    /// (docs/decisions/arts.md, "Daemon's blast edge and level").
    pub fn share(&self, distance: u32) -> Option<f32> {
        let most = f64::from(self.most);
        let distance = f64::from(distance);
        (distance <= most && most > 0.0)
            .then(|| narrow((most - distance) / most * f64::from((self.factor * 0.5).max(1.0))))
    }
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
    /// A template's entry, as the hero's loader reads it (`0x585C60`); none of a table but the
    /// two.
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

    /// The kind whose uses start its regeneration (`0x562470`): its table's, the spells' for
    /// 1019 and 1085 to 1087.
    pub fn kind(&self) -> Table {
        if matches!(self.art, 1019 | 1085..=1087) {
            Table::Spells
        } else {
            self.table
        }
    }

    /// Whether it regenerates at the spells' speed (`0x562730`): an art of the first table, and
    /// 1019; 1085 to 1087, which start as spells, run at the weapon arts'.
    fn at_spells_speed(&self) -> bool {
        self.table == Table::Spells || self.art == 1019
    }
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
    /// The speeds of a creature of type `kind` (`0x5796A0`): the spells'
    /// `(1 + bonuses[0] + effect) · (1 + magic / 100)` and the weapon arts'
    /// `(1 + bonuses[1] + effect) · (1 + physical / 100)`, none below 0, the Dwarf's spells at
    /// the weapon arts' speed. `bonuses` are its items' bonuses 813 and 814 (`0x32D`, `0x32E`),
    /// each a hundredth of its value; `effect` the value of its effect `0xB`; `magic` and
    /// `physical` its attributes `MagicRegen` (4) and `PhysicalRegen` (3) with its items'.
    pub fn of(bonuses: [f32; 2], effect: f32, magic: f32, physical: f32, kind: u32) -> Self {
        let speed = |bonus: f32, attribute: f32| {
            let base = 1.0 + bonus + effect;
            narrow((f64::from(attribute) * 0.01 + 1.0) * f64::from(base)).max(0.0)
        };
        let weapon_arts = speed(bonuses[1], physical);
        let spells = if kind == 8 {
            weapon_arts
        } else {
            speed(bonuses[0], magic)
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

    /// Gives the entries of a creature of the type `kind` their bonuses of the items' bonuses
    /// `bonuses` (each an art's id and a value, [`crate::fight::art_bonuses`]), the old ones
    /// cleared (`0x5796A0` at `0x57AC6E`): each art taken to its generic one (`0x52DA80`,
    /// [`generic`]) and found as `0x581D40` finds it ([`Arts::index`]), its value added to that
    /// entry's bonus not for good, and to its linked form's ([`Arts::linked`]) (`0x581F80(index, v,
    /// 0, 0)`), refused where the bonus would pass 255; then `weapon_arts`, the items' bonus of
    /// every weapon art ([`crate::fight::concentration`]), to each entry of the second table but
    /// 1019, the linked forms left (`0x57A9E3`: `0x581F80(index, v, 0, 1)`); then `every`, the
    /// sets' bonus of every art held (`0x571710`, sets 19 and 47), to each entry so.
    pub fn set_bonuses(
        &mut self,
        bonuses: &[(u16, u16)],
        (weapon_arts, every): (u16, u16),
        kind: u32,
    ) {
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
        for &(art, value) in bonuses {
            let Some(index) = self.index(generic(art)) else {
                continue;
            };
            if raise(&mut self.entries[index], value)
                && let Some(with) = self.linked(self.entries[index].art, kind)
            {
                raise(&mut self.entries[with], value);
            }
        }
        if weapon_arts > 0 {
            for entry in &mut self.entries {
                if entry.table == Table::WeaponArts && entry.art != CONCENTRATION_SPARED {
                    raise(entry, weapon_arts);
                }
            }
        }
        if every > 0 {
            for entry in &mut self.entries {
                raise(entry, every);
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
            None if !creature.player => Some(creature.level / 5 + 1),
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
    /// ([`Entry::kind`]), 0.8 of it where `flags` (the stats' `+0x148`) has the kind's
    /// [`QUICKER_SPELLS`] or [`QUICKER_WEAPON_ARTS`], each held within 0 and its time; with
    /// `group`, an art its executor names, only the arts that share its start ([`shares`]).
    /// While a combo runs the original runs the combos' instead, which are not here.
    pub fn start(&mut self, time: f32, kind: Table, group: Option<u16>, flags: u32) {
        let quicker = match kind {
            Table::Spells => QUICKER_SPELLS,
            Table::WeaponArts => QUICKER_WEAPON_ARTS,
        };
        let added = if flags & quicker != 0 {
            time * 0.8
        } else {
            time
        };
        for entry in &mut self.entries {
            if entry.kind() != kind || group.is_some_and(|group| !shares(entry.art, group)) {
                continue;
            }
            entry.remaining = (entry.remaining + added).min(entry.time).max(0.0);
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
#[cfg(test)]
mod tests;
