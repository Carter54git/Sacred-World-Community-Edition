//! The sounds of the hero's spells and combat arts (#1172, #1174; docs/re/sound.md, "Spells and
//! arts"): a spell's cast as its clip starts (`0x51E110`) and its act as it acts (`0x522480`,
//! `spells::Acts`); an art's own cry as it starts (the event `(5, 1)` of `0x4FD0F0`), after
//! some of which its battle cry is sure ([`battle_cry`], `voices`); and its executor's sound as
//! it starts (the executors' cases, `0x506770`, `0x50E6C0`, `0x514790`). Each plays at the caster
//! or the maker, the healing's cast at its target and an art's own cry in the middle, not placed
//! (#3938), at the volume 1 and a rate's factor of 0.5, the sample's own rate.
//!
//! The sounds of the objects that an art makes as it starts and at its point are here too
//! ([`objects`]); the spells' and arts' objects' other sounds, their flights, impacts and loops,
//! are #1173's.

use bevy::prelude::*;

use crate::frame::Unpaused;
use crate::making::{Making, Playing};
use crate::sfx::{Of, Play, Roll};
use crate::spells::Acts;
use opensacred_rules::arts::{self, Style};

/// The healing, whose cast sounds at its target.
const HEALING: u16 = 7;
/// The Gladiator's creature type, whose hand of god sounds its own (`0x4FD0F0`).
const GLADIATOR: u32 = 2;

/// The sounds of the cast of the spell `spell` (`0x51E110`, the jump table `0x521C34`).
pub fn cast(spell: u16) -> &'static [u32] {
    match spell {
        1 => &[2023],
        2 => &[2013],
        4 => &[2012],
        5 => &[2000],
        HEALING => &[2086],
        11 => &[2018],
        13 => &[2034],
        15 => &[2030],
        17 => &[2035],
        18 => &[2038],
        19 => &[2033],
        20 => &[2037],
        21 => &[2032],
        22 => &[2039],
        23 => &[2005],
        24 => &[2003],
        25 => &[2014],
        26 => &[2007],
        29 => &[2015],
        30 => &[2021],
        31 => &[2051],
        33 => &[2043],
        // The changeling's `HELF_VERWANDLUNG_CAST` plays at its ring (`changeling_rings`).
        36 | 37 | 40 => &[2059],
        41 => &[2065],
        60 => &[2118],
        61 => &[2125],
        66 => &[2121],
        62..=65 | 67 => &[2122],
        _ => &[],
    }
}

/// The sounds of the act of the spell `spell` (`0x522480`, the jump table `0x52947C`).
pub fn act(spell: u16) -> &'static [u32] {
    match spell {
        8 | 13 => &[2041],
        16 => &[2029],
        33 => &[2011],
        34 => &[2026],
        35 => &[2052],
        39 | 40 => &[2061],
        42 => &[2060],
        50 => &[2084],
        55 => &[2106],
        57 => &[2112],
        58 => &[2108],
        59 => &[2109],
        67 => &[2117],
        71 => &[2095, 2064],
        _ => &[],
    }
}

/// The rate factor of the act sound of the spell `spell` (`0x522480`): spell 50 (`VAMP_SPRUNG_HIT`,
/// 2084) plays at `0.49 + 0.02·u` (`0x527751`–`0x527788`), every other spell at fixed `0.5`.
pub fn act_rate(spell: u16) -> (f32, Roll) {
    if spell == 50 {
        (0.49, Roll::Share(0.02))
    } else {
        (0.5, Roll::None)
    }
}

/// The own cry of the art `art` as it starts, one of the sounds at even odds (`0x6828E0`, posted
/// by `0x4FD0F0` at `0x4FD87A`, `0x4FDE34`, `0x4FE630`): the jump into the pack, the neck
/// breakers, the hand of god for a maker of the type `maker` 2, the Gladiator, and the aura for
/// another, the hurled weapon, and the auras; after a walk to the art's distance by the maker's
/// own type too, where the original's post finds an unused record of the type 0 (#3947;
/// docs/decisions/sound.md, "Battle cry after a walk to the art's distance").
pub fn own_cry(art: u16, maker: u32) -> &'static [u32] {
    match art {
        1003 => &[2098],
        1009..=1011 => &[2099, 2100],
        1012 if maker == GLADIATOR => &[2102],
        1012 | 1014..=1016 => &[2101],
        1013 => &[2103, 2104],
        _ => &[],
    }
}

/// How the start of an art takes its maker's battle cry (`0x6828E0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cry {
    /// Surely, after the art's own cry.
    Sure,
    /// By its maker's roll (`voices`).
    Rolled,
}

/// The battle cry that the start of the art `art` by a maker of the type `maker` takes
/// (docs/re/sound.md, "The battle cry"): surely after the own cries of the jump into the pack,
/// the neck breakers and the hurled weapon; none after the Gladiator's hand of god, whose own cry
/// ends the handler's case; else by the roll, the auras' too. After a walk to the art's distance
/// as at its order, where the original's post finds an unused record of the type 0 and plays
/// none (#3947; docs/decisions/sound.md, "Battle cry after a walk to the art's distance").
pub fn battle_cry(art: u16, maker: u32) -> Option<Cry> {
    match art {
        1003 | 1009..=1011 | 1013 => Some(Cry::Sure),
        1012 if maker == GLADIATOR => None,
        _ => Some(Cry::Rolled),
    }
}

/// The sounds of the executor of the art `art` as it starts: the Vampiress's vampirism, wolves'
/// call, turbo boost, blood bite, leap and short casts, and the Dwarf's might. The Dark Elf's
/// panther's leap (1043) plays its turbo boost for the flowers' leap alone (186 and 333,
/// `0x507DC9`; #2230), the hero's none; the Daemon's 1103 plays `DEMON_CAST` at its act
/// ([`objects`]).
pub fn executor(art: u16) -> &'static [u32] {
    match art {
        1028 | 1029 => &[2081],
        1022 => &[2079],
        1026 | 1027 => &[2080],
        1030 => &[2076],
        1032 => &[2083],
        1034 | 1035 => &[2078],
        1084 => &[2107],
        _ => &[],
    }
}

/// The sounds of the objects that the art `art` makes as it starts and at its point, each
/// playing once as it starts: the Seraphim's 844 (`sera_sm_cast`) by its variant, the art
/// (`0x790CE0`; seen: 1018 and 1019), 1018's one as it starts (`0x506077`), `HELF_CAST_LANG`
/// (`0x790F5D`), and 1019's two at its point (`0x504B96`, `0x504C4F`), `SERA_CAST` each
/// (`0x790EAF`); the Dwarf's war cry's 1023 (`kriegsschrei`) as 1089 starts on foot
/// (`0x518ADC`), `DWARF_KRIEGSSCHREI` (`0x7B856A`); the Dark Elf's 865 (`dark_sm_cast`) as his
/// testosterone and adrenaline start (`0x50A5E1`), `DELF_CAST` by those two variants
/// (`0x794418`), his own Rundum, Hardhit and Attacke making it silent; and the Daemon's 1103 at
/// its act (`0x51B233`), `DEMON_CAST` once at its object.
pub fn objects(art: u16) -> (&'static [u32], &'static [u32]) {
    match art {
        1018 => (&[2065], &[]),
        1019 => (&[], &[2071, 2071]),
        1047 | 1048 => (&[2066], &[]),
        1089 => (&[2105], &[]),
        1103 => (&[], &[2122]),
        _ => (&[], &[]),
    }
}

/// A sound of an art's or a spell's at `at`.
fn play(sounds: &mut MessageWriter<Play>, id: u32, at: Entity) {
    sounds.write(Play {
        sound: Of::Id(id),
        at: Some(at),
        rate: (0.5, Roll::None),
    });
}

/// The sounds of the arts and the spells that the hero starts: a spell's cast, an art's own cry,
/// one of its sounds at even odds, its executor's, and those of the objects it makes as it starts
/// ([`objects`]).
fn starts(
    started: Query<(Entity, &Making, &Playing), Added<Playing>>,
    hero: Option<Res<crate::hero::Hero>>,
    mut sfx: ResMut<crate::sfx::Sfx>,
    mut sounds: MessageWriter<Play>,
) {
    let maker = hero.map_or(0, |hero| hero.creature);
    for (entity, making, playing) in &started {
        if matches!(arts::style(making.art), Some(Style::Cast(_))) {
            let at = if making.art == HEALING {
                playing.target()
            } else {
                entity
            };
            for &id in cast(making.art) {
                play(&mut sounds, id, at);
            }
            continue;
        }
        let cries = own_cry(making.art, maker);
        let pick = sfx.dice.below(u32::try_from(cries.len()).unwrap_or(1));
        // In the middle, not placed (`0x6828E0`'s `playSFX` of the placing flag 0).
        if let Some(&id) = usize::try_from(pick).ok().and_then(|pick| cries.get(pick)) {
            sounds.write(Play {
                sound: Of::Id(id),
                at: None,
                rate: (0.5, Roll::None),
            });
        }
        for &id in executor(making.art).iter().chain(objects(making.art).0) {
            play(&mut sounds, id, entity);
        }
    }
}

/// The sounds of the spells as they act, at their casters.
fn acts(mut acts: MessageReader<Acts>, mut sounds: MessageWriter<Play>) {
    for act in acts.read() {
        let rate = act_rate(act.spell);
        for &id in self::act(act.spell) {
            sounds.write(Play {
                sound: Of::Id(id),
                at: Some(act.caster),
                rate,
            });
        }
    }
}

/// The sounds of the hero's spells and combat arts.
pub struct ArtSoundsPlugin;

impl Plugin for ArtSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (starts, acts).in_set(Unpaused));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spell_sounds_its_cast_and_its_act() {
        assert_eq!(cast(5), [2000]);
        assert_eq!(cast(36), [2059]);
        assert_eq!(cast(64), [2122]);
        assert!(cast(3).is_empty());
        assert_eq!(act(13), [2041]);
        assert_eq!(act(71), [2095, 2064]);
        assert!(act(5).is_empty());
        assert_eq!(act_rate(50), (0.49, Roll::Share(0.02)));
        assert_eq!(act_rate(13), (0.5, Roll::None));

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Acts>()
            .add_message::<Play>()
            .add_systems(Update, acts);
        let caster = app.world_mut().spawn_empty().id();
        app.world_mut().write_message(Acts {
            caster,
            spell: 50,
            level: 1,
            target: caster,
            point: Vec3::ZERO,
        });
        app.update();
        let played: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<Play>>()
            .drain()
            .collect();
        assert_eq!(played.len(), 1);
        assert_eq!(played[0].sound, Of::Id(2084));
        assert_eq!(played[0].at, Some(caster));
        assert_eq!(played[0].rate, (0.49, Roll::Share(0.02)));
    }

    #[test]
    fn an_art_cries_by_its_maker_and_then_surely() {
        assert_eq!(own_cry(1012, GLADIATOR), [2102]);
        assert_eq!(own_cry(1012, 1), [2101]);
        assert_eq!(own_cry(1010, 1), [2099, 2100]);
        assert_eq!(battle_cry(1003, 5), Some(Cry::Sure));
        assert_eq!(battle_cry(1013, GLADIATOR), Some(Cry::Sure));
        assert_eq!(battle_cry(1012, GLADIATOR), None);
        assert_eq!(battle_cry(1012, 1), Some(Cry::Rolled));
        assert_eq!(battle_cry(1015, GLADIATOR), Some(Cry::Rolled));
        assert_eq!(battle_cry(1071, 9), Some(Cry::Rolled));
        assert!(executor(1103).is_empty());
        assert_eq!(objects(1103), (&[][..], &[2122][..]));
        // The hero's panther's leap sounds no turbo boost (#2230).
        assert!(executor(1043).is_empty());
        assert_eq!(executor(1028), [2081]);
        assert_eq!(objects(1018), (&[2065][..], &[][..]));
        assert_eq!(objects(1019).1, [2071, 2071]);
        assert_eq!(objects(1089).0, [2105]);
    }
}
