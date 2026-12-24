//! The lines of a combat art's tooltip (#1694; docs/re/arts.md, "The art's tooltip"), as the
//! bar's art slot asks for them (`0x5893B0` with the flags 0): its name in the hero's class's
//! colour (grey where the hero does not hold it, which colours the rest grey too), a red line
//! where it may not be made on horseback or wants a bow or a two-handed weapon, its short
//! description, its level, its regeneration time over the hero's speed, then its own lines by its
//! id, of its records' values at its level.
//!
//! The spells page asks for them with the flags 1 (#1696): a held art's lines end with the next
//! level's line and its block, its time the entry's scaled by the record's growth.
//!
//! The statistics window's line of the selected art's damage takes its ends from the same values
//! (`window_damage`, #1545).
//!
//! The times of the arts with a bow in hand (docs/decisions/arts.md, "Bow arts' tooltips tell the
//! times they start"), the difficulty's scaling of the levels of 66,
//! 1003 and 1091 (docs/decisions/arts.md, "Arts' tooltips' numbers from their code"), the stats'
//! flag `0x400000` of 1022 and 1023 (docs/decisions/arts.md, "Vampiress's form's time with set 42
//! told as applied") and 1011's value (docs/decisions/interface.md, "Art tooltip's 1011 value
//! whole") depart by their rows.

use opensacred_data::tables::{Arts as Tables, Spell, WeaponArt};
use opensacred_rules::arts::{self, Arts, Speeds};
use opensacred_rules::fight::{self, KINDS};

use super::{Line, Piece, WHITE};

/// The metres a unit of the world's distance tells, as the float `0x890E10` (docs/re/arts.md, "The
/// art's tooltip").
const UNIT_METRES: f32 = 0.02;
/// The block's chance's own value a level of the art, and its base, which the hero's level is
/// added to as well (`0x890754`, `0x890CB4`).
const BLOCK_PER_LEVEL: f64 = 5.0;
const BLOCK_BASE: f64 = 9.0;

/// The colours: the restriction's red, the level line's, the grey of an art not held, and the
/// damage's kinds' (fire, magic, poison; the physical in the line's own).
const RED: u32 = 0xFFFF_0000;
const LEVEL: u32 = 0xFFFF_FF80;
const GREY: u32 = 0xFFAF_AFAF;
const DAMAGE_COLOURS: [u32; 3] = [0xFFFF_5A09, 0xFF09_77FF, 0xFF09_FF15];

/// The art id whose record the tooltip shows for `art` (`0x5893B0`, `0x6A6550`): with a ranged
/// weapon in hand (`ranged`), a class's `Rundum` (and the Daemon's 1090) becomes
/// [`arts::BOW_RUNDUM`] and a class's `Hardhit` (and the Daemon's 1091) becomes
/// [`arts::BOW_HARDHIT`].
fn shown_id(art: u16, ranged: bool) -> u16 {
    if ranged && (arts::bow_rundum(art) || art == 1090) {
        arts::BOW_RUNDUM
    } else if ranged && (arts::bow_hardhit(art) || art == 1091) {
        arts::BOW_HARDHIT
    } else {
        art
    }
}

/// The hero that the tooltip weighs the art for: its creature type, its level, its arts, their
/// speeds, its damages' multipliers (the stats' `+0x96` and `+0xA6`) and its spells' (`+0x96`
/// and `+0xB6`), its attributes and skills, whether it holds a ranged weapon, whether the day
/// shows, and the fight's rules.
pub(crate) struct Hero<'a> {
    pub kind: u32,
    pub level: u32,
    pub arts: &'a Arts,
    pub speeds: Speeds,
    pub multipliers: [f32; KINDS],
    pub spells: [f32; KINDS],
    pub attributes: [f32; 6],
    /// The points spent on each attribute, which `attributes` hold already and which the traps'
    /// and 1013's factors add again (the stats' bytes `+0x1C`…).
    pub spent: [u8; 6],
    pub skills: &'a [(u8, u32)],
    pub ranged: bool,
    pub day: bool,
    pub rules: &'a opensacred_rules::fight::Rules,
    /// Whether its weapon arts' strikes are halved, the hero holding two weapons (its arts'
    /// clips' `halved`, `0x4EA3F0`).
    pub halved: bool,
    /// The damages that its hurled blades and its hurled weapon take.
    pub thrown: Thrown,
    /// How many times as long its sets make the Vampiress's night form and the Daemon's 1094
    /// last (`opensacred_rules::set_bonuses::Stats::night_form_times` and `flight_times`, #3136).
    pub night_times: f32,
    pub flight_times: f32,
}

/// The damages, each kind's least and most, that the hero's hurled blades 1054 and hurled
/// weapon 1013 take (#3115): its strike's (`fight::Combat::damage`), none without a weapon in
/// hand, and the item's own and its slots' that it would hurl (`sets::WeaponSets::hurled`,
/// `opensacred_rules::fight::ItemValues::hurled_damage`), none without one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Thrown {
    pub strike: Option<[[f32; 2]; KINDS]>,
    pub hurled: Option<[[f32; 2]; KINDS]>,
}

impl Hero<'_> {
    /// The level of its skill `skill`, 0 without it.
    fn skill(&self, skill: u8) -> u32 {
        self.skills
            .iter()
            .find(|&&(id, _)| id == skill)
            .map_or(0, |&(_, level)| level)
    }

    /// The curve of its skill `skill` at its level, 0 without it.
    fn curve(&self, skill: u8) -> f64 {
        match self.skill(skill) {
            0 => 0.0,
            level => f64::from(self.rules.lore_curve(skill, level).unwrap_or(0.0)),
        }
    }
}

/// The game's texts by name, and by their ids.
pub(crate) struct Words<'a> {
    pub text: &'a dyn Fn(&str) -> Option<String>,
    pub id: &'a dyn Fn(u32) -> Option<String>,
}

impl Words<'_> {
    fn of(&self, name: &str) -> String {
        (self.text)(name).unwrap_or_default()
    }

    /// The text of the number `number`.
    fn n(&self, number: u32) -> String {
        self.of(&number.to_string())
    }
}

/// `x` truncated toward zero, as the runtime's `_ftol`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a shown value, well within an i64, truncated as the original's _ftol"
)]
fn ftol(x: f64) -> i64 {
    x.trunc() as i64
}

/// `x` as a float, a shown value well within its precision.
#[expect(clippy::cast_precision_loss, reason = "a shown value, far below 2^52")]
fn float(x: i64) -> f64 {
    x as f64
}

/// A record's word `base + step·level` as its 16 bits hold it, signed.
fn word([base, step]: [u16; 2], level: u32) -> i64 {
    let raw = u32::from(step)
        .wrapping_mul(level)
        .wrapping_add(u32::from(base));
    i64::from(i16::from_le_bytes(
        u16::try_from(raw & 0xFFFF).unwrap_or(0).to_le_bytes(),
    ))
}

/// What the lines take of an art at its level.
struct Values<'a> {
    level: u32,
    hero: &'a Hero<'a>,
    spell: Option<&'a Spell>,
    weapon: Option<&'a WeaponArt>,
}

impl Values<'_> {
    fn l(&self) -> f64 {
        f64::from(self.level)
    }

    /// The effect `k` (`e_k`).
    fn e(&self, k: usize) -> i64 {
        self.spell.map_or(0, |s| word(s.effects[k], self.level))
    }

    /// The value `j` held at its cap (`v_j`, [`opensacred_rules::spells::value`]).
    fn v(&self, j: usize) -> i64 {
        self.spell.map_or(0, |s| {
            i64::from(opensacred_rules::spells::value(s, j, self.level))
        })
    }

    /// The raw value `a` over the raw value `b`, held at `a`'s cap, `a` alone where `b` is 0, as
    /// the cast counts the objects it makes (`0x4D26E0`, `opensacred_rules::spells::ratio`).
    fn r(&self, a: usize, b: usize) -> i64 {
        self.spell.map_or(0, |s| {
            i64::from(opensacred_rules::spells::ratio(s, a, b, self.level))
        })
    }

    /// The four damages dealt by the spell (`opensacred_rules::arts::bolt_damages`, held at
    /// 65,534 as the spell's hit deals them, where `0x5893B0` wraps each `D_k` at 16 bits;
    /// docs/decisions/arts.md, "Arts' tooltips' numbers from their code"), `weapon` the stats'
    /// damage multipliers rather than the spells'.
    fn damages(&self, weapon: bool) -> [i64; KINDS] {
        let Some(spell) = self.spell else {
            return [0; KINDS];
        };
        let multipliers = if weapon {
            self.hero.multipliers
        } else {
            self.hero.spells
        };
        let level = i32::try_from(self.level).unwrap_or(i32::MAX);
        arts::bolt_damages(spell, level, multipliers).map(|d| ftol(f64::from(d)))
    }

    /// The weapon art's values by the level: `W50`, `W58` (floats), `W60`, `W68` (whole).
    fn w50(&self) -> f64 {
        self.weapon.map_or(0.0, |w| {
            self.l() * f64::from(w.factor[1]) + f64::from(w.factor[0])
        })
    }

    /// The factor that the art's strike carries (`opensacred_rules::arts::strike_factor`): its
    /// `W50`, 1003's `W58`, halved where the hero holds two weapons but 1013's, where the
    /// original's lines take `W50` whole (docs/decisions/arts.md, "Arts' tooltips tell every
    /// effect").
    fn strike(&self) -> f64 {
        self.weapon.map_or(0.0, |w| {
            f64::from(arts::strike_factor(
                self.hero.kind,
                w,
                self.level,
                self.hero.halved,
            ))
        })
    }

    /// The ends of the damages `damages` times `times` and the strike's factor, each kind's
    /// summed and a half added (`0x958458`'s `%d - %d`), 0 - 0 without them.
    fn thrown_ends(&self, damages: Option<[[f32; 2]; KINDS]>, times: f64) -> [i64; 2] {
        let Some(damages) = damages else {
            return [0, 0];
        };
        let factor = times * self.strike();
        [0, 1].map(|end| {
            let sum: f64 = damages.iter().map(|kind| f64::from(kind[end])).sum();
            ftol(sum * factor + 0.5)
        })
    }

    /// The glance factor of the hero's hurled weapon, `1 + c(s₂)/100 + (a0 + e0)/BalanceGeschick`,
    /// as `hurled` takes it (`0x56ACD0`, #3135).
    fn glance(&self) -> f64 {
        let hero = self.hero;
        hero.rules
            .glance_factor(hero.skills, hero.attributes[0] + f32::from(hero.spent[0]))
    }

    fn w58(&self) -> f64 {
        self.weapon.map_or(0.0, |w| {
            self.l() * f64::from(w.value_58[1]) + f64::from(w.value_58[0])
        })
    }

    fn w60(&self) -> i64 {
        self.weapon.map_or(0, |w| {
            i64::from(w.value_60[1]) * i64::from(self.level) + i64::from(w.value_60[0])
        })
    }

    fn w68(&self) -> i64 {
        self.weapon.map_or(0, |w| {
            i64::from(w.value_68[1]) * i64::from(self.level) + i64::from(w.value_68[0])
        })
    }

    /// The attack's bonus in per cent, of the factor that the strike takes
    /// (`opensacred_rules::fight::art_attack_factor`), where the original's
    /// `⌊(0.125·L + 1.3f)·100 − 100⌋` takes the float 1.3 a little short and truncates, one
    /// short of the strike's at the level 0 (docs/decisions/arts.md, "Arts' tooltips' numbers
    /// from their code").
    fn attack(&self) -> i64 {
        per_cent(opensacred_rules::fight::art_attack_factor(self.level))
    }

    /// The chance to block of the level `⌊100·min(1, n(5L + 9)/(H + 9 + n(5L + 9)))⌋`.
    fn block(&self, n: f64) -> i64 {
        let own = n * BLOCK_PER_LEVEL.mul_add(self.l(), BLOCK_BASE);
        let chance = (own / (f64::from(self.hero.level) + BLOCK_BASE + own)).min(1.0);
        ftol(100.0 * chance)
    }

    /// The kicks' reach's factor ([`arts::kick_ratio`]).
    fn kick(&self) -> f64 {
        arts::kick_ratio(self.level, self.hero.level)
    }

    /// The trap's factor `1 + 0.01f·(c₂ + c₂₆) + (e2 + a2)/BalanceGeschick`, as its strikes take
    /// it (`opensacred_rules::fight::Rules::trap_factor`, `0x589737`).
    fn trap(&self) -> f64 {
        f64::from(self.hero.rules.trap_factor(
            self.hero.skills,
            (self.hero.attributes[2], self.hero.spent[2]),
        ))
    }

    /// The Dwarf's guns' factor `1 + a2/BalanceGeschick + 0.01·c₂` (`0x4D21C0`), as his guns
    /// take it (`opensacred_rules::fight::Rules::glance_factor`), 1 of another.
    fn gun(&self) -> f64 {
        if self.hero.kind == 8 {
            self.hero
                .rules
                .glance_factor(self.hero.skills, self.hero.attributes[2])
        } else {
            1.0
        }
    }

    /// The Daemon's multiplier of the kind `kind` that her arts of the second table take, 1.0
    /// for another caster (`0x4D2250`…).
    fn daemon(&self, kind: usize) -> f32 {
        if self.hero.kind == 9 {
            self.hero.multipliers[kind]
        } else {
            1.0
        }
    }
}

/// The characters of a line of the tooltip's text after which its first space breaks it (the
/// style's bit `0x80`, `0x6E69F0`).
const WRAP: usize = 46;
/// The characters of a colour's code before a line's text (`\c` or `\d` and eight digits), which
/// the wrap counts.
const CODE: usize = 10;

/// `text` broken as the tooltip's window breaks a line of its style's bit `0x80`: at the first
/// space from its 46th character on, the space left out, `code` characters of a colour's code
/// counted before it.
fn wrap(text: &str, code: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut count = code;
    for c in text.chars() {
        if c == ' ' && count >= WRAP {
            lines.push(std::mem::take(&mut line));
            count = 0;
            continue;
        }
        line.push(c);
        count += 1;
    }
    lines.push(line);
    lines
}

/// The lines of `text` in `colour` as the window breaks them, after a code of `code` characters.
pub(super) fn wrapped(text: &str, code: usize, colour: u32) -> impl Iterator<Item = Line> {
    wrap(text, code)
        .into_iter()
        .map(move |line| Line::of(line, colour))
}

/// The per cent that the factor `x` adds, `100·x − 100` rounded to the nearest, where the
/// original's `P` adds 0.5 and truncates toward zero, a negative factor's one point short: −19
/// for the 0.80000001 of 1071 (#1741; docs/decisions/arts.md, "Arts' tooltips' numbers from
/// their code").
fn per_cent(x: f64) -> i64 {
    ftol((100.0 * x - 100.0).round())
}

/// The damage's line (`DMG`): `label: total = physical+fire+magic+poison`, the fire, magic and
/// poison parts in their colours and each `+` after them white.
fn damage_line(label: String, total: i64, parts: [i64; KINDS], colour: u32) -> Line {
    let mut pieces = vec![Piece::Text(
        format!("{label}: {total} = {}+", parts[0]),
        colour,
    )];
    for (k, (&part, &tint)) in parts[1..].iter().zip(&DAMAGE_COLOURS).enumerate() {
        pieces.push(Piece::Text(part.to_string(), tint));
        if k < 2 {
            pieces.push(Piece::Text("+".into(), WHITE));
        }
    }
    Line(pieces)
}

/// The tooltip's lines of the art `art` for `hero`, and with `next` (the spells page's flags 1)
/// a held art's next level; none for no art or a combo's.
pub(crate) fn lines(
    art: u16,
    hero: &Hero,
    tables: &Tables,
    words: &Words,
    next: bool,
) -> Vec<Line> {
    if art == 0 || (0x200..=0x204).contains(&art) {
        return Vec::new();
    }
    // The level in play, 0 where the hero holds none (`0x580A10`).
    let (base_level, bonus) = hero
        .arts
        .entries
        .iter()
        .find(|entry| entry.art == art)
        .map_or((0, 0), |entry| {
            (u32::from(entry.level), u32::from(entry.bonus))
        });
    let held = base_level + bonus;
    let id = shown_id(art, hero.ranged);
    let spell = tables.spells.iter().find(|s| s.id == id);
    let weapon = tables.weapon_arts.iter().find(|w| w.id == id);
    let (name, description) = spell
        .map(|s| (s.name, s.short_description))
        .or_else(|| weapon.map(|w| (w.name, w.short_description)))
        .unwrap_or((0, 0));
    let cast = weapon
        .and_then(|_| arts::cast_spell(id))
        .and_then(|spell| tables.spells.iter().find(|s| s.id == spell));
    let spell = cast.or(spell);
    let base = if held == 0 { GREY } else { WHITE };
    let name_colour = if held == 0 {
        GREY
    } else {
        crate::game::class_colour(hero.kind)
    };
    // Each line as the window breaks it, those after a colour's code counting it.
    let mut lines: Vec<Line> =
        wrapped(&(words.id)(name).unwrap_or_default(), CODE, name_colour).collect();
    if let Some(key) = restriction(spell.map(|s| s.flags), weapon.map(|w| w.flags)) {
        lines.extend(wrapped(&words.of(key), CODE, RED));
    }
    lines.push(Line::default());
    let description = (words.id)(description).unwrap_or_default();
    for line in description.split(['\n']).flat_map(|line| line.split("<n>")) {
        lines.extend(wrapped(line, 0, base));
    }
    lines.push(Line::default());
    if held == 0 {
        lines.extend(wrapped(&format!("{}: 1", words.n(1072)), 0, base));
    } else {
        let level = format!("{} {}: {held}", words.n(1109), words.n(1070));
        lines.extend(wrapped(&level, CODE, LEVEL));
    }
    // The regeneration time of the level its block shows, and of the next where the spells page
    // shows it.
    let (time, next_time) = arts::told_times(
        tables,
        (art, id),
        ((base_level, bonus), next),
        |timed| {
            hero.arts
                .entries
                .iter()
                .find(|entry| entry.art == timed)
                .map(|entry| entry.time)
        },
        hero.speeds,
    );
    // The block of the level `level`, its time `time`.
    let block = |level: u32, time: f64| {
        let values = Values {
            level,
            hero,
            spell,
            weapon,
        };
        // An art of no case of its own shows its regeneration alone, which it has, where the
        // original's shows nothing (docs/decisions/arts.md, "Arts' tooltips tell every effect").
        let own = own_lines(id, &values, words, base).unwrap_or_default();
        let mut block = vec![Line::of(format!("{}: {time:.1}s", words.n(1107)), base)];
        block.extend(own);
        // A line of one colour broken as the window breaks it; the damage's of several colours
        // has no space after its 46th character.
        block
            .into_iter()
            .flat_map(|line| match line.0.as_slice() {
                [Piece::Text(text, colour)] => wrapped(text, 0, *colour).collect(),
                _ => vec![line],
            })
            .collect::<Vec<_>>()
    };
    lines.extend(block(held.max(1), time));
    // The spells page's next level of a held art (the flags 1): its line, then its block.
    if let Some(next_time) = next_time {
        lines.push(Line::default());
        lines.push(Line::of(
            format!("{}:", words.of("UI_TT_NEXTLEARNEDLEVEL")),
            LEVEL,
        ));
        lines.extend(block(held + 1, next_time));
    }
    // On the spells page a not-held art uses style `0x8B | 0x4000`, whose font flag `0x10`
    // ignores `\c` and `\w` and keeps `\d`'s grey throughout (docs/re/arts.md, "The spells page";
    // docs/re/interface.md, "The tooltip").
    if next && held == 0 {
        for line in &mut lines {
            for piece in &mut line.0 {
                match piece {
                    Piece::Text(_, colour) | Piece::Image(_, colour) => *colour = GREY,
                }
            }
        }
    }
    lines
}

/// The statistics window's damage of the art `art` (`0x6A6550`, docs/re/character.md, "The
/// hovered lines and their panels"): each kind's least and most at the hero's level of it, a
/// spell's of its record's effects times its multipliers (the traps' times their factor), a
/// weapon art's of the weapon's damages `weapon` (1013's and 1054's of `hero.thrown`, or of its
/// own values) times its factor by the art, each end `f·d + 0.5`; none where the hero holds no
/// such art or neither record is found.
pub(crate) fn window_damage(
    art: u16,
    hero: &Hero,
    tables: &Tables,
    weapon: [[f32; 2]; KINDS],
) -> Option<[[f64; 2]; KINDS]> {
    let (base_level, bonus) = hero
        .arts
        .entries
        .iter()
        .find(|entry| entry.art == art)
        .map_or((0, 0), |entry| {
            (u32::from(entry.level), u32::from(entry.bonus))
        });
    let held = base_level + bonus;
    if held == 0 {
        return None;
    }
    let id = shown_id(art, hero.ranged);
    let weapon_art = tables.weapon_arts.iter().find(|w| w.id == id);
    let cast = weapon_art
        .and_then(|_| arts::cast_spell(id))
        .and_then(|spell| tables.spells.iter().find(|s| s.id == spell));
    let spell = cast.or_else(|| tables.spells.iter().find(|s| s.id == id));
    let values = Values {
        level: held,
        hero,
        spell,
        weapon: weapon_art,
    };
    // A spell's: its damages, the mines' and 1018's by the weapon's multipliers, the traps' times
    // their factor, both ends alike, with no half added.
    if spell.is_some() {
        let mut damages = values.damages(id == 56 || id == 1018);
        if matches!(id, 1049 | 1050 | 1052) {
            let factor = values.trap();
            damages = damages.map(|d| ftol(float(d) * factor));
        }
        return Some(damages.map(|d| [float(d), float(d)]));
    }
    let weapon_art = weapon_art?;
    let (w50, w58) = (values.w50(), values.w58());
    let l = f64::from(held);
    let m = |k: usize| f64::from(hero.multipliers[k]);
    // The Daemon's arts' kinds by her multipliers (`0x4D2250` to `0x4D22B0`), 1 of another.
    let mu = |k: usize| if hero.kind == 9 { m(k) } else { 1.0 };
    let gamma = values.gun();
    let own = |d: f64| [d, d];
    let weapons = weapon.map(|ends| ends.map(f64::from));
    let mut d = [[0.0; 2]; KINDS];
    let f = match id {
        1004 | 1009 | 1060 | 1064 | 1068 | 1072 | 1076 => {
            d = weapons;
            w50
        }
        // 1013 takes the hurled weapon's own damages by its glance factor and its strike factor;
        // 1054 takes the strike's damages by its strike factor, halved with two weapons as the
        // strike carries it (docs/decisions/arts.md, "Arts' tooltips' numbers from their code").
        1013 | 1054 => {
            let (source, times) = if id == 1013 {
                (hero.thrown.hurled, values.glance())
            } else {
                (hero.thrown.strike, 1.0)
            };
            let Some(source) = source else {
                return Some([[0.0; 2]; KINDS]);
            };
            d = source.map(|ends| ends.map(f64::from));
            times * values.strike()
        }
        1008 => {
            d = weapons;
            w58
        }
        1007 => {
            d = weapons;
            1.0
        }
        1041 => {
            d = weapons;
            ((0.1 * l + 0.5 + 1.0) * 100.0 - 100.0 + 0.5) * 0.01
        }
        1014 | 1015 | 1031 => 1.0,
        1030 => {
            d[0] = own(w50);
            1.0
        }
        1033 => {
            d[0] = own(10.0 * w50);
            1.0
        }
        1016 => {
            let lore = 0.01 * hero.curve(2)
                + f64::from(hero.attributes[0]) / f64::from(hero.rules.geschick());
            d[0] = own((1.0 + lore) * w50);
            1.0
        }
        1032 => {
            d[1] = own(w58);
            1.0
        }
        1085 => {
            d[1] = own(w58 * m(1));
            gamma
        }
        1086 | 1087 => {
            d[0] = own(w50 * m(0));
            d[1] = own(w58 * m(1));
            gamma
        }
        1101 => {
            d[3] = own(mu(3) * w50);
            1.0
        }
        1102 => {
            d[1] = own(mu(1) * w50);
            1.0
        }
        1103 => {
            d[0] = own(w50);
            d[2] = own(mu(2) * w58);
            1.0
        }
        _ => {
            d = weapons;
            level_factor(id, l, (w50, w58), weapon_art)
        }
    };
    Some(d.map(|ends| ends.map(|end| f * end + 0.5)))
}

/// A weapon art's factor of its level (`0x4D1EB0`): `W50` of most, `W58` of 1003 and 1083,
/// `√L/W5C + W58` of 1024 and 1025, `0.1·L + 1` of 1010, 0 of the rest; 1014's case of
/// `0x4D1EB0` (`52 + 4·L`) is left to its own line, which reckons its values apart.
fn level_factor(id: u16, l: f64, (w50, w58): (f64, f64), weapon: &WeaponArt) -> f64 {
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
        | 1090..=1092 => w50,
        1003 | 1083 => w58,
        1024 | 1025 => {
            let step = f64::from(weapon.value_58[1]);
            let root = if step == 0.0 { 0.0 } else { l.sqrt() / step };
            root + f64::from(weapon.value_58[0])
        }
        1010 => 0.1 * l + 1.0,
        _ => 0.0,
    }
}

/// The key of the line of where the art may not be made, from its records' flags (the spell's
/// `+0x90`, the weapon art's `+0x74`): not on horseback, on horseback only with a bow, or with a
/// two-handed weapon only.
fn restriction(spell: Option<u8>, weapon: Option<u8>) -> Option<&'static str> {
    // Whether it may be made on horseback, with a bow (`b`) or not (`0x4D25A0`, `0x4D1BE0`).
    let may = opensacred_rules::arts::on_horseback;
    let mut kind = 0;
    for flags in [spell, weapon].into_iter().flatten() {
        if !may(flags, false) {
            kind = if may(flags, true) { 2 } else { 1 };
        }
    }
    let two_handed = opensacred_rules::arts::TWO_HANDED_ONLY;
    if [spell, weapon]
        .into_iter()
        .flatten()
        .any(|f| f & two_handed != 0)
    {
        kind = 4;
    }
    match kind {
        1 => Some("UI_HORSE_CANTCAST"),
        2 => Some("UI_HORSE_ONLYWITHBOW"),
        4 => Some("UI_STAT_2H_ONLY"),
        _ => None,
    }
}

/// The art's own lines by its id after its time's (`0x5893B0`'s switch), none where it has no
/// case or lacks the record its case reads.
fn own_lines(id: u16, v: &Values, words: &Words, base: u32) -> Option<Vec<Line>> {
    let n = |number: u32| words.n(number);
    let k = |key: &str| words.of(key);
    let plain = |text: String| Line::of(text, base);
    let seconds = |label: String, value: i64| plain(format!("{label}: {value}s"));
    let whole = |label: String, value: i64| plain(format!("{label}: {value}"));
    let signed = |label: String, value: i64| plain(format!("{label}: {value:+}"));
    let signed_pc = |label: String, value: i64| plain(format!("{label}: {value:+}%"));
    let pc = |label: String, value: i64| plain(format!("{label}: {value}%"));
    let metres = |label: String, value: f64| plain(format!("{label}: {value:2.2}m"));
    let dmg = |damages: [i64; KINDS]| damage_line(n(1085), damages.iter().sum(), damages, base);
    let duration = || seconds(n(1097), v.v(0));
    let spell = v.spell.is_some();
    let weapon = v.weapon.is_some();
    let magic_lore = || ftol(float(v.v(0)) * (1.0 + f64::from(0.01_f32) * v.hero.curve(14)));
    // The lines of the effects that a spell's objects give by their action 6, of the values that
    // give them (`opensacred_rules::spells::effects`), each by the game's own text: the attack's
    // and the defence's per cent, the four resistances, the speed's per cent, the regeneration of
    // the spells and of the weapon arts, and the regeneration (docs/decisions/arts.md, "Arts'
    // tooltips tell every effect").
    let effect_lines = || -> Vec<Line> {
        let per_cent = |value: f32| ftol((f64::from(value) * 100.0).round());
        let resistance = |key: &str, value: f32| signed(k(key), ftol(f64::from(value).round()));
        v.spell
            .map(|spell| opensacred_rules::spells::effects(spell, v.level))
            .unwrap_or_default()
            .into_iter()
            .flat_map(|(effect, _)| match effect.id {
                1 => vec![signed_pc(n(1166), per_cent(effect.value))],
                2 => vec![signed_pc(n(1167), per_cent(effect.value))],
                7 => vec![resistance("INVENTAR_RES_PHYSICAL", effect.value)],
                8 => vec![resistance("INVENTAR_RES_FIRE", effect.value)],
                9 => vec![resistance("INVENTAR_RES_MAGIC", effect.value)],
                10 => vec![resistance("INVENTAR_RES_POISON", effect.value)],
                11 => vec![
                    signed_pc(n(1148), per_cent(effect.value)),
                    signed_pc(n(1149), per_cent(effect.value)),
                ],
                12 => vec![signed_pc(n(1093), per_cent(effect.value))],
                28 => vec![signed_pc(n(1098), per_cent(effect.value - 1.0))],
                _ => Vec::new(),
            })
            .collect()
    };
    let lines = match id {
        // The farthest the teleport takes the caster, `v0 − 1` steps of 10 (`spells::teleport`,
        // `TELEPORT_STEP`) in metres as the other ranges, where the original's line prints the
        // count of its steps `v0` as the range (docs/decisions/arts.md, "Arts' tooltips' numbers
        // from their code").
        1 => vec![metres(
            n(1083),
            f64::from(UNIT_METRES)
                * f64::from(opensacred_rules::spells::TELEPORT_STEP)
                * float((v.v(0) - 1).max(0)),
        )],
        2 => vec![
            seconds(n(1097), v.v(0)),
            signed_pc(n(1167), v.e(5)),
            signed(k("INVENTAR_RES_PHYSICAL"), v.e(6)),
            signed(k("INVENTAR_RES_POISON"), v.e(9)),
            signed(k("INVENTAR_RES_FIRE"), v.e(7)),
        ],
        3 => vec![whole(n(1070), v.v(0))],
        4 | 6 | 9 | 10 | 16 | 18 | 19 | 25 | 36 | 40 => vec![duration()],
        5 | 13 | 38 => vec![dmg(v.damages(false))],
        7 => vec![plain(format!("{}: +{}", n(1073), magic_lore()))],
        8 => vec![duration(), whole(n(1098), v.v(1)), whole(n(1083), v.v(2))],
        11 | 15 | 17 | 23 | 60 | 64 => vec![dmg(v.damages(false)), duration()],
        12 => vec![whole(n(1097), v.v(0)), whole(n(1104), v.v(1))],
        14 => {
            let d = v.damages(false);
            vec![
                plain(format!(
                    "{}: {}({}+{}+{}+{})",
                    n(1085),
                    d.iter().sum::<i64>(),
                    d[0],
                    d[1],
                    d[2],
                    d[3]
                )),
                whole(n(1105), v.v(0)),
            ]
        }
        20 => vec![dmg(v.damages(false)), duration(), whole(n(1104), v.v(1))],
        21 => vec![duration(), signed_pc(n(1166), v.e(4))],
        22 => vec![pc(k("CHANCE4BLOCK"), v.block(2.0)), duration()],
        // The fire skin, the quickening, the speed, the shield wall and the mana's spring: every
        // effect that their objects' action 6 gives, from what gives it, where the original's lines
        // leave out the fire skin's defence, the quickening's and the speed's attack and the shield
        // wall's physical resistance, and name the spring's speed of both kinds of arts the mental
        // regeneration (docs/decisions/arts.md, "Arts' tooltips tell every effect").
        24 => [
            vec![
                pc(k("CHANCE4BLOCK"), v.block(1.0)),
                dmg(v.damages(false)),
                duration(),
            ],
            effect_lines(),
        ]
        .concat(),
        26 => vec![dmg(v.damages(false)), whole(n(1105), v.r(0, 1))],
        33 => vec![dmg(v.damages(false)), whole(n(1105), v.v(0))],
        27 | 31 | 37 => [vec![duration()], effect_lines()].concat(),
        28 => vec![
            pc(k("CHANCE4BLOCK"), v.block(1.0)),
            dmg(v.damages(false)),
            duration(),
        ],
        29 => vec![
            dmg(v.damages(false)),
            whole(n(1106), v.v(0)),
            whole(k("TOOLTIP_RUECKWURF_MAGE"), v.v(1)),
        ],
        30 => [
            vec![pc(k("CHANCE4BLOCK"), v.block(1.0)), duration()],
            effect_lines(),
        ]
        .concat(),
        32 => vec![duration(), signed_pc(n(1093), v.e(12))],
        34 => vec![whole(n(1106), v.r(0, 1)), dmg(v.damages(false))],
        35 => vec![duration(), dmg(v.damages(false))],
        39 | 41 => vec![
            dmg(v.damages(false)),
            whole(n(1105), v.r(0, 2)),
            seconds(n(1097), v.v(1)),
        ],
        42 => vec![whole(n(1073), magic_lore())],
        55 if spell => vec![
            signed(n(1124), v.v(1)),
            pc(k("UI_STAT_REDUCE_VW"), ten_thousandth(v.e(5))),
            duration(),
        ],
        56 if spell => vec![whole(n(1105), v.r(0, 1)), dmg(v.damages(true))],
        57 if spell => {
            let r = [v.e(6), v.e(7), v.e(8), v.e(9)];
            vec![
                signed_pc(n(1167), v.e(5)),
                damage_line(n(1086), r.iter().sum(), r, base),
                duration(),
            ]
        }
        58 if spell => {
            let r = [0, v.e(7), v.e(8), v.e(9)];
            vec![damage_line(n(1086), r.iter().sum(), r, base), duration()]
        }
        59 if spell => vec![
            signed_pc(n(1166), v.e(4)),
            pc(k("UI_STAT_REDUCE_ENEMY_PHY_RES"), ten_thousandth(v.e(6))),
            duration(),
        ],
        // The most that the kills raise the strikes' damage to, of its word `v1`
        // (`spells::doom_most`), where the original's line takes a tenth of the duration `v0`, +3 %
        // for +90 % at the level 1 (docs/decisions/arts.md, "Arts' tooltips' numbers from their
        // code").
        62 if spell => vec![
            plain(format!(
                "{}: +{}%",
                k("UI_MAX_DMGBONUS"),
                per_cent(f64::from(opensacred_rules::spells::doom_most(
                    u16::try_from(v.v(1)).unwrap_or(0)
                )))
            )),
            duration(),
        ],
        63 if spell => vec![
            signed_pc(n(1074), v.e(4)),
            dmg(v.damages(false)),
            signed_pc(k("UT_FIREDMG_BONUS"), v.v(1)),
            duration(),
        ],
        65 if spell => vec![
            dmg(v.damages(false)),
            seconds(k("UI_DAUER_TENTAKEL"), v.v(1)),
            seconds(k("UI_DAUER_AURA"), v.v(0)),
        ],
        // The time's factor that the choir's objects give a creature of the hero's level
        // (`spells::choir_slows`), where the original's line weighs `0.75·a/(5·L)`
        // (docs/decisions/arts.md, "Arts' tooltips' numbers from their code").
        66 if spell => {
            let q = f64::from(opensacred_rules::spells::choir_slows(
                v.hero.level,
                false,
                v.level,
            ));
            vec![
                dmg(v.damages(false)),
                plain(format!(
                    "{}: {}% ({})",
                    k("UT_SLOWDOWN_VS_LEVEL"),
                    ftol(100.0 * q),
                    v.hero.level
                )),
                duration(),
            ]
        }
        67 if spell => vec![
            pc(k("UI_REDUCED_ATTACK"), ten_thousandth(v.e(4))),
            pc(k("UI_REDUCED_DEFENSE"), ten_thousandth(v.e(5))),
            duration(),
        ],
        1000 | 1057 | 1061 | 1065 | 1069 | 1073 | 1078 | 1090 | 1038 => vec![
            signed_pc(n(1116), per_cent(v.strike())),
            plain(format!("{}: +{}%", n(1104), v.w60() - 100)),
            signed_pc(n(1074), v.attack()),
        ],
        1001 | 1058 | 1062 | 1066 | 1070 | 1074 | 1079 | 1002 | 1059 | 1063 | 1067 | 1071
        | 1075 | 1080 | 1092 | 1039 | 1040 => vec![
            signed_pc(n(1116), per_cent(v.strike())),
            signed_pc(n(1074), v.attack()),
        ],
        1003 | 1091 => {
            let level = v.hero.level;
            let chance = ftol(100.0 * arts::kick_ratio(v.level, level));
            let mut lines = vec![
                signed_pc(n(1116), per_cent(v.strike())),
                plain(format!(
                    "{} ({}) {chance}% ({level})",
                    k("UI_STAT_STUNNCHANCE"),
                    k("UI_STAT_AGAINST_LEVEL")
                )),
            ];
            if id == 1091 {
                lines.push(signed_pc(n(1074), v.attack()));
            }
            lines
        }
        1004 | 1012 | 1017 => vec![signed_pc(n(1116), per_cent(v.strike()))],
        1005 => vec![
            seconds(n(1097), v.w60()),
            whole(n(1105), ftol(v.w50() / v.w58())),
            signed_pc(n(1074), v.attack()),
        ],
        1006 => vec![
            whole(n(1105), if v.w68() == 0 { 0 } else { v.w60() / v.w68() }),
            whole(
                n(1070),
                (5 * i64::from(v.level)).min(i64::from(v.hero.level)),
            ),
        ],
        1007 => vec![whole(k("TOOLTIP_RUECKWURF_HELF"), v.w60())],
        1008 => vec![
            pc(n(1116), per_cent(v.w58())),
            seconds(n(1097), ftol(v.w50())),
        ],
        1009 | 1060 | 1064 | 1068 | 1072 | 1076 | 1093 | 1041 => {
            let base_60 = v.weapon.map_or(0.0, |w| f64::from(w.value_60[0]));
            let reach = metres(n(1083), f64::from(UNIT_METRES) * base_60 * v.kick());
            let strike = if id == 1041 {
                pc(
                    n(1116),
                    ftol((f64::from(0.1_f32) * v.l() + 0.5 + 1.0) * 100.0 - 100.0 + 0.5),
                )
            } else {
                signed_pc(n(1116), per_cent(v.strike()))
            };
            vec![reach, strike, signed_pc(n(1074), v.attack())]
        }
        1010 => vec![signed_pc(n(1116), ftol(10.0 * v.l() + 0.5))],
        1011 => {
            let w = v.weapon;
            let value = w.map_or(0.0, |w| {
                (v.l() * f64::from(w.factor[1]) + f64::from(w.value_58[0]) + f64::from(w.factor[0])
                    - f64::from(w.value_58[1]))
                .max(f64::from(w.factor[0]))
            });
            vec![whole(n(1104), ftol(value))]
        }
        // The hurled weapon's damages by the throw's glance factor, and the blades' of the
        // strike, each by the strike's factor, as `hurled` and `making::Blade` deal them
        // (`0x958458`; docs/decisions/arts.md, "Arts' tooltips' numbers from their code").
        1013 | 1054 => {
            let [least, most] = if id == 1013 {
                v.thrown_ends(v.hero.thrown.hurled, v.glance())
            } else {
                v.thrown_ends(v.hero.thrown.strike, 1.0)
            };
            vec![plain(format!("{}: {least} - {most}", n(1085)))]
        }
        1021 | 1034 => vec![],
        1014 => {
            let mage = v.weapon.map_or(0.0, |w| {
                f64::from(UNIT_METRES)
                    * ((f64::from(w.value_60[1]) + 1.0) * v.l() - f64::from(w.value_68[1])
                        + f64::from(w.value_68[0])
                        + f64::from(w.value_60[0]))
            });
            vec![
                whole(n(1104), ftol(v.w50())),
                metres(k("TOOLTIP_RUECKWURF_MAGE"), mage),
                seconds(n(1097), ftol(v.w58())),
            ]
        }
        1015 => vec![
            signed_pc(n(1166), ftol(100.0 * v.w50())),
            signed_pc(n(1167), ftol(100.0 * v.w50())),
            seconds(n(1097), ftol(v.w58())),
        ],
        // The strike's whole value as the art gives it, taken whole, where the original's line
        // rounds it, one above it at times (13 shown for 12 dealt; docs/decisions/arts.md, "Arts'
        // tooltips' numbers from their code").
        1016 => {
            let factor = v
                .hero
                .rules
                .glance_factor(v.hero.skills, v.hero.attributes[0]);
            let strikes = v
                .weapon
                .and_then(|w| opensacred_rules::arts::glance(w, v.level, factor))
                .and_then(|boon| boon.effects.first().map(|(effect, _)| effect.whole))
                .unwrap_or(0);
            vec![
                plain(format!("{}: {strikes}/s", n(1116))),
                seconds(n(1097), ftol(v.w58())),
            ]
        }
        1018 | 1019 => vec![dmg(v.damages(id == 1018)), seconds(n(1097), ftol(v.w58()))],
        1020 => vec![
            signed_pc(n(1116), per_cent(v.strike())),
            plain(format!(
                "{}: {:2.2}",
                k("TOOLTIP_RUECKWURF_HELF"),
                f64::from(UNIT_METRES) * v.w58()
            )),
            plain(format!("{}: +{}%", n(1104), v.w60() - 100)),
        ],
        // The changeling's night form as long as it lasts at this time of the day, doubled but
        // by day (`opensacred_rules::arts::changeling_seconds`), where the original's line shows
        // the day's alone (docs/decisions/arts.md, "Arts' tooltips tell every effect").
        1022 | 1023 => {
            let w = v.weapon?;
            vec![seconds(
                n(1097),
                ftol(f64::from(arts::changeling_seconds(
                    w,
                    v.level,
                    v.hero.day,
                    v.hero.night_times,
                ))),
            )]
        }
        1024 | 1025 | 1031 => vec![seconds(
            n(1097),
            ftol(if id == 1031 { v.w58() } else { v.w50() }),
        )],
        1026 | 1027 => {
            let level = float(ftol(arts::WOLF_BY_HERO * f64::from(v.hero.level)));
            let per = if v.hero.day {
                arts::WOLF_BY_DAY
            } else {
                arts::WOLF_BY_NIGHT
            };
            vec![whole(n(1070), ftol(per * v.l() + level))]
        }
        1028 | 1029 => vec![metres(n(1083), f64::from(UNIT_METRES) * float(v.w60()))],
        1030 => vec![whole(k("TOOLTIP_LEBEN_ABSAUGUNG2"), ftol(v.w50()))],
        1032 => vec![
            metres(n(1104), f64::from(UNIT_METRES) * v.w50()),
            whole(n(1085), ftol(v.w58())),
        ],
        // The death's kiss: its bleeding a second, the curse of its target's attack and defence,
        // and how long both hold, as the skull gives them (`opensacred_rules::arts::bleed_value`,
        // `curse`, `CURSE_SECONDS`), where the original's line shows the bleeding once, leaves the
        // curse out and gives the skull's flight as the duration (docs/decisions/arts.md, "Arts'
        // tooltips tell every effect").
        1033 => {
            let w = v.weapon?;
            let bleeds = ftol(f64::from(arts::bleed_value(w, v.level)));
            let curse = ftol((f64::from(arts::curse(w, v.level)) * 100.0).round());
            vec![
                plain(format!("{}: {bleeds}/s", n(1085))),
                signed_pc(n(1166), curse),
                signed_pc(n(1167), curse),
                seconds(n(1097), ftol(f64::from(arts::CURSE_SECONDS))),
            ]
        }
        // The bats that the art keeps, 1 to 4 by its level.
        1035..=1037 => vec![whole(
            n(1105),
            i64::from(opensacred_rules::arts::bats_most(v.level)),
        )],
        1042 => vec![
            metres(n(1104), f64::from(UNIT_METRES) * v.w50()),
            seconds(n(1097), ftol(v.w58())),
        ],
        1043 => vec![metres(
            n(1083),
            f64::from(UNIT_METRES) * float(ftol(v.w50())),
        )],
        1044 => vec![plain(format!("{}: +{}", n(1073), v.v(1))), duration()],
        1045 | 1046 => vec![
            pc(k("CHANCE4BLOCK"), v.block(1.0)),
            seconds(n(1097), ftol(v.w50())),
            signed_pc(n(1085), ftol(100.0 * v.w58() - 100.0)),
        ],
        1047 | 1048 => vec![
            seconds(n(1097), v.w60()),
            signed_pc(
                n(if id == 1047 { 1166 } else { 1167 }),
                ftol(100.0 * v.w50()),
            ),
            signed_pc(
                n(if id == 1047 { 1165 } else { 1093 }),
                ftol(100.0 * v.w58()),
            ),
        ],
        1049 | 1050 | 1052 => {
            let g = v.trap();
            let d = v.damages(false);
            let total = ftol(float(d.iter().sum::<i64>()) * g);
            let line = damage_line(n(1085), total, d.map(|d| ftol(float(d) * g)), base);
            match id {
                1049 => vec![line],
                1050 => vec![duration(), whole(n(1070), v.v(1)), line],
                _ => vec![duration(), line],
            }
        }
        1051 | 1053 => vec![duration()],
        1082 if weapon => {
            let berserk = v.weapon.map_or(0, |w| {
                i64::from(opensacred_rules::arts::berserk(w, v.level))
            });
            vec![
                signed(n(1100), ftol(v.w58())),
                signed_pc(k("UI_STAT_BERSERK"), berserk),
                seconds(n(1097), ftol(v.w50())),
            ]
        }
        1083 if weapon => vec![
            signed_pc(n(1116), ftol(100.0 * (v.w58() - 1.0) + 0.5)),
            signed_pc(n(1074), v.attack()),
        ],
        1084 if weapon => vec![
            signed_pc(n(1116), ftol(100.0 * (f64::from(stored(v.w50())) - 1.0))),
            signed_pc(n(1074), v.attack()),
        ],
        // The guns' damages and the flames' seconds as the Dwarf's guns deal them
        // (`opensacred_rules::arts::gun_damage`, `flame_seconds`, `cannon_damages`), where the
        // original's lines leave out the flames' least of 2 s, pair the cannon's damages with
        // their own kinds' multipliers, which its shot crosses, and sum its untruncated products
        // before truncating (docs/decisions/arts.md, "Arts' tooltips' numbers from their code").
        1085..=1087 if weapon => {
            let w = v.weapon?;
            let m = v.hero.multipliers;
            let gun = v.gun();
            let whole = |d: f32| ftol(f64::from(d));
            let [p, f] = match id {
                1085 => [0.0, arts::gun_damage(w.value_58, v.level, m[1], gun)],
                1086 => [
                    arts::gun_damage(w.factor, v.level, m[0], gun),
                    arts::gun_damage(w.value_58, v.level, m[1], gun),
                ],
                _ => {
                    let [p, f, ..] = arts::cannon_damages(w, v.level, m, gun, true);
                    [p, f]
                }
            };
            let (p, f) = (whole(p), whole(f));
            let mut lines = vec![damage_line(n(1085), p + f, [p, f, 0, 0], base)];
            if id == 1085 {
                lines.push(seconds(
                    k("UI_STAT_BURN_TIME"),
                    i64::from(arts::flame_seconds(w, v.level)),
                ));
            }
            lines
        }
        // The allies take half of each effect, the attack's of `W50`, and the time is `W60/100`
        // seconds, where the original's line takes the attack's half of `W58` and the float 0.01 a
        // little short, a whole time one short (docs/decisions/arts.md, "Arts' tooltips' numbers
        // from their code").
        1089 if weapon => vec![
            plain(format!(
                "{}: {:+}% ({}: {:+}%)",
                n(1166),
                ftol(100.0 * v.w50()),
                k("UI_STAT_ON_ALLIES"),
                ftol(50.0 * v.w50())
            )),
            plain(format!(
                "{}: {:+}% ({}: {:+}%)",
                n(1167),
                ftol(100.0 * v.w58()),
                k("UI_STAT_ON_ALLIES"),
                ftol(50.0 * v.w58())
            )),
            seconds(n(1097), ftol(float(v.w60()) / 100.0)),
        ],
        1094 if weapon => vec![
            signed_pc(n(1167), ftol(100.0 * v.w58())),
            signed_pc(n(1098), v.w60() - 100),
            // Its time, held at 180, times set 59's factor, as its run applies it (`0x519A5E`),
            // which the original's line leaves out (docs/decisions/arts.md, "Daemon's 1094
            // tooltip tells set 59's factor", #3136).
            seconds(
                n(1097),
                ftol(
                    v.w50().min(f64::from(arts::FORM_SECONDS_MOST))
                        * f64::from(v.hero.flight_times),
                ),
            ),
        ],
        // The effects 1 and 3 of `W68/100` and `W60/100`, in per cent their whole `W68` and `W60`,
        // where the original's line takes the float 0.01 a little short, 19 for 20
        // (docs/decisions/arts.md, "Arts' tooltips' numbers from their code").
        1097 if weapon => vec![
            signed_pc(n(1166), v.w68()),
            plain(format!("{} {:+}%", k("UI_PHY_DMG"), v.w60())),
            plain(format!(
                "{} {:+}",
                k("INVENTAR_RES_PHYSICAL"),
                ftol(v.w58())
            )),
            whole(
                n(1097),
                ftol(v.w50().min(f64::from(arts::FORM_SECONDS_MOST))),
            ),
        ],
        1098..=1100 if weapon => {
            let (redirect, resistance) = match id {
                1098 => ("UI_REDIRECT_PHY2FIRE", "INVENTAR_RES_FIRE"),
                1099 => ("UI_REDIRECT_PHY2POISON", "INVENTAR_RES_POISON"),
                _ => ("UI_REDIRECT_PHY2MAGIC", "INVENTAR_RES_MAGIC"),
            };
            // Its effects, as its boon gives them: the effect 53 and its resistance's.
            let effects: Vec<fight::Effect> = v
                .weapon
                .and_then(|w| arts::form(w, v.level))
                .map(|boon| boon.effects.into_iter().map(|(effect, _)| effect).collect())
                .unwrap_or_default();
            let turns = effects
                .iter()
                .find(|effect| effect.id == fight::effects::TURNS);
            // The part it turns, as the recompute turns it (`fight::turned`).
            let turned = turns.map_or(0.0, fight::turned);
            let mut lines = vec![pc(k(redirect), ftol(100.0 * f64::from(turned)))];
            // The kind's weapon multiplier that the form raises while it holds, and by how much in
            // per cent (`fight::form_rise`), in the words of an item's bonus to that multiplier, the
            // kind's text and 1087, which the original's tooltip leaves out (docs/decisions/arts.md,
            // "Daemon's forms' tooltip tells the rise").
            if let Some((kind, rise)) = effects
                .iter()
                .find_map(|effect| fight::form_rise(effect, v.hero.rules))
            {
                let kind = u32::try_from(kind).unwrap_or(0);
                lines.push(plain(format!(
                    "{} {}: {:+}%",
                    n(1078 + kind),
                    n(1087),
                    ftol((100.0 * rise).round())
                )));
            }
            lines.extend([
                plain(format!("{} {:+}", k(resistance), ftol(v.w58()))),
                seconds(
                    n(1097),
                    ftol(v.w50().min(f64::from(arts::FORM_SECONDS_MOST))),
                ),
            ]);
            lines
        }
        // The Daemon's blows as her objects take them, whole (`opensacred_rules::arts::
        // ring_poison`, `fan_magic`, `daemon_ratio`), where the original's lines round them, one
        // above them at times (docs/decisions/arts.md, "Arts' tooltips' numbers from their code").
        1101 | 1102 if weapon => {
            let w = v.weapon?;
            let kind = if id == 1101 { 3 } else { 1 };
            let (damage, time) = if id == 1101 {
                ("UI_POI_DMG", n(1097))
            } else {
                ("UI_STAT_FEUERHAUCH_DMG", k("UI_STAT_FEUERHAUCH_TIME"))
            };
            vec![
                whole(
                    k(damage),
                    ftol(f64::from(arts::ring_poison(w, v.level, v.daemon(kind)))),
                ),
                seconds(time, i64::from(arts::daemon_ratio(w, v.level))),
            ]
        }
        1103 if weapon => {
            let w = v.weapon?;
            // `0x4D22E0` answers 1.0 for every creature, the Daemon's type included.
            let physical = ftol(f64::from(arts::ring_poison(w, v.level, 1.0)));
            let magic = ftol(f64::from(arts::fan_magic(w, v.level, v.daemon(2))));
            vec![
                damage_line(n(1085), physical + magic, [physical, 0, magic, 0], base),
                whole(
                    k("UI_NUMBER_FLASHS"),
                    2 * i64::from(arts::daemon_ratio(w, v.level)) + 1,
                ),
            ]
        }
        _ => return None,
    };
    Some(lines)
}

/// `10000/x` truncated, of a whole `x` (`0x890C3C`), 0 of 0
/// (docs/decisions/arts.md, "Ten-thousandths of nothing shown as 0").
fn ten_thousandth(x: i64) -> i64 {
    if x == 0 { 0 } else { ftol(10_000.0 / float(x)) }
}

/// `x` as the float the original stores it, then widened.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the original stores the product as a float"
)]
fn stored(x: f64) -> f32 {
    x as f32
}

#[cfg(test)]
mod tests {
    use opensacred_rules::arts::{Entry, Table};

    use super::*;

    fn texts(line: &Line) -> String {
        line.0
            .iter()
            .map(|piece| match piece {
                Piece::Text(text, _) => text.clone(),
                Piece::Image(index, _) => format!("[{index}]"),
            })
            .collect()
    }

    fn spell(id: u16) -> Spell {
        Spell {
            id,
            name: 7,
            description: 8,
            short_description: 9,
            icon: String::new(),
            sprites: [0; 3],
            launch: 1,
            regeneration: [10, 2],
            effects: [[0, 0]; 13],
            values: [[0, 0]; 3],
            caps: [0; 3],
            element: 0,
            classes: 1,
            flags: 0,
        }
    }

    fn weapon_art(id: u16) -> WeaponArt {
        WeaponArt {
            id,
            name: 7,
            description: 8,
            short_description: 9,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [4.0, 0.5],
            distance: 0,
            launch: 1,
            factor: [1.2, 0.1],
            value_58: [0.0, 0.0],
            value_60: [110, 10],
            value_68: [0, 0],
            classes: 1,
            flags: 0,
        }
    }

    fn entry(table: Table, art: u16, level: u8, time: f32) -> Entry {
        Entry {
            table,
            art,
            level,
            bonus: 0,
            flags: 0,
            time,
            factor: 1.0,
            remaining: 0.0,
        }
    }

    fn shown(art: u16, arts: &Arts, tables: &Tables) -> Vec<String> {
        shown_next(art, arts, tables, false)
    }

    fn shown_next(art: u16, arts: &Arts, tables: &Tables, next: bool) -> Vec<String> {
        shown_halved(art, arts, tables, next, false)
    }

    fn shown_halved(
        art: u16,
        arts: &Arts,
        tables: &Tables,
        next: bool,
        halved: bool,
    ) -> Vec<String> {
        shown_by(art, arts, tables, next, halved, false)
    }

    fn shown_by(
        art: u16,
        arts: &Arts,
        tables: &Tables,
        next: bool,
        halved: bool,
        ranged: bool,
    ) -> Vec<String> {
        shown_of(1, art, (arts, tables), next, halved, ranged)
    }

    /// The lines of `art` for a hero of the kind `kind`.
    fn shown_of(
        kind: u32,
        art: u16,
        (arts, tables): (&Arts, &Tables),
        next: bool,
        halved: bool,
        ranged: bool,
    ) -> Vec<String> {
        let rules = opensacred_rules::fight::Rules::default();
        let hero = Hero {
            kind,
            level: 4,
            arts,
            speeds: Speeds {
                spells: 2.0,
                weapon_arts: 1.0,
            },
            multipliers: [1.0; KINDS],
            spells: [1.5; KINDS],
            attributes: [10.0; 6],
            spent: [0; 6],
            skills: &[],
            ranged,
            day: true,
            rules: &rules,
            halved,
            thrown: Thrown {
                strike: Some([[10.0, 20.0], [0.0, 0.0], [5.0, 5.0], [0.0, 0.0]]),
                hurled: Some([[8.0, 12.0], [0.0, 0.0], [0.0, 0.0], [2.0, 4.0]]),
            },
            night_times: 1.0,
            flight_times: 1.0,
        };
        let words = Words {
            text: &|name| Some(format!("<{name}>")),
            id: &|id| Some(format!("#{id}")),
        };
        lines(art, &hero, tables, &words, next)
            .iter()
            .map(texts)
            .collect()
    }

    #[test]
    fn the_spells_page_shows_a_held_arts_next_level() {
        let mut fire = spell(5);
        fire.effects[1] = [20, 10];
        let tables = Tables {
            spells: vec![fire],
            weapon_arts: Vec::new(),
        };
        let arts = Arts {
            entries: vec![entry(Table::Spells, 5, 2, 9.0)],
        };
        let lines = shown_next(5, &arts, &tables, true);
        // The level 2's time 4.5 s scaled by the record's 14 s to 16 s, its fire 30 · 1.5.
        assert_eq!(
            lines[5..],
            [
                "<1107>: 4.5s",
                "<1085>: 60 = 0+60+0+0",
                "",
                "<UI_TT_NEXTLEARNEDLEVEL>:",
                "<1107>: 5.1s",
                "<1085>: 75 = 0+75+0+0",
            ]
        );
        // An art not held has no next level, and the page shows its record's time at the level 1
        // (12 s over the speed 2), the bar's at 0.
        let not_held = shown_next(5, &Arts::default(), &tables, true);
        assert_eq!((not_held.len(), not_held[5].as_str()), (7, "<1107>: 6.0s"));
        assert_eq!(shown(5, &Arts::default(), &tables)[5], "<1107>: 5.0s");
    }

    #[test]
    fn a_bow_arts_times_are_those_its_shot_starts() {
        let mut bow_rundum = weapon_art(arts::BOW_RUNDUM);
        bow_rundum.regeneration = [7.0, 1.0];
        let mut bow_hardhit = weapon_art(arts::BOW_HARDHIT);
        bow_hardhit.regeneration = [20.0, 3.0];
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![weapon_art(1057), bow_rundum, weapon_art(1058), bow_hardhit],
        };
        let arts = Arts {
            entries: vec![
                entry(Table::WeaponArts, 1057, 2, 9.0),
                entry(Table::WeaponArts, 1058, 2, 6.0),
            ],
        };
        let times = |art| {
            shown_by(art, &arts, &tables, true, false, true)
                .into_iter()
                .filter(|line| line.starts_with("<1107>"))
                .collect::<Vec<_>>()
        };
        // The `Rundum` tells 1061's record at 0, as its next level does, the class's own entry not.
        assert_eq!(times(1057), ["<1107>: 7.0s", "<1107>: 7.0s"]);
        // The `Hardhit` tells its own entry's time, grown by its own record's 5 s to 5.5 s.
        assert_eq!(times(1058), ["<1107>: 6.0s", "<1107>: 6.6s"]);
        // In melee the `Rundum` tells its own entry's.
        let melee = shown_by(1057, &arts, &tables, false, false, false);
        assert!(melee.contains(&"<1107>: 9.0s".to_owned()));
    }

    #[test]
    fn a_line_breaks_at_its_first_space_from_its_46th_character() {
        let text = "Aura which increases the attacking capabilities of the hero and her friends.";
        assert_eq!(
            wrap(text, 0),
            [
                "Aura which increases the attacking capabilities",
                "of the hero and her friends."
            ]
        );
        // A colour's code before it counts.
        assert_eq!(wrap("a b", 46), ["a", "b"]);
        assert_eq!(wrap("short", CODE), ["short"]);
    }

    #[test]
    fn a_held_spell_shows_its_name_level_time_and_damages() {
        let mut fire = spell(5);
        fire.effects[1] = [20, 10];
        fire.effects[3] = [4, 0];
        let tables = Tables {
            spells: vec![fire],
            weapon_arts: Vec::new(),
        };
        let arts = Arts {
            entries: vec![entry(Table::Spells, 5, 2, 9.0)],
        };
        assert_eq!(
            shown(5, &arts, &tables),
            [
                "#7",
                "",
                "#9",
                "",
                "<1109> <1070>: 2",
                "<1107>: 4.5s",
                // Fire 20 + 10·2 and poison 4, times 1.5.
                "<1085>: 66 = 0+60+0+6",
            ]
        );
    }

    #[test]
    fn an_art_not_held_shows_its_first_level_in_grey() {
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![weapon_art(1000)],
        };
        let lines = shown(1000, &Arts::default(), &tables);
        assert_eq!(lines[4], "<1072>: 1");
        // Its time at the level 0 of its record, its strike's 1.3 at 1, its radius and its
        // attack's 1.425 at 1, +42.5 % rounded (#1741).
        assert_eq!(
            lines[5..],
            [
                "<1107>: 4.0s",
                "<1116>: +30%",
                "<1104>: +20%",
                "<1074>: +43%"
            ]
        );
    }

    #[test]
    fn a_spells_lines_tell_every_effect_its_objects_give() {
        // The mana's spring: both arts' regeneration speeds of (95 + 5·L)/100, and the shield
        // wall's physical resistance beside the others (#1742).
        let mut spring = spell(31);
        spring.values[0] = [70, 2];
        spring.effects[11] = [95, 5];
        let mut wall = spell(30);
        wall.values[0] = [44, 1];
        wall.effects[6] = [4, 6];
        wall.effects[7] = [25, 40];
        let tables = Tables {
            spells: vec![spring, wall],
            weapon_arts: Vec::new(),
        };
        let arts = Arts {
            entries: vec![
                entry(Table::Spells, 31, 1, 5.0),
                entry(Table::Spells, 30, 1, 5.0),
            ],
        };
        let lines = shown(31, &arts, &tables);
        assert_eq!(
            lines[lines.len() - 3..],
            ["<1097>: 72s", "<1148>: +100%", "<1149>: +100%"]
        );
        let lines = shown(30, &arts, &tables);
        assert_eq!(
            lines[lines.len() - 2..],
            ["<INVENTAR_RES_PHYSICAL>: +10", "<INVENTAR_RES_FIRE>: +65"]
        );
    }

    #[test]
    fn the_meteors_count_is_the_raw_values_ratio() {
        // docs/re/arts.md, "The spells' lock and their objects' tables" (#5457): the raw values,
        // not those held at their caps, divided, then held at the first's cap, as the cast counts.
        let mut meteors = spell(26);
        meteors.values[0] = [201, 100];
        meteors.caps[0] = 16;
        meteors.values[1] = [93, 7];
        let tables = Tables {
            spells: vec![meteors],
            weapon_arts: Vec::new(),
        };
        let count = |level| {
            let arts = Arts {
                entries: vec![entry(Table::Spells, 26, level, 5.0)],
            };
            shown(26, &arts, &tables)
                .into_iter()
                .find(|line| line.starts_with("<1105>"))
        };
        assert_eq!(count(1).as_deref(), Some("<1105>: 3"));
        assert_eq!(count(10).as_deref(), Some("<1105>: 7"));
    }

    #[test]
    fn an_art_of_no_case_shows_its_regeneration() {
        let tables = Tables {
            spells: vec![spell(43)],
            weapon_arts: Vec::new(),
        };
        let arts = Arts {
            entries: vec![entry(Table::Spells, 43, 1, 5.0)],
        };
        let lines = shown(43, &arts, &tables);
        assert_eq!(lines.last().map(String::as_str), Some("<1107>: 2.5s"));
    }

    #[test]
    fn two_weapons_halve_the_strikes_factor_on_the_line() {
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![weapon_art(1001)],
        };
        let arts = Arts {
            entries: vec![entry(Table::WeaponArts, 1001, 1, 5.0)],
        };
        // Its strike's 1.3 at the level 1: +30 % with one weapon, its half 0.65, −35 %, with two
        // (#1742), as the strike carries it.
        let one = shown_halved(1001, &arts, &tables, false, false);
        let two = shown_halved(1001, &arts, &tables, false, true);
        assert!(one.contains(&"<1116>: +30%".to_owned()), "{one:?}");
        assert!(two.contains(&"<1116>: -35%".to_owned()), "{two:?}");
    }

    #[test]
    fn the_hurled_arts_tell_the_damage_they_deal() {
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![weapon_art(1013), weapon_art(1054)],
        };
        let arts = Arts {
            entries: vec![
                entry(Table::WeaponArts, 1013, 1, 5.0),
                entry(Table::WeaponArts, 1054, 1, 5.0),
            ],
        };
        // 1054's blades the strike's 15 to 25 by its factor 1.3: 20 - 33.
        let blades = shown(1054, &arts, &tables);
        assert_eq!(blades.last().map(String::as_str), Some("<1085>: 20 - 33"));
        // 1013's weapon its own 10 to 16 by the glance factor 1 + 10/200, then by 1.3: 14 - 22.
        let hurled = shown(1013, &arts, &tables);
        assert_eq!(hurled.last().map(String::as_str), Some("<1085>: 14 - 22"));
        // The Gladiator's hurled weapon whole with two weapons, the blades halved: 10 - 16.
        let gladiators = shown_of(2, 1013, (&arts, &tables), false, true, false);
        assert_eq!(
            gladiators.last().map(String::as_str),
            Some("<1085>: 14 - 22")
        );
        let halved = shown_halved(1054, &arts, &tables, false, true);
        assert_eq!(halved.last().map(String::as_str), Some("<1085>: 10 - 16"));
    }

    #[test]
    fn the_gladiators_jump_tells_its_landings_factor_halved_with_two_weapons() {
        let jump = WeaponArt {
            value_58: [1.8, 0.2],
            ..weapon_art(1003)
        };
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![jump],
        };
        let arts = Arts {
            entries: vec![entry(Table::WeaponArts, 1003, 1, 5.0)],
        };
        // 1.8 + 0.2 at the level 1: +100 %, its half +0 %.
        let one = shown_of(2, 1003, (&arts, &tables), false, false, false);
        let two = shown_of(2, 1003, (&arts, &tables), false, true, false);
        assert!(one.contains(&"<1116>: +100%".to_owned()), "{one:?}");
        assert!(two.contains(&"<1116>: +0%".to_owned()), "{two:?}");
    }

    #[test]
    fn the_hurled_arts_without_a_weapon_deal_nothing() {
        let values = Values {
            level: 1,
            hero: &Hero {
                kind: 2,
                level: 1,
                arts: &Arts::default(),
                speeds: Speeds {
                    spells: 1.0,
                    weapon_arts: 1.0,
                },
                multipliers: [1.0; KINDS],
                spells: [1.0; KINDS],
                attributes: [10.0; 6],
                spent: [0; 6],
                skills: &[],
                ranged: false,
                day: true,
                rules: &opensacred_rules::fight::Rules::default(),
                halved: false,
                thrown: Thrown::default(),
                night_times: 1.0,
                flight_times: 1.0,
            },
            spell: None,
            weapon: Some(&weapon_art(1013)),
        };
        assert_eq!(values.thrown_ends(None, 2.0), [0, 0]);
        assert_eq!(
            values.thrown_ends(Some([[1.0, 2.0]; KINDS]), 1.0),
            [ftol(4.0 * 1.3 + 0.5), ftol(8.0 * 1.3 + 0.5)]
        );
    }

    #[test]
    fn the_daemons_forms_tell_the_weapon_multiplier_they_raise() {
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![weapon_art(1098), weapon_art(1099), weapon_art(1100)],
        };
        let arts = Arts {
            entries: vec![
                entry(Table::WeaponArts, 1098, 10, 5.0),
                entry(Table::WeaponArts, 1099, 10, 5.0),
                entry(Table::WeaponArts, 1100, 10, 5.0),
            ],
        };
        // 0.02 a level, +20 % at the level 10, of the kind each turns his damage into: the fire
        // form the fire's (1079), the poison form the poison's (1081), the energy form the magic's
        // (1080), as the items' bonus to the weapon's multiplier (1087) words it.
        for (art, kind) in [(1098, 1079), (1099, 1081), (1100, 1080)] {
            let lines = shown(art, &arts, &tables);
            let line = format!("<{kind}> <1087>: +20%");
            assert_eq!(lines.iter().filter(|l| **l == line).count(), 1, "{lines:?}");
        }
        // A form not held is weighed at the level 1: +2 %.
        let not_held = shown(1098, &Arts::default(), &tables);
        assert!(
            not_held.contains(&"<1079> <1087>: +2%".to_owned()),
            "{not_held:?}"
        );
    }

    #[test]
    fn the_attack_bonus_tells_the_strikes_factor() {
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![weapon_art(1001)],
        };
        let arts = Arts {
            entries: vec![entry(Table::WeaponArts, 1001, 2, 5.0)],
        };
        // The strike's 1.3 + 0.125·2 (#1741), where the original's float 1.2999999523 shows 54.
        let lines = shown(1001, &arts, &tables);
        assert_eq!(lines.last().map(String::as_str), Some("<1074>: +55%"));
    }

    #[test]
    fn the_flags_name_where_an_art_may_not_be_made() {
        assert_eq!(restriction(Some(1), None), Some("UI_HORSE_CANTCAST"));
        assert_eq!(restriction(Some(2), None), Some("UI_HORSE_ONLYWITHBOW"));
        assert_eq!(restriction(None, Some(5)), Some("UI_STAT_2H_ONLY"));
        assert_eq!(restriction(Some(0), Some(0)), None);
        // A negative share rounds to the nearest (#1741), where the original's `_ftol` gives −19.
        assert_eq!(per_cent(0.8_f32.into()), -20);
        assert_eq!(per_cent(1.3), 30);
    }

    #[test]
    fn an_arts_next_level_grows_by_bonus_and_spell_damages_cap_at_bolts_limit() {
        // 10 + 5L with base level 1 and bonus 2: t(1,2) = 20, t(2,2) = 25 -> ×1.25 (not 1.2).
        let mut fire = spell(5);
        fire.regeneration = [10, 5];
        fire.effects[1] = [50_000, 0];
        let tables = Tables {
            spells: vec![fire],
            weapon_arts: Vec::new(),
        };
        let mut e = entry(Table::Spells, 5, 1, 20.0);
        e.bonus = 2;
        let arts = Arts { entries: vec![e] };
        // Speeds::spells = 2.0 in shown_next -> 10.0s growing by 1.25 to 12.5s (not 12.0s).
        // Fire 50,000 × 1.5 = 75,000, capped at 65,534 as arts::bolt_damages deals it.
        let lines = shown_next(5, &arts, &tables, true);
        assert_eq!(
            lines[5..],
            [
                "<1107>: 10.0s",
                "<1085>: 65534 = 0+65534+0+0",
                "",
                "<UI_TT_NEXTLEARNEDLEVEL>:",
                "<1107>: 12.5s",
                "<1085>: 65534 = 0+65534+0+0",
            ]
        );
    }

    #[test]
    fn a_not_held_arts_page_tooltip_keeps_every_span_grey() {
        // docs/re/arts.md, "The spells page"; docs/re/interface.md, "The tooltip" (#5352): a
        // not-held art's page tooltip (`0x8B | 0x4000`) renders its restriction line, damage parts
        // and `+` all in `GREY`.
        let mut fire = spell(5);
        fire.flags = 1;
        fire.effects[1] = [10, 5];
        fire.effects[2] = [20, 5];
        fire.effects[3] = [30, 5];
        let tables = Tables {
            spells: vec![fire],
            weapon_arts: Vec::new(),
        };
        let rules = opensacred_rules::fight::Rules::of(None);
        let not_held = Arts::default();
        let held = Arts {
            entries: vec![entry(Table::Spells, 5, 1, 10.0)],
        };
        let text = |name: &str| Some(format!("<{name}>"));
        let id = |n: u32| Some(format!("#{n}"));
        let words = Words {
            text: &text,
            id: &id,
        };
        let make = |arts: &Arts, next: bool| {
            let hero = Hero {
                kind: 3,
                level: 1,
                arts,
                speeds: Speeds {
                    spells: 1.0,
                    weapon_arts: 1.0,
                },
                multipliers: [1.0; KINDS],
                spells: [1.0; KINDS],
                attributes: [0.0; 6],
                spent: [0; 6],
                skills: &[],
                ranged: false,
                day: true,
                rules: &rules,
                halved: false,
                thrown: Thrown::default(),
                night_times: 1.0,
                flight_times: 1.0,
            };
            lines(5, &hero, &tables, &words, next)
        };
        let plain = |line: &Line| -> String {
            line.0
                .iter()
                .map(|piece| match piece {
                    Piece::Text(s, _) => s.as_str(),
                    Piece::Image(..) => "",
                })
                .collect()
        };
        let colours = |ls: &[Line]| -> Vec<u32> {
            ls.iter()
                .flat_map(|line| line.0.iter())
                .map(|piece| match *piece {
                    Piece::Text(_, c) | Piece::Image(_, c) => c,
                })
                .collect()
        };
        // Not held on spells page: restriction line and multi-piece damage line are present, and
        // every span across the entire tooltip is GREY.
        let page_unheld = make(&not_held, true);
        assert!(
            page_unheld
                .iter()
                .any(|l| plain(l) == "<UI_HORSE_CANTCAST>")
        );
        let damage = page_unheld
            .iter()
            .find(|l| plain(l).starts_with("<1085>:"))
            .expect("damage line present");
        assert!(damage.0.len() > 1);
        assert!(colours(&page_unheld).into_iter().all(|c| c == GREY));
        // Held on spells page: restriction stays RED and damage parts keep their colours and WHITE.
        let page_held = make(&held, true);
        let held_colours = colours(&page_held);
        assert!(held_colours.contains(&RED));
        assert!(held_colours.contains(&DAMAGE_COLOURS[0]));
        assert!(held_colours.contains(&WHITE));
        // Not held on bar slot (`next == false`, style `0x8B`): restriction and damage keep colour.
        let slot_unheld = make(&not_held, false);
        let slot_colours = colours(&slot_unheld);
        assert!(slot_colours.contains(&RED));
        assert!(slot_colours.contains(&DAMAGE_COLOURS[0]));
        assert!(slot_colours.contains(&WHITE));
    }

    #[test]
    fn the_daemons_1103_physical_part_takes_multiplier_one() {
        // `0x4D22E0` answers 1.0 for every creature, the Daemon included.
        let mut bolts = weapon_art(1103);
        bolts.factor = [5.0, 0.0];
        bolts.value_58 = [0.0, 0.0];
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![bolts],
        };
        let arts = Arts {
            entries: vec![entry(Table::WeaponArts, 1103, 1, 5.0)],
        };
        let rules = opensacred_rules::fight::Rules::default();
        let hero = Hero {
            kind: 9,
            level: 4,
            arts: &arts,
            speeds: Speeds {
                spells: 1.0,
                weapon_arts: 1.0,
            },
            multipliers: [2.0, 1.0, 3.0, 1.0],
            spells: [1.0; KINDS],
            attributes: [10.0; 6],
            spent: [0; 6],
            skills: &[],
            ranged: false,
            day: true,
            rules: &rules,
            halved: false,
            thrown: Thrown::default(),
            night_times: 1.0,
            flight_times: 1.0,
        };
        let words = Words {
            text: &|name| Some(format!("<{name}>")),
            id: &|id| Some(format!("#{id}")),
        };
        let shown: Vec<String> = lines(1103, &hero, &tables, &words, false)
            .iter()
            .map(texts)
            .collect();
        assert!(
            shown.contains(&"<1085>: 5 = 5+0+0+0".to_owned()),
            "{shown:?}"
        );
    }

    #[test]
    fn the_statistics_window_damage_of_1013_and_1054_takes_their_thrown_damages() {
        // docs/decisions/arts.md, "Arts' tooltips' numbers from their code": 1013 takes
        // `thrown.hurled` by its glance and strike factors, and 1054 takes `thrown.strike` by its
        // strike factor (halved with two weapons), ignoring the passed weapon damages.
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![weapon_art(1013), weapon_art(1054)],
        };
        let arts = Arts {
            entries: vec![
                entry(Table::WeaponArts, 1013, 1, 5.0),
                entry(Table::WeaponArts, 1054, 1, 5.0),
            ],
        };
        let rules = opensacred_rules::fight::Rules::default();
        let strike = [[10.0, 20.0], [0.0, 0.0], [5.0, 5.0], [0.0, 0.0]];
        let hurled = [[8.0, 12.0], [0.0, 0.0], [0.0, 0.0], [2.0, 4.0]];
        let other_weapon = [[99.0, 99.0]; KINDS];
        let hero = |kind, halved, thrown| Hero {
            kind,
            level: 4,
            arts: &arts,
            speeds: Speeds {
                spells: 1.0,
                weapon_arts: 1.0,
            },
            multipliers: [1.0; KINDS],
            spells: [1.0; KINDS],
            attributes: [10.0; 6],
            spent: [0; 6],
            skills: &[],
            ranged: false,
            day: true,
            rules: &rules,
            halved,
            thrown,
            night_times: 1.0,
            flight_times: 1.0,
        };
        let thrown = Thrown {
            strike: Some(strike),
            hurled: Some(hurled),
        };
        // 1013: glance = 1 + 10/200 = 1.05, strike factor = 1.3 (unhalved even with two weapons).
        let glance = rules.glance_factor(&[], 10.0);
        let factor_1013 = glance * f64::from(1.2_f32 + 0.1_f32);
        let expected_1013 = hurled.map(|ends| ends.map(|e| factor_1013 * f64::from(e) + 0.5));
        assert_eq!(
            window_damage(1013, &hero(2, true, thrown), &tables, other_weapon),
            Some(expected_1013)
        );
        // 1054: strike factor = 1.3 whole, 0.65 halved with two weapons.
        let factor_1054 = f64::from(1.2_f32 + 0.1_f32);
        let expected_1054 = strike.map(|ends| ends.map(|e| factor_1054 * f64::from(e) + 0.5));
        assert_eq!(
            window_damage(1054, &hero(1, false, thrown), &tables, other_weapon),
            Some(expected_1054)
        );
        let expected_halved =
            strike.map(|ends| ends.map(|e| 0.5 * factor_1054 * f64::from(e) + 0.5));
        assert_eq!(
            window_damage(1054, &hero(1, true, thrown), &tables, other_weapon),
            Some(expected_halved)
        );
        // Without a weapon in hand, both return zeros.
        assert_eq!(
            window_damage(
                1013,
                &hero(2, false, Thrown::default()),
                &tables,
                other_weapon
            ),
            Some([[0.0; 2]; KINDS])
        );
        assert_eq!(
            window_damage(
                1054,
                &hero(1, false, Thrown::default()),
                &tables,
                other_weapon
            ),
            Some([[0.0; 2]; KINDS])
        );
    }
}
