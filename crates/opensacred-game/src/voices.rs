//! The creatures' and the heroes' voices in the fight (#711; docs/re/sound.md, "The fight's
//! sounds"): a creature speaks through its type's voice (`tables/voices.ron`, `0x6852B0`) at a
//! strike's start that does not chain (`ATTACK`), at a hit that did damage (`NORMALHIT`, or
//! `CRITICALHIT` below 26 % of its health) and at its death (`DEATH`). A line plays when its
//! roll gives 0, the heroes' taking one of their two profiles; it plays only while its sound id
//! waits for nothing, but at a critical hit and at a death; it gives way to the creature's own
//! line still playing but at a normal hit, which stops that line, and at a death; it records the
//! wait of its id. One line a creature.
//!
//! The hero speaks lines of its own too, samples by name (`0x693FE0`, #713), one at a time
//! with the dialogues' voice-overs ([`NamedLine`], #1238): a battle cry at a combat art started
//! at its order or after a walk to its distance (docs/decisions/sound.md, "Battle cry after a
//! walk to the art's distance"), one in three, one in two for the Gladiator and the Vampiress,
//! surely after some arts' own cries (`art_sounds::battle_cry`), giving way to a line by name of
//! the hero's own (#3938); its death's line; its refusal of an item it may not use ([`NotMine`],
//! #1289); and its comments in the fight on one clock, which each comment that plays sets back
//! to 0 (`+0xB7E8`, #1175; docs/re/sound.md, "The hero's comments"): a taunt at a boss's or a
//! champion's hit while the hero's own grunt still sounds, the kind of the foe near it as it
//! attacks, its kill and its hit, the hero hit near its death, a foe too weak or too strong for
//! it, and the foes on the run ([`flight`], by the creatures' motions of their last 16 updates,
//! [`Motions`], which the fights' music weighs too with the foes engaged, [`Engaged`]). The hero
//! breathes, by its sound id, after a long walk, run or stand ([`breathe`]).
//!
//! A voice plays at the volume of its place, lowered with the distance from the hero and panned
//! by its side as the original places it (`sfx::placed_by`, `0x678260`), at a rate of its
//! sample's times 0.45 + (`rand() % 10`) / 90 + 0.5, 0.95 to 1.05 (`0x693510`, #1140); a line by
//! name, the hero's, plays in the middle at the speech's level alone (`sfx::IN_THE_MIDDLE`,
//! `0x693FE0`, #4009) and at its sample's own rate (`1.0`, `playSFX` factor `0.5`).
//!
//! The creatures make their idle noises (#714; docs/re/sound.md, "The idle noises"), as the sound
//! manager's update does (`0x69B770`) at each world tick: a creature near the hero that is not
//! hostile to it rolls one in 70, one hostile to it one in 20 but while it casts or dies (its
//! record's state, [`Motions::state`], #3335), then its type's noise rolls its own
//! (`tables/idle_noises.ron`) and plays a variant of its profile's group, the hostile's by its
//! state, or one of its run of sound ids, unless the creature speaks or the id waits; the id then
//! waits the noise's seconds, and the rate's factor adds the noise's own.

use crate::sfx::PlayMiles;
use std::collections::HashMap;

use anyhow::Result;
use bevy::log::debug;
use bevy::prelude::{
    Added, App, AssetServer, Assets, Commands, Component, Entity, GlobalTransform, Handle, Has,
    IntoScheduleConfigs, Message, MessageReader, MessageWriter, Mut, Plugin, Query, Res, ResMut,
    Resource, Time, Update, Vec2, Vec3, With, Without, World,
};
use bevy_kira_audio::MainTrack;
use bevy_kira_audio::prelude::{Audio, AudioChannel, AudioInstance, AudioTween};
use opensacred_data::tables::{IDLE_NOISES, IdleNoise, IdleNoises, IdleSound, VOICES, Voice};

use crate::events::{PlayNoted, Played};
use crate::files;
use crate::frame::Unpaused;
use crate::hero::{self, Body};
use crate::npcs::Dies;
use crate::sfx::{self, Sfx};
use crate::sounding::Sounding;
use crate::spawning::Rng;
use crate::volumes::Speech;

/// The groups of a creature's profile that the fight passes (docs/re/sound.md, "Profile groups").
pub const ATTACK: u8 = 1;
pub const NORMAL_HIT: u8 = 2;
pub const CRITICAL_HIT: u8 = 3;
pub const DEATH: u8 = 7;
/// The line of one that casts a spell, the special 1 of `0x6852B0` (`Voice::casts`, `0x51D438`,
/// ignoring id waits at `0x68B811`): no group of the profiles.
pub const CAST: u8 = 0xFD;
/// The line of one that falls unconscious, the special 2 of `0x6852B0` (`Voice::faints`, #3087):
/// no group of the profiles.
pub const FAINTS: u8 = 0xFE;
/// The types whose line of one that falls unconscious waits 3 s, the cases that end through
/// `0x689B9D`; any other's 1 s (docs/re/sound.md, "The line of one that falls unconscious").
const FAINTS_WAIT_LONGER: [u32; 3] = [224, 361, 368];

/// The share of its most health under which a hit's line is `CRITICALHIT` (`0x532161`: the
/// record's `+0x2C`, health in per cent, below 26).
const CRITICAL: u32 = 26;

/// The Vampiress's creature types (on foot and mounted) whose night form uses `realvamp` while the
/// manager's `+0xAF48` holds her form's flag (`0x6852B0`'s case 5, `0x689AD4`; event `(9, 0x49)`,
/// #2009).
const VAMPIRESS: [u32; 2] = [6, 7];
const REALVAMP: u16 = 1012;

/// The profile of a line of `creature`'s voice of `profiles`: the Vampiress's `realvamp` in her
/// night form (`night`), else the profile of the roll `roll` of their count.
fn profile_of(creature: u32, profiles: &[u16], night: bool, roll: usize) -> Option<u16> {
    if night && VAMPIRESS.contains(&creature) {
        Some(REALVAMP)
    } else {
        profiles.get(roll).copied()
    }
}

/// First sound ids of second-list idle runs gated on the record's flag 2 (`+0x1F4` bit `0x100`,
/// hired follower, `0x54B2CB`, `0x5943EF`): townsfolk murmurs and children 702–705.
const FOLLOW_GATED_IDLE_FIRST: [u16; 4] = [13450, 13600, 16050, 16000];
/// Dragon types whose second-list idle noise asks `0x678DA0` (`0x678BD0`) for its group
/// (`0x69EFC2`–`0x69F004`, profile 2040).
const SECOND_LIST_DRAGONS: [u32; 7] = [52, 74, 88, 100, 101, 102, 103];

/// The sound id run `(first, count)` of children 702–705 (`0x69F61D`–`0x69F74A`):
/// per-type runs when manager `+0x8C == 1` (`LANGUAGE = DE`, `0x81729C`), else `16000..=16013`.
fn child_idle_ids(creature: u32, german: bool) -> Option<(u16, u16)> {
    match (creature, german) {
        (702, true) => Some((16000, 3)),
        (703, true) => Some((16018, 7)),
        (704, true) => Some((16003, 15)),
        (705, true) => Some((16025, 13)),
        (702..=705, false) => Some((16000, 14)),
        _ => None,
    }
}

/// The profile group of a living second-list creature's idle noise: dragons in
/// [`SECOND_LIST_DRAGONS`] ask `0x678DA0`/`0x678BD0` (`ATTACK` while in an attack or defend clip,
/// else `APPROACH` = 0), every other type takes `0` (`IDLE`).
fn second_list_group(creature: u32, attacking: bool) -> u8 {
    if SECOND_LIST_DRAGONS.contains(&creature) && attacking {
        ATTACK
    } else {
        IDLE
    }
}

/// The animals' types, which the comments on a kill, a boss and a foe's strength leave out
/// (`0x687656`).
const ANIMALS: std::ops::RangeInclusive<u32> = 512..=596;

/// How near a foe stands that the hero names as it attacks (`ENEMYTYPE`, the record's `+0x14`),
/// in the place's pixels.
const NAMES_WITHIN: i32 = 149;

/// The kinds of foe that the hero names as it attacks (`ENEMYTYPE`, `0x686254`–`0x686CFE`), its
/// lines `SOUND_FX_ENEMYTYPE_<KIND>nn_<CLASS>`: the orcs and the thieves for every class, the
/// others for the Dwarf and the Daemon alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Foe {
    Orc,
    Thief,
    DarkElf,
    Demon,
    Demordrey,
    Dragon,
    Giant,
    Mage,
    Monster,
    Undead,
    Goblin,
}

impl Foe {
    fn name(self) -> &'static str {
        match self {
            Self::Orc => "ORC",
            Self::Thief => "THIEF",
            Self::DarkElf => "DARKELF",
            Self::Demon => "DEMON",
            Self::Demordrey => "DEMORDREY",
            Self::Dragon => "DRAGON",
            Self::Giant => "GIANT",
            Self::Mage => "MAGE",
            Self::Monster => "MONSTER",
            Self::Undead => "UNDEAD",
            Self::Goblin => "GOBLIN",
        }
    }
}

/// What a type's name makes of a creature that the hero may name: a kind of foe, or the search's
/// end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Named {
    Foe(Foe),
    Ends,
}

/// The parts of the monsters' types' names, each after `TYPE_NPC_`.
const MONSTERS: [&str; 13] = [
    "GHUL",
    "MINOTAUR",
    "GARGOYLE",
    "TATZELANNOY",
    "TROLL",
    "HARPIEN",
    "FLIGHT_L",
    "FEUER",
    "GLORBFRESSER",
    "FETZER",
    "BLUTSCHRECKE",
    "STACHERALB",
    "SCHLEIMWURM",
];

/// What the type's name `name` makes of a creature for `ENEMYTYPE` (`0x686254`, the names of
/// `0x43CED0` searched for parts, in this order): a soldier of none of Demordrey's types is a
/// deserter only by a shown name that holds the German `desertiert` (`0x686938`), which the
/// English text never does, and the search ends at it with no line.
fn named(name: &str) -> Option<Named> {
    let has = |parts: &[&str]| parts.iter().any(|part| name.contains(part));
    let foe = if has(&["TYPE_NPC_ORC_"]) {
        Foe::Orc
    } else if has(&["TYPE_NPC_THIEF_"]) {
        Foe::Thief
    } else if has(&["TYPE_NPC_DARKELVE"]) {
        Foe::DarkElf
    } else if has(&[
        "BIG_DEMON",
        "FLIGHT_DEMON",
        "GARGOYLE_LESSERDEMON",
        "ANDUCAR_DEMON",
        "SPIDER_M2_DEMON",
        "GIGANT_SPIDER_DEMON",
    ]) {
        Foe::Demon
    } else if has(&[
        "SOLDIER01",
        "SOLDIER02",
        "SOLDIER03",
        "SOLDIER04",
        "SOLDIER05",
        "SOLDIER14",
        "SOLDIER23",
    ]) {
        Foe::Demordrey
    } else if has(&["TYPE_NPC_SOLDIER"]) {
        return Some(Named::Ends);
    } else if has(&["TYPE_NPC_DRAGON"]) {
        Foe::Dragon
    } else if name == "TYPE_NPC_RIESE" || has(&["TYPE_NPC_BAUMBART"]) {
        Foe::Giant
    } else if has(&["TYPE_NPC_BLACK_MAGICIAN"]) {
        Foe::Mage
    } else if MONSTERS
        .iter()
        .any(|part| name.contains(&format!("TYPE_NPC_{part}")))
    {
        Foe::Monster
    } else if has(&["GOBLIN_UNDEAD", "GOBLIN_MAGIC_UNDEAD", "UPIRATE", "ZOMBIE"]) {
        Foe::Undead
    } else if has(&["TYPE_NPC_GOBLIN"]) {
        Foe::Goblin
    } else {
        return None;
    };
    Some(Named::Foe(foe))
}

/// The creatures' types that the hero may name as it attacks ([`named`]), by the types' names of
/// a new game's tables.
#[derive(Resource, Default)]
struct Names(HashMap<u32, Named>);

impl Names {
    fn of(names: &[opensacred_data::tables::TypeName]) -> Self {
        Self(
            names
                .iter()
                .filter_map(|n| named(&n.name).map(|named| (n.kind, named)))
                .collect(),
        )
    }
}

/// The kind of the first foe within [`NAMES_WITHIN`] of the hero at `at`, of the first list's
/// records `foes`, each its coming into the list ([`Motions::arrived`]), its place and its type,
/// the earliest first, whose type names one that the hero of type `creature` has lines for
/// (`0x6861B5`–`0x6861E1`): one of a kind without lines passes to the next, a soldier of none of
/// Demordrey's types ends the search.
fn foe_near(
    (at, creature): (Vec3, u32),
    names: &Names,
    foes: impl Iterator<Item = (u64, Vec3, u32)>,
    sfx: &Sfx,
) -> Option<Foe> {
    let mut near: Vec<(u64, u32)> = foes
        .filter(|&(_, place, _)| sfx::screen_distance(place, at) <= NAMES_WITHIN)
        .map(|(arrived, _, kind)| (arrived, kind))
        .collect();
    near.sort_by_key(|&(arrived, _)| arrived);
    for (_, kind) in near {
        match names.0.get(&kind) {
            Some(Named::Ends) => return None,
            Some(&Named::Foe(foe))
                if HeroLine::EnemyType(foe)
                    .name(creature, 0)
                    .is_some_and(|name| sfx.named(&name).is_some()) =>
            {
                return Some(foe);
            }
            _ => {}
        }
    }
    None
}

/// The names of a new game's types.
fn names(mut commands: Commands, data: Option<Res<crate::game::Data>>) {
    let names = data
        .as_ref()
        .and_then(|data| data.0.tables.type_names().ok());
    commands.insert_resource(names.map_or_else(Names::default, Names::of));
}

/// The idle noises' rolls at each world tick (`0x69B770`): one in 20 for a creature hostile to the
/// hero (the update's first list), one in 70 for the others (the second).
const HOSTILE_IDLE: u8 = 20;
const PEACEFUL_IDLE: u8 = 70;
/// The profiles' group of the idle noises.
const IDLE: u8 = 0;
/// The heroes' creature types whose battle cry's roll is one in two, the Gladiator and the
/// Vampiress by day and by night (`0x6828E0`, the jump table `0x685200`); the others' one in
/// three.
const CRIES_ONE_IN_TWO: [u32; 3] = [2, 6, 7];
/// The hero's cries at a critical hit (`SOUND_FX_HERO_CRITICALHIT01`, `02`).
const HERO_CRIES: [u32; 2] = [16301, 16302];

/// The hero makes a combat art: its battle cry, one in three, one in two for the Gladiator and
/// the Vampiress, or surely after the art's own cry (`0x4FD0F0`, `art_sounds`).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BattleCry {
    pub hero: Entity,
    pub sure: bool,
}

/// The hero's lines by name (`0x693FE0`): the name's stem, how many a class has, and the roll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HeroLine {
    HitEnemy,
    KillEnemy,
    BossMob,
    EnemyHitMe,
    EnemyTooWeak,
    EnemyTooStrong,
    /// The kind of the foe the hero attacks.
    EnemyType(Foe),
    /// A battle cry, `sure` after an art's own cry, `night` in the Vampiress's night's form.
    BattleCry {
        sure: bool,
        night: bool,
    },
    EnemyKillMe,
    /// The hero's breath (`0x68BEA0`), by its sound id rather than as a line by name.
    Breathing,
    /// The foes on the run (`0x68BEA0`).
    FoeOnTheRun,
    EnemyFlees,
    /// An item that the hero's class may not use, and one whose level or other requirements it
    /// does not meet (the inventory's window, `0x6B6690`; #1289).
    NotMyItem,
    NotMyItemLevel,
}

/// The hero refuses an item it may not use (#1289): `level` where its class may use it but not
/// its level or other requirements (`(9, 8)`, `NOTMYITEMLVL`), else `(9, 6)`, `NOTMYITEM`.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotMine {
    pub level: bool,
}

impl HeroLine {
    fn stem(self) -> &'static str {
        match self {
            Self::HitEnemy => "HITENEMY",
            Self::KillEnemy => "KILLENEMY",
            Self::BossMob => "BOSSMOB",
            Self::EnemyHitMe => "ENEMYHITME",
            Self::EnemyTooWeak => "ENEMYTOOWEAK",
            Self::EnemyTooStrong => "ENEMYTOOSTRONG",
            Self::EnemyType(_) => "ENEMYTYPE",
            Self::BattleCry { .. } => "BATTLECRY",
            Self::EnemyKillMe => "ENEMYKILLME",
            Self::Breathing => "BREATHING",
            Self::FoeOnTheRun => "FOE_ON_THE_RUN",
            Self::EnemyFlees => "ENEMYFLEES",
            Self::NotMyItem => "NOTMYITEM",
            Self::NotMyItemLevel => "NOTMYITEMLVL",
        }
    }

    fn count(self) -> u32 {
        match self {
            Self::HitEnemy => 11,
            Self::KillEnemy => 14,
            Self::BossMob | Self::EnemyHitMe | Self::EnemyTooWeak | Self::EnemyTooStrong => 6,
            Self::EnemyType(_) => 5,
            Self::BattleCry { .. } => 10,
            Self::EnemyKillMe => 6,
            Self::Breathing | Self::FoeOnTheRun => 10,
            Self::EnemyFlees => 5,
            Self::NotMyItem => 6,
            Self::NotMyItemLevel => 7,
        }
    }

    /// The roll of the line of the hero of type `creature`: one in this many.
    fn roll(self, creature: u32) -> u8 {
        match self {
            Self::HitEnemy => 5,
            Self::KillEnemy | Self::BossMob => 3,
            Self::EnemyHitMe => 4,
            Self::EnemyType(_) => 8,
            Self::EnemyTooWeak | Self::EnemyTooStrong => 20,
            Self::BattleCry { sure: true, .. } => 1,
            Self::BattleCry { .. } if CRIES_ONE_IN_TWO.contains(&creature) => 2,
            Self::BattleCry { .. } => 3,
            Self::EnemyKillMe
            | Self::Breathing
            | Self::FoeOnTheRun
            | Self::EnemyFlees
            | Self::NotMyItem
            | Self::NotMyItemLevel => 1,
        }
    }

    /// The sound's name of the line `n` of the hero of type `creature`: the Vampiress's battle
    /// cries in her night's form her own (the event `(9, 0x49)` sets the manager's `+0xAF48`).
    fn name(self, creature: u32, n: u32) -> Option<String> {
        let class = match creature {
            6 | 7 if matches!(self, Self::BattleCry { night: true, .. }) => "REALVAMP",
            _ => class(creature)?,
        };
        Some(match self {
            Self::EnemyType(foe) => {
                format!(
                    "SOUND_FX_{}_{}{:02}_{class}",
                    self.stem(),
                    foe.name(),
                    n + 1
                )
            }
            Self::Breathing
            | Self::FoeOnTheRun
            | Self::EnemyFlees
            | Self::NotMyItem
            | Self::NotMyItemLevel => {
                format!("SOUND_FX_{}{:02}_{class}", self.stem(), n + 1)
            }
            _ => format!("SOUND_FX_{}_{:02}_{class}", self.stem(), n + 1),
        })
    }
}

/// The class of the hero of the type `creature` in its lines' names (`+0xAF42`): `SERA`, `GLAD`,
/// `MAGE`, `DELF`, `HELF`, `VAMP` (6 and 7, the Vampiress by day and by night), `DWARF`, `DEMON`.
pub(crate) fn class(creature: u32) -> Option<&'static str> {
    Some(match creature {
        1 => "SERA",
        2 => "GLAD",
        3 => "MAGE",
        4 => "DELF",
        5 => "HELF",
        6 | 7 => "VAMP",
        8 => "DWARF",
        9 => "DEMON",
        _ => return None,
    })
}

/// A creature speaks: the group of its profile that the fight passes.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Speak {
    pub speaker: Entity,
    pub group: u8,
}

impl Speak {
    /// The line of a hit that did damage to `target`, at `health` of `most` left.
    pub fn hit(target: Entity, health: u32, most: u32) -> Self {
        let critical = most > 0 && health.saturating_mul(100) < CRITICAL * most;
        Self {
            speaker: target,
            group: if critical { CRITICAL_HIT } else { NORMAL_HIT },
        }
    }
}

/// The profile voice line a creature speaks (`+0x34`, `MainTrack`), while it plays; lines by name
/// (`+0xB7E0`, `Speech`) are held independently by [`NamedLine`]. Kept only for first-list
/// creatures (the hero and hostile creatures, `0x678980`, `0x678AF0`).
#[derive(Component)]
pub(crate) struct Speaking(pub(crate) Handle<AudioInstance>);

/// The idle noise a peaceful creature of the second list plays (`+0x1ED8`, `MainTrack`), kept
/// separate from [`Speaking`] so peaceful creatures' fight voices (`voices::speak`) and second-list
/// idle noises (`voices::idle`) do not block or interrupt each other (`0x678E40`).
#[derive(Component)]
pub(crate) struct IdleSpeaking(pub(crate) Handle<AudioInstance>);

/// The line by name that plays: the sound manager's one at a time (`0x693FE0`, `+0xB7E0`), which
/// the hero's lines by name and the dialogues' voice-overs (`talk`) share, so that each stops the
/// one before, and which `0x693FB0` stops (#1238); and whether the hero speaks it, the line's
/// speaker the listener (`+0xB7E2`, `+0xAF40`), to which a battle cry gives way (#3938).
#[derive(Resource, Default)]
pub struct NamedLine(Option<Handle<AudioInstance>>, bool);

impl NamedLine {
    /// Whether a line by name sounds on the speech's channel `audio` (`volumes`), as `sounding`
    /// tells.
    pub(crate) fn plays(&self, sounding: &Sounding, audio: &AudioChannel<Speech>) -> bool {
        self.0
            .as_ref()
            .is_some_and(|line| sounding.sounds(line, audio))
    }

    /// Whether a line by name that the hero speaks sounds on the speech's channel `audio`.
    pub(crate) fn hero_plays(&self, sounding: &Sounding, audio: &AudioChannel<Speech>) -> bool {
        self.1 && self.plays(sounding, audio)
    }

    /// `line` now the line by name, the hero's where `hero`, the one before stopped, in `sounding`
    /// too; with none, only the stop (`0x693FB0`). The line stopped, if one was.
    pub(crate) fn name(
        &mut self,
        (instances, sounding): (&mut Assets<AudioInstance>, &mut Sounding),
        line: Option<Handle<AudioInstance>>,
        hero: bool,
    ) -> Option<Handle<AudioInstance>> {
        self.1 = hero && line.is_some();
        let old = std::mem::replace(&mut self.0, line)?;
        sounding.stop(&old);
        if let Some(mut instance) = instances.get_mut(&old) {
            debug!("voices: the line by name stops");
            instance.stop(AudioTween::default());
        }
        Some(old)
    }
}

/// [`NamedLine::name`] in `world`: `line`, a dialogue's voice-over, now the line by name, or the
/// line by name stopped (`talk`).
pub fn name_line(world: &mut World, line: Option<Handle<AudioInstance>>) {
    if !world.contains_resource::<NamedLine>() || !world.contains_resource::<Sounding>() {
        return;
    }
    world.resource_scope(|world, mut named: Mut<NamedLine>| {
        world.resource_scope(|world, mut sounding: Mut<Sounding>| {
            if let Some(mut instances) = world.get_resource_mut::<Assets<AudioInstance>>() {
                named.name((&mut instances, &mut sounding), line, false);
            }
        });
    });
}

/// The voices of the types, the waits of the sound ids that played, and the dice.
#[derive(Resource)]
pub struct Voices {
    voices: HashMap<u32, Voice>,
    /// Until when, in the game's seconds, a sound id waits.
    waits: HashMap<u32, f64>,
    /// When the hero last made a comment (`+0xB7E8` counts the seconds since), reset at game start.
    commented: f64,
    /// The idle noises of the types hostile to the hero, and of the others.
    hostile_idle: HashMap<u32, IdleNoise>,
    peaceful_idle: HashMap<u32, IdleNoise>,
    dice: Rng,
}

impl Voices {
    /// Reads `tables/voices.ron` and `tables/idle_noises.ron` through `tables`; without them
    /// (assets converted before they existed), no creature speaks or makes an idle noise.
    pub fn read(tables: &crate::tables::Tables) -> Result<Self> {
        let voices = if files::exists(tables.path(VOICES)) {
            tables
                .voices()?
                .voices
                .iter()
                .map(|v| (u32::from(v.creature), v.clone()))
                .collect()
        } else {
            HashMap::new()
        };
        // Without `tables/idle_noises.ron` (assets converted before it), no creature makes one.
        let idle = if files::exists(tables.path(IDLE_NOISES)) {
            tables.idle_noises()?.clone()
        } else {
            IdleNoises {
                hostile: Vec::new(),
                peaceful: Vec::new(),
            }
        };
        let by_type = |noises: Vec<IdleNoise>| {
            noises
                .into_iter()
                .map(|n| (u32::from(n.creature), n))
                .collect()
        };
        Ok(Self {
            voices,
            waits: HashMap::new(),
            commented: 0.0,
            hostile_idle: by_type(idle.hostile),
            peaceful_idle: by_type(idle.peaceful),
            dice: crate::seed::dice(3),
        })
    }

    /// Whether the sound id `id` still waits at `now` (`0x679170`).
    pub(crate) fn waiting(&self, id: u32, now: f64) -> bool {
        self.waits.get(&id).is_some_and(|&until| until > now)
    }

    /// Whether `creature` has a voice entry loaded from `tables/voices.ron`.
    #[cfg(test)]
    pub(crate) fn has_voice(&self, creature: u32) -> bool {
        self.voices.contains_key(&creature)
    }

    /// The seconds at `now` since the last comment (the clock `+0xB7E8`), starting at 0.
    pub(crate) fn since_comment(&self, now: f64) -> f64 {
        (now - self.commented).max(0.0)
    }

    /// The comments' clock set back at `now` (`+0xB7E8` to 0).
    pub(crate) fn clock_back(&mut self, now: f64) {
        self.commented = now;
    }

    /// A comment of the sound id `id` said at `now`: the comments' clock set back (`+0xB7E8`)
    /// and the id waiting `wait` seconds (`0x679120`).
    pub(crate) fn commented(&mut self, id: u32, now: f64, wait: f64) {
        self.commented = now;
        self.waits.insert(id, now + wait);
    }

    /// The idle noise of `creature` at this tick, hostile to the hero or not, if the update's roll
    /// and then the type's give one.
    fn idle_roll(&mut self, creature: u32, hostile: bool) -> Option<IdleNoise> {
        let (roll, noises) = if hostile {
            (HOSTILE_IDLE, &self.hostile_idle)
        } else {
            (PEACEFUL_IDLE, &self.peaceful_idle)
        };
        let noise = noises.get(&creature)?.clone();
        (rolls(roll, &mut self.dice) && rolls(noise.roll, &mut self.dice)).then_some(noise)
    }

    /// The idle noise of `creature` at this tick, if the rolls give one, of its profile's group
    /// `group`: the sound id, its file, its wait and what it adds to the rate's factor; a failed
    /// roll stays silent (docs/decisions/sound.md, "Idle noise of a failed roll silent").
    /// Second-list townsfolk murmurs and children stay silent while hired (`follows`, flag 2 at
    /// `0x5943EF`), and children 702–705 switch runs on `german` (`+0x8C == 1`, `0x69F61D`).
    fn idle_noise(
        &mut self,
        sfx: &mut Sfx,
        (creature, hostile, follows, german): (u32, bool, bool, bool),
        group: u8,
    ) -> Option<(u32, String, f32, f32)> {
        if !hostile
            && follows
            && let Some(noise) = self.peaceful_idle.get(&creature)
            && let IdleSound::Ids { first, .. } = noise.sound
            && FOLLOW_GATED_IDLE_FIRST.contains(&first)
        {
            return None;
        }
        let noise = self.idle_roll(creature, hostile)?;
        let (id, file) = match noise.sound {
            IdleSound::Profile(profile) => sfx.pick(u32::from(profile), group)?,
            IdleSound::Ids { first, count } => {
                let (first, count) = if !hostile {
                    child_idle_ids(creature, german).unwrap_or((first, count))
                } else {
                    (first, count)
                };
                sfx.with_id(u32::from(first) + self.dice.below(u32::from(count)))?
            }
        };
        Some((id, file, noise.wait, noise.rate))
    }

    /// The line of `creature`'s voice for `group`, if its roll gives one: the profile (one of
    /// the heroes' two at random, the Vampiress's `realvamp` in her night form, `night`), a
    /// variant of its group (`Sfx::pick`), the sound id and its file, and the voice's wait.
    fn line(
        &mut self,
        sfx: &mut Sfx,
        (creature, night): (u32, bool),
        group: u8,
    ) -> Option<(u32, String, f32)> {
        let voice = self.voices.get(&creature)?;
        if !rolls(voice.roll(group), &mut self.dice) {
            return None;
        }
        let count = u32::try_from(voice.profiles.len()).ok()?;
        let roll = usize::try_from(self.dice.below(count)).ok()?;
        let profile = profile_of(creature, &voice.profiles, night, roll)?;
        let wait = voice.wait;
        let (id, file) = sfx.pick(u32::from(profile), group)?;
        Some((id, file, wait))
    }

    /// The cast line of a creature of type `creature` (`0x6852B0`'s special 1, `0x51D438`): one of
    /// `Voice::casts` at random, none where it has none; its sound, its file and its wait.
    fn cast_line(&mut self, sfx: &Sfx, creature: u32) -> Option<(u32, String, f32)> {
        let voice = self.voices.get(&creature)?;
        let count = u32::try_from(voice.casts.len()).ok().filter(|&n| n > 0)?;
        let at = if count == 1 {
            0
        } else {
            self.dice.below(count)
        };
        let id = *voice.casts.get(usize::try_from(at).ok()?)?;
        let wait = voice.wait;
        let (id, file) = sfx.with_id(u32::from(id))?;
        Some((id, file, wait))
    }

    /// The line of a creature of type `creature` that falls unconscious (`0x6852B0`'s special 2):
    /// its one line of `Voice::faints`, or one of its four by a roll, none where it has none; its
    /// sound, its file and how long its id then waits.
    fn faint(&mut self, sfx: &Sfx, creature: u32) -> Option<(u32, String, f32)> {
        let voice = self.voices.get(&creature)?;
        let count = u32::try_from(voice.faints.len()).ok().filter(|&n| n > 0)?;
        let at = if count == 1 {
            0
        } else {
            self.dice.below(count)
        };
        let id = *voice.faints.get(usize::try_from(at).ok()?)?;
        let wait = if FAINTS_WAIT_LONGER.contains(&creature) {
            3.0
        } else {
            1.0
        };
        let (id, file) = sfx.with_id(u32::from(id))?;
        Some((id, file, wait))
    }

    /// The hero's `line`, of the hero of type `creature`, if its roll gives one: one of the
    /// class's at random.
    fn hero_line(&mut self, sfx: &Sfx, creature: u32, line: HeroLine) -> Option<(u32, String)> {
        if !rolls(line.roll(creature), &mut self.dice) {
            return None;
        }
        let name = line.name(creature, self.dice.below(line.count()))?;
        sfx.named(&name)
    }

    /// The comment that `heard` makes the hero say (`0x6852B0`), its line's sound and file, at
    /// `now`: the clock set back to 0 when one comes, even one that names no line.
    fn comment(
        &mut self,
        sfx: &Sfx,
        creature: u32,
        (heard, hero): (Heard, HeroState),
        now: f64,
    ) -> Option<(u32, String)> {
        let clock = self.since_comment(now);
        let (line, n) = comment(heard, hero, clock, &mut self.dice)?;
        self.commented = now;
        let name = line.name(creature, n)?;
        // The sixth line that a class lacks is its fifth again (by its id, `0x689199`).
        sfx.named(&name).or_else(|| {
            (n == 5 && matches!(line, HeroLine::EnemyTooWeak | HeroLine::EnemyTooStrong))
                .then(|| line.name(creature, 4))
                .flatten()
                .and_then(|name| sfx.named(&name))
        })
    }
}

/// A line of the fight as the hero's comments hear it: its group, whether the hero speaks it,
/// and its speaker's type, whether it is a boss or a champion (the sound manager's record's flag
/// 4) and its level; at the hero's attack, the kind of the foe near it that it has lines for.
#[derive(Clone, Copy, Debug)]
struct Heard {
    group: u8,
    hero: bool,
    kind: u32,
    marked: bool,
    level: u32,
    foe: Option<Foe>,
}

/// The hero as its comments look at it: its level, its health in per cent, and whether its own
/// grunt of its profile still sounds (the record's `+0x34`).
#[derive(Clone, Copy, Debug)]
struct HeroState {
    level: u32,
    health: u32,
    grunts: bool,
}

/// The comment the line `heard` makes, the clock `clock` seconds on, by the rolls of `dice`
/// (`0x6852B0`, its blocks in order, at most one): a taunt (`HITENEMY`) at a boss's or a
/// champion's hit while the hero's grunt sounds, more than 10 s on, one in five; the kind of the
/// foe near the hero as it attacks (`ENEMYTYPE`), more than 20 s on, one in eight; the hero's own
/// hit near its death (`ENEMYHITME`), more than 20 s on, one in four, silent; a boss's or a
/// champion's death (`KILLENEMY`, 14 lines of 15 rolls) or hit (`BOSSMOB`, a second roll of one in
/// four past 30 s), more than 10 s on, one in three, the hero silent and the speaker no animal; a
/// foe hit two levels or more below the hero at 71 % of its health or more (`ENEMYTOOWEAK`), or
/// one striking two levels or more above it at 29 % or less (`ENEMYTOOSTRONG`), more than 15 s on,
/// one in 20, silent. The line and its number, `None` for no comment; a number past the class's
/// lines names none, and still sets the clock back.
fn comment(heard: Heard, hero: HeroState, clock: f64, dice: &mut Rng) -> Option<(HeroLine, u32)> {
    let hit = matches!(heard.group, NORMAL_HIT | CRITICAL_HIT);
    if !heard.hero && hit && heard.marked && hero.grunts && clock > 10.0 && dice.below(5) == 0 {
        return Some((HeroLine::HitEnemy, dice.below(11)));
    }
    if heard.hero
        && heard.group == ATTACK
        && clock > 20.0
        && dice.below(8) == 0
        && let Some(foe) = heard.foe
    {
        return Some((HeroLine::EnemyType(foe), dice.below(5)));
    }
    if heard.hero
        && heard.group == CRITICAL_HIT
        && clock > 20.0
        && dice.below(4) == 0
        && !hero.grunts
    {
        return Some((HeroLine::EnemyHitMe, dice.below(6)));
    }
    let foe = !heard.hero && !ANIMALS.contains(&heard.kind) && !hero.grunts;
    if foe && heard.marked && (heard.group == DEATH || hit) && clock > 10.0 && dice.below(3) == 0 {
        if heard.group == DEATH {
            // One roll of 15 of 14 lines, the clock set back even by the last.
            let n = dice.below(15);
            return Some((HeroLine::KillEnemy, n));
        }
        if clock > 30.0 && dice.below(4) == 0 {
            return Some((HeroLine::BossMob, dice.below(6)));
        }
    }
    if foe && clock > 15.0 {
        let weak = hit && hero.level >= heard.level + 2 && hero.health >= 71;
        let strong = heard.group == ATTACK && heard.level >= hero.level + 2 && hero.health <= 29;
        if weak && dice.below(20) == 0 {
            return Some((HeroLine::EnemyTooWeak, dice.below(6)));
        }
        if strong && dice.below(20) == 0 {
            return Some((HeroLine::EnemyTooStrong, dice.below(6)));
        }
    }
    None
}

/// A line to play: who speaks it, its sound id and file, the wait it records, what it does to
/// the speaker's own line, and whether it is a line by name.
struct Said {
    speaker: Entity,
    id: u32,
    file: String,
    wait: Option<f32>,
    play: Play,
    named: bool,
}

/// Whether a line of a group of roll `n` plays: always for 1, never for 0, else when
/// `rand() % n` gives 0.
fn rolls(n: u8, dice: &mut Rng) -> bool {
    match n {
        0 => false,
        1 => true,
        n => dice.below(u32::from(n)) == 0,
    }
}

/// What a line does: plays, plays over the creature's own line (stopping it), or gives way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Play {
    Plays,
    Interrupts,
    GivesWay,
    /// Plays over the creature's own line, stopping nothing: a peaceful creature's, which never
    /// counts as speaking (`0x678AF0`).
    Over,
}

/// What a line of `group` does, `speaking` the creature's own line still playing, `waiting` its
/// sound id's wait still running.
fn play(group: u8, speaking: bool, waiting: bool) -> Play {
    match group {
        DEATH => Play::Interrupts,
        NORMAL_HIT if waiting => Play::GivesWay,
        NORMAL_HIT if speaking => Play::Interrupts,
        NORMAL_HIT => Play::Plays,
        CRITICAL_HIT if speaking => Play::GivesWay,
        CRITICAL_HIT => Play::Plays,
        _ if speaking || waiting => Play::GivesWay,
        _ => Play::Plays,
    }
}

/// Plays the lines that the fight asks for: the creatures' by their voices, and the hero's own.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
fn speak(
    mut commands: Commands,
    mut lines: MessageReader<Speak>,
    (mut cries, mut refusals): (MessageReader<BattleCry>, MessageReader<NotMine>),
    mut voices: ResMut<Voices>,
    mut sfx: ResMut<Sfx>,
    (hero, forms, mut sounds, heard): (
        Option<Res<hero::Hero>>,
        Option<Res<crate::forms::Forms>>,
        MessageWriter<sfx::Play>,
        Res<sfx::Listener>,
    ),
    speakers: Query<(
        &GlobalTransform,
        Option<&crate::ai::Mind>,
        Has<Body>,
        Option<&Speaking>,
        (Option<&crate::fight::Health>, Option<&crate::fight::Ranked>),
    )>,
    heroes: Query<(Entity, &GlobalTransform), With<Body>>,
    assets: Res<AssetServer>,
    (audio, speech, mut placed): (
        Res<Audio>,
        Res<AudioChannel<crate::volumes::Speech>>,
        ResMut<sfx::Placed>,
    ),
    mut instances: ResMut<Assets<AudioInstance>>,
    (mut named_line, mut sounding, played): (ResMut<NamedLine>, ResMut<Sounding>, Res<Played>),
    time: Res<Time>,
    (names, foes): (
        Option<Res<Names>>,
        Query<
            (&GlobalTransform, &crate::ai::Mind, Option<&Motions>),
            (Without<Body>, Without<Dies>),
        >,
    ),
    settings: Option<Res<crate::settings::Settings>>,
) {
    // At the lowest sound quality no creature's voice and no fight comment (`0x6852E2`); hero
    // battle cries (`0x6828E0`) do not check `SOUNDQUALITY`.
    if crate::settings::low_sound(settings.as_deref()) {
        lines.clear();
    }
    let now = time.elapsed_secs_f64();
    let the_hero = heroes.iter().next();
    let listener = the_hero.map(|(_, at)| at.translation());
    let hero_type = hero.as_ref().map(|hero| hero.creature);
    let playing = |sounding: &Sounding, speaking: Option<&Speaking>| {
        speaking.is_some_and(|s| sounding.sounds(&s.0, &*audio))
    };
    // The hero as its comments look at it: its level, its health in per cent and whether its
    // own grunt of its profile still sounds.
    let percent = |health: Option<&crate::fight::Health>| {
        health.map_or(0, |h| {
            u32::try_from(100 * u64::from(h.current) / u64::from(h.most.max(1))).unwrap_or(0)
        })
    };
    let hero_state = the_hero.and_then(|(hero, _)| speakers.get(hero).ok()).map(
        |(_, _, _, speaking, (health, _))| HeroState {
            level: health.map_or(1, |h| h.level),
            health: percent(health),
            grunts: playing(&sounding, speaking),
        },
    );
    let mut said = Vec::new();
    for line in lines.read() {
        let Ok((_, mind, is_hero, speaking, (health, ranked))) = speakers.get(line.speaker) else {
            continue;
        };
        // A creature's cast line (`0x51D438`, `0x6852B0` special 1): no roll and ignores id waits
        // (`0x68B811`), giving way only while a first-list speaker already speaks (`0x685473`).
        if line.group == CAST {
            if let Some((id, file, wait)) =
                mind.and_then(|mind| voices.cast_line(&sfx, mind.thinks.creature))
            {
                said.push(Said {
                    speaker: line.speaker,
                    id,
                    file,
                    wait: Some(wait),
                    play: Play::Plays,
                    named: false,
                });
            }
            continue;
        }
        // One that falls unconscious, with no roll, but while its id waits (`0x53EAD1`).
        if line.group == FAINTS {
            if let Some((id, file, wait)) = mind
                .and_then(|mind| voices.faint(&sfx, mind.thinks.creature))
                .filter(|(id, ..)| voices.waits.get(id).is_none_or(|&until| until <= now))
            {
                said.push(Said {
                    speaker: line.speaker,
                    id,
                    file,
                    wait: Some(wait),
                    play: Play::Over,
                    named: false,
                });
            }
            continue;
        }
        if is_hero && line.group == DEATH {
            // The hero's death speaks its line by name (`0x6852B0`, `0x693FE0`).
            if let Some((id, file)) = hero_type
                .and_then(|creature| voices.hero_line(&sfx, creature, HeroLine::EnemyKillMe))
            {
                said.push(Said {
                    speaker: line.speaker,
                    id,
                    file,
                    wait: None,
                    play: Play::Over,
                    named: true,
                });
            }
            continue;
        }
        // The hero's comments on the line, which stop its line by name that plays (`0x6852B0`,
        // `0x693FE0`).
        let heard = Heard {
            group: line.group,
            hero: is_hero,
            kind: mind.map_or(0, |mind| mind.thinks.creature),
            marked: ranked.is_some_and(|r| {
                matches!(
                    r.0,
                    opensacred_rules::fight::Rank::Boss | opensacred_rules::fight::Rank::Champion
                )
            }),
            level: health.map_or(1, |h| h.level),
            // The foes hostile to the hero about it as it attacks (`0x68616B`).
            foe: listener
                .zip(hero_type)
                .zip(names.as_deref())
                .filter(|_| is_hero && line.group == ATTACK)
                .and_then(|(hero, names)| {
                    let near = foes.iter().filter_map(|(at, mind, record)| {
                        record
                            .filter(|_| mind.hostile())
                            .map(|record| (record.arrived, at.translation(), mind.thinks.creature))
                    });
                    foe_near(hero, names, near, &sfx)
                }),
        };
        if let (Some((hero, _)), Some(creature), Some(state)) = (the_hero, hero_type, hero_state)
            && let Some((id, file)) = voices.comment(&sfx, creature, (heard, state), now)
        {
            debug!("voices: the hero comments with {id}");
            said.push(Said {
                speaker: hero,
                id,
                file,
                wait: None,
                play: Play::Over,
                named: true,
            });
        }
        // The hero's cry at a critical hit, at the voice's rate's factor, before its line's own
        // test, which stops the line by name that plays, its own or a dialogue's (`0x6852B0` at
        // `0x686F4F`, `0x693FB0`).
        if is_hero && line.group == CRITICAL_HIT {
            let cry = HERO_CRIES[usize::try_from(sfx.dice.below(2)).unwrap_or(0)];
            sounds.write(sfx::Play {
                sound: sfx::Of::Id(cry),
                at: Some(line.speaker),
                rate: (0.45, sfx::Roll::Tenths),
            });
            if named_line.plays(&sounding, &speech) {
                named_line.name((&mut instances, &mut sounding), None, false);
            }
        }
        let creature = match (is_hero, mind) {
            (true, _) => match hero_type {
                Some(creature) => creature,
                None => continue,
            },
            (false, Some(mind)) => mind.thinks.creature,
            (false, None) => continue,
        };
        let night = forms.as_ref().is_some_and(|forms| forms.by_night());
        let Some((id, file, wait)) = voices.line(&mut sfx, (creature, night), line.group) else {
            continue;
        };
        let waiting = voices.waits.get(&id).is_some_and(|&until| until > now);
        // Only first-list creatures (the hero and hostile creatures) count as speaking in
        // `0x6852B0` (`0x678980`, `0x678AF0`); peaceful creatures never give way or interrupt.
        let first_list = is_hero || mind.is_some_and(|m| m.hostile());
        let play = play(
            line.group,
            first_list && playing(&sounding, speaking),
            waiting,
        );
        if play != Play::GivesWay {
            said.push(Said {
                speaker: line.speaker,
                id,
                file,
                wait: Some(wait),
                play,
                named: false,
            });
        }
    }
    for cry in cries.read() {
        // It gives way to a line by name of the hero's that plays, and plays over its other
        // lines, stopping another speaker's line by name (`0x682A86`–`0x682AAA`, #3938).
        if named_line.hero_plays(&sounding, &speech) {
            continue;
        }
        if let Some((id, file)) = hero_type.and_then(|creature| {
            let night = forms.as_ref().is_some_and(|forms| forms.by_night());
            let line = HeroLine::BattleCry {
                sure: cry.sure,
                night,
            };
            voices.hero_line(&sfx, creature, line)
        }) {
            said.push(Said {
                speaker: cry.hero,
                id,
                file,
                wait: None,
                play: Play::Over,
                named: true,
            });
        }
    }
    for refusal in refusals.read() {
        let line = if refusal.level {
            HeroLine::NotMyItemLevel
        } else {
            HeroLine::NotMyItem
        };
        if let (Some((hero, _)), Some((id, file))) = (
            the_hero,
            hero_type.and_then(|creature| voices.hero_line(&sfx, creature, line)),
        ) {
            said.push(Said {
                speaker: hero,
                id,
                file,
                wait: None,
                play: Play::Over,
                named: true,
            });
        }
    }
    let mut started: HashMap<Entity, Handle<AudioInstance>> = HashMap::new();
    for line in said {
        let Ok((at, mind, is_hero, speaking, _)) = speakers.get(line.speaker) else {
            continue;
        };
        let first_list = is_hero || mind.is_some_and(|m| m.hostile());
        if !line.named {
            match line.play {
                Play::GivesWay => continue,
                Play::Plays if first_list => {
                    let current = started
                        .get(&line.speaker)
                        .or_else(|| speaking.map(|s| &s.0));
                    if current.is_some_and(|handle| sounding.sounds(handle, &*audio)) {
                        continue;
                    }
                }
                Play::Interrupts if first_list => {
                    let current = started
                        .get(&line.speaker)
                        .or_else(|| speaking.map(|s| &s.0));
                    if let Some(handle) = current {
                        sounding.stop(handle);
                        if let Some(mut old) = instances.get_mut(handle) {
                            old.stop(AudioTween::default());
                        }
                    }
                }
                Play::Plays | Play::Over | Play::Interrupts => {}
            }
        }
        // Silent where it lies beyond its hearing, but within the records' reach (#3344).
        if !sfx::within_reach(at.translation(), listener) {
            continue;
        }
        let rate = line_rate(line.named, &mut sfx);
        // A line by name in the middle at the speech's level alone (#4009; music kept at its
        // level, docs/decisions/sound.md, "Music kept under lines by name"), the others placed at
        // their speaker.
        let (volume, pan) = if line.named {
            sfx::IN_THE_MIDDLE
        } else {
            sfx::placed_at(at.translation(), listener, *heard)
        };
        let sample = sfx.sample(line.id, line.file, &assets);
        // A line by name at the speech's volume, the others at the effects' (`volumes`).
        let mut playing = if line.named {
            speech.play_noted(sample.clone(), &played)
        } else {
            audio.play_noted(sample.clone(), &played)
        };
        let instance = playing
            .miles(volume, pan)
            .with_playback_rate(f64::from(rate))
            .handle();
        if line.named {
            sounding.keep::<Speech>(&instance, &sample, f64::from(rate), now);
        } else {
            sounding.keep::<MainTrack>(&instance, &sample, f64::from(rate), now);
        }
        if !line.named {
            placed.follow(sfx::Following::new(
                instance.clone(),
                Some(line.speaker),
                at.translation(),
            ));
        }
        if let Some(wait) = line.wait {
            voices.waits.insert(line.id, now + f64::from(wait));
        }
        debug!(
            "voices: {} speaks {}, at {volume:.2}, panned {pan:.2}, at a rate of {rate:.2}",
            line.speaker, line.id
        );
        // A line by name stops the one that plays, a dialogue's voice-over too, without touching
        // the creature's profile voice channel (`Speaking`, `+0x34`). Only first-list creatures
        // record `+0x34` (`0x678980`).
        if line.named {
            named_line.name((&mut instances, &mut sounding), Some(instance), true);
        } else if first_list {
            started.insert(line.speaker, instance.clone());
            commands.entity(line.speaker).insert(Speaking(instance));
        }
    }
}

/// The playback rate of a voice line: lines by name (`0x693FE0`) play at `1.0` (`playSFX` factor
/// `0.5`) without consuming `sfx`'s dice, while profile voices roll `0.95` to `1.05` (`0x693510`).
fn line_rate(named: bool, sfx: &mut Sfx) -> f32 {
    if named { 1.0 } else { rate(sfx.roll(10), 0.0) }
}

/// The rate of a line or an idle noise, of its sample's: `playSFX`'s factor, 0.45 + `roll` / 90
/// for a `roll` of `rand() % 10` plus the noise's own `higher`, and 0.5 (`0x693510`; docs/re/
/// sound.md, #1140).
fn rate(roll: f32, higher: f32) -> f32 {
    0.45 + roll / 90.0 + higher + 0.5
}

/// A creature's record of the sound manager's first list (`+0xDA4 + 0x88·i`), which it holds
/// while it stands within the records' reach of the hero, 1,200 pixels (`sfx::within_reach`): its
/// motions over its last 16 updates (`0x679040`), by its motion's class, the stand, the walk, the
/// run, the defence, the strike and the cast (`MOTION_IDLE` 0, `WALK` 1, `RUN` 2, `DEFEND` 3,
/// `ATTACK` 4, `CAST` 5), at first the stand's; its facing projected into 2:1 screen pixels; and
/// its state ([`Motions::state`]).
#[derive(Component, Default)]
pub(crate) struct Motions {
    classes: [u8; 16],
    at: usize,
    /// The creature's facing projected into 2:1 screen pixels (`+0x20`–`+0x28`, updated on every
    /// tick by sound event `(6, 3)`, `0x5941A0`, `0x683BB9`).
    heading: Vec2,
    /// Its state (`+0x18`, [`next_state`]), 0 for a new record.
    state: u8,
    /// Its coming into the list, counted: the list keeps its records in the order they came, a
    /// new one at its end (`0x684253`–`0x6842A3`), which no sort changes.
    arrived: u64,
}

/// Projects a ground vector onto the original's 2:1 screen-pixel axes (`48·(x − z)` right,
/// `24·(x + z)` down) as a unit vector, or zero when the ground vector is zero.
fn screen_dir(world: Vec3) -> Vec2 {
    Vec2::new(48.0 * (world.x - world.z), 24.0 * (world.x + world.z)).normalize_or_zero()
}

/// The ground facing vector of an entity's `GlobalTransform`: models face `+X` in their bind pose
/// (`hero::facing`).
fn facing_of(at: &GlobalTransform) -> Vec3 {
    at.right().as_vec3().with_y(0.0)
}

/// The most records the first list holds (`+0xDA4`, its count `+0xAF34`): a foe that comes within
/// the reach while it is full is not listed (`0x684253`; idle noises themselves are rolled
/// without list limits, docs/decisions/sound.md, "Idle noises' lists unlimited").
const RECORDS: usize = 32;

/// The motions' classes (`0x679040`).
const STANDS: u8 = 0;
const WALKS: u8 = 1;
const RUNS: u8 = 2;
const DEFENDS: u8 = 3;
const STRIKES: u8 = 4;
const CASTS: u8 = 5;

/// The class of a creature's script clip by its slot (`0x68C04E`–`0x68C465`): a defending clip's
/// the defence's, its attack's first slot, which an idle fidget plays, the strike's (`0x54EA30`;
/// seen: a dormant goblin's fidget, #3335), any other's none, the fun idles' and the specials'
/// among them, so that its shares stay as they stood.
fn clip_class(clip: &crate::npcs::ScriptClip, attack_slot: Option<u16>) -> Option<u8> {
    if clip.defends() {
        Some(DEFENDS)
    } else if attack_slot == Some(clip.slot()) {
        Some(STRIKES)
    } else {
        None
    }
}

/// A record's states (`+0x18`, `0x68BEA0`; docs/re/sound.md, "The states"): at rest, striking,
/// casting, coming at the hero, following the hero who runs, fleeing from it, and dying.
const AT_REST: u8 = 0;
const STRIKING: u8 = 1;
const CASTING: u8 = 2;
const COMING: u8 = 3;
const FOLLOWING: u8 = 4;
const FLEEING: u8 = 5;
const DYING: u8 = 6;

/// A record's move against the hero (`+0x1E`, `0x68C6FF`–`0x68C765`): toward it, away from it, or
/// aside, a record of no step among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    Toward,
    Away,
    Aside,
}

/// How near on each axis a record's step must lie to the line between it and the hero to go
/// toward it or away from it (`0x68C6FF`).
const ALONG: f32 = 0.2;

/// The share of the walk or the run above which a record moves, of the stand above which it rests,
/// of the strike from which it strikes, and of the cast from which it casts, per cent; the hero's
/// run's share above which the records that come at it follow it instead; how near a record
/// flees from the hero, in the place's pixels; and its health's per cent below which it dies
/// (`0x68C773`–`0x68C82F`).
const MOVES_ABOVE: usize = 50;
const RESTS_ABOVE: usize = 50;
const STRIKES_FROM: usize = 31;
const CASTS_FROM: usize = 2;
const HERO_RUNS_ABOVE: usize = 70;
const DIES_BELOW: u64 = 1;

impl Motions {
    /// Keeps the class of this update and the creature's facing ([`Self::step`]).
    fn push(&mut self, class: u8, facing: Vec3) {
        self.classes[self.at] = class;
        self.at = (self.at + 1) % self.classes.len();
        self.step(facing);
    }

    /// Whether this record is in the dying state (`6`, `0x678F80`).
    pub(crate) fn is_dying(&self) -> bool {
        self.state == DYING
    }

    /// Whether this record is in an active fight state (`1` striking, `3` coming, `4` following;
    /// `0x678F80`).
    pub(crate) fn is_active_fight(&self) -> bool {
        matches!(self.state, STRIKING | COMING | FOLLOWING)
    }

    /// A synthetic record with `state` set, for unit tests.
    #[cfg(test)]
    pub(crate) fn with_state(state: u8) -> Self {
        Self {
            state,
            ..Self::default()
        }
    }

    /// Updates the record's 2:1 screen-pixel facing direction from the creature's world facing
    /// (`0x5941A0`, `0x683BB9`).
    fn step(&mut self, facing: Vec3) {
        let dir = screen_dir(facing);
        if dir != Vec2::ZERO {
            self.heading = dir;
        }
    }

    /// Keeps this update's class `class` at `at` facing `facing`, none for a slot of no class,
    /// then its state ([`next_state`]) by its move against the hero at `hero`, the hero's run's
    /// share `hero_runs` and its `health`.
    fn keep(
        &mut self,
        class: Option<u8>,
        (at, facing, hero): (Vec3, Vec3, Vec3),
        hero_runs: usize,
        health: &crate::fight::Health,
    ) {
        match class {
            Some(class) => self.push(class, facing),
            None => self.step(facing),
        }
        let moved = (self.move_against(at, hero), sfx::screen_distance(at, hero));
        let dies = u64::from(health.current) * 100 < DIES_BELOW * u64::from(health.most);
        self.state = next_state(self, moved, hero_runs, dies);
    }

    /// Its state (`+0x18`): what its idle noise plays ([`idle_group`]).
    pub(crate) fn state(&self) -> u8 {
        self.state
    }

    /// The move of the record at `at` against the hero at `hero` (`+0x1E`, `0x68C6FF`–`0x68C765`):
    /// its 2:1 screen-pixel facing `d` against the unit vector `u` from the hero to it in 2:1
    /// screen pixels, toward where `|d + u| < ALONG` on both axes, else away where `|d − u| <
    /// ALONG` on both.
    fn move_against(&self, at: Vec3, hero: Vec3) -> Move {
        let u = screen_dir(at - hero);
        let near = |v: Vec2| v.x.abs() < ALONG && v.y.abs() < ALONG;
        if self.heading == Vec2::ZERO || u == Vec2::ZERO {
            Move::Aside
        } else if near(self.heading + u) {
            Move::Toward
        } else if near(self.heading - u) {
            Move::Away
        } else {
            Move::Aside
        }
    }

    /// The share of the class `class`, in per cent of the 16 updates.
    fn share(&self, class: u8) -> usize {
        100 * self.classes.iter().filter(|&&c| c == class).count() / self.classes.len()
    }

    /// The shares of the stand, the walk, the run and the strike, per cent (`+0x5A` to
    /// `+0x62` of the sound manager's record).
    pub(crate) fn shares(&self) -> [u32; 4] {
        [STANDS, WALKS, RUNS, STRIKES]
            .map(|class| u32::try_from(self.share(class)).unwrap_or(u32::MAX))
    }
}

/// How near the foes stand that the hero counts in its fight, and that it sees flee, in the
/// place's pixels (`0x68BEA0`).
const ENGAGED_WITHIN: i32 = 450;
const FLEES_WITHIN: i32 = 500;

/// The most foes engaged over the last five updates (`+0xD96`), which the fights' music
/// weighs (`music`).
#[derive(Resource, Default)]
pub(crate) struct Engaged(pub(crate) usize);

/// The hero's own 16-tick motion shares (`0x68BEA0`), shared between [`flight`] and [`breathe`]
/// so the breathing clocks track the hero's 100 % walk, run, and stand shares (`0x68CA34`–
/// `0x68CA6D`).
#[derive(Resource, Default)]
struct HeroMotions(Motions);

/// The hero's fight as its comments on the foes on the run see it (`0x68BEA0`): the counts of the
/// foes engaged over the last five updates (`+0xD96`, `+0xD98`).
#[derive(Default)]
struct Flight {
    engaged: [usize; 5],
    at: usize,
    /// The records that have come into the first list, counted ([`Motions::arrived`]).
    arrivals: u64,
}

/// The state of a record of `motions` after this update (`0x68C773`–`0x68C82F`; docs/re/sound.md,
/// "The states"), its move `moved` against the hero, at `distance` of the place's pixels from it,
/// the hero's run's share `hero_runs`, and whether its health is below 1 % (`+0x2C`): the first
/// rule that holds of casting where its cast's share is 2 or more (one among the 16); striking
/// where its strike's is 31 or more; where neither its walk's nor its run's is above 50, at rest
/// where its stand's is, else as it was; else, with the hero's run 70 or less, coming at it where
/// it moves toward it and fleeing where it moves away within 500, else as it was; with the hero's
/// run above 70, following where it moves toward it, else as it was; then dying below 1 %
/// whatever came before.
fn next_state(
    motions: &Motions,
    (moved, distance): (Move, i32),
    hero_runs: usize,
    dies: bool,
) -> u8 {
    let state = if motions.share(CASTS) >= CASTS_FROM {
        CASTING
    } else if motions.share(STRIKES) >= STRIKES_FROM {
        STRIKING
    } else if motions.share(WALKS) <= MOVES_ABOVE && motions.share(RUNS) <= MOVES_ABOVE {
        if motions.share(STANDS) > RESTS_ABOVE {
            AT_REST
        } else {
            motions.state
        }
    } else if hero_runs <= HERO_RUNS_ABOVE {
        match moved {
            Move::Toward => COMING,
            Move::Away if distance < FLEES_WITHIN => FLEEING,
            _ => motions.state,
        }
    } else if moved == Move::Toward {
        FOLLOWING
    } else {
        motions.state
    };
    if dies { DYING } else { state }
}

/// The profile's group of the idle noise of a record in `state` (`0x69B770`): at rest 0, striking
/// 1 (`ATTACK`), coming at the hero 4 (`FOLLOW`), following the hero who runs 5
/// (`FOLLOW_HEROFLEE`) and fleeing 6 (`FLEE`); none while it casts or dies.
fn idle_group(state: u8) -> Option<u8> {
    match state {
        AT_REST => Some(IDLE),
        STRIKING => Some(ATTACK),
        COMING => Some(4),
        FOLLOWING => Some(5),
        FLEEING => Some(6),
        _ => None,
    }
}

/// Whether a creature of `motions` engages in the fight (`0x68BEA0`): a strike's share above 20,
/// a run's above 30 or a walk's above 50.
fn engages(motions: &Motions) -> bool {
    motions.share(STRIKES) > 20 || motions.share(RUNS) > 30 || motions.share(WALKS) > 50
}

/// Whether a creature's record is in the fleeing state (`+0x18 == 5`, `0x68BEA0`): set by
/// [`next_state`] when it neither casts nor strikes, walks or runs above 50 %, faces away from
/// the hero within 0.2 per axis in 2:1 screen pixels and nearer than [`FLEES_WITHIN`] while the
/// hero runs 70 % or less, and kept across brief pauses until another state rule supersedes it.
fn flees(motions: &Motions) -> bool {
    motions.state() == FLEEING
}

/// The hero sees its foes run (`0x68BEA0`, `FOE_ON_THE_RUN` and `ENEMYFLEES`): at each update, the
/// world's tick, the records of the creatures hostile to it within the records' reach are kept,
/// their motions and their states ([`Motions`], [`next_state`]), the bosses and the champions and
/// those that
/// engage counted (those nearer than 450 of a level at least the hero's less 2 as engaged); where
/// more of them flee than 0.6 of the most engaged over the last five updates, more than 20 s
/// after the hero's last comment, one in five, `rand() % 15` names one of the ten
/// `FOE_ON_THE_RUN` or the five `ENEMYFLEES` of the hero's class (none for the Dwarf and the
/// Daemon), which plays at the hero while no line by name plays and its sound id does not wait,
/// sets the comments' clock back and waits 60 s.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn flight(
    mut commands: Commands,
    (mut state, mut hero_motions): (bevy::prelude::Local<Flight>, ResMut<HeroMotions>),
    (hero, mut voices, mut sfx, settings): (
        Option<Res<hero::Hero>>,
        ResMut<Voices>,
        ResMut<Sfx>,
        Option<Res<crate::settings::Settings>>,
    ),
    heroes: Query<
        (
            &Body,
            &GlobalTransform,
            &crate::fight::Health,
            (
                Has<crate::attack::Striking>,
                Has<crate::making::Playing>,
                Has<crate::riding::Saddle>,
            ),
        ),
        Without<Dies>,
    >,
    mut creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &crate::ai::Mind,
            &crate::fight::Health,
            Option<&crate::fight::Ranked>,
            (
                Option<&crate::npcs::Walk>,
                Has<crate::npcs::Strikes>,
                Has<crate::creature_casts::Casting>,
                Option<&crate::npcs::ScriptClip>,
                Option<&crate::npcs::Npc>,
            ),
            Option<&mut Motions>,
        ),
        (Without<Body>, Without<Dies>),
    >,
    (assets, audio, mut named_line, mut sounding, played): (
        Res<AssetServer>,
        // The hero's comment at the speech's volume (`volumes`).
        Res<AudioChannel<Speech>>,
        ResMut<NamedLine>,
        ResMut<Sounding>,
        Res<Played>,
    ),
    (time, mut most_engaged): (Res<Time>, ResMut<Engaged>),
) {
    let (Some(hero), Ok((body, at, health, (striking, acting, rides)))) = (hero, heroes.single())
    else {
        return;
    };
    let now = time.elapsed_secs_f64();
    let hero_at = at.translation();
    // A rider's class is its horse's stand, walk or run, whatever it does (the case of a slot
    // named `MOTION_H`, `0x68C1A6`, #3332), for the hero alone (docs/decisions/sound.md, "Riding
    // motion substitution for the hero alone").
    let class = match ((acting && !rides, striking && !rides), body.moving()) {
        ((true, _), _) => CASTS,
        ((false, true), _) => STRIKES,
        ((false, false), Some(hero::Gait::Walk)) => WALKS,
        ((false, false), Some(hero::Gait::Run)) => RUNS,
        ((false, false), None) => STANDS,
    };
    hero_motions.0.push(class, facing_of(at));
    let mut listed = creatures
        .iter()
        .filter(|(.., motions)| motions.is_some())
        .count();
    let (mut engaged, mut fleeing) = (0, 0);
    for (creature, at, mind, of, ranked, (walk, strikes, casts, clip, npc), motions) in
        &mut creatures
    {
        if !mind.hostile() {
            continue;
        }
        let place = at.translation();
        // A record within the reach alone, dropped beyond it and made anew as it comes back
        // (`0x683964`–`0x683B65`).
        if !sfx::within_reach(place, Some(hero_at)) {
            if motions.is_some() {
                commands.entity(creature).remove::<Motions>();
                listed -= 1;
            }
            continue;
        }
        // By the slot in play: the cast's, the strike's, a script clip's own, the walk's, the
        // run's or the stand's.
        let class = match (walk, clip) {
            _ if casts => Some(CASTS),
            _ if strikes => Some(STRIKES),
            (_, Some(clip)) => clip_class(clip, npc.map(crate::npcs::Npc::attack_slot)),
            (Some(walk), None) if walk.runs() => Some(RUNS),
            (Some(_), None) => Some(WALKS),
            (None, None) => Some(STANDS),
        };
        let hero_runs = hero_motions.0.share(RUNS);
        let facing = facing_of(at);
        let (record_engaged, record_fleeing) = match motions {
            Some(mut motions) => {
                let was = motions.state;
                motions.keep(class, (place, facing, hero_at), hero_runs, of);
                if motions.state != was {
                    debug!(
                        "voices: {creature}'s record goes from the state {was} to {}",
                        motions.state
                    );
                }
                (engages(&motions), flees(&motions))
            }
            None => {
                if listed >= RECORDS {
                    continue;
                }
                listed += 1;
                let mut motions = Motions {
                    arrived: state.arrivals,
                    ..Motions::default()
                };
                state.arrivals += 1;
                motions.keep(class, (place, facing, hero_at), hero_runs, of);
                let counts = (engages(&motions), flees(&motions));
                commands.entity(creature).insert(motions);
                counts
            }
        };
        if record_fleeing {
            fleeing += 1;
        }
        let marked = ranked.is_some_and(|r| {
            matches!(
                r.0,
                opensacred_rules::fight::Rank::Boss | opensacred_rules::fight::Rank::Champion
            )
        });
        if !marked && !record_engaged {
            continue;
        }
        if sfx::screen_distance(place, hero_at) < ENGAGED_WITHIN && of.level + 2 >= health.level {
            engaged += 1;
        }
    }
    let at_now = state.at;
    state.engaged[at_now] = engaged;
    state.at = (at_now + 1) % state.engaged.len();
    let most = state.engaged.iter().copied().max().unwrap_or(0);
    most_engaged.0 = most;
    let clock = voices.since_comment(now);
    // More flee than 0.6 of the most engaged: `fleeing > 0.6·most`, in whole numbers.
    if fleeing == 0 || 10 * fleeing <= 6 * most || clock <= 20.0 || voices.dice.below(5) != 0 {
        return;
    }
    let n = voices.dice.below(15);
    let (line, n) = if n < 10 {
        (HeroLine::FoeOnTheRun, n)
    } else {
        (HeroLine::EnemyFlees, n - 10)
    };
    if matches!(hero.creature, 8 | 9) {
        return;
    }
    // The comment none at the lowest sound quality (`0x68D571`), the weighing all the same.
    if crate::settings::low_sound(settings.as_deref()) {
        return;
    }
    let named = named_line.plays(&sounding, &audio);
    let Some((id, file)) = line
        .name(hero.creature, n)
        .and_then(|name| sfx.named(&name))
    else {
        return;
    };
    if named || voices.waits.get(&id).is_some_and(|&until| until > now) {
        return;
    }
    // A line by name in the middle, at the speech's level alone (#4009), at its sample's own rate
    // (`0x693FE0`).
    let (volume, pan) = sfx::IN_THE_MIDDLE;
    debug!("voices: the hero sees {fleeing} of {most} foes flee, {id}");
    voices.commented = now;
    voices.waits.insert(id, now + 60.0);
    let sample = sfx.sample(id, file, &assets);
    let instance = audio
        .play_noted(sample.clone(), &played)
        .miles(volume, pan)
        .handle();
    sounding.keep::<Speech>(&instance, &sample, 1.0, now);
    // No line by name plays: the slot only takes it, the hero's, without touching `Speaking`.
    named_line.0 = Some(instance);
    named_line.1 = true;
}

/// How long the hero walks or runs before it breathes hard, and stands before it breathes, in
/// seconds; and how long it rests from a breath that ended (`0x68BEA0`).
const BREATHES_MOVING: f32 = 20.0;
const BREATHES_STANDING: f32 = 15.0;
const BREATH_RESTS: f32 = 10.0;

/// The hero's breath (`0x68BEA0`, `BREATHING`): the seconds it has walked or run (`+0xD70`) and
/// stood (`+0xD80`) without a break, the rest still to run (`+0xD78`), and the breath playing
/// (`+0xD94`) with the times it may still play, for the hero it keeps.
#[derive(Resource, Default)]
struct Breath {
    hero: Option<Entity>,
    moved: f32,
    stood: f32,
    rests: f32,
    playing: Option<(Handle<AudioInstance>, u8, (u32, String))>,
}

/// The number of the breath of the hero of type `creature` for its gait, by the roll `n` of
/// `rand() % 5`: walking 1 to 5, running 6 to 10, the Vampiress's 8, 9, 8, 9 and 10, standing 1
/// to 5.
fn breath(creature: u32, gait: Option<hero::Gait>, n: u32) -> u32 {
    match gait {
        Some(hero::Gait::Run) if matches!(creature, 6 | 7) => {
            [8, 9, 8, 9, 10][usize::try_from(n % 5).unwrap_or(0)]
        }
        Some(hero::Gait::Run) => 6 + n % 5,
        _ => 1 + n % 5,
    }
}

/// The hero breathes (`0x68BEA0`): after more than 20 s at 100 % walk or run share without a
/// break (`0x68CA34`–`0x68CA6D`), rested, a breath of its gait twice in a row, but once only if
/// it stops; after more than 15 s at 100 % stand share without a break, a breath of the walk once;
/// at the hero, at a rate of 0.9 to 1.1 of its sample, by its sound id
/// (`SOUND_FX_BREATHINGnn_<CLASS>`). A breath that ends rests the next 10 s; a hero's line by name
/// stops an active breath at once and clears the rest timer, falling through to the start checks,
/// which do not block on speech. A rider breathes hard never, the hard breath asking for the
/// hero's own walking or running slot (`0x68C1A6`, `0x68D677`, `0x68D73F`, #3332), while its
/// standing run counts while its horse stands.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn breathe(
    mut breath_of: ResMut<Breath>,
    (hero, hero_motions): (Option<Res<hero::Hero>>, Option<Res<HeroMotions>>),
    heroes: Query<(Entity, &Body, &GlobalTransform, Has<crate::riding::Saddle>), Without<Dies>>,
    (mut sfx, named_line, mut placed): (ResMut<Sfx>, Res<NamedLine>, ResMut<sfx::Placed>),
    (heard, mut sounding): (Res<sfx::Listener>, ResMut<Sounding>),
    (assets, (audio, played), mut instances): (
        Res<AssetServer>,
        (Res<Audio>, Res<Played>),
        ResMut<Assets<AudioInstance>>,
    ),
    (time, speech, settings): (
        Res<Time>,
        Res<AudioChannel<Speech>>,
        Option<Res<crate::settings::Settings>>,
    ),
) {
    // None at the lowest sound quality (`0x68D571`).
    if crate::settings::low_sound(settings.as_deref()) {
        return;
    }
    let (Some(hero), Ok((entity, body, at, rides))) = (hero, heroes.single()) else {
        return;
    };
    let state = &mut *breath_of;
    if state.hero != Some(entity) {
        *state = Breath {
            hero: Some(entity),
            ..Breath::default()
        };
    }
    let dt = time.delta_secs();
    let gait = body.moving();
    // Moving clock ticks while walk or run share is 100 % and resets on walk↔run switches or any
    // other motion; standing clock ticks while stand share is 100 % (`0x68CA34`–`0x68CA6D`).
    let (moving_100, standing_100) = hero_motions.as_deref().map_or((false, true), |hm| {
        (
            hm.0.share(WALKS) == 100 || hm.0.share(RUNS) == 100,
            hm.0.share(STANDS) == 100,
        )
    });
    state.moved = if moving_100 { state.moved + dt } else { 0.0 };
    state.stood = if standing_100 { state.stood + dt } else { 0.0 };
    state.rests -= dt;
    let now = time.elapsed_secs_f64();
    let hero_named = named_line.hero_plays(&sounding, &speech);
    if let Some((handle, plays, sound)) = state.playing.take() {
        if hero_named {
            sounding.stop(&handle);
            if let Some(mut instance) = instances.get_mut(&handle) {
                instance.stop(AudioTween::default());
            }
            state.rests = 0.0;
        } else if sounding.sounds(&handle, &*audio) {
            state.playing = Some((handle, plays, sound));
            return;
        } else if plays > 1 && gait.is_some() {
            // Looped twice while the hero moves on, once when it stops.
            let again = play_breath(
                &mut sfx,
                sound.clone(),
                (entity, at.translation()),
                *heard,
                (&assets, (&audio, &played), &mut placed),
                (&mut sounding, now),
            );
            state.playing = again.map(|handle| (handle, plays - 1, sound));
            return;
        } else {
            state.rests = BREATH_RESTS;
            return;
        }
    }
    let (number, plays) =
        if state.moved > BREATHES_MOVING && state.rests <= 0.0 && !rides && gait.is_some() {
            (breath(hero.creature, gait, sfx.dice.below(5)), 2)
        } else if state.stood > BREATHES_STANDING {
            state.stood = 0.0;
            (breath(hero.creature, None, sfx.dice.below(5)), 1)
        } else {
            return;
        };
    let Some(sound) = HeroLine::Breathing
        .name(hero.creature, number - 1)
        .and_then(|name| sfx.named(&name))
    else {
        return;
    };
    debug!("voices: the hero breathes {}", sound.0);
    let handle = play_breath(
        &mut sfx,
        sound.clone(),
        (entity, at.translation()),
        *heard,
        (&assets, (&audio, &played), &mut placed),
        (&mut sounding, now),
    );
    state.playing = handle.map(|handle| (handle, plays, sound));
}

/// Plays the breath `sound` at the hero `hero` at `at`, at a rate's factor of 0.4 to 0.6 of its
/// sample's (`playSFX`'s, and 0.5), placed again as it plays, kept in `sounding` from the game's
/// time `now`.
fn play_breath(
    sfx: &mut Sfx,
    (id, file): (u32, String),
    (hero, at): (Entity, Vec3),
    heard: sfx::Listener,
    (assets, (audio, played), placed): (&AssetServer, (&Audio, &Played), &mut sfx::Placed),
    (sounding, now): (&mut Sounding, f64),
) -> Option<Handle<AudioInstance>> {
    let (volume, pan) = sfx::placed_at(at, Some(at), heard);
    if volume <= 0.0 {
        return None;
    }
    let rate = 0.4 + 0.2 * sfx.share() + 0.5;
    let sample = sfx.sample(id, file, assets);
    let handle = audio
        .play_noted(sample.clone(), played)
        .miles(volume, pan)
        .with_playback_rate(f64::from(rate))
        .handle();
    sounding.keep::<MainTrack>(&handle, &sample, f64::from(rate), now);
    placed.follow(sfx::Following::new(handle.clone(), Some(hero), at));
    Some(handle)
}

/// The creatures near the hero make their idle noises at the world's tick, after their records'
/// states are kept ([`flight`]): those not hostile to it of their profile's group 0, those hostile
/// of their state's group, none while they cast or die ([`idle_group`]; a creature of no record
/// yet at rest), rolled without list limits (docs/decisions/sound.md, "Idle noises' lists
/// unlimited"); the noise plays as the voices do, at the volume of its place and its own rate.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn idle(
    mut commands: Commands,
    mut voices: ResMut<Voices>,
    mut sfx: ResMut<Sfx>,
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &crate::ai::Mind,
            (Option<&Speaking>, Option<&IdleSpeaking>),
            Option<&Motions>,
            (
                Has<crate::npcs::Strikes>,
                Option<&crate::npcs::ScriptClip>,
                Option<&crate::npcs::Npc>,
            ),
        ),
        Without<Dies>,
    >,
    heroes: Query<&GlobalTransform, With<Body>>,
    assets: Res<AssetServer>,
    (audio, played): (Res<Audio>, Res<Played>),
    (time, heard, mut placed): (Res<Time>, Res<sfx::Listener>, ResMut<sfx::Placed>),
    (settings, mut sounding): (Option<Res<crate::settings::Settings>>, ResMut<Sounding>),
) {
    // None at the lowest sound quality (`0x69CB23`).
    if crate::settings::low_sound(settings.as_deref()) {
        return;
    }
    let Some(listener) = heroes.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    let now = time.elapsed_secs_f64();
    for (creature, at, mind, (speaking, idle_speaking), record, (strikes, clip, npc)) in &creatures
    {
        let (near, pan) = sfx::placed_at(at.translation(), Some(listener), *heard);
        let hostile = mind.thinks.hostile();
        // The first list's, the hostile, within the records' reach, silent beyond the hearing;
        // the second's within the hearing (#3344).
        let listed = if hostile {
            sfx::within_reach(at.translation(), Some(listener))
        } else {
            near > 0.0
        };
        if !listed {
            continue;
        }
        let speaks = if hostile {
            speaking.is_some_and(|s| sounding.sounds(&s.0, &*audio))
        } else {
            idle_speaking.is_some_and(|s| sounding.sounds(&s.0, &*audio))
        };
        let group = if hostile {
            idle_group(record.map_or(AT_REST, Motions::state))
        } else {
            let attacking = strikes
                || clip.is_some_and(|clip| {
                    matches!(
                        clip_class(clip, npc.map(crate::npcs::Npc::attack_slot)),
                        Some(STRIKES | DEFENDS)
                    )
                });
            Some(second_list_group(mind.thinks.creature, attacking))
        };
        let Some(group) = group.filter(|_| !speaks) else {
            continue;
        };
        let follows = mind.thinks.flags & opensacred_rules::minds::FOLLOWS != 0;
        let Some((id, file, wait, higher)) = voices.idle_noise(
            &mut sfx,
            (mind.thinks.creature, hostile, follows, false),
            group,
        ) else {
            continue;
        };
        if voices.waits.get(&id).is_some_and(|&until| until > now) {
            continue;
        }
        let rate = rate(sfx.roll(10), higher);
        let sample = sfx.sample(id, file, &assets);
        let instance = audio
            .play_noted(sample.clone(), &played)
            .miles(near, pan)
            .with_playback_rate(f64::from(rate))
            .handle();
        sounding.keep::<MainTrack>(&instance, &sample, f64::from(rate), now);
        placed.follow(sfx::Following::new(
            instance.clone(),
            Some(creature),
            at.translation(),
        ));
        voices.waits.insert(id, now + f64::from(wait));
        debug!(
            "voices: {creature} makes the idle noise {id} of the group {group}, at {near:.2}, \
             panned {pan:.2}, at a rate of {rate:.2}"
        );
        if hostile {
            commands.entity(creature).insert(Speaking(instance));
        } else {
            commands.entity(creature).insert(IdleSpeaking(instance));
        }
    }
}

/// Resets the hero's comments clock (`+0xB7E8`) and motion shares whenever a game begins.
fn reset_clock(
    mut voices: Option<ResMut<Voices>>,
    mut hero_motions: Option<ResMut<HeroMotions>>,
    time: Res<Time>,
) {
    if let Some(voices) = voices.as_deref_mut() {
        voices.clock_back(time.elapsed_secs_f64());
    }
    if let Some(hero_motions) = hero_motions.as_deref_mut() {
        *hero_motions = HeroMotions::default();
    }
}

/// A creature that dies speaks its death, but a body put back lying (#2457) and a sudden death,
/// whose case plays no line (`0x52F3C3`, #4044).
fn dies(dying: Query<(Entity, &Dies), Added<Dies>>, mut lines: MessageWriter<Speak>) {
    for (speaker, _) in dying
        .iter()
        .filter(|(_, dies)| !dies.fallen && !dies.sudden)
    {
        lines.write(Speak {
            speaker,
            group: DEATH,
        });
    }
}

/// The voices of the fight.
pub struct VoicesPlugin;

impl Plugin for VoicesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::events::Played>();
        app.add_message::<Speak>()
            .add_message::<BattleCry>()
            .add_message::<NotMine>()
            .init_resource::<NamedLine>()
            .add_systems(
                bevy::prelude::OnEnter(crate::game::AppState::InGame),
                (names, reset_clock),
            )
            .add_systems(Update, (dies, speak).chain().in_set(Unpaused))
            .init_resource::<Engaged>()
            .init_resource::<HeroMotions>()
            .init_resource::<Breath>()
            .add_systems(
                Update,
                (flight, idle)
                    .chain()
                    .after(speak)
                    .in_set(Unpaused)
                    .run_if(crate::frame::ticked),
            )
            .add_systems(Update, breathe.after(speak).after(flight).in_set(Unpaused));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hero_names_the_earliest_foe_listed_within_its_reach_not_the_nearest() {
        use opensacred_data::sound::{Sound, SoundName};
        use opensacred_data::tables::TypeName;
        // An orc 10 and a dark elf 11, whose lines the Seraphim (1) has.
        let names = Names::of(&[
            TypeName {
                kind: 10,
                name: "TYPE_NPC_ORC_01".into(),
            },
            TypeName {
                kind: 11,
                name: "TYPE_NPC_DARKELVE_01".into(),
            },
        ]);
        let lines: Vec<SoundName> = [Foe::Orc, Foe::DarkElf]
            .into_iter()
            .zip([1, 2])
            .map(|(foe, id)| SoundName {
                id,
                name: HeroLine::EnemyType(foe).name(1, 0).unwrap(),
            })
            .collect();
        let sfx = Sfx::new(&Sound {
            samples: vec![1, 2],
            profiles: Vec::new(),
            music: Vec::new(),
            names: lines,
        });
        let hero = (Vec3::ZERO, 1);
        let near = Vec3::new(10.0, 0.0, 0.0);
        let farther = Vec3::new(60.0, 0.0, 0.0);
        // The dark elf came into the list first: named before the orc nearer the hero.
        let foes = [(5, near, 10), (2, farther, 11)];
        assert_eq!(
            foe_near(hero, &names, foes.into_iter(), &sfx),
            Some(Foe::DarkElf)
        );
        // Beyond the names' reach, the earlier passes to the next.
        let far = Vec3::new(400.0, 0.0, 0.0);
        let foes = [(5, near, 10), (2, far, 11)];
        assert_eq!(
            foe_near(hero, &names, foes.into_iter(), &sfx),
            Some(Foe::Orc)
        );
    }

    #[test]
    fn a_voice_plays_at_a_rate_about_its_samples() {
        // A line at 0.95 to 1.05 of its sample's rate; a noise of a case's 0.7 higher.
        assert!((rate(0.0, 0.0) - 0.95).abs() < 1e-6);
        assert!((rate(9.0, 0.0) - 1.05).abs() < 1e-6);
        assert!((rate(0.0, 0.7) - 1.65).abs() < 1e-6);
        // The noises converted before name it their volume.
        let noise: IdleNoise = ron::from_str(
            "(creature: 1, roll: 1, sound: Ids(first: 9, count: 2), wait: 0.0, volume: 0.2)",
        )
        .unwrap();
        assert_eq!(noise.rate, 0.2);
    }

    #[test]
    fn the_hero_comments_on_its_foes_by_the_original_conditions() {
        let boss = Heard {
            group: NORMAL_HIT,
            hero: false,
            kind: 300,
            marked: true,
            level: 10,
            foe: None,
        };
        let hero = HeroState {
            level: 10,
            health: 100,
            grunts: true,
        };
        // A taunt at a boss's hit only while the hero's grunt sounds, more than 10 s on.
        let taunts = |heard: Heard, hero: HeroState, clock: f64| {
            let mut dice = Rng::of(0, 0, 1);
            (0..200)
                .filter_map(|_| comment(heard, hero, clock, &mut dice))
                .map(|(line, _)| line)
                .collect::<Vec<_>>()
        };
        let lines = taunts(boss, hero, 11.0);
        assert!(!lines.is_empty() && lines.iter().all(|&l| l == HeroLine::HitEnemy));
        assert!(taunts(boss, hero, 9.0).is_empty());
        let silent = HeroState {
            grunts: false,
            ..hero
        };
        // Silent, a boss's hit makes `BOSSMOB` only past 30 s; a common creature's nothing.
        assert!(taunts(boss, silent, 20.0).is_empty());
        let late = taunts(boss, silent, 31.0);
        assert!(!late.is_empty() && late.iter().all(|&l| l == HeroLine::BossMob));
        let common = Heard {
            marked: false,
            ..boss
        };
        assert!(taunts(common, silent, 100.0).is_empty());
        // A foe two levels below the hero at full health is too weak; an animal never.
        let weak = Heard { level: 8, ..common };
        assert!(taunts(weak, silent, 16.0).contains(&HeroLine::EnemyTooWeak));
        let animal = Heard { kind: 520, ..weak };
        assert!(taunts(animal, silent, 16.0).is_empty());
        // A boss's death, more than 10 s on.
        let dies = Heard {
            group: DEATH,
            ..boss
        };
        assert!(taunts(dies, silent, 11.0).contains(&HeroLine::KillEnemy));
        // The hero's attack names the foe near it, more than 20 s on.
        let attacks = Heard {
            group: ATTACK,
            hero: true,
            kind: 1,
            marked: false,
            level: 10,
            foe: Some(Foe::Orc),
        };
        let named = taunts(attacks, silent, 21.0);
        assert!(!named.is_empty() && named.iter().all(|&l| l == HeroLine::EnemyType(Foe::Orc)));
        assert!(taunts(attacks, silent, 19.0).is_empty());
        assert!(
            taunts(
                Heard {
                    foe: None,
                    ..attacks
                },
                silent,
                21.0
            )
            .is_empty()
        );
        assert_eq!(
            HeroLine::EnemyType(Foe::Orc).name(1, 0).as_deref(),
            Some("SOUND_FX_ENEMYTYPE_ORC01_SERA")
        );
    }

    #[test]
    fn the_hero_breathes_by_its_gait() {
        use hero::Gait;
        // The Seraphim walking 1 to 5, running 6 to 10; the Vampiress lacks 6 and 7.
        assert_eq!([0, 4].map(|n| breath(1, Some(Gait::Walk), n)), [1, 5]);
        assert_eq!([0, 4].map(|n| breath(1, Some(Gait::Run), n)), [6, 10]);
        assert_eq!(
            (0..5)
                .map(|n| breath(6, Some(Gait::Run), n))
                .collect::<Vec<_>>(),
            [8, 9, 8, 9, 10]
        );
        assert_eq!(breath(6, None, 2), 3);
        assert_eq!(
            HeroLine::Breathing.name(2, 5).as_deref(),
            Some("SOUND_FX_BREATHING06_GLAD")
        );
    }

    /// Converts a 2:1 screen-pixel direction `(sx, sy)` back into a world ground vector so
    /// `screen_dir(world_from_screen(sx, sy)) == Vec2::new(sx, sy).normalize()`.
    fn world_from_screen(sx: f32, sy: f32) -> Vec3 {
        Vec3::new((sx + 2.0 * sy) / 96.0, 0.0, (2.0 * sy - sx) / 96.0)
    }

    #[test]
    fn a_foe_flees_running_away_from_the_hero() {
        let health = crate::fight::Health {
            current: 50,
            most: 100,
            level: 1,
        };
        let mut foe = Motions::default();
        // Sixteen updates running east, facing east, the hero to the west of it.
        for _ in 0..16 {
            foe.keep(
                Some(RUNS),
                (Vec3::new(250.0, 0.0, 0.0), Vec3::X, Vec3::ZERO),
                0,
                &health,
            );
        }
        assert_eq!(foe.share(RUNS), 100);
        assert!(engages(&foe));
        assert!(flees(&foe));
        // A fleeing foe paused for one tick keeps FLEEING (state 5).
        foe.keep(
            Some(STANDS),
            (Vec3::new(250.0, 0.0, 0.0), Vec3::X, Vec3::ZERO),
            0,
            &health,
        );
        assert!(flees(&foe));
        // One cast among the 16 (`share(CASTS) >= 2`) leaves FLEEING for CASTING.
        foe.keep(
            Some(CASTS),
            (Vec3::new(250.0, 0.0, 0.0), Vec3::X, Vec3::ZERO),
            0,
            &health,
        );
        assert!(!flees(&foe));
        // Axis-wise `< 0.2` in 2:1 screen pixels matches unit vectors at 37.7° and 52.3°
        // (`(|dx|, |dy|) ≈ (0.18, 0.18)`, Euclidean `0.254 > 0.2`).
        let mut angled = Motions::default();
        let a = 37.7_f32.to_radians();
        let b = 52.3_f32.to_radians();
        let at = world_from_screen(a.cos(), a.sin()) * 200.0;
        let facing = world_from_screen(b.cos(), b.sin());
        for _ in 0..16 {
            angled.keep(Some(RUNS), (at, facing, Vec3::ZERO), 0, &health);
        }
        assert!(flees(&angled));
        // Running toward the hero, or far off, it does not flee.
        let mut toward = Motions::default();
        for _ in 0..16 {
            toward.keep(
                Some(RUNS),
                (Vec3::new(240.0, 0.0, 0.0), -Vec3::X, Vec3::ZERO),
                0,
                &health,
            );
        }
        assert!(!flees(&toward));
        let mut far = Motions::default();
        for _ in 0..16 {
            far.keep(
                Some(RUNS),
                (Vec3::new(5_150.0, 0.0, 0.0), Vec3::X, Vec3::ZERO),
                0,
                &health,
            );
        }
        assert!(!flees(&far));
        // A creature that stands does not engage.
        assert!(!engages(&Motions::default()));
    }

    /// A record of `n` updates of `class` after those of the stand, in the state `state`.
    fn record(class: u8, n: usize, state: u8) -> Motions {
        let mut motions = Motions {
            state,
            ..Motions::default()
        };
        for _ in 0..n {
            motions.push(class, Vec3::ZERO);
        }
        motions
    }

    #[test]
    fn a_records_state_follows_its_motions_shares_by_the_first_rule_that_holds() {
        let near = (Move::Toward, 400);
        // One cast among the 16 (6 %) casts, before the strike.
        let mut casting = record(STRIKES, 10, AT_REST);
        casting.push(CASTS, Vec3::ZERO);
        assert_eq!(next_state(&casting, near, 0, false), CASTING);
        // The strike from 31 % (5 of 16); at 25 % (4) at rest, the stand at 75 %.
        assert_eq!(
            next_state(&record(STRIKES, 5, AT_REST), near, 0, false),
            STRIKING
        );
        assert_eq!(
            next_state(&record(STRIKES, 4, STRIKING), near, 0, false),
            AT_REST
        );
        // At rest with the stand above 50 %; at 50 % the state stays.
        assert_eq!(
            next_state(&record(WALKS, 7, STRIKING), near, 0, false),
            AT_REST
        );
        assert_eq!(
            next_state(&record(WALKS, 8, COMING), near, 0, false),
            COMING
        );
        // Walking or running above 50 %: coming at the hero, fleeing from it within 500, aside as
        // it was; with the hero running above 70 %, following it.
        let walks = record(WALKS, 9, AT_REST);
        assert_eq!(next_state(&walks, near, 70, false), COMING);
        assert_eq!(next_state(&walks, (Move::Away, 499), 70, false), FLEEING);
        assert_eq!(next_state(&walks, (Move::Away, 500), 70, false), AT_REST);
        assert_eq!(next_state(&walks, (Move::Aside, 100), 70, false), AT_REST);
        assert_eq!(
            next_state(&record(RUNS, 9, AT_REST), near, 75, false),
            FOLLOWING
        );
        assert_eq!(
            next_state(&record(RUNS, 9, COMING), (Move::Away, 100), 75, false),
            COMING
        );
        // Dying whatever came before.
        assert_eq!(next_state(&casting, near, 0, true), DYING);
    }

    #[test]
    fn a_records_move_is_its_facing_in_screen_pixels_against_the_line_to_the_hero() {
        let hero = Vec3::ZERO;
        let mut motions = Motions::default();
        assert_eq!(motions.move_against(Vec3::X * 100.0, hero), Move::Aside);
        // Turning in place without displacement updates heading immediately.
        let at = Vec3::new(100.0, 0.0, 0.0);
        motions.push(STANDS, -Vec3::X);
        assert_eq!(motions.move_against(at, hero), Move::Toward);
        motions.push(STANDS, Vec3::X);
        assert_eq!(motions.move_against(at, hero), Move::Away);
        // `facing_of` matches `hero::facing` (+X bind pose).
        let turned = GlobalTransform::from(bevy::prelude::Transform::from_rotation(hero::facing(
            -Vec3::X,
        )));
        motions.step(facing_of(&turned));
        assert_eq!(motions.move_against(at, hero), Move::Toward);
        // 2:1 screen-pixel anisotropy: at `(100, 0, 100)` (`u = (0, 1)` on screen), facing
        // `(120, 0, 80)` is only 11.3° off in world XZ (`|dx|, |dz| < 0.2`) yet 0.371 off along
        // screen X, so it classifies as Aside.
        let vertical = Vec3::new(100.0, 0.0, 100.0);
        motions.step(Vec3::new(120.0, 0.0, 80.0));
        assert_eq!(motions.move_against(vertical, hero), Move::Aside);
        // Along screen horizontal `(100, 0, -100)` (`u = (1, 0)`), the same 11.3° world tilt
        // `(120, 0, -80)` shrinks in screen Y to `0.10 < 0.2`, so it classifies as Away.
        let horizontal = Vec3::new(100.0, 0.0, -100.0);
        motions.step(Vec3::new(120.0, 0.0, -80.0));
        assert_eq!(motions.move_against(horizontal, hero), Move::Away);
        // Exact `0.2` axis boundary uses strict `< ALONG` (`Move::Aside`).
        motions.step(world_from_screen((1.0_f32 - 0.04).sqrt(), 0.2));
        assert_eq!(motions.move_against(horizontal, hero), Move::Aside);
    }

    #[test]
    fn a_hostile_creatures_idle_noise_is_of_its_states_group() {
        assert_eq!(
            [
                AT_REST, STRIKING, CASTING, COMING, FOLLOWING, FLEEING, DYING
            ]
            .map(idle_group),
            [Some(0), Some(1), None, Some(4), Some(5), Some(6), None]
        );
        // A new record rests, of the stand's 16 classes, and keeps its state at each update.
        let health = crate::fight::Health {
            current: 50,
            most: 100,
            level: 1,
        };
        let mut motions = Motions::default();
        assert_eq!(motions.share(STANDS), 100);
        for x in 0..9 {
            let at = Vec3::new(300.0 - 10.0 * x as f32, 0.0, 0.0);
            motions.keep(Some(RUNS), (at, -Vec3::X, Vec3::ZERO), 0, &health);
        }
        assert_eq!(motions.state(), COMING);
        let dying = crate::fight::Health {
            current: 0,
            most: 100,
            level: 1,
        };
        motions.keep(
            Some(RUNS),
            (Vec3::new(200.0, 0.0, 0.0), -Vec3::X, Vec3::ZERO),
            0,
            &dying,
        );
        assert_eq!(motions.state(), DYING);
        // A slot of no class pushes nothing: the shares stay.
        let runs = motions.share(RUNS);
        motions.keep(
            None,
            (Vec3::new(200.0, 0.0, 0.0), -Vec3::X, Vec3::ZERO),
            0,
            &health,
        );
        assert_eq!(motions.share(RUNS), runs);
    }

    #[test]
    fn the_hero_names_its_foes_by_their_types_names() {
        let kind = |name: &str| named(name);
        assert_eq!(kind("TYPE_NPC_ORC_01"), Some(Named::Foe(Foe::Orc)));
        assert_eq!(kind("TYPE_NPC_SOLDIER14"), Some(Named::Foe(Foe::Demordrey)));
        assert_eq!(kind("TYPE_NPC_SOLDIER06"), Some(Named::Ends));
        assert_eq!(kind("TYPE_NPC_RIESE"), Some(Named::Foe(Foe::Giant)));
        assert_eq!(kind("TYPE_NPC_RIESE_02"), None);
        // The lesser demon of the gargoyles is a demon, the other gargoyles monsters.
        assert_eq!(
            kind("TYPE_NPC_GARGOYLE_LESSERDEMON"),
            Some(Named::Foe(Foe::Demon))
        );
        assert_eq!(kind("TYPE_NPC_GARGOYLE01"), Some(Named::Foe(Foe::Monster)));
        // The undead goblins before the goblins.
        assert_eq!(
            kind("TYPE_NPC_GOBLIN_UNDEAD"),
            Some(Named::Foe(Foe::Undead))
        );
        assert_eq!(
            kind("TYPE_NPC_GOBLIN_WARRIOR"),
            Some(Named::Foe(Foe::Goblin))
        );
        assert_eq!(kind("TYPE_NPC_WOLF"), None);
    }

    #[test]
    fn the_battle_cry_rolls_one_in_two_for_the_gladiator_and_the_vampiress() {
        let cry = |sure| HeroLine::BattleCry { sure, night: false };
        for creature in [2, 6, 7] {
            assert_eq!(cry(false).roll(creature), 2);
        }
        for creature in [1, 3, 4, 5, 8, 9] {
            assert_eq!(cry(false).roll(creature), 3);
        }
        assert_eq!(cry(true).roll(9), 1);
    }

    #[test]
    fn a_line_plays_by_its_roll() {
        let mut dice = Rng::of(0, 0, 3);
        assert!(rolls(1, &mut dice));
        assert!(!rolls(0, &mut dice));
        // One in four over many rolls.
        let played = (0..4_000).filter(|_| rolls(4, &mut dice)).count();
        assert!((800..1_200).contains(&played), "{played}");
    }

    #[test]
    fn a_line_gives_way_or_interrupts_by_its_group() {
        // An attack's line gives way to the creature's own line and to its id's wait.
        assert_eq!(play(ATTACK, false, false), Play::Plays);
        assert_eq!(play(ATTACK, true, false), Play::GivesWay);
        assert_eq!(play(ATTACK, false, true), Play::GivesWay);
        // A hit's line stops the creature's own, but waits for its id.
        assert_eq!(play(NORMAL_HIT, true, false), Play::Interrupts);
        assert_eq!(play(NORMAL_HIT, false, true), Play::GivesWay);
        // A critical hit's gives way to the creature's own line, not to the wait.
        assert_eq!(play(CRITICAL_HIT, true, false), Play::GivesWay);
        assert_eq!(play(CRITICAL_HIT, false, true), Play::Plays);
        // A death always plays, over the creature's own line.
        assert_eq!(play(DEATH, true, true), Play::Interrupts);
    }

    #[test]
    fn the_hero_lines_are_named_by_the_class() {
        assert_eq!(
            HeroLine::HitEnemy.name(1, 0).as_deref(),
            Some("SOUND_FX_HITENEMY_01_SERA")
        );
        assert_eq!(
            HeroLine::BattleCry {
                sure: false,
                night: false
            }
            .name(9, 9)
            .as_deref(),
            Some("SOUND_FX_BATTLECRY_10_DEMON")
        );
        assert_eq!(
            HeroLine::BattleCry {
                sure: false,
                night: true
            }
            .name(6, 0)
            .as_deref(),
            Some("SOUND_FX_BATTLECRY_01_REALVAMP")
        );
        assert_eq!(
            HeroLine::EnemyKillMe.name(5, 5).as_deref(),
            Some("SOUND_FX_ENEMYKILLME_06_HELF")
        );
        assert_eq!(HeroLine::HitEnemy.name(76, 0), None);
    }

    #[test]
    fn an_idle_noise_rolls_one_in_20_hostile_or_70_not_then_its_own() {
        let noise = |creature, roll| IdleNoise {
            creature,
            roll,
            sound: IdleSound::Profile(2014),
            wait: 0.0,
            rate: 0.0,
        };
        let mut voices = Voices {
            voices: HashMap::new(),
            waits: HashMap::new(),
            commented: 0.0,
            hostile_idle: HashMap::from([(512, noise(512, 2))]),
            peaceful_idle: HashMap::from([(560, noise(560, 2)), (677, noise(677, 1))]),
            dice: Rng::of(0, 0, 3),
        };
        let mut count = |creature, hostile| {
            (0..56_000)
                .filter(|_| voices.idle_roll(creature, hostile).is_some())
                .count()
        };
        // A wolf hostile to the hero: 56,000 / 20 / 2 = 1,400; a pig 400; a novice 800.
        let wolf = count(512, true);
        assert!((1_250..1_550).contains(&wolf), "{wolf}");
        let pig = count(560, false);
        assert!((330..470).contains(&pig), "{pig}");
        let novice = count(677, false);
        assert!((700..900).contains(&novice), "{novice}");
        // No noise of its list, none at all.
        assert_eq!(count(512, false), 0);
        assert_eq!(count(76, true), 0);
    }

    #[test]
    fn one_that_falls_unconscious_speaks_one_of_its_types_lines_with_no_roll() {
        let voice = |creature: u16, faints: Vec<u16>| Voice {
            creature,
            profiles: Vec::new(),
            rolls: [0; 4],
            wait: 1.0,
            casts: Vec::new(),
            faints,
        };
        let mut voices = Voices {
            voices: HashMap::from([
                (697, voice(697, vec![20170])),
                (224, voice(224, vec![20831, 20832, 20833, 20834])),
                (76, voice(76, Vec::new())),
            ]),
            waits: HashMap::new(),
            commented: 0.0,
            hostile_idle: HashMap::new(),
            peaceful_idle: HashMap::new(),
            dice: Rng::of(0, 0, 3),
        };
        let sfx = Sfx::new(&opensacred_data::sound::Sound {
            samples: vec![20170, 20831, 20832, 20833, 20834],
            profiles: Vec::new(),
            music: Vec::new(),
            names: Vec::new(),
        });
        // Sharifa's one line, its rolls of the groups none of its matter, waiting 1 s after.
        let (id, _, wait) = voices.faint(&sfx, 697).unwrap();
        assert_eq!((id, wait), (20170, 1.0));
        // One of four by a roll, each in turn, and 3 s after for the type 224.
        let mut heard = std::collections::HashSet::new();
        for _ in 0..64 {
            let (id, _, wait) = voices.faint(&sfx, 224).unwrap();
            assert_eq!(wait, 3.0);
            heard.insert(id);
        }
        assert_eq!(heard.len(), 4);
        // None for a type without such a line, nor one without a voice.
        assert!(voices.faint(&sfx, 76).is_none());
        assert!(voices.faint(&sfx, 513).is_none());
    }

    #[test]
    fn the_vampiress_speaks_by_realvamp_in_her_night_form() {
        assert_eq!(profile_of(6, &[1010, 1011], false, 1), Some(1011));
        assert_eq!(profile_of(6, &[1010, 1011], true, 0), Some(REALVAMP));
        assert_eq!(profile_of(7, &[1010, 1011], true, 1), Some(REALVAMP));
        // Another creature type keeps its own profiles by night even with identical day profiles.
        assert_eq!(profile_of(1, &[1010, 1011], true, 1), Some(1011));
        assert_eq!(profile_of(1, &[1000, 1001], true, 1), Some(1001));
    }

    #[test]
    fn a_hit_below_a_quarter_of_the_health_is_critical() {
        let target = Entity::PLACEHOLDER;
        assert_eq!(Speak::hit(target, 30, 100).group, NORMAL_HIT);
        assert_eq!(Speak::hit(target, 26, 100).group, NORMAL_HIT);
        assert_eq!(Speak::hit(target, 25, 100).group, CRITICAL_HIT);
        assert_eq!(Speak::hit(target, 10, 52).group, CRITICAL_HIT);
    }

    #[test]
    fn named_lines_play_at_unity_rate_without_pitch_jitter() {
        let mut sfx = Sfx::new(&opensacred_data::sound::Sound {
            samples: Vec::new(),
            profiles: Vec::new(),
            music: Vec::new(),
            names: Vec::new(),
        });
        assert_eq!(line_rate(true, &mut sfx), 1.0);
        for _ in 0..32 {
            let r = line_rate(false, &mut sfx);
            assert!((0.95..=1.05).contains(&r), "{r}");
        }
    }

    #[test]
    fn comments_clock_starts_at_zero_and_resets_on_entering_in_game() {
        let mut voices = Voices {
            voices: HashMap::new(),
            waits: HashMap::new(),
            commented: 0.0,
            hostile_idle: HashMap::new(),
            peaceful_idle: HashMap::new(),
            dice: Rng::of(0, 0, 3),
        };
        assert_eq!(voices.since_comment(0.0), 0.0);
        // At t = 0 s, NOARMOR (400 s) and fight comments (> 10 s) do not fire.
        let sfx = Sfx::new(&opensacred_data::sound::Sound {
            samples: Vec::new(),
            profiles: Vec::new(),
            music: Vec::new(),
            names: Vec::new(),
        });
        let heard = Heard {
            group: NORMAL_HIT,
            hero: false,
            kind: 76,
            marked: true,
            level: 1,
            foe: None,
        };
        let state = HeroState {
            level: 1,
            health: 100,
            grunts: true,
        };
        assert!(voices.comment(&sfx, 1, (heard, state), 0.0).is_none());
        // Entering InGame at t = 500 s resets the comments clock so menu time does not count.
        let mut world = World::new();
        world.insert_resource(voices);
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs(500));
        world.insert_resource(time);
        world.run_system_cached(reset_clock).unwrap();
        assert_eq!(world.resource::<Voices>().since_comment(500.0), 0.0);
    }

    #[test]
    fn lines_by_name_keep_unity_rate_and_preserve_hero_profile_grunts() {
        use bevy::asset::AssetApp;
        use opensacred_data::sound::{Profile, Sound, SoundName};
        let mut names = Vec::new();
        let mut samples = vec![101];
        for i in 1..=11u32 {
            let id = 1000 + i;
            samples.push(id);
            names.push(SoundName {
                id,
                name: format!("SOUND_FX_HITENEMY_{i:02}_SERA"),
            });
        }
        for i in 1..=10u32 {
            let id = 1100 + i;
            samples.push(id);
            names.push(SoundName {
                id,
                name: format!("SOUND_FX_BATTLECRY_{i:02}_SERA"),
            });
        }
        for i in 1..=6u32 {
            let id = 1200 + i;
            samples.push(id);
            names.push(SoundName {
                id,
                name: format!("SOUND_FX_NOTMYITEM{i:02}_SERA"),
            });
        }
        let sound = Sound {
            samples,
            profiles: vec![Profile {
                slot: 1000,
                name: "hero".into(),
                groups: vec![vec![], vec![101]],
            }],
            music: Vec::new(),
            names,
        };
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioInstance>()
        .init_asset::<bevy_kira_audio::prelude::AudioSource>()
        .insert_resource(AudioChannel::<MainTrack>::default())
        .insert_resource(AudioChannel::<Speech>::default())
        .insert_resource(Sfx::new(&sound))
        .insert_resource(sfx::Listener::default())
        .init_resource::<sfx::Placed>()
        .init_resource::<NamedLine>()
        .insert_resource(Sounding::new(true))
        .init_resource::<Played>()
        .insert_resource({
            let mut hero = hero::Hero::new(
                String::new(),
                [String::new(), String::new(), String::new()],
                Vec3::ZERO,
            );
            hero.creature = 1;
            hero
        })
        .insert_resource(Voices {
            voices: HashMap::from([(
                1,
                Voice {
                    creature: 1,
                    profiles: vec![1000],
                    rolls: [1, 1, 1, 1],
                    wait: 0.0,
                    casts: Vec::new(),
                    faints: Vec::new(),
                },
            )]),
            waits: HashMap::new(),
            commented: 0.0,
            hostile_idle: HashMap::new(),
            peaceful_idle: HashMap::new(),
            dice: Rng::of(0, 0, 3),
        })
        .add_message::<Speak>()
        .add_message::<BattleCry>()
        .add_message::<NotMine>()
        .add_message::<sfx::Play>()
        .add_systems(Update, speak);
        // Advance time past the 10 s HITENEMY comment cooldown.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(30));
        let hero = app
            .world_mut()
            .spawn((
                Body::standing(),
                GlobalTransform::default(),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 10,
                },
            ))
            .id();
        // Start a hero profile grunt (ATTACK) on MainTrack.
        app.world_mut().write_message(Speak {
            speaker: hero,
            group: ATTACK,
        });
        app.update();
        let grunt = app.world().get::<Speaking>(hero).unwrap().0.clone();
        let grunt_rate = app.world().resource::<Sounding>().rate_of(&grunt).unwrap();
        assert!((0.949..=1.051).contains(&grunt_rate), "{grunt_rate}");
        assert!(
            app.world()
                .resource::<Sounding>()
                .sounds(&grunt, app.world().resource::<AudioChannel<MainTrack>>())
        );
        // Fire BattleCry and NotMine (both named lines on Speech): grunt must remain intact on
        // Speaking/MainTrack, and each named line must run at 1.0x rate.
        app.world_mut()
            .write_message(BattleCry { hero, sure: true });
        app.update();
        let cry = app.world().resource::<NamedLine>().0.clone().unwrap();
        assert_eq!(app.world().resource::<Sounding>().rate_of(&cry), Some(1.0));
        assert_eq!(app.world().get::<Speaking>(hero).unwrap().0, grunt);
        assert!(
            app.world()
                .resource::<Sounding>()
                .sounds(&grunt, app.world().resource::<AudioChannel<MainTrack>>())
        );
        app.world_mut().write_message(NotMine { level: false });
        app.update();
        let refusal = app.world().resource::<NamedLine>().0.clone().unwrap();
        assert_ne!(refusal, cry);
        assert_eq!(
            app.world().resource::<Sounding>().rate_of(&refusal),
            Some(1.0)
        );
        assert_eq!(app.world().get::<Speaking>(hero).unwrap().0, grunt);
        assert!(
            app.world()
                .resource::<Sounding>()
                .sounds(&grunt, app.world().resource::<AudioChannel<MainTrack>>())
        );
    }

    #[test]
    fn peaceful_creatures_do_not_count_as_speaking_and_keep_idle_separate() {
        use bevy::asset::AssetApp;
        use opensacred_data::sound::{Profile, Sound};
        let sound = Sound {
            samples: vec![201, 202, 203, 204],
            profiles: vec![Profile {
                slot: 2000,
                name: "peaceful".into(),
                groups: vec![vec![204], vec![201], vec![202], vec![203]],
            }],
            music: Vec::new(),
            names: Vec::new(),
        };
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioInstance>()
        .init_asset::<bevy_kira_audio::prelude::AudioSource>()
        .insert_resource(AudioChannel::<MainTrack>::default())
        .insert_resource(AudioChannel::<Speech>::default())
        .insert_resource(Sfx::new(&sound))
        .insert_resource(sfx::Listener::default())
        .init_resource::<sfx::Placed>()
        .init_resource::<NamedLine>()
        .insert_resource(Sounding::new(true))
        .init_resource::<Played>()
        .insert_resource(Voices {
            voices: HashMap::from([(
                697,
                Voice {
                    creature: 697,
                    profiles: vec![2000],
                    rolls: [1, 1, 1, 1],
                    wait: 0.0,
                    casts: Vec::new(),
                    faints: Vec::new(),
                },
            )]),
            waits: HashMap::new(),
            commented: 0.0,
            hostile_idle: HashMap::new(),
            peaceful_idle: HashMap::from([(
                697,
                IdleNoise {
                    creature: 697,
                    roll: 1,
                    sound: IdleSound::Profile(2000),
                    wait: 0.0,
                    rate: 0.0,
                },
            )]),
            dice: Rng::of(0, 0, 1),
        })
        .add_message::<Speak>()
        .add_message::<BattleCry>()
        .add_message::<NotMine>()
        .add_message::<sfx::Play>()
        .add_systems(Update, (speak, idle).chain());
        app.world_mut()
            .spawn((Body::standing(), GlobalTransform::default()));
        let peaceful = app
            .world_mut()
            .spawn((
                GlobalTransform::from_xyz(10.0, 0.0, 0.0),
                crate::ai::Mind::new(
                    Vec3::new(10.0, 0.0, 0.0),
                    0,
                    (false, false),
                    None,
                    [100.0, 200.0],
                    (697, 1),
                ),
            ))
            .id();
        // Trigger NORMAL_HIT, then ATTACK, CRITICAL_HIT, and a second NORMAL_HIT on a peaceful
        // creature: none sets `Speaking`, none gives way, and none stops the first.
        for group in [NORMAL_HIT, ATTACK, CRITICAL_HIT, NORMAL_HIT] {
            app.world_mut().write_message(Speak {
                speaker: peaceful,
                group,
            });
            app.update();
            assert!(app.world().get::<Speaking>(peaceful).is_none());
        }
        assert_eq!(app.world().resource::<Played>().count(), 4);
        // Second-list idle noise uses `IdleSpeaking`, never `Speaking`, and blocks a second idle
        // noise without blocking `speak`.
        let mut played_idle = false;
        for _ in 0..500 {
            app.update();
            if app.world().get::<IdleSpeaking>(peaceful).is_some() {
                played_idle = true;
                break;
            }
        }
        assert!(played_idle);
        assert!(app.world().get::<Speaking>(peaceful).is_none());
        let before = app.world().resource::<Played>().count();
        app.world_mut().write_message(Speak {
            speaker: peaceful,
            group: ATTACK,
        });
        app.update();
        assert_eq!(app.world().resource::<Played>().count(), before + 1);
    }

    #[test]
    fn low_sound_quality_silences_voice_lines_but_keeps_battle_cries() {
        use bevy::asset::AssetApp;
        use opensacred_data::sound::{Profile, Sound, SoundName};
        let mut names = Vec::new();
        let mut samples = vec![101];
        for i in 1..=10u32 {
            let id = 1100 + i;
            samples.push(id);
            names.push(SoundName {
                id,
                name: format!("SOUND_FX_BATTLECRY_{i:02}_SERA"),
            });
        }
        let sound = Sound {
            samples,
            profiles: vec![Profile {
                slot: 1000,
                name: "hero".into(),
                groups: vec![vec![], vec![101]],
            }],
            music: Vec::new(),
            names,
        };
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioInstance>()
        .init_asset::<bevy_kira_audio::prelude::AudioSource>()
        .insert_resource(AudioChannel::<MainTrack>::default())
        .insert_resource(AudioChannel::<Speech>::default())
        .insert_resource(Sfx::new(&sound))
        .insert_resource(sfx::Listener::default())
        .init_resource::<sfx::Placed>()
        .init_resource::<NamedLine>()
        .insert_resource(Sounding::new(true))
        .init_resource::<Played>()
        .insert_resource({
            let mut settings = crate::settings::Settings::default();
            settings.sound.quality = 0;
            settings
        })
        .insert_resource({
            let mut hero = hero::Hero::new(
                String::new(),
                [String::new(), String::new(), String::new()],
                Vec3::ZERO,
            );
            hero.creature = 1;
            hero
        })
        .insert_resource(Voices {
            voices: HashMap::from([(
                1,
                Voice {
                    creature: 1,
                    profiles: vec![1000],
                    rolls: [1, 1, 1, 1],
                    wait: 0.0,
                    casts: Vec::new(),
                    faints: Vec::new(),
                },
            )]),
            waits: HashMap::new(),
            commented: 0.0,
            hostile_idle: HashMap::new(),
            peaceful_idle: HashMap::new(),
            dice: Rng::of(0, 0, 1),
        })
        .add_message::<Speak>()
        .add_message::<BattleCry>()
        .add_message::<NotMine>()
        .add_message::<sfx::Play>()
        .add_systems(Update, speak);
        let hero = app
            .world_mut()
            .spawn((
                Body::standing(),
                GlobalTransform::default(),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 10,
                },
            ))
            .id();
        app.world_mut().write_message(Speak {
            speaker: hero,
            group: ATTACK,
        });
        app.world_mut()
            .write_message(BattleCry { hero, sure: true });
        app.update();
        assert!(app.world().get::<Speaking>(hero).is_none());
        assert!(app.world().resource::<NamedLine>().hero_plays(
            app.world().resource::<Sounding>(),
            app.world().resource::<AudioChannel<Speech>>(),
        ));
    }

    #[test]
    fn newly_listed_boss_counts_as_engaged_on_first_flight_tick() {
        use bevy::asset::AssetApp;
        use opensacred_data::sound::Sound;
        let sound = Sound {
            samples: Vec::new(),
            profiles: Vec::new(),
            music: Vec::new(),
            names: Vec::new(),
        };
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioInstance>()
        .init_asset::<bevy_kira_audio::prelude::AudioSource>()
        .insert_resource(AudioChannel::<Speech>::default())
        .insert_resource(Sfx::new(&sound))
        .init_resource::<NamedLine>()
        .insert_resource(Sounding::new(true))
        .init_resource::<Played>()
        .init_resource::<Engaged>()
        .init_resource::<HeroMotions>()
        .insert_resource({
            let mut hero = hero::Hero::new(
                String::new(),
                [String::new(), String::new(), String::new()],
                Vec3::ZERO,
            );
            hero.creature = 1;
            hero
        })
        .insert_resource(Voices {
            voices: HashMap::new(),
            waits: HashMap::new(),
            commented: 0.0,
            hostile_idle: HashMap::new(),
            peaceful_idle: HashMap::new(),
            dice: Rng::of(0, 0, 1),
        })
        .add_systems(Update, flight);
        app.world_mut().spawn((
            Body::standing(),
            GlobalTransform::default(),
            crate::fight::Health {
                current: 100,
                most: 100,
                level: 10,
            },
        ));
        let boss = app
            .world_mut()
            .spawn((
                GlobalTransform::from_xyz(100.0, 0.0, 0.0),
                crate::ai::Mind::new(
                    Vec3::new(100.0, 0.0, 0.0),
                    0,
                    (false, false),
                    None,
                    [100.0, 200.0],
                    (33, 8),
                ),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 10,
                },
                crate::fight::Ranked(opensacred_rules::fight::Rank::Boss),
            ))
            .id();
        app.update();
        assert!(app.world().get::<Motions>(boss).is_some());
        assert_eq!(app.world().resource::<Engaged>().0, 1);
    }

    #[test]
    fn hero_breathing_waits_for_full_share_resets_on_gait_switch_and_follows_speech_rules() {
        use bevy::asset::AssetApp;
        use opensacred_data::sound::{Sound, SoundName};
        use std::time::Duration;
        let mut names = Vec::new();
        let mut samples = Vec::new();
        for i in 1..=10u32 {
            let id = 2000 + i;
            samples.push(id);
            names.push(SoundName {
                id,
                name: format!("SOUND_FX_BREATHING{i:02}_SERA"),
            });
        }
        let sound = Sound {
            samples,
            profiles: Vec::new(),
            music: Vec::new(),
            names,
        };
        let make_world = || {
            let mut app = App::new();
            app.add_plugins((
                bevy::prelude::MinimalPlugins,
                bevy::asset::AssetPlugin::default(),
            ))
            .init_asset::<AudioInstance>()
            .init_asset::<bevy_kira_audio::prelude::AudioSource>()
            .insert_resource(AudioChannel::<MainTrack>::default())
            .insert_resource(AudioChannel::<Speech>::default())
            .insert_resource(Sfx::new(&sound))
            .insert_resource(sfx::Listener::default())
            .init_resource::<sfx::Placed>()
            .init_resource::<NamedLine>()
            .insert_resource(Sounding::new(true))
            .init_resource::<Played>()
            .init_resource::<Engaged>()
            .init_resource::<HeroMotions>()
            .init_resource::<Breath>()
            .insert_resource(Time::<()>::default())
            .insert_resource({
                let mut hero = hero::Hero::new(
                    String::new(),
                    [String::new(), String::new(), String::new()],
                    Vec3::ZERO,
                );
                hero.creature = 1;
                hero
            })
            .insert_resource(Voices {
                voices: HashMap::new(),
                waits: HashMap::new(),
                commented: 0.0,
                hostile_idle: HashMap::new(),
                peaceful_idle: HashMap::new(),
                dice: Rng::of(0, 0, 1),
            });
            app.world_mut().spawn((
                Body::standing(),
                GlobalTransform::default(),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 10,
                },
            ));
            app
        };
        let tick = |app: &mut App, ms: u64| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(ms));
            app.world_mut().run_system_cached(flight).unwrap();
            app.world_mut().run_system_cached(breathe).unwrap();
        };
        let played = |app: &App| app.world().resource::<Played>().count();

        // 1. Walking from standstill for 20.1 s (16 ticks = 1.6 s to reach 100 % walk share):
        // no breath at 20.1 s, then starts once 20 s at 100 % pass.
        let mut app = make_world();
        let hero = app
            .world_mut()
            .query_filtered::<Entity, With<Body>>()
            .single(app.world())
            .unwrap();
        *app.world_mut().get_mut::<Body>(hero).unwrap() = Body::moving_with(hero::Gait::Walk);
        for _ in 0..201 {
            tick(&mut app, 100);
        }
        assert_eq!(played(&app), 0);
        for _ in 0..16 {
            tick(&mut app, 100);
        }
        assert_eq!(played(&app), 1);

        // 2. Switching walk -> run at 15 s resets moving clock to 0 (share drops below 100 %).
        let mut app = make_world();
        let hero = app
            .world_mut()
            .query_filtered::<Entity, With<Body>>()
            .single(app.world())
            .unwrap();
        *app.world_mut().get_mut::<Body>(hero).unwrap() = Body::moving_with(hero::Gait::Walk);
        for _ in 0..166 {
            tick(&mut app, 100);
        }
        assert_eq!(played(&app), 0);
        *app.world_mut().get_mut::<Body>(hero).unwrap() = Body::moving_with(hero::Gait::Run);
        for _ in 0..200 {
            tick(&mut app, 100);
        }
        assert_eq!(played(&app), 0);
        for _ in 0..17 {
            tick(&mut app, 100);
        }
        assert_eq!(played(&app), 1);

        // 3. Standing after moving waits 16 ticks for 100 % stand share (silent at 15.1 s).
        let mut app = make_world();
        let hero = app
            .world_mut()
            .query_filtered::<Entity, With<Body>>()
            .single(app.world())
            .unwrap();
        *app.world_mut().get_mut::<Body>(hero).unwrap() = Body::moving_with(hero::Gait::Walk);
        for _ in 0..16 {
            tick(&mut app, 100);
        }
        *app.world_mut().get_mut::<Body>(hero).unwrap() = Body::standing();
        for _ in 0..151 {
            tick(&mut app, 100);
        }
        assert_eq!(played(&app), 0);
        for _ in 0..16 {
            tick(&mut app, 100);
        }
        assert_eq!(played(&app), 1);

        // 4. Non-hero named line leaves an active breath playing; hero named line stops it,
        // clears `rests = 0.0`, and does not block a due breath from starting during speech.
        let mut app = make_world();
        let hero = app
            .world_mut()
            .query_filtered::<Entity, With<Body>>()
            .single(app.world())
            .unwrap();
        // Stand 15.1 s from default 100 % STANDS to trigger a standing breath.
        for _ in 0..151 {
            tick(&mut app, 100);
        }
        assert_eq!(played(&app), 1);
        let breath_handle = app
            .world()
            .resource::<Breath>()
            .playing
            .as_ref()
            .unwrap()
            .0
            .clone();
        assert!(app.world().resource::<Sounding>().sounds(
            &breath_handle,
            app.world().resource::<AudioChannel<MainTrack>>(),
        ));
        // Non-hero speech keeps the active breath playing.
        let npc_speech = Handle::<AudioInstance>::default();
        let dummy_sample = Handle::<bevy_kira_audio::prelude::AudioSource>::default();
        let now = app.world().resource::<Time>().elapsed_secs_f64();
        app.world_mut().resource_mut::<Sounding>().keep::<Speech>(
            &npc_speech,
            &dummy_sample,
            1.0,
            now,
        );
        app.world_mut().resource_mut::<NamedLine>().0 = Some(npc_speech);
        app.world_mut().resource_mut::<NamedLine>().1 = false;
        tick(&mut app, 100);
        assert!(app.world().resource::<Breath>().playing.is_some());
        assert!(app.world().resource::<Sounding>().sounds(
            &breath_handle,
            app.world().resource::<AudioChannel<MainTrack>>(),
        ));
        // Seed a non-zero rest timer, then play a hero named line: stops active breath and
        // explicitly clears `rests = 0.0`.
        app.world_mut().resource_mut::<Breath>().rests = 5.0;
        let hero_speech = app
            .world_mut()
            .resource_mut::<Assets<AudioInstance>>()
            .reserve_handle();
        let now = app.world().resource::<Time>().elapsed_secs_f64();
        app.world_mut().resource_mut::<Sounding>().keep::<Speech>(
            &hero_speech,
            &dummy_sample,
            1.0,
            now,
        );
        app.world_mut().resource_mut::<NamedLine>().0 = Some(hero_speech.clone());
        app.world_mut().resource_mut::<NamedLine>().1 = true;
        tick(&mut app, 100);
        assert!(app.world().resource::<Breath>().playing.is_none());
        assert_eq!(app.world().resource::<Breath>().rests, 0.0);
        assert!(!app.world().resource::<Sounding>().sounds(
            &breath_handle,
            app.world().resource::<AudioChannel<MainTrack>>(),
        ));
        // While hero speech is still active, walking 21.7 s still starts a new breath during
        // speech (no speech block).
        *app.world_mut().get_mut::<Body>(hero).unwrap() = Body::moving_with(hero::Gait::Walk);
        let before = played(&app);
        for _ in 0..217 {
            let now = app.world().resource::<Time>().elapsed_secs_f64();
            app.world_mut().resource_mut::<Sounding>().keep::<Speech>(
                &hero_speech,
                &dummy_sample,
                1.0,
                now,
            );
            tick(&mut app, 100);
        }
        assert!(played(&app) > before);
    }

    #[test]
    fn cast_line_plays_ignoring_id_wait_and_gives_way_to_speaking_first_list() {
        use bevy::asset::AssetApp;
        let mut voices = Voices {
            voices: HashMap::from([(
                53,
                Voice {
                    creature: 53,
                    profiles: vec![2047],
                    rolls: [2, 2, 2, 1],
                    wait: 5.0,
                    casts: vec![11409],
                    faints: Vec::new(),
                },
            )]),
            waits: HashMap::from([(11409, 999.0)]),
            commented: 0.0,
            hostile_idle: HashMap::new(),
            peaceful_idle: HashMap::new(),
            dice: Rng::of(0, 0, 1),
        };
        let sfx = Sfx::new(&opensacred_data::sound::Sound {
            samples: vec![11409],
            profiles: Vec::new(),
            music: Vec::new(),
            names: Vec::new(),
        });
        // Direct lookup picks from `Voice::casts`.
        assert_eq!(
            voices.cast_line(&sfx, 53).map(|(id, _, wait)| (id, wait)),
            Some((11409, 5.0))
        );
        // Through `speak`: ignores the active id wait (999.0 s) at `0x68B811`, yet still gives
        // way while a first-list speaker already speaks (`0x685473`).
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<bevy_kira_audio::prelude::AudioSource>()
        .init_asset::<AudioInstance>()
        .insert_resource(AudioChannel::<MainTrack>::default())
        .insert_resource(AudioChannel::<Speech>::default())
        .init_resource::<Played>()
        .insert_resource(Sounding::new(true))
        .init_resource::<NamedLine>()
        .init_resource::<sfx::Listener>()
        .init_resource::<sfx::Placed>()
        .add_message::<Speak>()
        .add_message::<BattleCry>()
        .add_message::<NotMine>()
        .add_message::<sfx::Play>()
        .insert_resource(sfx)
        .insert_resource(voices)
        .add_systems(Update, speak);
        let caster = app
            .world_mut()
            .spawn((
                GlobalTransform::default(),
                crate::ai::Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (53, 8)),
            ))
            .id();
        app.world_mut().write_message(Speak {
            speaker: caster,
            group: CAST,
        });
        app.update();
        assert_eq!(app.world().resource::<Played>().count(), 1);
        assert!(app.world().get::<Speaking>(caster).is_some());
        // While still speaking (`Speaking` active), a second cast line gives way.
        app.world_mut().write_message(Speak {
            speaker: caster,
            group: CAST,
        });
        app.update();
        assert_eq!(app.world().resource::<Played>().count(), 1);
    }

    #[test]
    fn second_list_idle_rules_gate_followers_language_and_dragons() {
        // 1. Children `702..=705` switch runs on `+0x8C == 1` (`DE`) vs other languages (`0x69F61D`).
        assert_eq!(child_idle_ids(702, false), Some((16000, 14)));
        assert_eq!(child_idle_ids(705, false), Some((16000, 14)));
        assert_eq!(child_idle_ids(702, true), Some((16000, 3)));
        assert_eq!(child_idle_ids(703, true), Some((16018, 7)));
        assert_eq!(child_idle_ids(704, true), Some((16003, 15)));
        assert_eq!(child_idle_ids(705, true), Some((16025, 13)));
        assert_eq!(child_idle_ids(220, true), None);

        // 2. Dragons `52, 74, 88, 100..=103` pick group 1 (`ATTACK`) while attacking/defending
        // and group 0 (`IDLE`) otherwise (`0x678DA0`, `0x678BD0`).
        assert_eq!(second_list_group(52, false), IDLE);
        assert_eq!(second_list_group(52, true), ATTACK);
        assert_eq!(second_list_group(103, true), ATTACK);
        assert_eq!(second_list_group(220, true), IDLE);

        // 3. Flag 2 (`FOLLOWS`) suppresses townsfolk murmurs (13450/13600/16050) and children
        // (16000), while leaving non-murmur second-list runs (e.g. 11710) unaffected.
        let idle_of = |creature, first, count| IdleNoise {
            creature,
            roll: 1,
            sound: IdleSound::Ids { first, count },
            wait: 2.0,
            rate: 0.0,
        };
        let mut voices = Voices {
            voices: HashMap::new(),
            waits: HashMap::new(),
            commented: 0.0,
            hostile_idle: HashMap::new(),
            peaceful_idle: HashMap::from([
                (220, idle_of(220, 13600, 1)),
                (703, idle_of(703, 16000, 14)),
                (225, idle_of(225, 11710, 1)),
            ]),
            dice: Rng::of(0, 0, 3),
        };
        let mut sfx = Sfx::new(&opensacred_data::sound::Sound {
            samples: vec![
                13600, 16000, 16018, 16019, 16020, 16021, 16022, 16023, 16024, 11710,
            ],
            profiles: Vec::new(),
            music: Vec::new(),
            names: Vec::new(),
        });
        // Hired follower (`follows = true`): townsfolk 220 and child 703 stay silent over many
        // ticks, while guard 225 (11710) still rolls.
        assert!((0..2000).all(|_| {
            voices
                .idle_noise(&mut sfx, (220, false, true, false), IDLE)
                .is_none()
        }));
        assert!((0..2000).all(|_| {
            voices
                .idle_noise(&mut sfx, (703, false, true, false), IDLE)
                .is_none()
        }));
        assert!((0..2000).any(|_| {
            voices
                .idle_noise(&mut sfx, (225, false, true, false), IDLE)
                .is_some()
        }));
        // Non-follower child 703 with `german = true` rolls within `16018..=16024`.
        let de = (0..2000)
            .find_map(|_| voices.idle_noise(&mut sfx, (703, false, false, true), IDLE))
            .expect("DE child 703 should roll");
        assert!((16018..=16024).contains(&de.0), "{de:?}");
    }
}
