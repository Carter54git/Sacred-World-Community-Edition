//! The Dark Elf's arts (docs/re/arts.md, "The Dark Elf's"): the souls of his soulcatcher
//! ([`soulcatcher`], [`soul_heals`]), his traps and their objects ([`trap_spell`],
//! [`confusion_seconds`], [`fog_takes`]), the panther ([`panther_point`]), his wards ([`ward`]) and
//! the viper ([`viper`]).

use super::*;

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
/// `0x76AA40`): at once the effect [`crate::spells::BORNE`] for the first table's record 47's
/// value 0 at
/// the level `level`, `39 + L` at most 90 taken whole (`spell`), keyed by 1044; and the effect
/// `0x22` keyed by 1044 for 0.8 of his shown time of the art, `shown`, its time over his weapon
/// arts' speed (`0x539E70` given no seconds, `0x5828E0`; docs/re/arts.md, "The first table: the spells",
/// #3439), by which the art is refused while it holds; and its clip plays on to its end, the
/// action's ending flag set (`0x507E94`).
pub fn soulcatcher(spell: &Spell, level: u32, shown: f32) -> Boon {
    let seconds = crate::spells::value(spell, 0, level);
    let effect = Effect {
        id: crate::spells::BORNE,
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
