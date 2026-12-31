//! The lines of a combat art's tooltip (#1694; docs/re/arts.md, "The art's tooltip"), as the
//! bar's art slot asks for them (`0x5893B0` with the flags 0): its name in the hero's class's
//! colour (grey where the hero does not hold it, which colours the rest grey too), red lines
//! where it has mount, bow, cannon, weapon or two-handed restrictions, its short description, its
//! level, its regeneration time over the hero's speed, then its own lines by its id, of its
//! records' values at its level.
//!
//! The spells page asks for them with the flags 1 (#1696): a held art's lines end with the next
//! level's line and its block, its time the entry's scaled by the record's growth.
//!
//! The statistics window's line of the selected art's damage takes its ends from the same values
//! (`window_damage`, #1545).
//!
//! The bow arts' tooltips (docs/decisions/arts.md, "Bow art tooltips match bow execution",
//! "Bow arts' tooltips tell the times they start"), the Dwarf's gun arts (docs/decisions/arts.md,
//! "Dwarf gun arts keep their own tooltips"), the difficulty's scaling of 66, 1003 and 1091
//! (docs/decisions/arts.md, "Arts' tooltips' numbers from their code"), set 42's flag `0x400000`
//! (docs/decisions/arts.md, "Vampiress's form's time with set 42 told as applied") and 1011's
//! value (docs/decisions/interface.md, "Art tooltip's 1011 value whole") depart by their rows.

use opensacred_data::tables::{Arts as Tables, Spell, WeaponArt};
use opensacred_rules::arts::{self, Arts, Speeds};
use opensacred_rules::fight::{self, KINDS};

use super::{Line, Piece, WHITE};

/// The metres a unit of the world's distance tells, as the float `0x890E10` (docs/re/arts.md, "The
/// art's tooltip").
pub(super) const UNIT_METRES: f32 = 0.02;

/// The colours: the restriction's red, the level line's, the grey of an art not held, and the
/// damage's kinds' (fire, magic, poison; the physical in the line's own).
const RED: u32 = 0xFFFF_0000;
const LEVEL: u32 = 0xFFFF_FF80;
const GREY: u32 = 0xFFAF_AFAF;
const DAMAGE_COLOURS: [u32; 3] = [0xFFFF_5A09, 0xFF09_77FF, 0xFF09_FF15];

/// The art id whose record the tooltip shows for `art` (`0x5893B0`, `0x6A6550`): with a bow or
/// crossbow in hand (`ranged`, excluding Dwarf guns; docs/decisions/arts.md, "Dwarf gun arts keep
/// their own tooltips", "Bow art tooltips match bow execution"), a class's `Rundum` becomes
/// [`arts::BOW_RUNDUM`], a class's `Hardhit` becomes [`arts::BOW_HARDHIT`] and a class's `Attacke`
/// becomes [`arts::BOW_ATTACKE`], matching `making::styles::bow_shot` (the Daemon's 1091 keeps its
/// own record).
pub(crate) fn shown_id(art: u16, ranged: bool) -> u16 {
    if !ranged {
        art
    } else if arts::bow_rundum(art) {
        arts::BOW_RUNDUM
    } else if arts::bow_hardhit(art) {
        arts::BOW_HARDHIT
    } else if arts::bow_attacke(art) {
        arts::BOW_ATTACKE
    } else {
        art
    }
}

/// The level at which the shown art `id` strikes when invoked from `art` at `level`: for a
/// non-Wood-Elf class `Attacke` remapped to [`arts::BOW_ATTACKE`], the shot strikes at 1063's own
/// level in play (`0` when not held; `making::order`, docs/decisions/arts.md, "Bow art tooltips
/// match bow execution"), otherwise `level`.
fn struck_level(art: u16, id: u16, level: u32, hero: &Hero) -> u32 {
    if id == arts::BOW_ATTACKE && art != arts::BOW_ATTACKE {
        hero.arts
            .level_in_play(
                arts::BOW_ATTACKE,
                arts::Creature {
                    kind: hero.kind,
                    level: hero.level,
                    player: true,
                },
            )
            .unwrap_or(0)
    } else {
        level
    }
}

/// The hero that the tooltip weighs the art for: its creature type, its level, its arts, their
/// speeds, its damages' multipliers (the stats' `+0x96` and `+0xA6`) and its spells' (`+0x96`
/// and `+0xB6`), its attributes and skills, whether it holds a bow or crossbow (`ranged`,
/// excluding Dwarf guns; docs/decisions/arts.md, "Dwarf gun arts keep their own tooltips"),
/// whether it holds a Dwarf pistol or musket (`gun`), whether the day shows, and the fight's
/// rules.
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
    pub gun: bool,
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
    /// Level used for the shown art's own strike factor, attack bonus and record fields.
    level: u32,
    /// Level of the invoked art, which sets the arrow count of bow `Rundum` and bow `Attacke`
    /// (`arts::bow_rundum_arrows`).
    arrow_level: u32,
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

    /// The summed flat fire damage of the Daemon's Force of Hell (`spells::FORCE`, `0x7C40E0`),
    /// multiplied by her weapon fire multiplier `multipliers[1]`, as `spells::daemons` and
    /// `fight::combat` apply its two stacked `effects::FIRE` entries (docs/decisions/arts.md,
    /// "Arts' tooltips tell every effect").
    fn force_fire_damage(&self) -> i64 {
        let Some(spell) = self.spell else {
            return 0;
        };
        let flat: i64 = opensacred_rules::spells::daemons(spell, self.level)
            .into_iter()
            .filter(|(effect, _)| effect.id == fight::effects::FIRE)
            .map(|(effect, _)| i64::from(effect.whole))
            .sum();
        ftol((float(flat) * f64::from(self.hero.multipliers[1])).max(0.0))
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

    /// The chance to block of the level (`opensacred_rules::arrows::deflection_chance`).
    fn block(&self, id: u16) -> i64 {
        let level = u16::try_from(self.level).unwrap_or(u16::MAX);
        let chance =
            opensacred_rules::arrows::deflection_chance(level, u32::from(id), self.hero.level);
        ftol(100.0 * f64::from(chance))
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
    for line in restrictions(
        id,
        hero.kind,
        spell.map(|s| s.flags),
        weapon.map(|w| w.flags),
        words,
    ) {
        lines.extend(wrapped(&line, CODE, RED));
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
            level: struck_level(art, id, level, hero),
            arrow_level: level,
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

/// Whether the selected art `art`'s statistics damage takes the hero's spell multipliers
/// (`Combat::spells`) rather than weapon damage multipliers (`Combat::multipliers`): spells other
/// than mines `56`, Force of Hell `63` (whose `effects::FIRE` adds into weapon `multipliers[1]`)
/// and `1018` (`0x6A6550`, [`window_damage`]; docs/decisions/interface.md, "Statistics art line
/// and panel match executed art").
pub(crate) fn uses_spell_multipliers(art: u16, ranged: bool, tables: &Tables) -> bool {
    let id = shown_id(art, ranged);
    let weapon_art = tables.weapon_arts.iter().find(|w| w.id == id);
    let cast = weapon_art
        .and_then(|_| arts::cast_spell(id))
        .and_then(|spell| tables.spells.iter().find(|s| s.id == spell));
    let spell = cast.or_else(|| tables.spells.iter().find(|s| s.id == id));
    spell.is_some() && !matches!(id, 56 | opensacred_rules::spells::FORCE | 1018)
}

/// The statistics window's damage of the art `art` (`0x6A6550`, docs/re/character.md, "The
/// hovered lines and their panels"): each kind's least and most at the hero's level of it, a
/// spell's of its record's effects times its multipliers (the traps' times their factor), a
/// weapon art's of the weapon's damages `weapon` (1013's and 1054's of `hero.thrown`, or of its
/// own values) times its factor by the art, without the original's unconditional `+ 0.5` per
/// element (docs/decisions/interface.md, "Statistics art line and panel match executed art");
/// none where the hero holds no such art or neither record is found.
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
    let level = struck_level(art, id, held, hero);
    let weapon_art = tables.weapon_arts.iter().find(|w| w.id == id);
    let cast = weapon_art
        .and_then(|_| arts::cast_spell(id))
        .and_then(|spell| tables.spells.iter().find(|s| s.id == spell));
    let spell = cast.or_else(|| tables.spells.iter().find(|s| s.id == id));
    let values = Values {
        level,
        arrow_level: held,
        hero,
        spell,
        weapon: weapon_art,
    };
    // A spell's: its damages, the mines' and 1018's by the weapon's multipliers, Force of Hell
    // 63's stacked fire damage by the weapon's fire multiplier, the traps' times their factor,
    // both ends alike, with no half added.
    if spell.is_some() {
        if id == opensacred_rules::spells::FORCE {
            let fire = float(values.force_fire_damage());
            return Some([[0.0; 2], [fire, fire], [0.0; 2], [0.0; 2]]);
        }
        let mut damages = values.damages(id == 56 || id == 1018);
        if matches!(id, 1049 | 1050 | 1052) {
            let factor = values.trap();
            damages = damages.map(|d| ftol(float(d) * factor));
        }
        return Some(damages.map(|d| [float(d), float(d)]));
    }
    let weapon_art = weapon_art?;
    let w50 = values.w50();
    let gamma = values.gun();
    let own = |d: f64| [d, d];
    let weapons = weapon.map(|ends| ends.map(f64::from));
    let mut d = [[0.0; 2]; KINDS];
    let f = match id {
        // Explosive arrow 1004 (bow/crossbow only) and Dwarf sweep 1084 (two-handed only) can
        // never execute dual-wielded, so their factor is unhalved even while holding two weapons
        // (docs/decisions/arts.md, "Arts' tooltips tell every effect").
        1004 | 1084 => {
            d = weapons;
            f64::from(arts::factor(weapon_art, held))
        }
        // Kicks take their strike factor (halved with two weapons, and using 1041's record factor
        // rather than the original's hardcoded formula; docs/decisions/arts.md, "Arts' tooltips'
        // numbers from their code"). Wood Elf kick 1064 has no hit point and deals nothing.
        1009 | 1041 | 1060 | 1068 | 1072 | 1076 => {
            d = weapons;
            values.strike()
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
            f64::from(arts::blades(weapon_art, held).1)
        }
        1007 => {
            d = weapons;
            f64::from(fight::scaled(1.0, arts::factor(weapon_art, held)))
        }
        1014 | 1015 | 1031 | 1064 => 1.0,
        1030 => {
            d[0] = own(w50);
            1.0
        }
        1033 => {
            d[0] = own(10.0 * w50);
            1.0
        }
        1016 => {
            let factor = hero.rules.glance_factor(hero.skills, hero.attributes[0]);
            let strikes = arts::glance(weapon_art, held, factor)
                .and_then(|boon| {
                    boon.effects
                        .first()
                        .map(|(effect, _)| f64::from(effect.whole))
                })
                .unwrap_or(0.0);
            d[0] = own(strikes);
            1.0
        }
        // Claw Jump deals clamped physical damage (`arts::claw_quake`; docs/decisions/interface.md,
        // "Statistics art line and panel match executed art").
        1032 => {
            d[0] = own(f64::from(arts::claw_quake(weapon_art, held).1));
            1.0
        }
        // The Dwarf's guns' damages as `arts::gun_damage` and `arts::cannon_damages` deal them
        // (docs/decisions/arts.md, "Arts' tooltips' numbers from their code").
        1085 => {
            d[1] = own(f64::from(arts::gun_damage(
                weapon_art.value_58,
                held,
                hero.multipliers[1],
                gamma,
            )));
            1.0
        }
        1086 => {
            d[0] = own(f64::from(arts::gun_damage(
                weapon_art.factor,
                held,
                hero.multipliers[0],
                gamma,
            )));
            d[1] = own(f64::from(arts::gun_damage(
                weapon_art.value_58,
                held,
                hero.multipliers[1],
                gamma,
            )));
            1.0
        }
        // The cannon's shot crosses physical `W50` with the fire multiplier and fire `W58` with
        // the physical multiplier (`arts::cannon_damages`; docs/decisions/arts.md, "Arts'
        // tooltips' numbers from their code").
        1087 => {
            let shot = arts::cannon_damages(weapon_art, held, hero.multipliers, gamma, true);
            d[0] = own(f64::from(shot[0]));
            d[1] = own(f64::from(shot[1]));
            1.0
        }
        1101 => {
            d[3] = own(f64::from(arts::ring_poison(
                weapon_art,
                held,
                values.daemon(3),
            )));
            1.0
        }
        1102 => {
            d[1] = own(f64::from(arts::ring_poison(
                weapon_art,
                held,
                values.daemon(1),
            )));
            1.0
        }
        1103 => {
            d[0] = own(f64::from(arts::ring_poison(weapon_art, held, 1.0)));
            d[2] = own(f64::from(arts::fan_magic(
                weapon_art,
                held,
                values.daemon(2),
            )));
            1.0
        }
        _ => {
            d = weapons;
            arts::window_level_factor(id, level, weapon_art, hero.halved)
        }
    };
    Some(d.map(|ends| ends.map(|end| f * end)))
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

/// All red restriction lines for `id` and hero creature type `kind`: the record's flag
/// restriction ([`restriction`]), bow/crossbow requirement for `Style::Arrow` (`1004`,
/// `1006`–`1008`) even if record flags omit it, Dwarf cannon requirement (`arts::wants_cannon`),
/// bow/crossbow refusal (`arts::refused_with_bow`), and weapon-in-hand requirement for
/// `Style::Throw` (`1013`) (docs/decisions/arts.md, "Arts' tooltips tell every effect").
fn restrictions(
    id: u16,
    kind: u32,
    spell: Option<u8>,
    weapon: Option<u8>,
    words: &Words,
) -> Vec<String> {
    let mut lines = Vec::new();
    let flag_key = restriction(spell, weapon);
    if let Some(key) = flag_key {
        lines.push(words.of(key));
    }
    if arts::style(id) == Some(arts::Style::Arrow) && flag_key != Some("UI_HORSE_ONLYWITHBOW") {
        lines.push(words.of("UI_HORSE_ONLYWITHBOW"));
    }
    if arts::wants_cannon(id) {
        lines.push(crate::own_texts::text("tooltip-requires-cannon").to_owned());
    }
    if arts::refused_with_bow(kind, id, 7) {
        lines.push(crate::own_texts::text("tooltip-no-ranged").to_owned());
    }
    if arts::style(id) == Some(arts::Style::Throw) {
        lines.push(crate::own_texts::text("tooltip-requires-weapon").to_owned());
    }
    lines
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
    let healing = || {
        let lore = opensacred_rules::fight::magic_lore(v.hero.skills, v.hero.rules);
        v.spell.map_or(0, |s| {
            i64::from(opensacred_rules::spells::healing(s, v.level, lore))
        })
    };
    // The lines of the effects that a spell's objects give by their action 6, of the values that
    // give them (`opensacred_rules::spells::effects`), each by the game's own text: the attack's
    // and the defence's per cent, the four resistances, the speed's per cent, the regeneration of
    // the spells and of the weapon arts, and the regeneration. When `double_non_speed` is true
    // (Wood Elf Speed 37, `0x526625`), every effect other than `effects::SPEEDS` (28) is applied
    // twice (docs/decisions/arts.md, "Arts' tooltips tell every effect").
    let effect_lines = |double_non_speed: bool| -> Vec<Line> {
        let scale = |effect_id: u32| {
            if double_non_speed && effect_id != fight::effects::SPEEDS {
                2.0
            } else {
                1.0
            }
        };
        let per_cent = |effect_id: u32, value: f32| {
            ftol((f64::from(value) * scale(effect_id) * 100.0).round())
        };
        let resistance = |key: &str, effect_id: u32, value: f32| {
            signed(k(key), ftol((f64::from(value) * scale(effect_id)).round()))
        };
        v.spell
            .map(|spell| opensacred_rules::spells::effects(spell, v.level))
            .unwrap_or_default()
            .into_iter()
            .flat_map(|(effect, _)| match effect.id {
                1 => vec![signed_pc(n(1166), per_cent(effect.id, effect.value))],
                2 => vec![signed_pc(n(1167), per_cent(effect.id, effect.value))],
                7 => vec![resistance("INVENTAR_RES_PHYSICAL", effect.id, effect.value)],
                8 => vec![resistance("INVENTAR_RES_FIRE", effect.id, effect.value)],
                9 => vec![resistance("INVENTAR_RES_MAGIC", effect.id, effect.value)],
                10 => vec![resistance("INVENTAR_RES_POISON", effect.id, effect.value)],
                11 => vec![
                    signed_pc(n(1148), per_cent(effect.id, effect.value)),
                    signed_pc(n(1149), per_cent(effect.id, effect.value)),
                ],
                12 => vec![signed_pc(n(1093), per_cent(effect.id, effect.value))],
                28 => vec![signed_pc(n(1098), per_cent(effect.id, effect.value - 1.0))],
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
        3 => vec![whole(n(1070), v.v(0))],
        4 => vec![seconds(
            n(1097),
            v.v(0) + ftol(f64::from(opensacred_rules::spells::WATER_AFTER)),
        )],
        6 | 9 | 10 | 16 | 18 | 19 | 25 | 36 | 40 => vec![duration()],
        5 | 13 | 38 => vec![dmg(v.damages(false))],
        7 | 42 => vec![plain(format!("{}: +{}", n(1073), healing()))],
        8 => vec![duration(), whole(n(1098), v.v(1)), whole(n(1083), v.v(2))],
        11 | 15 | 17 | 23 | 60 | 64 => vec![dmg(v.damages(false)), duration()],
        12 => vec![seconds(n(1097), v.v(0)), whole(n(1104), v.v(1))],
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
        20 => {
            let mut lines = vec![dmg(v.damages(false)), duration()];
            if let Some(area) = opensacred_rules::spells::area(id) {
                lines.push(metres(
                    n(1104),
                    f64::from(UNIT_METRES) * f64::from(area.reach),
                ));
                let classes: Vec<String> = area
                    .classes
                    .iter()
                    .filter_map(|&c| {
                        usize::from(c)
                            .checked_sub(1)
                            .and_then(|i| super::lines::OPPONENTS.get(i))
                            .map(|key| words.of(key))
                    })
                    .collect();
                if !classes.is_empty() {
                    lines.push(plain(format!("{} {}", n(1161), classes.join(", "))));
                }
            }
            lines
        }
        21 => vec![duration(), signed_pc(n(1166), v.e(4))],
        22 => vec![pc(k("CHANCE4BLOCK"), v.block(id)), duration()],
        // The stone skin, fire skin, quickening, speed, shield wall, mana's spring and dwarven
        // armor: every effect that their objects' action 6 gives, from what gives it, omitting
        // zero pairs (like Stone Skin's unused fire resistance) and doubling Speed 37's stacked
        // non-speed effects (docs/decisions/arts.md, "Arts' tooltips tell every effect").
        24 => [
            vec![
                pc(k("CHANCE4BLOCK"), v.block(id)),
                dmg(v.damages(false)),
                duration(),
            ],
            effect_lines(false),
        ]
        .concat(),
        26 => vec![dmg(v.damages(false)), whole(n(1105), v.r(0, 1))],
        33 => vec![dmg(v.damages(false)), whole(n(1105), v.v(0))],
        2 | 27 | 31 | 37 => [vec![duration()], effect_lines(id == 37)].concat(),
        28 => {
            let level = v.hero.level;
            let chance = if v.level == 0 || v.level > level + 3 {
                100
            } else {
                ftol((100.0 / float(3 * i64::from(level + 6 - v.level) + 1)).round())
            };
            vec![
                pc(k("CHANCE4BLOCK"), v.block(id)),
                dmg(v.damages(false)),
                duration(),
                plain(format!(
                    "{} ({}) {chance}% ({level})",
                    k("UI_TT_ENTWAFFNEN"),
                    k("UI_STAT_AGAINST_LEVEL")
                )),
            ]
        }
        29 => vec![
            dmg(v.damages(false)),
            whole(n(1106), v.v(0)),
            metres(
                k("TOOLTIP_RUECKWURF_MAGE"),
                f64::from(UNIT_METRES) * float(v.v(1)),
            ),
        ],
        30 => [
            vec![pc(k("CHANCE4BLOCK"), v.block(id)), duration()],
            effect_lines(false),
        ]
        .concat(),
        32 => vec![duration(), signed_pc(n(1093), v.e(12))],
        34 => vec![whole(n(1106), v.r(0, 1)), dmg(v.damages(false))],
        35 => vec![duration(), dmg(v.damages(false))],
        39 => {
            let s = v.spell?;
            vec![
                dmg(v.damages(false)),
                whole(n(1105), v.r(0, 2)),
                seconds(
                    n(1097),
                    ftol(f64::from(opensacred_rules::spells::thorn_seconds(
                        s, v.level, true,
                    ))),
                ),
            ]
        }
        41 => vec![
            dmg(v.damages(false)),
            whole(n(1105), v.r(0, 2)),
            seconds(n(1097), v.v(1)),
        ],
        55 if spell => vec![
            signed(n(1124), v.v(1)),
            pc(k("UI_STAT_REDUCE_VW"), reduction_percent(v.e(5))),
            duration(),
        ],
        56 if spell => vec![whole(n(1105), v.r(0, 1)), dmg(v.damages(true))],
        57 if spell => {
            let r = [v.e(6), v.e(7), v.e(8), v.e(9)];
            vec![
                signed_pc(n(1167), v.e(5)),
                damage_line(n(1086), r.iter().sum(), r, base),
                whole(n(1101), 0),
                duration(),
            ]
        }
        58 if spell => [effect_lines(false), vec![duration()]].concat(),
        59 if spell => vec![
            signed_pc(n(1166), v.e(4)),
            pc(k("UI_STAT_REDUCE_ENEMY_PHY_RES"), reduction_percent(v.e(6))),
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
        63 if spell => {
            let s = v.spell?;
            let effects = opensacred_rules::spells::daemons(s, v.level);
            let attack: f64 = effects
                .iter()
                .filter(|(effect, _)| effect.id == fight::effects::ATTACK)
                .map(|(effect, _)| f64::from(effect.value))
                .sum();
            let fire_bonus: f64 = effects
                .iter()
                .filter(|(effect, _)| effect.id == fight::effects::DAMAGE + 1)
                .map(|(effect, _)| f64::from(effect.value))
                .sum();
            vec![
                signed_pc(n(1074), ftol((100.0 * attack).round())),
                dmg([0, v.force_fire_damage(), 0, 0]),
                signed_pc(k("UT_FIREDMG_BONUS"), ftol((100.0 * fire_bonus).round())),
                duration(),
            ]
        }
        65 if spell => {
            let s = v.spell?;
            vec![
                dmg(v.damages(false)),
                seconds(
                    k("UI_DAUER_TENTAKEL"),
                    ftol(f64::from(opensacred_rules::spells::tentacle_seconds(
                        s, v.level,
                    ))),
                ),
                seconds(k("UI_DAUER_AURA"), v.v(0)),
            ]
        }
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
        67 if spell => {
            let secs = f64::from(
                opensacred_rules::spells::FEAR_LIFE + opensacred_rules::spells::FEAR_FADES,
            );
            vec![
                pc(k("UI_REDUCED_ATTACK"), ten_thousandth(v.e(4))),
                pc(k("UI_REDUCED_DEFENSE"), ten_thousandth(v.e(5))),
                plain(format!("{}: {secs:.1}s", n(1097))),
            ]
        }
        1000 | 1057 | 1061 | 1065 | 1069 | 1073 | 1078 | 1090 | 1038 => {
            // With a pistol or musket, the Dwarf's 1078 gathers targets within `GUN_RUNDUM_WITHIN`
            // rather than using its melee `W60` radius (docs/decisions/arts.md, "Dwarf gun arts
            // keep their own tooltips"); with a bow or crossbow, 1061 fires
            // `arts::bow_rundum_arrows` arrows rather than using its melee `W60` radius
            // (docs/decisions/arts.md, "Bow art tooltips match bow execution").
            let reach = if id == arts::DWARF_RUNDUM && v.hero.gun {
                metres(
                    n(1083),
                    f64::from(UNIT_METRES) * f64::from(arts::GUN_RUNDUM_WITHIN),
                )
            } else if id == arts::BOW_RUNDUM && v.hero.ranged {
                whole(n(1105), i64::from(arts::bow_rundum_arrows(v.arrow_level)))
            } else {
                plain(format!("{}: +{}%", n(1104), v.w60() - 100))
            };
            vec![
                signed_pc(n(1116), per_cent(v.strike())),
                reach,
                signed_pc(n(1074), v.attack()),
            ]
        }
        1001 | 1058 | 1062 | 1066 | 1070 | 1074 | 1079 | 1002 | 1059 | 1063 | 1067 | 1071
        | 1075 | 1080 | 1092 | 1039 | 1040 => {
            let mut lines = vec![signed_pc(n(1116), per_cent(v.strike()))];
            if id == arts::BOW_ATTACKE && v.hero.ranged {
                lines.push(whole(
                    n(1105),
                    i64::from(arts::bow_rundum_arrows(v.arrow_level)),
                ));
            }
            lines.push(signed_pc(n(1074), v.attack()));
            lines
        }
        1003 => {
            let w = v.weapon?;
            let level = v.hero.level;
            let chance = ftol(100.0 * arts::kick_ratio(v.level, level));
            let (radius, _) = arts::jump_quake(w, v.level);
            let stun = ftol(f64::from(arts::jump_stun(level)));
            vec![
                signed_pc(n(1116), per_cent(v.strike())),
                signed_pc(n(1074), v.attack()),
                metres(n(1104), f64::from(UNIT_METRES) * f64::from(radius)),
                plain(format!(
                    "{} ({}) {chance}% ({level})",
                    k("UI_STAT_STUNNCHANCE"),
                    k("UI_STAT_AGAINST_LEVEL")
                )),
                plain(format!(
                    "{} ({}) {stun}s ({level})",
                    crate::own_texts::text("tooltip-stun-duration"),
                    k("UI_STAT_AGAINST_LEVEL")
                )),
            ]
        }
        1091 => {
            let w = v.weapon?;
            let level = v.hero.level;
            let blast = arts::Blast::of(w, v.level);
            let peak = blast.share(0).unwrap_or(0.0);
            let chance = ftol(100.0 * arts::kick_ratio(v.level, level));
            vec![
                signed_pc(n(1116), per_cent(v.strike())),
                signed_pc(n(1074), v.attack()),
                metres(n(1104), f64::from(UNIT_METRES) * f64::from(blast.most)),
                signed_pc(
                    crate::own_texts::text("tooltip-blast-damage").to_owned(),
                    per_cent(f64::from(peak)),
                ),
                metres(
                    k("TOOLTIP_RUECKWURF_MAGE"),
                    f64::from(UNIT_METRES) * f64::from(blast.strength),
                ),
                plain(format!(
                    "{} ({}) {chance}% ({level})",
                    crate::own_texts::text("tooltip-knockback-chance"),
                    k("UI_STAT_AGAINST_LEVEL")
                )),
            ]
        }
        1004 => {
            let w = v.weapon?;
            vec![
                signed_pc(n(1116), per_cent(f64::from(arts::factor(w, v.level)))),
                signed_pc(n(1074), v.attack()),
            ]
        }
        1012 | 1017 => vec![
            signed_pc(n(1116), per_cent(v.strike())),
            signed_pc(n(1074), v.attack()),
        ],
        1005 => {
            let w = v.weapon?;
            let (effect, secs) = arts::volley(w, v.level);
            let arrows = opensacred_rules::arrows::volley(Some(effect.whole));
            let factor = per_cent(f64::from(v.hero.rules.multi_shot(arrows)));
            let mut lines = vec![
                seconds(n(1097), ftol(f64::from(secs))),
                whole(n(1105), i64::from(arrows)),
            ];
            if factor != 0 {
                lines.push(signed_pc(n(1116), factor));
            }
            lines
        }
        1006 => {
            let w = v.weapon?;
            let (count, level) = arts::spiders(w, v.level, v.hero.level);
            vec![
                whole(n(1105), i64::from(count)),
                whole(n(1070), i64::from(level)),
            ]
        }
        1007 => {
            let w = v.weapon?;
            let factor = per_cent(f64::from(fight::scaled(1.0, arts::factor(w, v.level))));
            let mut lines = Vec::new();
            if factor != 0 {
                lines.push(signed_pc(n(1116), factor));
            }
            lines.push(metres(
                k("TOOLTIP_RUECKWURF_HELF"),
                f64::from(UNIT_METRES) * f64::from(arts::club_knockback(w, v.level)),
            ));
            lines.push(signed_pc(n(1074), v.attack()));
            lines
        }
        1008 => {
            let w = v.weapon?;
            let (secs, factor) = arts::blades(w, v.level);
            vec![
                signed_pc(n(1116), per_cent(f64::from(factor))),
                seconds(n(1097), ftol(f64::from(secs))),
                signed_pc(n(1074), v.attack()),
            ]
        }
        // Every kick, 1041 included, tells its strike factor from its record rather than the
        // original's hardcoded `0.1·L + 1.5` for 1041 (docs/decisions/arts.md, "Arts' tooltips'
        // numbers from their code"). Wood Elf kick 1064 has no strike point in play.
        1009 | 1060 | 1068 | 1072 | 1076 | 1093 | 1041 => {
            let base_60 = v.weapon.map_or(0.0, |w| f64::from(w.value_60[0]));
            let reach = metres(n(1083), f64::from(UNIT_METRES) * base_60 * v.kick());
            vec![
                reach,
                signed_pc(n(1116), per_cent(v.strike())),
                signed_pc(n(1074), v.attack()),
            ]
        }
        1010 => vec![
            signed_pc(
                n(1116),
                per_cent(f64::from(arts::backbreaker_factor(v.level))),
            ),
            signed_pc(n(1074), v.attack()),
        ],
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
        // 1054 strikes as `Kind::Art` (receiving `art_attack_factor`), while 1013 is `Kind::Hurled`.
        1013 => {
            let [least, most] = v.thrown_ends(v.hero.thrown.hurled, v.glance());
            vec![plain(format!("{}: {least} - {most}", n(1085)))]
        }
        1054 => {
            let [least, most] = v.thrown_ends(v.hero.thrown.strike, 1.0);
            vec![
                plain(format!("{}: {least} - {most}", n(1085))),
                signed_pc(n(1074), v.attack()),
            ]
        }
        1021 | 1023 | 1064 => vec![],
        1014 => {
            let w = v.weapon?;
            let radius = f64::from(UNIT_METRES) * f64::from(arts::roar_radius(w, v.level));
            let mage = f64::from(UNIT_METRES) * f64::from(arts::roar_knockback(w, v.level));
            vec![
                metres(n(1104), radius),
                metres(k("TOOLTIP_RUECKWURF_MAGE"), mage),
                seconds(n(1097), ftol(f64::from(arts::roar_hold(w, v.level)))),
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
        1018 => vec![dmg(v.damages(true)), seconds(n(1097), ftol(v.w58()))],
        1019 => vec![
            dmg(v.damages(false)),
            whole(n(1105), i64::from(arts::Bolt::Railgun.count())),
            seconds(n(1097), ftol(v.w58())),
        ],
        1020 => vec![
            signed_pc(n(1116), per_cent(v.strike())),
            signed_pc(n(1074), v.attack()),
            metres(
                k("TOOLTIP_RUECKWURF_HELF"),
                f64::from(UNIT_METRES) * v.w58(),
            ),
            plain(format!("{}: +{}%", n(1104), v.w60() - 100)),
        ],
        // The changeling's night form as long as it lasts at this time of the day, doubled but
        // by day (`opensacred_rules::arts::changeling_seconds`), where the original's line shows
        // the day's alone (docs/decisions/arts.md, "Arts' tooltips tell every effect", "Vampiress's
        // form's time with set 42 told as applied").
        1022 => {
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
        1030 => {
            let w = v.weapon?;
            vec![
                whole(
                    k("TOOLTIP_LEBEN_ABSAUGUNG2"),
                    i64::from(arts::bite_drain(w, v.level)),
                ),
                plain(format!(
                    "{}: {:.1}s",
                    crate::own_texts::text("tooltip-freeze-duration"),
                    arts::BITE_HOLD
                )),
            ]
        }
        1032 => {
            let w = v.weapon?;
            let (radius, damage) = arts::claw_quake(w, v.level);
            let level = v.hero.level;
            let chance = ftol(100.0 * arts::kick_ratio(v.level, level));
            vec![
                metres(n(1104), f64::from(UNIT_METRES) * f64::from(radius)),
                whole(n(1085), ftol(f64::from(damage))),
                plain(format!(
                    "{} ({}) {chance}% ({level})",
                    k("UI_STAT_STUNNCHANCE"),
                    k("UI_STAT_AGAINST_LEVEL")
                )),
                seconds(
                    crate::own_texts::text("tooltip-stun-duration").to_owned(),
                    ftol(f64::from(arts::CLAW_HOLD)),
                ),
            ]
        }
        1034 => {
            let w = v.weapon?;
            vec![
                whole(
                    n(1070),
                    i64::from(arts::raised_level(v.hero.level, v.level)),
                ),
                seconds(n(1097), ftol(f64::from(arts::raised_seconds(w, v.level)))),
            ]
        }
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
            pc(k("CHANCE4BLOCK"), v.block(id)),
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
            let parts = v.damages(false).map(|d| ftol(float(d) * g));
            let line = damage_line(n(1085), parts.iter().sum(), parts, base);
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
        1083 if weapon => {
            let w = v.weapon?;
            vec![
                signed_pc(n(1116), per_cent(f64::from(arts::hurl_factor(w, v.level)))),
                signed_pc(n(1074), v.attack()),
            ]
        }
        1084 if weapon => {
            let w = v.weapon?;
            let radius = f64::from(UNIT_METRES) * f64::from(w.value_58[0]).trunc().max(0.0).sqrt();
            vec![
                signed_pc(n(1116), per_cent(f64::from(arts::factor(w, v.level)))),
                signed_pc(n(1074), v.attack()),
                metres(n(1104), radius),
                signed_pc(
                    crate::own_texts::text("tooltip-splash-damage").to_owned(),
                    per_cent(f64::from(arts::sweep_factor(w, v.level))),
                ),
            ]
        }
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
        // The Dwarf's war cry values from `arts::boon` and `spells::war_cry_shared`, where
        // followers receive half of `W58` for both attack and defence (`0x516582`–`0x5165C7`;
        // docs/decisions/arts.md, "Arts' tooltips' numbers from their code").
        1089 if weapon => {
            let w = v.weapon?;
            let boon = arts::boon(w, v.level, 1.0)?;
            let shared = opensacred_rules::spells::war_cry_shared(&boon.effects);
            let pct = |effects: &[(fight::Effect, f32)], effect_id: u32| {
                effects
                    .iter()
                    .find(|(effect, _)| effect.id == effect_id)
                    .map_or(0, |(effect, _)| {
                        ftol((100.0 * f64::from(effect.value)).round())
                    })
            };
            let secs = boon
                .effects
                .first()
                .map_or(0, |&(_, seconds)| ftol(f64::from(seconds)));
            vec![
                plain(format!(
                    "{}: {:+}% ({}: {:+}%)",
                    n(1166),
                    pct(&boon.effects, fight::effects::ATTACK),
                    k("UI_STAT_ON_ALLIES"),
                    pct(&shared, fight::effects::ATTACK)
                )),
                plain(format!(
                    "{}: {:+}% ({}: {:+}%)",
                    n(1167),
                    pct(&boon.effects, fight::effects::DEFENCE),
                    k("UI_STAT_ON_ALLIES"),
                    pct(&shared, fight::effects::DEFENCE)
                )),
                seconds(n(1097), secs),
            ]
        }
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
            seconds(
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

/// The per cent reduced when a stat is divided by `x / 100`, `round((1 − 100/x) · 100)` (`0` when
/// `x <= 0`), for labels without `"to"` (`UI_STAT_REDUCE_VW`, `UI_STAT_REDUCE_ENEMY_PHY_RES`;
/// docs/decisions/arts.md, "Arts' tooltips' numbers from their code").
fn reduction_percent(x: i64) -> i64 {
    if x <= 0 {
        0
    } else {
        ftol(((1.0 - 100.0 / float(x)) * 100.0).round())
    }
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
            gun: false,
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
        // 1054's blades the strike's 15 to 25 by its factor 1.3: 20 - 33, plus Attack bonus.
        let blades = shown(1054, &arts, &tables);
        assert!(blades.contains(&"<1085>: 20 - 33".to_owned()), "{blades:?}");
        assert!(blades.contains(&"<1074>: +43%".to_owned()), "{blades:?}");
        // 1013's weapon its own 10 to 16 by the glance factor 1 + 10/200, then by 1.3: 14 - 22,
        // without Attack bonus (`Kind::Hurled`).
        let hurled = shown(1013, &arts, &tables);
        assert_eq!(hurled.last().map(String::as_str), Some("<1085>: 14 - 22"));
        assert!(
            !hurled.iter().any(|l| l.starts_with("<1074>:")),
            "{hurled:?}"
        );
        // The Gladiator's hurled weapon whole with two weapons, the blades halved: 10 - 16.
        let gladiators = shown_of(2, 1013, (&arts, &tables), false, true, false);
        assert_eq!(
            gladiators.last().map(String::as_str),
            Some("<1085>: 14 - 22")
        );
        let halved = shown_halved(1054, &arts, &tables, false, true);
        assert!(halved.contains(&"<1085>: 10 - 16".to_owned()), "{halved:?}");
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
            arrow_level: 1,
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
                gun: false,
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
                gun: false,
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
            gun: false,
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
            gun: false,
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
        let expected_1013 = hurled.map(|ends| ends.map(|e| factor_1013 * f64::from(e)));
        assert_eq!(
            window_damage(1013, &hero(2, true, thrown), &tables, other_weapon),
            Some(expected_1013)
        );
        // 1054: strike factor = 1.3 whole, 0.65 halved with two weapons.
        let factor_1054 = f64::from(1.2_f32 + 0.1_f32);
        let expected_1054 = strike.map(|ends| ends.map(|e| factor_1054 * f64::from(e)));
        assert_eq!(
            window_damage(1054, &hero(1, false, thrown), &tables, other_weapon),
            Some(expected_1054)
        );
        let expected_halved = strike.map(|ends| ends.map(|e| 0.5 * factor_1054 * f64::from(e)));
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

    #[test]
    fn window_damage_crosses_multipliers_for_dwarf_cannon_1087() {
        let mut cannon = weapon_art(1087);
        cannon.factor = [10.0, 0.0];
        cannon.value_58 = [4.0, 0.0];
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![cannon],
        };
        let arts = Arts {
            entries: vec![entry(Table::WeaponArts, 1087, 1, 5.0)],
        };
        let rules = opensacred_rules::fight::Rules::default();
        let multipliers = [2.0, 5.0, 1.0, 1.0];
        let hero = Hero {
            kind: 8,
            level: 10,
            arts: &arts,
            speeds: Speeds {
                spells: 1.0,
                weapon_arts: 1.0,
            },
            multipliers,
            spells: [1.0; KINDS],
            attributes: [10.0; 6],
            spent: [0; 6],
            skills: &[],
            ranged: false,
            gun: false,
            day: true,
            rules: &rules,
            halved: false,
            thrown: Thrown::default(),
            night_times: 1.0,
            flight_times: 1.0,
        };
        let gamma = Values {
            level: 1,
            arrow_level: 1,
            hero: &hero,
            spell: None,
            weapon: Some(&tables.weapon_arts[0]),
        }
        .gun();
        let shot = arts::cannon_damages(&tables.weapon_arts[0], 1, multipliers, gamma, true);
        let expected_phys = f64::from(shot[0]);
        let expected_fire = f64::from(shot[1]);
        let got = window_damage(1087, &hero, &tables, [[0.0; 2]; KINDS]).unwrap();
        assert!((got[0][0] - expected_phys).abs() < 1e-6);
        assert!((got[0][1] - expected_phys).abs() < 1e-6);
        assert!((got[1][0] - expected_fire).abs() < 1e-6);
        assert!((got[1][1] - expected_fire).abs() < 1e-6);
        assert_eq!(got[2], [0.0, 0.0]);
        assert_eq!(got[3], [0.0, 0.0]);
    }

    #[test]
    fn vampiress_kick_1041_and_dual_wield_window_damage_match_strike_factor() {
        let mut kick = weapon_art(1041);
        kick.factor = [0.8, 0.1];
        kick.value_60 = [100, 0];
        let mut hardhit = weapon_art(1001);
        hardhit.factor = [1.4, 0.2];
        let mut jump = weapon_art(1003);
        jump.value_58 = [1.8, 0.2];
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![kick, hardhit, jump],
        };
        let arts = Arts {
            entries: vec![
                entry(Table::WeaponArts, 1041, 1, 5.0),
                entry(Table::WeaponArts, 1001, 1, 5.0),
                entry(Table::WeaponArts, 1003, 1, 5.0),
            ],
        };
        // Vampiress 1041 at level 1: factor 0.8 + 0.1 = 0.9 -> -10% single, -55% dual-wield.
        let one = shown_of(7, 1041, (&arts, &tables), false, false, false);
        let two = shown_of(7, 1041, (&arts, &tables), false, true, false);
        assert!(one.contains(&"<1116>: -10%".to_owned()), "{one:?}");
        assert!(two.contains(&"<1116>: -55%".to_owned()), "{two:?}");

        let rules = opensacred_rules::fight::Rules::default();
        let make_hero = |kind, halved| Hero {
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
            gun: false,
            day: true,
            rules: &rules,
            halved,
            thrown: Thrown::default(),
            night_times: 1.0,
            flight_times: 1.0,
        };
        let weapon = [[100.0, 200.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]];

        // 1041 window_damage: 0.9 single, 0.45 dual-wield.
        let d_1041_one = window_damage(1041, &make_hero(7, false), &tables, weapon).unwrap();
        let d_1041_two = window_damage(1041, &make_hero(7, true), &tables, weapon).unwrap();
        assert!((d_1041_one[0][0] - 90.0).abs() < 1e-4);
        assert!((d_1041_two[0][0] - 45.0).abs() < 1e-4);

        // 1001 window_damage: 1.6 single, 0.8 dual-wield.
        let d_1001_one = window_damage(1001, &make_hero(2, false), &tables, weapon).unwrap();
        let d_1001_two = window_damage(1001, &make_hero(2, true), &tables, weapon).unwrap();
        assert!((d_1001_one[0][0] - 160.0).abs() < 1e-4);
        assert!((d_1001_two[0][0] - 80.0).abs() < 1e-4);

        // 1003 window_damage: 2.0 single, 1.0 dual-wield.
        let d_1003_one = window_damage(1003, &make_hero(2, false), &tables, weapon).unwrap();
        let d_1003_two = window_damage(1003, &make_hero(2, true), &tables, weapon).unwrap();
        assert!((d_1003_one[0][0] - 200.0).abs() < 1e-4);
        assert!((d_1003_two[0][0] - 100.0).abs() < 1e-4);
    }

    #[test]
    fn spiders_1006_and_roar_1014_respect_rule_clamps() {
        let mut spiders = weapon_art(1006);
        spiders.value_60 = [1, 0];
        spiders.value_68 = [100, 0];
        let mut roar = weapon_art(1014);
        roar.factor = [150.0, 10.0];
        roar.value_58 = [3.0, 0.5];
        roar.value_60 = [1, 0];
        roar.value_68 = [0, 50];
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![spiders, roar],
        };
        let arts = Arts {
            entries: vec![
                entry(Table::WeaponArts, 1006, 1, 5.0),
                entry(Table::WeaponArts, 1014, 1, 5.0),
            ],
        };
        // 1006 clamps spider count to at least 1 even when numerator < denominator.
        let spider_lines = shown(1006, &arts, &tables);
        assert!(
            spider_lines.contains(&"<1105>: 1".to_owned()),
            "{spider_lines:?}"
        );
        // 1014 clamps roar knockback to at least 10 world units (0.20 m).
        let roar_lines = shown(1014, &arts, &tables);
        assert!(
            roar_lines.contains(&"<TOOLTIP_RUECKWURF_MAGE>: 0.20m".to_owned()),
            "{roar_lines:?}"
        );
    }

    #[test]
    fn dwarf_gun_arts_keep_own_record_and_1078_shows_gun_range() {
        // docs/decisions/arts.md, "Dwarf gun arts keep their own tooltips": holding a pistol or
        // musket (`ranged = false, gun = true`) keeps 1078 and 1079 on their own records and
        // replaces 1078's melee radius with its 20.00m gun-gathering range.
        let mut wrath = weapon_art(1078);
        wrath.name = 8282;
        wrath.short_description = 9182;
        wrath.factor = [0.8, 0.1];
        wrath.value_60 = [160, 20];
        wrath.flags = 1;
        let mut heavy = weapon_art(1079);
        heavy.name = 8283;
        heavy.short_description = 9183;
        heavy.factor = [1.4, 0.2];
        heavy.flags = 1;
        let mut bow_rundum = weapon_art(1061);
        bow_rundum.name = 8264;
        bow_rundum.short_description = 9164;
        bow_rundum.factor = [0.7, 0.05];
        bow_rundum.flags = 2;
        let mut bow_hardhit = weapon_art(1062);
        bow_hardhit.name = 8265;
        bow_hardhit.short_description = 9165;
        bow_hardhit.factor = [1.2, 0.1];
        bow_hardhit.flags = 2;
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![wrath, heavy, bow_rundum, bow_hardhit],
        };
        let arts = Arts {
            entries: vec![
                entry(Table::WeaponArts, 1078, 1, 8.0),
                entry(Table::WeaponArts, 1079, 1, 10.0),
            ],
        };
        let rules = opensacred_rules::fight::Rules::default();
        let make_hero = |ranged, gun| Hero {
            kind: 8,
            level: 10,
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
            ranged,
            gun,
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
        // With a gun: 1078 keeps Dwarf name/description, factor -10% (0.9), and shows 20.00m range
        // instead of melee Radius +80%.
        let gun_hero = make_hero(false, true);
        let wrath_gun: Vec<String> = lines(1078, &gun_hero, &tables, &words, true)
            .iter()
            .map(texts)
            .collect();
        assert_eq!(wrath_gun[0], "#8282", "{wrath_gun:?}");
        assert!(wrath_gun.contains(&"#9182".to_owned()), "{wrath_gun:?}");
        assert!(
            wrath_gun.contains(&"<1116>: -10%".to_owned()),
            "{wrath_gun:?}"
        );
        assert!(
            wrath_gun.contains(&"<1083>: 20.00m".to_owned()),
            "{wrath_gun:?}"
        );
        assert!(
            !wrath_gun.iter().any(|l| l.starts_with("<1104>:")),
            "{wrath_gun:?}"
        );
        // With melee weapon: 1078 shows melee Radius +80% instead of gun range.
        let melee_hero = make_hero(false, false);
        let wrath_melee: Vec<String> = lines(1078, &melee_hero, &tables, &words, false)
            .iter()
            .map(texts)
            .collect();
        assert!(
            wrath_melee.contains(&"<1104>: +80%".to_owned()),
            "{wrath_melee:?}"
        );
        assert!(
            !wrath_melee.iter().any(|l| l.starts_with("<1083>:")),
            "{wrath_melee:?}"
        );
        // With a gun: 1079 keeps its own name/factor (+60%) and window_damage uses 1.6 (not 1062's 1.3).
        let heavy_gun: Vec<String> = lines(1079, &gun_hero, &tables, &words, false)
            .iter()
            .map(texts)
            .collect();
        assert_eq!(heavy_gun[0], "#8283", "{heavy_gun:?}");
        assert!(
            heavy_gun.contains(&"<1116>: +60%".to_owned()),
            "{heavy_gun:?}"
        );
        let weapon = [[100.0, 100.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]];
        let d_1078 = window_damage(1078, &gun_hero, &tables, weapon).unwrap();
        let d_1079 = window_damage(1079, &gun_hero, &tables, weapon).unwrap();
        assert!((d_1078[0][0] - 90.0).abs() < 1e-4, "{d_1078:?}");
        assert!((d_1079[0][0] - 160.0).abs() < 1e-4, "{d_1079:?}");
        assert_eq!(d_1078[1], [0.0, 0.0]);
    }

    #[test]
    fn claw_jump_1032_and_zero_damage_arts_in_window_damage() {
        let mut claw = weapon_art(1032);
        claw.value_58 = [5.0, 10.0];
        let mut huge_claw = weapon_art(1032);
        huge_claw.value_58 = [70_000.0, 0.0];
        let war_cry = weapon_art(1089);
        let tables = Tables {
            spells: vec![spell(5), spell(56)],
            weapon_arts: vec![claw, war_cry],
        };
        let arts = Arts {
            entries: vec![
                entry(Table::WeaponArts, 1032, 3, 5.0),
                entry(Table::WeaponArts, 1089, 1, 5.0),
            ],
        };
        let rules = opensacred_rules::fight::Rules::default();
        let hero = Hero {
            kind: 7,
            level: 10,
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
            gun: false,
            day: true,
            rules: &rules,
            halved: false,
            thrown: Thrown::default(),
            night_times: 1.0,
            flight_times: 1.0,
        };
        // 1032 deals physical damage (d[0]), not fire (d[1]), at 5 + 10*3 = 35.
        let d_claw = window_damage(1032, &hero, &tables, [[100.0, 100.0]; KINDS]).unwrap();
        assert_eq!(d_claw, [[35.0, 35.0], [0.0; 2], [0.0; 2], [0.0; 2]]);
        // Clamped at 65,534 via `arts::claw_quake`.
        let huge_tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![huge_claw],
        };
        let d_huge = window_damage(1032, &hero, &huge_tables, [[0.0; 2]; KINDS]).unwrap();
        assert_eq!(d_huge, [[65_534.0, 65_534.0], [0.0; 2], [0.0; 2], [0.0; 2]]);
        // Zero-damage weapon art (War Cry 1089) stays all zeros (no +0.5 -> 2-2).
        let d_cry = window_damage(
            1089,
            &hero,
            &tables,
            [[50.0, 80.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        )
        .unwrap();
        assert_eq!(d_cry, [[0.0; 2]; KINDS]);
        // `uses_spell_multipliers`: true for spells (5), false for mines (56) and weapon arts (1032).
        assert!(uses_spell_multipliers(5, false, &tables));
        assert!(!uses_spell_multipliers(56, false, &tables));
        assert!(!uses_spell_multipliers(1032, false, &tables));
    }

    #[test]
    fn bow_remapping_keeps_daemon_1091_and_remaps_attacke_to_1063_with_arrow_counts() {
        // docs/decisions/arts.md, "Bow art tooltips match bow execution".
        let mut rundum = weapon_art(1057);
        rundum.name = 1057;
        rundum.value_60 = [140, 20];
        let mut attacke = weapon_art(1059);
        attacke.name = 1059;
        attacke.regeneration = [4.0, 0.5];
        attacke.factor = [1.2, 0.1];
        let mut bow_rundum = weapon_art(arts::BOW_RUNDUM);
        bow_rundum.name = 1061;
        bow_rundum.regeneration = [7.0, 1.0];
        bow_rundum.factor = [0.7, 0.05];
        bow_rundum.value_60 = [130, 10];
        let mut bow_hardhit = weapon_art(arts::BOW_HARDHIT);
        bow_hardhit.name = 1062;
        bow_hardhit.factor = [1.5, 0.2];
        let mut bow_attacke = weapon_art(arts::BOW_ATTACKE);
        bow_attacke.name = 1063;
        bow_attacke.regeneration = [6.0, 1.0];
        bow_attacke.factor = [0.8, 0.1];
        let mut descent = weapon_art(1091);
        descent.name = 1091;
        descent.factor = [1.35, 0.15];
        let mut daemon_attacke = weapon_art(1092);
        daemon_attacke.name = 1092;
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![
                rundum,
                attacke,
                bow_rundum,
                bow_hardhit,
                bow_attacke,
                descent,
                daemon_attacke,
            ],
        };
        assert_eq!(shown_id(1091, true), 1091);
        assert_eq!(shown_id(1090, true), 1090);
        assert_eq!(shown_id(1059, true), arts::BOW_ATTACKE);
        assert_eq!(shown_id(1092, true), arts::BOW_ATTACKE);
        assert_eq!(shown_id(1059, false), 1059);

        let rules = opensacred_rules::fight::Rules::default();
        fn make_hero<'a>(
            kind: u32,
            arts: &'a Arts,
            rules: &'a opensacred_rules::fight::Rules,
            ranged: bool,
        ) -> Hero<'a> {
            Hero {
                kind,
                level: 10,
                arts,
                speeds: Speeds {
                    spells: 1.0,
                    weapon_arts: 1.0,
                },
                multipliers: [1.0; KINDS],
                spells: [1.0; KINDS],
                attributes: [10.0; 6],
                spent: [0; 6],
                skills: &[],
                ranged,
                gun: false,
                day: true,
                rules,
                halved: false,
                thrown: Thrown::default(),
                night_times: 1.0,
                flight_times: 1.0,
            }
        }
        let words = Words {
            text: &|name| Some(format!("<{name}>")),
            id: &|id| Some(format!("#{id}")),
        };
        let weapon = [[100.0, 100.0], [0.0; 2], [0.0; 2], [0.0; 2]];

        // Daemon 1091 with a bow keeps 1091's name, blast/knockback lines, strike factor (+65% at
        // L2), and window_damage (1.65 -> 165.0), never mapping to 1062.
        let daemon_arts = Arts {
            entries: vec![entry(Table::WeaponArts, 1091, 2, 10.0)],
        };
        let daemon = make_hero(9, &daemon_arts, &rules, true);
        let d_lines: Vec<String> = lines(1091, &daemon, &tables, &words, false)
            .iter()
            .map(texts)
            .collect();
        assert_eq!(d_lines[0], "#1091", "{d_lines:?}");
        assert!(d_lines.contains(&"<1116>: +65%".to_owned()), "{d_lines:?}");
        assert!(
            d_lines
                .iter()
                .any(|l| l.starts_with("Knockback chance (<UI_STAT_AGAINST_LEVEL>)")),
            "{d_lines:?}"
        );
        assert!(
            !d_lines
                .iter()
                .any(|l| l.starts_with("<UI_STAT_STUNNCHANCE>")),
            "{d_lines:?}"
        );
        let d_1091 = window_damage(1091, &daemon, &tables, weapon).unwrap();
        assert!((d_1091[0][0] - 165.0).abs() < 1e-4, "{d_1091:?}");

        // Gladiator 1059 (L2) with a bow remaps to 1063 at 1063's held level (0 -> -20%, +30%),
        // keeps 1059's regen time (8.0s -> 8.8s) and arrow count (3 -> 4), and window_damage uses
        // 0.8 (80.0).
        let glad_arts = Arts {
            entries: vec![
                entry(Table::WeaponArts, 1057, 2, 9.0),
                entry(Table::WeaponArts, 1059, 2, 8.0),
            ],
        };
        let glad_bow = make_hero(2, &glad_arts, &rules, true);
        let atk_bow: Vec<String> = lines(1059, &glad_bow, &tables, &words, true)
            .iter()
            .map(texts)
            .collect();
        assert_eq!(atk_bow[0], "#1063", "{atk_bow:?}");
        assert_eq!(
            atk_bow[5..],
            [
                "<1107>: 8.0s",
                "<1116>: -20%",
                "<1105>: 3",
                "<1074>: +30%",
                "",
                "<UI_TT_NEXTLEARNEDLEVEL>:",
                "<1107>: 8.8s",
                "<1116>: -20%",
                "<1105>: 4",
                "<1074>: +30%",
            ]
        );
        let d_1059_bow = window_damage(1059, &glad_bow, &tables, weapon).unwrap();
        assert!((d_1059_bow[0][0] - 80.0).abs() < 1e-4, "{d_1059_bow:?}");

        // Gladiator 1057 (L2) with a bow shows arrow count (<1105>: 3 -> 4) instead of melee
        // radius (<1104>).
        let rund_bow: Vec<String> = lines(1057, &glad_bow, &tables, &words, true)
            .iter()
            .map(texts)
            .collect();
        assert_eq!(rund_bow[0], "#1061", "{rund_bow:?}");
        assert!(rund_bow.contains(&"<1105>: 3".to_owned()), "{rund_bow:?}");
        assert!(rund_bow.contains(&"<1105>: 4".to_owned()), "{rund_bow:?}");
        assert!(
            !rund_bow.iter().any(|l| l.starts_with("<1104>:")),
            "{rund_bow:?}"
        );

        // Wood Elf holding 1061 and 1063 (L2): with a bow uses own level L for 1063 (+0%, +55%,
        // 3 arrows -> +10%, +68%, 4 arrows) and arrow count on 1061; in melee keeps melee radius
        // on 1061 and omits arrow count on both.
        let elf_arts = Arts {
            entries: vec![
                entry(Table::WeaponArts, 1061, 2, 7.0),
                entry(Table::WeaponArts, 1063, 2, 8.0),
            ],
        };
        let elf_bow = make_hero(5, &elf_arts, &rules, true);
        let elf_1063_bow: Vec<String> = lines(1063, &elf_bow, &tables, &words, true)
            .iter()
            .map(texts)
            .collect();
        assert!(
            elf_1063_bow.contains(&"<1116>: +0%".to_owned()),
            "{elf_1063_bow:?}"
        );
        assert!(
            elf_1063_bow.contains(&"<1105>: 3".to_owned()),
            "{elf_1063_bow:?}"
        );
        assert!(
            elf_1063_bow.contains(&"<1074>: +55%".to_owned()),
            "{elf_1063_bow:?}"
        );
        assert!(
            elf_1063_bow.contains(&"<1116>: +10%".to_owned()),
            "{elf_1063_bow:?}"
        );
        assert!(
            elf_1063_bow.contains(&"<1105>: 4".to_owned()),
            "{elf_1063_bow:?}"
        );
        let d_1063_elf = window_damage(1063, &elf_bow, &tables, weapon).unwrap();
        assert!((d_1063_elf[0][0] - 100.0).abs() < 1e-4, "{d_1063_elf:?}");

        let elf_melee = make_hero(5, &elf_arts, &rules, false);
        let elf_1061_melee: Vec<String> = lines(1061, &elf_melee, &tables, &words, false)
            .iter()
            .map(texts)
            .collect();
        assert!(
            elf_1061_melee.contains(&"<1104>: +50%".to_owned()),
            "{elf_1061_melee:?}"
        );
        assert!(
            !elf_1061_melee.iter().any(|l| l.starts_with("<1105>:")),
            "{elf_1061_melee:?}"
        );
        let elf_1063_melee: Vec<String> = lines(1063, &elf_melee, &tables, &words, false)
            .iter()
            .map(texts)
            .collect();
        assert!(
            !elf_1063_melee.iter().any(|l| l.starts_with("<1105>:")),
            "{elf_1063_melee:?}"
        );
    }

    #[test]
    fn force_of_hell_63_and_speed_37_show_doubled_stacked_effects() {
        let mut force = spell(63);
        force.effects[1] = [4, 1];
        force.effects[4] = [20, 20];
        force.values[0] = [29, 1];
        force.values[1] = [25, 5];
        let mut speed = spell(37);
        speed.effects[4] = [10, 7];
        speed.effects[10] = [13, 2];
        speed.values[0] = [19, 1];
        let tables = Tables {
            spells: vec![force, speed],
            weapon_arts: Vec::new(),
        };
        let arts = Arts {
            entries: vec![
                entry(Table::Spells, 63, 1, 10.0),
                entry(Table::Spells, 37, 1, 10.0),
            ],
        };
        let rules = opensacred_rules::fight::Rules::default();
        let hero = Hero {
            kind: 9,
            level: 10,
            arts: &arts,
            speeds: Speeds {
                spells: 1.0,
                weapon_arts: 1.0,
            },
            multipliers: [1.0, 2.0, 1.0, 1.0],
            spells: [1.0, 5.0, 1.0, 1.0],
            attributes: [10.0; 6],
            spent: [0; 6],
            skills: &[],
            ranged: false,
            gun: false,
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
        // 63 at L1: two stacked copies -> Attack +80%, flat fire 2*5=10 * multipliers[1](2.0)=20
        // (not spells[1]=5.0), Fire damage bonus +60%, Duration 30s.
        let force_lines: Vec<String> = lines(63, &hero, &tables, &words, false)
            .iter()
            .map(texts)
            .collect();
        assert_eq!(
            force_lines[5..],
            [
                "<1107>: 10.0s",
                "<1074>: +80%",
                "<1085>: 20 = 0+20+0+0",
                "<UT_FIREDMG_BONUS>: +60%",
                "<1097>: 30s",
            ]
        );
        assert!(!uses_spell_multipliers(63, false, &tables));
        let d_63 = window_damage(63, &hero, &tables, [[0.0; 2]; KINDS]).unwrap();
        assert_eq!(d_63, [[0.0; 2], [20.0, 20.0], [0.0; 2], [0.0; 2]]);
        // 37 at L1: Attack doubled (+34%), Speed single (+15%), Duration 20s.
        let speed_lines = shown(37, &arts, &tables);
        assert_eq!(
            speed_lines[5..],
            [
                "<1107>: 5.0s",
                "<1097>: 20s",
                "<1166>: +34%",
                "<1098>: +15%",
            ]
        );
    }

    #[test]
    fn multi_shot_stone_skin_changeling_awakening_and_kick_1064_match_execution() {
        let mut stone_skin = spell(2);
        stone_skin.effects[5] = [15, 5];
        stone_skin.effects[6] = [25, 40];
        stone_skin.effects[7] = [0, 0];
        stone_skin.effects[9] = [10, 15];
        stone_skin.values[0] = [44, 1];
        let mut multi = weapon_art(1005);
        multi.factor = [50.0, 144.0];
        multi.value_58 = [77.0, 20.0];
        multi.value_60 = [20, 0];
        multi.flags = 2;
        let mut changeling_back = weapon_art(1023);
        changeling_back.factor = [0.0, 0.0];
        let mut awakening = weapon_art(1034);
        awakening.factor = [27.0, 3.0];
        let mut welf_kick = weapon_art(1064);
        welf_kick.factor = [0.72, 0.08];
        welf_kick.value_60 = [1000, 0];
        let tables = Tables {
            spells: vec![stone_skin],
            weapon_arts: vec![multi, changeling_back, awakening, welf_kick],
        };
        let arts = Arts {
            entries: vec![
                entry(Table::Spells, 2, 1, 10.0),
                entry(Table::WeaponArts, 1005, 1, 10.0),
                entry(Table::WeaponArts, 1023, 1, 3.0),
                entry(Table::WeaponArts, 1034, 2, 10.0),
                entry(Table::WeaponArts, 1064, 1, 5.0),
            ],
        };
        // Stone Skin 2 omits dead Fire Resistance: +0.
        let s2 = shown(2, &arts, &tables);
        assert!(
            !s2.iter().any(|l| l.contains("INVENTAR_RES_FIRE")),
            "{s2:?}"
        );
        assert!(s2.contains(&"<1167>: +20%".to_owned()), "{s2:?}");
        assert!(
            s2.contains(&"<INVENTAR_RES_PHYSICAL>: +65".to_owned()),
            "{s2:?}"
        );
        assert!(
            s2.contains(&"<INVENTAR_RES_POISON>: +25".to_owned()),
            "{s2:?}"
        );
        // Multi-Shot 1005 omits Attack and shows per-arrow damage penalty (0.83^2 -> -31%).
        let m = shown(1005, &arts, &tables);
        assert!(!m.iter().any(|l| l.starts_with("<1074>:")), "{m:?}");
        assert!(m.contains(&"<1097>: 20s".to_owned()), "{m:?}");
        assert!(m.contains(&"<1105>: 2".to_owned()), "{m:?}");
        assert!(m.contains(&"<1116>: -31%".to_owned()), "{m:?}");
        // Changeling night->day 1023 omits Duration: 0s.
        let c = shown(1023, &arts, &tables);
        assert_eq!(c.last().map(String::as_str), Some("<1107>: 3.0s"));
        // Awakening 1034 at L2 with hero L4: raised level = floor(3*2 + 0.4*4) = 7, secs = 66s.
        let a = shown(1034, &arts, &tables);
        assert!(a.contains(&"<1070>: 7".to_owned()), "{a:?}");
        assert!(a.contains(&"<1097>: 66s".to_owned()), "{a:?}");
        // Wood Elf Kick 1064 has no strike point: no effect lines and zero window_damage.
        let k = shown(1064, &arts, &tables);
        assert_eq!(k.last().map(String::as_str), Some("<1107>: 5.0s"));
        let rules = opensacred_rules::fight::Rules::default();
        let hero = Hero {
            kind: 5,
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
            gun: false,
            day: true,
            rules: &rules,
            halved: false,
            thrown: Thrown::default(),
            night_times: 1.0,
            flight_times: 1.0,
        };
        assert_eq!(
            window_damage(1064, &hero, &tables, [[100.0, 200.0]; KINDS]),
            Some([[0.0; 2]; KINDS])
        );
    }

    #[test]
    fn greed_55_steel_59_fear_67_and_charge_1091_jump_1003_match_execution() {
        let mut greed = spell(55);
        greed.effects[5] = [100, 10];
        greed.values[0] = [19, 1];
        greed.values[1] = [15, 5];
        let mut steel = spell(59);
        steel.effects[4] = [15, 10];
        steel.effects[6] = [100, 15];
        steel.values[0] = [29, 1];
        let mut fear = spell(67);
        fear.effects[4] = [110, 10];
        fear.effects[5] = [110, 10];
        fear.values[0] = [25, 0];
        let mut jump = weapon_art(1003);
        jump.factor = [190.0, 10.0];
        jump.value_58 = [1.8, 0.2];
        let mut charge = weapon_art(1091);
        charge.factor = [1.35, 0.15];
        charge.value_58 = [150.0, 2.0];
        charge.value_60 = [400, 20];
        let tables = Tables {
            spells: vec![greed, steel, fear],
            weapon_arts: vec![jump, charge],
        };
        let arts = Arts {
            entries: vec![
                entry(Table::Spells, 55, 1, 6.0),
                entry(Table::Spells, 59, 1, 10.0),
                entry(Table::Spells, 67, 1, 10.0),
                entry(Table::WeaponArts, 1003, 1, 9.0),
                entry(Table::WeaponArts, 1091, 5, 5.0),
            ],
        };
        // Greed 55 L1 (e5=110): reduction = 1 - 100/110 = 9%.
        let l55 = shown(55, &arts, &tables);
        assert!(
            l55.contains(&"<UI_STAT_REDUCE_VW>: 9%".to_owned()),
            "{l55:?}"
        );
        // Steel 59 L1 (e6=115): reduction = 1 - 100/115 = 13%.
        let l59 = shown(59, &arts, &tables);
        assert!(
            l59.contains(&"<UI_STAT_REDUCE_ENEMY_PHY_RES>: 13%".to_owned()),
            "{l59:?}"
        );
        // Fear 67 L1: keeps remaining 83% ("Reduce ... to") and shows 28.3s active duration.
        let l67 = shown(67, &arts, &tables);
        assert!(
            l67.contains(&"<UI_REDUCED_ATTACK>: 83%".to_owned()),
            "{l67:?}"
        );
        assert!(l67.contains(&"<1097>: 28.3s".to_owned()), "{l67:?}");
        // Gladiator Jump 1003 L1 (hero L4): Attack +43%, Radius 4.00m, Stun duration 7s.
        let l1003 = shown_of(2, 1003, (&arts, &tables), false, false, false);
        assert!(l1003.contains(&"<1074>: +43%".to_owned()), "{l1003:?}");
        assert!(l1003.contains(&"<1104>: 4.00m".to_owned()), "{l1003:?}");
        assert!(
            l1003.contains(&"Stun duration (<UI_STAT_AGAINST_LEVEL>) 7s (4)".to_owned()),
            "{l1003:?}"
        );
        // Daemon Charge 1091 L5: factor 2.10 -> Blast peak max(1.0, 1.05) = +5%, Radius 3.20m,
        // Knockback 0.40m, Knockback chance (not stun chance).
        let l1091 = shown_of(9, 1091, (&arts, &tables), false, false, false);
        assert!(l1091.contains(&"<1116>: +110%".to_owned()), "{l1091:?}");
        assert!(l1091.contains(&"<1074>: +93%".to_owned()), "{l1091:?}");
        assert!(l1091.contains(&"<1104>: 3.20m".to_owned()), "{l1091:?}");
        assert!(l1091.contains(&"Blast Damage: +5%".to_owned()), "{l1091:?}");
        assert!(
            l1091.contains(&"<TOOLTIP_RUECKWURF_MAGE>: 0.40m".to_owned()),
            "{l1091:?}"
        );
        assert!(
            l1091
                .iter()
                .any(|l| l.starts_with("Knockback chance (<UI_STAT_AGAINST_LEVEL>)")),
            "{l1091:?}"
        );
        assert!(
            !l1091.iter().any(|l| l.starts_with("<UI_STAT_STUNNCHANCE>")),
            "{l1091:?}"
        );
    }

    #[test]
    fn attack_bonuses_restrictions_and_unhalved_1004_1084_match_execution() {
        let mut a1004 = weapon_art(1004);
        a1004.factor = [2.35, 0.35];
        let mut a1007 = weapon_art(1007);
        a1007.factor = [0.0, 0.0];
        a1007.value_60 = [15, 0];
        let mut a1008 = weapon_art(1008);
        a1008.factor = [5.66, 0.35];
        a1008.value_58 = [0.7, 0.05];
        let a1010 = weapon_art(1010);
        let a1012 = weapon_art(1012);
        let mut a1013 = weapon_art(1013);
        a1013.flags = 1;
        let a1017 = weapon_art(1017);
        let mut a1020 = weapon_art(1020);
        a1020.flags = 1;
        a1020.value_58 = [170.0, 5.0];
        let mut a1054 = weapon_art(1054);
        a1054.flags = 1;
        let mut a1084 = weapon_art(1084);
        a1084.factor = [1.35, 0.15];
        a1084.value_58 = [26_000.0, 0.6];
        a1084.flags = 4;
        let a1085 = weapon_art(1085);
        let tables = Tables {
            spells: Vec::new(),
            weapon_arts: vec![
                a1004, a1007, a1008, a1010, a1012, a1013, a1017, a1020, a1054, a1084, a1085,
            ],
        };
        let arts = Arts {
            entries: [
                1004, 1007, 1008, 1010, 1012, 1013, 1017, 1020, 1054, 1084, 1085,
            ]
            .into_iter()
            .map(|id| entry(Table::WeaponArts, id, 1, 5.0))
            .collect(),
        };
        // All weapon arts emitting Kind::Art include Attack (+43% at L1).
        for id in [1004, 1007, 1008, 1010, 1012, 1017, 1020, 1054] {
            let ls = shown(id, &arts, &tables);
            assert!(
                ls.contains(&"<1074>: +43%".to_owned()),
                "art {id} missing Attack: {ls:?}"
            );
        }
        // 1004 even with flags=0 shows bow restriction, and does NOT halve under dual-wield.
        let l1004 = shown_halved(1004, &arts, &tables, false, true);
        assert!(
            l1004.contains(&"<UI_HORSE_ONLYWITHBOW>".to_owned()),
            "{l1004:?}"
        );
        assert!(l1004.contains(&"<1116>: +170%".to_owned()), "{l1004:?}");
        // 1084 is two-handed only: does NOT halve under dual-wield.
        let l1084 = shown_halved(1084, &arts, &tables, false, true);
        assert!(l1084.contains(&"<1116>: +50%".to_owned()), "{l1084:?}");
        // 1085 shows cannon requirement.
        let l1085 = shown_of(8, 1085, (&arts, &tables), false, false, false);
        assert!(l1085.contains(&"Requires a cannon".to_owned()), "{l1085:?}");
        // Seraphim 1020 and 1054 show bow refusal; 1013 shows weapon-in-hand requirement.
        let l1020 = shown_of(1, 1020, (&arts, &tables), false, false, false);
        assert!(
            l1020.contains(&"Not usable with ranged weapons".to_owned()),
            "{l1020:?}"
        );
        let l1054 = shown_of(1, 1054, (&arts, &tables), false, false, false);
        assert!(
            l1054.contains(&"Not usable with ranged weapons".to_owned()),
            "{l1054:?}"
        );
        let l1013 = shown_of(2, 1013, (&arts, &tables), false, false, false);
        assert!(
            l1013.contains(&"Requires a weapon in hand".to_owned()),
            "{l1013:?}"
        );
        assert!(
            !l1013.contains(&"Not usable with ranged weapons".to_owned()),
            "{l1013:?}"
        );
        // window_damage: 1004 and 1084 unhalved when hero.halved == true; 1007 uses scaled factor.
        let rules = opensacred_rules::fight::Rules::default();
        let hero = Hero {
            kind: 5,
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
            gun: false,
            day: true,
            rules: &rules,
            halved: true,
            thrown: Thrown::default(),
            night_times: 1.0,
            flight_times: 1.0,
        };
        let weapon = [[100.0, 100.0], [0.0; 2], [0.0; 2], [0.0; 2]];
        let d_1004 = window_damage(1004, &hero, &tables, weapon).unwrap();
        assert!((d_1004[0][0] - 270.0).abs() < 1e-4, "{d_1004:?}");
        let d_1084 = window_damage(1084, &hero, &tables, weapon).unwrap();
        assert!((d_1084[0][0] - 150.0).abs() < 1e-4, "{d_1084:?}");
        let d_1007 = window_damage(1007, &hero, &tables, weapon).unwrap();
        assert!((d_1007[0][0] - 100.0).abs() < 1e-4, "{d_1007:?}");
    }

    #[test]
    fn precision_durations_units_and_secondary_effects_match_execution() {
        let mut water = spell(4);
        water.values[0] = [9, 1];
        let mut heal = spell(7);
        heal.values[0] = [10, 50];
        let mut plant_heal = spell(42);
        plant_heal.values[0] = [10, 50];
        let mut acid = spell(12);
        acid.values[0] = [24, 1];
        let mut light = spell(20);
        light.effects[2] = [9, 6];
        light.values[0] = [44, 1];
        light.values[1] = [400, 25];
        let mut gust = spell(28);
        gust.effects[0] = [2, 1];
        gust.values[0] = [44, 1];
        let mut whirl = spell(29);
        whirl.effects[3] = [6, 4];
        whirl.values[0] = [6, 1];
        whirl.values[1] = [60, 10];
        let mut thorns = spell(39);
        thorns.values[0] = [10, 130];
        thorns.values[1] = [19, 1];
        thorns.values[2] = [49, 21];
        let mut burrow = spell(57);
        burrow.effects[5] = [30, 20];
        burrow.effects[6] = [5, 25];
        burrow.values[0] = [7, 1];
        let mut armour = spell(58);
        armour.effects[7] = [13, 22];
        armour.effects[9] = [13, 22];
        armour.values[0] = [44, 1];
        let mut tentacles = spell(65);
        tentacles.values[0] = [44, 1];
        tentacles.values[1] = [10, 0];
        let mut trap_spell = spell(45);
        trap_spell.effects[0] = [1, 0];
        trap_spell.effects[1] = [1, 0];
        trap_spell.effects[2] = [1, 0];

        let mut a1007 = weapon_art(1007);
        a1007.factor = [1.2, 0.1];
        a1007.value_60 = [15, 0];
        let mut a1008 = weapon_art(1008);
        a1008.factor = [5.66, 0.35];
        a1008.value_58 = [1.1, 0.1];
        let mut a1014 = weapon_art(1014);
        a1014.factor = [150.0, 10.0];
        a1014.value_58 = [3.0, 0.35];
        a1014.value_60 = [50, 3];
        a1014.value_68 = [20, 18];
        let mut a1019 = weapon_art(1019);
        a1019.value_58 = [29.5, 0.5];
        let mut a1020 = weapon_art(1020);
        a1020.value_58 = [170.0, 5.0];
        let mut a1030 = weapon_art(1030);
        a1030.factor = [10.0, 20.0];
        let mut a1032 = weapon_art(1032);
        a1032.factor = [190.0, 10.0];
        a1032.value_58 = [5.0, 10.0];
        let a1049 = weapon_art(1049);
        let mut a1083 = weapon_art(1083);
        a1083.value_58 = [0.7, 0.1];
        let mut a1084 = weapon_art(1084);
        a1084.factor = [1.35, 0.15];
        a1084.value_58 = [26_000.0, 0.6];
        let mut a1089 = weapon_art(1089);
        a1089.factor = [0.4, 0.1];
        a1089.value_58 = [0.6, 0.1];
        a1089.value_60 = [2950, 50];
        let mut a1097 = weapon_art(1097);
        a1097.factor = [44.0, 1.0];
        a1097.value_58 = [10.0, 20.0];
        a1097.value_60 = [15, 5];
        a1097.value_68 = [15, 5];
        let tables = Tables {
            spells: vec![
                water, heal, plant_heal, acid, light, gust, whirl, thorns, burrow, armour,
                tentacles, trap_spell,
            ],
            weapon_arts: vec![
                a1007, a1008, a1014, a1019, a1020, a1030, a1032, a1049, a1083, a1084, a1089, a1097,
            ],
        };
        let arts = Arts {
            entries: vec![
                entry(Table::Spells, 4, 1, 10.0),
                entry(Table::Spells, 7, 1, 10.0),
                entry(Table::Spells, 42, 1, 10.0),
                entry(Table::Spells, 12, 1, 10.0),
                entry(Table::Spells, 20, 1, 10.0),
                entry(Table::Spells, 28, 1, 10.0),
                entry(Table::Spells, 29, 1, 10.0),
                entry(Table::Spells, 39, 1, 10.0),
                entry(Table::Spells, 57, 1, 10.0),
                entry(Table::Spells, 58, 1, 10.0),
                entry(Table::Spells, 65, 1, 10.0),
                entry(Table::WeaponArts, 1007, 1, 5.0),
                entry(Table::WeaponArts, 1008, 1, 5.0),
                entry(Table::WeaponArts, 1014, 1, 5.0),
                entry(Table::WeaponArts, 1019, 1, 5.0),
                entry(Table::WeaponArts, 1020, 1, 5.0),
                entry(Table::WeaponArts, 1030, 1, 5.0),
                entry(Table::WeaponArts, 1032, 1, 5.0),
                entry(Table::WeaponArts, 1049, 1, 5.0),
                entry(Table::WeaponArts, 1083, 1, 5.0),
                entry(Table::WeaponArts, 1084, 2, 5.0),
                entry(Table::WeaponArts, 1089, 1, 5.0),
                entry(Table::WeaponArts, 1097, 1, 5.0),
            ],
        };
        // Active durations: 4 -> 10+2=12s, 39 -> 20+2=22s, 65 -> 10+1=11s.
        assert!(shown(4, &arts, &tables).contains(&"<1097>: 12s".to_owned()));
        assert!(shown(39, &arts, &tables).contains(&"<1097>: 22s".to_owned()));
        assert!(shown(65, &arts, &tables).contains(&"<UI_DAUER_TENTAKEL>: 11s".to_owned()));
        // Units/signs: 12 -> 25s, 42 -> +60, 1097 -> 45s, 1008 -> +20%, 1014 -> 3.20m,
        // 1020 -> 3.50m, 1007 -> +30% and 0.30m, 29 -> 1.40m.
        assert!(shown(12, &arts, &tables).contains(&"<1097>: 25s".to_owned()));
        assert!(shown(42, &arts, &tables).contains(&"<1073>: +60".to_owned()));
        assert!(shown(1097, &arts, &tables).contains(&"<1097>: 45s".to_owned()));
        assert!(shown(1008, &arts, &tables).contains(&"<1116>: +20%".to_owned()));
        assert!(shown(1014, &arts, &tables).contains(&"<1104>: 3.20m".to_owned()));
        assert!(
            shown(1020, &arts, &tables).contains(&"<TOOLTIP_RUECKWURF_HELF>: 3.50m".to_owned())
        );
        let l1007 = shown(1007, &arts, &tables);
        assert!(l1007.contains(&"<1116>: +30%".to_owned()), "{l1007:?}");
        assert!(
            l1007.contains(&"<TOOLTIP_RUECKWURF_HELF>: 0.30m".to_owned()),
            "{l1007:?}"
        );
        assert!(shown(29, &arts, &tables).contains(&"<TOOLTIP_RUECKWURF_MAGE>: 1.40m".to_owned()));
        // Rounding: 1084 L2 -> +65% (not +64%), splash radius 3.22m, splash damage -1% (0.99);
        // 1083 L1 (0.8) -> -20% (not -19%).
        let l1084 = shown(1084, &arts, &tables);
        assert!(l1084.contains(&"<1116>: +65%".to_owned()), "{l1084:?}");
        assert!(l1084.contains(&"<1104>: 3.22m".to_owned()), "{l1084:?}");
        assert!(
            l1084.contains(&"Splash Damage: -1%".to_owned()),
            "{l1084:?}"
        );
        assert!(shown(1083, &arts, &tables).contains(&"<1116>: -20%".to_owned()));
        // 1049 trap total equals sum of truncated parts (3 parts of 1 * 1.5 * 1.05 = 1 each -> 3).
        let l1049 = shown(1049, &arts, &tables);
        assert!(
            l1049.contains(&"<1085>: 3 = 1+1+1+0".to_owned()),
            "{l1049:?}"
        );
        // Secondary effects: 1030 freeze 4.4s, 1032 stun chance + 3s, 57 Movement Speed 0,
        // 28 disarm chance (L1 vs hero L4 -> 1/(3*9+1) = 4%), 1019 Quantity 2,
        // 20 Radius 4.00m + vs. <1180>, <1182>, <1188>, 58 via effect_lines(),
        // 1089 allies take half of W58 (+35%) for BOTH attack and defence via war_cry_shared.
        assert!(shown(1030, &arts, &tables).contains(&"Freeze duration: 4.4s".to_owned()));
        let l1032 = shown(1032, &arts, &tables);
        assert!(
            l1032
                .iter()
                .any(|l| l.starts_with("<UI_STAT_STUNNCHANCE> (<UI_STAT_AGAINST_LEVEL>)")),
            "{l1032:?}"
        );
        assert!(l1032.contains(&"Stun duration: 3s".to_owned()), "{l1032:?}");
        assert!(shown(57, &arts, &tables).contains(&"<1101>: 0".to_owned()));
        assert!(
            shown(28, &arts, &tables)
                .join(" ")
                .contains("<UI_TT_ENTWAFFNEN> (<UI_STAT_AGAINST_LEVEL>) 4% (4)")
        );
        assert!(shown(1019, &arts, &tables).contains(&"<1105>: 2".to_owned()));
        let l20 = shown(20, &arts, &tables);
        assert!(l20.contains(&"<1104>: 4.00m".to_owned()), "{l20:?}");
        assert!(
            l20.contains(&"<1161> <1180>, <1182>, <1188>".to_owned()),
            "{l20:?}"
        );
        let l58 = shown(58, &arts, &tables);
        assert!(
            l58.contains(&"<INVENTAR_RES_FIRE>: +35".to_owned()),
            "{l58:?}"
        );
        assert!(
            l58.contains(&"<INVENTAR_RES_POISON>: +35".to_owned()),
            "{l58:?}"
        );
        assert!(!l58.iter().any(|l| l.starts_with("<1086>:")), "{l58:?}");
        let l1089 = shown(1089, &arts, &tables);
        assert!(
            l1089.contains(&"<1166>: +50% (<UI_STAT_ON_ALLIES>: +35%)".to_owned()),
            "{l1089:?}"
        );
        assert!(
            l1089.contains(&"<1167>: +70% (<UI_STAT_ON_ALLIES>: +35%)".to_owned()),
            "{l1089:?}"
        );
    }
}
