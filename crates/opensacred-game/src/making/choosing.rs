//! What the hero may make, and with which clips: its arts' actions' clips for what it holds
//! ([`clips`]), a boon's effects ([`boon_of`]), an art's launch type ([`launch`]), its first art
//! ([`first_art`]), and whether it may make an art where it stands ([`may_make`], [`standing`]).

use super::*;

/// The clips of the arts' actions of a hero of type `kind` holding what is of `class`, by the
/// slots of its model, `slots`, and the hit points of the motions, `points` (`npcs::hit_points`).
pub fn clips(
    kind: u32,
    class: u8,
    slots: Option<&Slots>,
    points: &HashMap<String, Vec<f32>>,
) -> Vec<ArtClipName> {
    [
        Style::Attacke,
        Style::Rundum,
        Style::Hardhit,
        Style::Kick,
        Style::Boon,
        Style::Frenzy,
        Style::Bolts,
        Style::Glance,
        Style::Charge,
        Style::Ring,
        Style::Fan,
        Style::Flamer,
        Style::Mortar,
        Style::Cannon,
        Style::Breath,
        Style::Sweep,
        Style::Hurl,
        Style::Cast(154),
        Style::Cast(155),
        Style::Cast(156),
        Style::Cast(157),
        Style::Cast(158),
        Style::Cast(159),
        Style::Cast(160),
        Style::Cast(161),
        Style::Cast(162),
        Style::Cast(163),
        Style::Cast(164),
        // The riders' clips of the spells and, with the slots 169 and 194, of the arts from the
        // saddle (`arts::saddle_clip`, #3134).
        Style::Cast(169),
        Style::Cast(194),
        Style::Cast(197),
        Style::Cast(199),
        Style::Smite,
        Style::Blades,
        Style::Throw,
        Style::Whirl,
        Style::Jump,
        Style::Roar,
        Style::Viper,
        Style::Ward,
        Style::WardSpells,
        Style::Trap,
        Style::Form,
        Style::Panther,
        Style::Changeling,
        Style::Dash,
        Style::Backbreaker,
        Style::Bite,
        Style::Dominate,
        Style::Summon,
        Style::Raise,
        Style::MasterBite,
        Style::Bats,
        Style::Kiss,
    ]
    .into_iter()
    .filter_map(|style| {
        let action = arts::action(kind, style, class)?;
        // The slot's clip, else the executor's explicit fallback (the Dwarf's), else `0x593320`
        // (`174 -> 173`) and `0x4118B0` (`79..=153` stand-in timed by `INVALID_MOTION` record 0).
        let (clip, stand_in) = match action.clip {
            ArtClip::Slot(slot) => {
                let slots = slots?;
                let (name, stand_in) = slots
                    .slot(slot)
                    .map(|name| (name, false))
                    .or_else(|| {
                        action
                            .fallback
                            .and_then(|s| slots.slot(s))
                            .map(|n| (n, false))
                    })
                    .or_else(|| slots.resolve_slot(slot))?;
                (Some(name.to_owned()), stand_in)
            }
            ArtClip::Attack => (None, false),
        };
        let floats = clip
            .as_ref()
            .and_then(|name| {
                let key = if stand_in {
                    crate::motions::LACKING.to_owned()
                } else {
                    name.to_ascii_uppercase()
                };
                points.get(&key)
            })
            .cloned()
            .unwrap_or_default();
        // A kick strikes at its class's point of its clip, not at the clip's hit points, and the
        // backbreaker at its own by what the hero holds.
        let points = if style == Style::Kick {
            arts::kick_point(kind, class).into_iter().collect()
        } else if style == Style::Backbreaker {
            vec![1.0 - arts::backbreaker_lets_go(class)]
        } else {
            arts::hit_points(&floats)
        };
        Some(ArtClipName {
            style,
            clip,
            stand_in,
            points,
            rate: action.rate,
            fixed: action.fixed,
            cast: action.cast,
            halved: class == 8,
            blend: action.blend,
        })
    })
    .collect()
}

/// What a boon of `record` gives at the level in play `level` ([`Style::Boon`] and its kin): the
/// effects of `arts::boon` (1094's time `flight` times as long, set 59's), `ward`, `form` or
/// `glance` (by the factor `glance`), or the Dark Elf's 1044's by the first table's record 47
/// (`arts::soulcatcher`).
pub(super) fn boon_of(
    arts: &HeroArts,
    record: &WeaponArt,
    level: u32,
    (glance, flight): (f64, f32),
) -> Option<arts::Boon> {
    arts::boon(record, level, flight)
        .or_else(|| arts::ward(record, level))
        .or_else(|| arts::form(record, level))
        .or_else(|| arts::glance(record, level, glance))
        .or_else(|| {
            let spell = arts.tables.spells.iter().find(|spell| spell.id == 47)?;
            // Its shown time, its time over the weapon arts' speed (`0x5828E0`).
            let speed = arts.speeds.weapon_arts;
            let time = arts.arts.time_of(record.id, &arts.tables);
            let shown = if speed > 0.0 { time / speed } else { time };
            (record.id == 1044).then(|| arts::soulcatcher(spell, level, shown))
        })
}

/// The launch type of `art`, a weapon art's or a spell's (`0x51D840`): 1 on an enemy, 2 on a
/// friend, 3 on the ground, 4 on the dead, 5 on itself, 0 any.
pub fn launch(arts: &HeroArts, art: u16) -> Option<u8> {
    let weapon = arts.tables.weapon_arts.iter().find(|a| a.id == art);
    weapon.map(|a| a.launch).or_else(|| {
        let spell = arts.tables.spells.iter().find(|s| s.id == art)?;
        u8::try_from(spell.launch).ok()
    })
}

/// The hero's first art whose action is read, which a new game's first art slot holds (#678,
/// `art_slots`).
pub(crate) fn first_art(arts: &HeroArts) -> Option<u16> {
    arts.arts
        .entries
        .iter()
        .find(|e| arts::style(e.art).is_some())
        .map(|e| e.art)
}

/// What the hero wears, its pack, and the class of what it holds (`motions::class`,
/// `0x546F80(0)`), which the launch test asks ([`refused_before_cases`]).
pub type Gear<'a> = (Option<&'a crate::pickup::Pack>, u8);

/// Whether the hero may make `art` now: it holds it, it is ready, its action is read, the launch
/// test's refusals before its cases pass ([`refused_before_cases`], `held` what it wears and
/// the class of what it holds); riding (`riding`, with a bow or a crossbow in hand or not), an
/// art that may be made on horseback alone (`HeroArts::on_horseback`; the others go to the horse,
/// whose trample they start, `trample`). `effects` are the hero's own.
pub fn may_make(
    arts: &HeroArts,
    art: u16,
    (effects, locks, held, riding): (
        Option<&crate::effects::Effects>,
        Option<&crate::effects::Effects>,
        Gear<'_>,
        Option<bool>,
    ),
    standing: Option<(bool, bool)>,
) -> Result<(), String> {
    if arts.arts.get(art).is_none() {
        return Err(format!("the hero holds no art {art}"));
    }
    if !arts.arts.ready(art) {
        return Err(format!("{art} is not ready"));
    }
    if arts::style(art).is_none() {
        return Err(format!("{art}'s action is not read yet"));
    }
    refused_before_cases(arts, art, (effects, locks, held), standing)?;
    if let Some(bow) = riding
        && !arts.on_horseback(art, bow)
    {
        return Err(format!("{art} is not made on horseback"));
    }
    Ok(())
}

/// The launch test's refusals of `art` before its cases (`0x51D840`; docs/re/arts.md, "A step's
/// ends"), which a combo's step asks too: an effect that refuses it on its target or on the hero
/// (`locks`, [`lock_holder`], `arts::refused_while`), the Vampiress's form not the art's
/// (`arts::in_form`), the Daemon's 1094 or her forms where she stands (`standing`, [`standing`];
/// `arts::refused_where`), the cannon that its art wants not worn (`pack`'s slot 14,
/// `arts::wants_cannon`), and the two-handed weapon that it wants not held, the hero holding
/// what is of the class `class` (`motions::class`, `HeroArts::refused_one_handed`). `effects`
/// are the hero's own.
pub fn refused_before_cases(
    arts: &HeroArts,
    art: u16,
    (effects, locks, (pack, class)): (
        Option<&crate::effects::Effects>,
        Option<&crate::effects::Effects>,
        Gear<'_>,
    ),
    standing: Option<(bool, bool)>,
) -> Result<(), String> {
    if locks.is_some_and(|effects| effects.holds_any(arts::refused_while(art))) {
        return Err(format!("{art}'s effects still hold"));
    }
    if !arts::in_form(art, arts.kind) {
        return Err(format!("{art} is not made in this form"));
    }
    // The Daemon's 1094 on a town's cell, her forms where she wades (`0x51D840`, #3895).
    let wading = effects.is_some_and(|effects| effects.holds_any(&[arts::FORM]));
    if standing.is_some_and(|standing| arts::refused_where(art, standing, wading)) {
        return Err(format!("{art} is refused where the hero stands"));
    }
    let cannon = pack
        .and_then(|pack| pack.worn.get(usize::from(arts::CANNON_SLOT)))
        .is_some_and(Option::is_some);
    if arts::wants_cannon(art) && !cannon {
        return Err(format!("{art} wants a cannon worn"));
    }
    if arts.refused_one_handed(art, class) {
        return Err(format!("{art} wants a two-handed weapon held"));
    }
    Ok(())
}

/// The effects whose keys refuse `art` of the launch type `launch` ([`may_make`]): those of its
/// target, `target`'s where it is another creature and `arts::locked_on_target` holds, else the
/// hero's own, `own` (`0x51D840` at `0x51DA76`).
pub fn lock_holder<'a>(
    (art, launch): (u16, Option<u8>),
    own: Option<&'a crate::effects::Effects>,
    target: Option<Option<&'a crate::effects::Effects>>,
) -> Option<&'a crate::effects::Effects> {
    match target {
        Some(effects) if launch.is_some_and(|launch| arts::locked_on_target(art, launch)) => {
            effects
        }
        _ => own,
    }
}

/// Where the hero at `at` on the level `level` stands for the order's test of its arts
/// ([`may_make`], `0x51D840`): whether its cell is a building's footprint, the ground's bit 0
/// (`0x635240`), which the inside layers' cells have not; and whether it may be walked on
/// (`0x636890`).
pub fn standing(
    heights: &crate::terrain::Heights,
    at: Vec3,
    level: crate::terrain::Level,
) -> (bool, bool) {
    let cell = crate::paths::cell_of(at.x, at.z);
    let town = level.is_none()
        && heights
            .flags(cell)
            .is_some_and(|flags| flags & crate::buildings::BUILDING_CELL != 0);
    (town, heights.walkable_on(cell, level))
}
