//! The text of the hero's list of bonuses (#1698; docs/re/interface.md, "The bar's and the
//! column's tooltips"), which the column's "+" shows (`0x55E5E0`): a line for each entry of the
//! list (`opensacred_rules::fight::listed_bonuses`), its class and its opponent before it as an
//! item's bonus's, in its effect's colour, of the format its effect takes, the value whole and
//! signed.
//!
//! The opponent a bonus holds against is named as an item's tooltip names it (`0x43D0E0`,
//! `tooltip::lines::OPPONENTS`), and the effect 852's line is its text `SCHRECKEN_NEU` of the
//! terror's base per cent by the difficulty, its value and the highest level it fells
//! (`0x55E5E0` at `0x55F1B6`, `opensacred_rules::fight::Rules::terror_base` and
//! `terror_threshold`).
//!
//! A rare effect's per cent is the share of its rolls that hold, as its code rolls them
//! (`opensacred_rules::fight::rare_odds`; docs/decisions/interface.md, "Rare effects' odds in the
//! bonuses list"); the magic defence's (858) has none, its chance being the caster's.

use opensacred_data::tables::{Arts, EffectChance};
use opensacred_rules::drops::Difficulty;
use opensacred_rules::fight::{self, Listed};

/// Skill 30 (Two-handed Weapons) is unlearnable by every hero class and unhandled in `0x566070`.
const DEAD_SKILL: u8 = 30;

/// The colours: white, the kinds' (physical, fire, magic, poison), the rare effects' gold and the
/// others' blue.
const WHITE: u32 = 0xFFFF_FFFF;
const KIND_COLOURS: [u32; 4] = [0xFFFF_FFA0, 0xFFFF_A0A0, 0xFFA0_A0FF, 0xFFA0_FFA0];
const GOLD: u32 = 0xFFD8_AB30;
const BLUE: u32 = 0xFF44_9BEA;
const RESISTANCE_KEYS: [&str; 4] = [
    "INVENTAR_RES_PHYSICAL",
    "INVENTAR_RES_FIRE",
    "INVENTAR_RES_MAGIC",
    "INVENTAR_RES_POISON",
];

/// The game's texts by name, and the combat arts' names by their ids.
pub(crate) struct Words<'a> {
    pub text: &'a dyn Fn(&str) -> Option<String>,
    pub art: &'a dyn Fn(u32) -> Option<String>,
    /// The terror's base per cent and the highest level that the hero's look fells by the
    /// effect 852 of a value (`Rules::terror_base`, `Rules::terror_threshold`).
    pub terror: &'a dyn Fn(f32) -> (u32, u32),
}

impl Words<'_> {
    fn of(&self, name: &str) -> String {
        (self.text)(name).unwrap_or_default()
    }

    fn n(&self, number: u32) -> String {
        self.of(&number.to_string())
    }
}

/// The text of the terror's line (`0x957124`).
const TERROR_TEXT: &str = "SCHRECKEN_NEU";

/// The game's text `format` with its `%d` filled by `numbers` in turn and its `%%` a per cent,
/// as the original's `swprintf` fills it, a trailing line's end left out.
fn printf(format: &str, numbers: &[i64]) -> String {
    let mut out = String::new();
    let mut numbers = numbers.iter();
    let mut rest = format.trim_end_matches("\\n").trim_end();
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        if let Some(tail) = after.strip_prefix('d') {
            out.push_str(&numbers.next().map_or(String::new(), i64::to_string));
            rest = tail;
        } else if let Some(tail) = after.strip_prefix('%') {
            out.push('%');
            rest = tail;
        } else {
            out.push('%');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// `x` truncated toward zero, as the runtime's `_ftol`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a bonus's value, well within an i64, truncated as the original's _ftol"
)]
fn ftol(x: f64) -> i64 {
    x.trunc() as i64
}

/// Hero and rules context for formatting the `+` bonuses list ([`text`]).
pub(crate) struct Context<'a> {
    /// The hero's `Creature.pak` type (`1..=9`).
    pub holder: u32,
    /// Active difficulty (scales life leech `841` and caps gold-for-health `866`).
    pub difficulty: Difficulty,
    /// Whether worn items mark the hero for `item_effect` (`fight::is_marked`); derived from the
    /// passed list when `None`.
    pub marked: Option<bool>,
    /// Applied `[day, night]` clock rates (`fight::clock_rates`).
    pub clock_rates: [f32; 2],
    /// Currently held hero skills (`HeroArts::skills`); when `Some`, unheld skill bonuses are
    /// omitted.
    pub skills: Option<&'a [(u8, u32)]>,
    /// Combat-art tables (`HeroArts::tables`); when `Some`, class-inapplicable spell/weapon-art
    /// and specific-art bonuses are omitted.
    pub arts: Option<&'a Arts>,
    /// Fight rules (`Rules`), used to scale Painkiller (`842`) and Wounds (`867`) on modded
    /// balances.
    pub rules: Option<&'a fight::Rules>,
    /// Rare-effect curve parameters (`Balance::effect_chances`).
    pub chances: &'a [EffectChance],
    /// Whether the hero holds a lit torch in the active weapon set (`daynight::holds_torch`).
    pub torch_light: bool,
    /// Whether any worn/held item marks struck undead (`fight::marks_undead`, halving their
    /// resurrection chance).
    pub marks_undead: bool,
}

/// The list's text of the entries `list` under `ctx`: a line each, coloured by the tags of the
/// game's texts, omitting dead (`844`, `857`, skill `30`), unmarked `item_effect`, unread
/// opponent-class, class-inapplicable, unheld-skill, and no-op clock-rate entries, and appending
/// active lit-torch light-radius and anti-undead resurrection-halving lines
/// (docs/decisions/interface.md, "Bonus lines of what the code applies").
pub(crate) fn text(list: &[Listed], ctx: &Context, words: &Words) -> String {
    let marked = ctx.marked.unwrap_or_else(|| {
        list.iter().any(|listed| {
            fight::Bonus {
                condition: listed.condition,
                effect: listed.effect,
                value: 0,
            }
            .holds(ctx.holder)
                && fight::marks(listed.effect & 0xFFFF)
        })
    });
    let mut shown_clock = [false; 2];
    let mut lines: Vec<String> = list
        .iter()
        .filter(|listed| fight::counts_against_class(listed.condition, listed.effect))
        .filter_map(|listed| line(listed, ctx, marked, &mut shown_clock, words))
        .collect();
    if ctx.torch_light {
        lines.push(format!(
            "<colorl={GOLD:08X}>{}: {} ({})",
            words.n(1133),
            per_cent(opensacred_rules::daynight::torch_light_bonus_percent()),
            crate::own_texts::text("tooltip-torch-light"),
        ));
    }
    if ctx.marks_undead {
        lines.push(format!(
            "<colorl={GOLD:08X}>{}: -{}%",
            crate::own_texts::text("tooltip-undead-resurrection"),
            opensacred_rules::undead::RISE_HALVING_PERCENT,
        ));
    }
    lines.join("<n>")
}

/// The line of the entry `listed` under `ctx`, none for dead, unmarked, or inapplicable entries
/// (docs/decisions/interface.md, "Bonus lines of what the code applies", "Generic art bonuses
/// named by the hero's class").
fn line(
    listed: &Listed,
    ctx: &Context,
    marked: bool,
    shown_clock: &mut [bool; 2],
    words: &Words,
) -> Option<String> {
    let c = u32::from(listed.condition);
    let e = listed.effect & 0xFFFF;
    if fight::is_item_effect(e) && !marked {
        return None;
    }
    let a = (listed.effect >> 16) & 0xFF;
    let v = ftol(f64::from(listed.value));
    let attribute = match a {
        1 => Some("1090"),
        2 => Some("1092"),
        3 => Some("1091"),
        4 => Some("1093"),
        5 => Some("1094"),
        6 => Some("1095"),
        _ => None,
    }
    .map(|text| words.of(text));
    let kind = |from: u32| usize::try_from(e - from).unwrap_or(0).min(3);
    let named = |number: u32| format!("{}: {v:+}", words.n(number));
    let per_cent_of = |number: u32| format!("{}: {v:+}%", words.n(number));
    let params = ctx
        .chances
        .iter()
        .find(|chance| chance.effect == e)
        .map_or(fight::RARE, |chance| [chance.a, chance.b, chance.most]);
    // The share of the effect's rolls of `faces` faces that hold, to a tenth
    // (docs/decisions/interface.md, "Rare effects' odds in the bonuses list").
    let odds = |name: String, faces: u32| {
        let odds = fight::rare_odds(listed.value, params, faces);
        format!("{}: {v:+} ({})", name.trim_end(), per_cent(odds))
    };
    let body = match e {
        1..200 | 1000.. => {
            let art = u16::try_from(e)
                .ok()
                .and_then(|id| opensacred_rules::arts::for_class(id, ctx.holder))?;
            if !ctx.arts.is_none_or(|tables| {
                opensacred_rules::arts::class_admits_art(art, ctx.holder, tables)
            }) {
                return None;
            }
            format!("{}: {v:+}", (words.art)(u32::from(art))?)
        }
        600..=798 => {
            let skill = u8::try_from(e - 599).ok()?;
            if skill == DEAD_SKILL {
                return None;
            }
            if let Some(skills) = ctx.skills
                && !skills.iter().any(|&(id, _)| id == skill)
            {
                return None;
            }
            named(e + 8800)
        }
        801..=804 => {
            let (sign, name) = attribute.as_deref().map_or(("", ""), |name| ("%", name));
            if c & 0x8000 == 0 {
                format!(
                    "{} {}: {v:+}{sign} {name}",
                    words.n(1154),
                    words.n(1078 + u32::try_from(kind(801)).unwrap_or(0))
                )
            } else {
                format!(
                    "{}: {v:+}{sign} {name}",
                    words.of(RESISTANCE_KEYS[kind(801)])
                )
            }
        }
        805..=808 if c & 0x8000 != 0 => format!("{}: {v:+}%", words.of(RESISTANCE_KEYS[kind(805)])),
        805..=808 => {
            let of = if c & 0x4000 != 0 {
                1087
            } else if c & 0x2000 != 0 {
                if !ctx.arts.is_none_or(|tables| {
                    opensacred_rules::arts::uses_spell_damage(ctx.holder, tables)
                }) {
                    return None;
                }
                1088
            } else {
                1076
            };
            format!(
                "{} {}: {v:+}%",
                words.n(1078 + u32::try_from(kind(805)).unwrap_or(0)),
                words.n(of)
            )
        }
        809 | 810 => {
            let (space, name) = attribute.as_deref().map_or(("", ""), |name| (" ", name));
            format!(
                "{v:+}% {space}{name} {} {}",
                words.n(1110),
                words.n(if e == 809 { 1074 } else { 1075 })
            )
        }
        811 => named(1100),
        812 => named(1098),
        813 => {
            if !ctx.arts.is_none_or(|tables| {
                opensacred_rules::arts::uses_spell_regeneration(ctx.holder, tables)
            }) {
                return None;
            }
            per_cent_of(1148)
        }
        814 => {
            if !ctx
                .arts
                .is_none_or(|tables| opensacred_rules::arts::uses_weapon_arts(ctx.holder, tables))
            {
                return None;
            }
            per_cent_of(1149)
        }
        815 => named(1090),
        816 => named(1092),
        817 => named(1091),
        818 => named(1093),
        819 => named(1094),
        820 => named(1095),
        // Luck adds `v` to base 100 (`fight::items_luck`), i.e. `+v%` (docs/decisions/interface.md,
        // "Bonus lines of what the code applies").
        840 => format!("{}: {v:+} ({v:+}%)", words.n(1124)),
        // Scaled by the difficulty's life leech factor (docs/decisions/interface.md, "Bonus lines
        // of what the code applies").
        841 => format!(
            "{}: {}",
            words.n(1125),
            per_cent(f64::from(listed.value.trunc()) * f64::from(ctx.difficulty.leech()))
        ),
        // Scaled by `Balance.bin`'s `Painkiller` factor and clarified as bonus damage
        // (docs/decisions/interface.md, "Bonus lines of what the code applies").
        842 => {
            let factor = ctx.rules.map_or(1.0, fight::Rules::painkiller_factor);
            format!(
                "{}: {} ({})",
                words.n(1127),
                per_cent(f64::from(listed.value.trunc()) * f64::from(factor)),
                crate::own_texts::text("tooltip-painkiller-bonus"),
            )
        }
        843 => per_cent_of(1128),
        // Dead "all spells" (844) and open wounds on worn items (857) do nothing
        // (docs/decisions/interface.md, "Bonus lines of what the code applies").
        844 | 857 => return None,
        845 => {
            if !ctx
                .arts
                .is_none_or(|tables| opensacred_rules::arts::uses_weapon_arts(ctx.holder, tables))
            {
                return None;
            }
            named(1137)
        }
        846 => per_cent_of(1238),
        847 => per_cent_of(1139),
        848 => per_cent_of(1140),
        849 => named(1136),
        fight::NIGHT_SLOWER => {
            if shown_clock[1] {
                return None;
            }
            let pct = fight::clock_extension_percent(ctx.clock_rates[1])?;
            shown_clock[1] = true;
            format!("{}: {}", words.n(1141), per_cent(pct))
        }
        fight::DAY_SLOWER => {
            if shown_clock[0] {
                return None;
            }
            let pct = fight::clock_extension_percent(ctx.clock_rates[0])?;
            shown_clock[0] = true;
            format!("{}: {}", words.n(1142), per_cent(pct))
        }
        853 => named(1130),
        856 => per_cent_of(1143),
        // The magic defence's chance is its caster's (M17, #1727): the value alone.
        858 => format!("{}: {v:+}", words.of("UI_RARE_MAGIEABWEHR").trim_end()),
        859 => odds(words.n(1132), fight::CRITICAL_FACES),
        860 => format!("{}: {v:+}%", words.of("UI_RARE_SCHADEN").trim_end()),
        861 => odds(words.of("UI_RARE_STONEWALL"), fight::STONEWALL_FACES),
        862 => odds(words.of("UI_RARE_SCHOCK"), fight::STUN_FACES),
        863 => odds(
            words.of("UI_RARE_EXORZIST"),
            opensacred_rules::undead::EXORCISM_FACES,
        ),
        864 => format!(
            "{} ({})",
            words.n(1144).trim_end(),
            crate::own_texts::text("tooltip-animals-hostile"),
        ),
        865 => per_cent_of(1133),
        // Gold-for-health is capped by difficulty (`fight::gold_for_health_cap`, 40%–80%;
        // docs/decisions/interface.md, "Bonus lines of what the code applies").
        866 => {
            let cap = fight::gold_for_health_cap(ctx.difficulty);
            let capped = ftol(f64::from(listed.value.min(cap)));
            format!("{}: {capped:+}%", words.n(1134))
        }
        // Scaled by `Balance.bin`'s `TollwutFactor` (docs/decisions/interface.md, "Bonus lines
        // of what the code applies").
        867 => {
            let factor = ctx.rules.map_or(1.0, fight::Rules::tollwut_factor);
            format!(
                "{}: {}",
                words.n(1135),
                per_cent(f64::from(listed.value.trunc()) * f64::from(factor))
            )
        }
        868 => odds(words.of("UI_RARE_ALCHEMIE"), fight::ALCHEMY_FACES),
        // The trap of the flyers: the chance that a swooping flyer's pass at the hero cages it, of
        // the faces of the roll's 101 below the value (docs/decisions/interface.md, "Bonus lines
        // of what the code applies").
        fight::CAGING => format!(
            "{}: {v:+} ({})",
            words.n(1150),
            per_cent(f64::from(fight::caging_chance(listed.value)) * 100.0)
        ),
        fight::TERROR => {
            let (base, most) = (words.terror)(listed.value);
            printf(
                &words.of(TERROR_TEXT),
                &[i64::from(base), v, i64::from(most)],
            )
        }
        _ => return None,
    };
    let colour = match e {
        801..=808 => KIND_COLOURS[usize::try_from((e - 801) % 4).unwrap_or(0)],
        840..=868 if e != 854 => GOLD,
        _ => BLUE,
    };
    let mut line = String::new();
    match (c >> 8) & 0xF {
        0 => {}
        15 => line.push_str(&format!("<colorl={WHITE:08X}>{} ", words.n(1183))),
        class => line.push_str(&format!(
            "<colorl={:08X}>{} ",
            crate::game::class_colour(class),
            words.n(class)
        )),
    }
    line.push_str(&format!("<colorl={colour:08X}>"));
    // The opponent by the condition's low byte, only when the effect filters by opponent class.
    let opponent = fight::reads_against_opponent(e)
        .then(|| match c & 0xFF {
            0x80 => Some("RES_GEG_FERNK"),
            0x81 => Some("RES_GEG_REITER"),
            low => usize::try_from(low)
                .ok()
                .and_then(|low| low.checked_sub(1))
                .and_then(|k| crate::tooltip::lines::OPPONENTS.get(k))
                .copied(),
        })
        .flatten();
    if let Some(key) = opponent {
        line.push_str(&format!("{} {} ", words.n(1161), words.of(key)));
    }
    line.push_str(&body);
    Some(line)
}

/// A per cent signed, to a tenth, whole where the tenth is 0.
fn per_cent(x: f64) -> String {
    let tenths = (x * 10.0).round() / 10.0;
    if tenths.fract() == 0.0 {
        format!("{tenths:+}%")
    } else {
        format!("{tenths:+.1}%")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> Words<'static> {
        Words {
            text: &|name| Some(format!("[{name}]")),
            art: &|id| Some(format!("[art {id}]")),
            terror: &|_| (12, 20),
        }
    }

    fn listed(condition: u16, effect: u32, value: f32) -> Listed {
        Listed {
            condition,
            effect,
            value,
        }
    }

    fn ctx<'a>(holder: u32, difficulty: Difficulty, chances: &'a [EffectChance]) -> Context<'a> {
        Context {
            holder,
            difficulty,
            marked: None,
            clock_rates: [1.0, 1.0],
            skills: None,
            arts: None,
            rules: None,
            chances,
            torch_light: false,
            marks_undead: false,
        }
    }

    #[test]
    fn the_terrors_text_takes_its_three_numbers() {
        // The text's own format (`SCHRECKEN_NEU`): the base, the value and the highest level.
        let format = "Opponents die on sight: %d%% + %d%% current lvl (max. lvl %d)\n";
        assert_eq!(
            printf(format, &[12, 3, 20]),
            "Opponents die on sight: 12% + 3% current lvl (max. lvl 20)"
        );
        assert_eq!(printf("%x %d", &[]), "%x ");
    }

    #[test]
    fn each_entry_is_a_line_in_its_effects_colour_and_format() {
        let chances = [EffectChance {
            effect: 862,
            a: 300.0,
            b: 301.0,
            most: 75.0,
        }];
        let list = [
            listed(0, 801 | 2 << 16, 35.0),
            listed(0x80, 805, 80.0),
            listed(0, 813, 25.0),
            listed(0x0300, 816, 3.0),
            listed(0, 858, 50.0),
            listed(0, 862, 10.0),
            listed(0, 859, 10.0),
            listed(0, 1071, 1.0),
            listed(0, 854, 5.0),
            listed(0, 855, 20.0),
            // Against the dragons (the class 11, #3100), and the terror.
            listed(0x000B, 805, 15.0),
            listed(0, 852, 3.0),
        ];
        let text = text(&list, &ctx(1, Difficulty::Bronze, &chances), &words());
        let lines: Vec<&str> = text.split("<n>").collect();
        assert_eq!(
            lines,
            [
                "<colorl=FFFFFFA0>[1154] [1078]: +35% [1092]",
                "<colorl=FFFFFFA0>[1161] [RES_GEG_FERNK] [1078] [1076]: +80%",
                "<colorl=FF449BEA>[1148]: +25%",
                "<colorl=FF6C4CE5>[3] <colorl=FF449BEA>[1092]: +3",
                // The magic defence's value alone; the stun's 4.04 holds on 5 rolls of 100, the
                // critical hit's 9.59 of the default parameters on 10 of 101.
                "<colorl=FFD8AB30>[UI_RARE_MAGIEABWEHR]: +50",
                "<colorl=FFD8AB30>[UI_RARE_SCHOCK]: +10 (+5%)",
                "<colorl=FFD8AB30>[1132]: +10 (+9.9%)",
                "<colorl=FF449BEA>[art 1071]: +1",
                "<colorl=FFD8AB30>[1150]: +20 (+19.8%)",
                "<colorl=FFFFFFA0>[1161] [1188] [1078] [1076]: +15%",
                "<colorl=FFD8AB30>[SCHRECKEN_NEU]",
            ]
        );
    }

    #[test]
    fn bonus_list_scales_leech_omits_open_wounds_gates_alchemy_and_keeps_flat_resistance() {
        // Silver leech 0.8 scales +10 to +8%; Gold 0.7 scales +5 to +3.5%.
        assert_eq!(
            text(
                &[listed(0, 841, 10.0)],
                &ctx(1, Difficulty::Silver, &[]),
                &words(),
            ),
            "<colorl=FFD8AB30>[1125]: +8%"
        );
        assert_eq!(
            text(
                &[listed(0, 841, 5.0)],
                &ctx(1, Difficulty::Gold, &[]),
                &words(),
            ),
            "<colorl=FFD8AB30>[1125]: +3.5%"
        );
        // Open wounds (857) is omitted, and alchemy (868) alone is omitted.
        assert_eq!(
            text(
                &[listed(0, 857, 10.0)],
                &ctx(1, Difficulty::Bronze, &[]),
                &words(),
            ),
            ""
        );
        assert_eq!(
            text(
                &[listed(0, 868, 5.0)],
                &ctx(1, Difficulty::Bronze, &[]),
                &words(),
            ),
            ""
        );
        // Opponent-classed or wrong-class marking bonuses do NOT mark alchemy (`Bonus::holds`).
        assert_eq!(
            text(
                &[listed(5, 857, 10.0), listed(0, 868, 10.0)],
                &ctx(1, Difficulty::Bronze, &[]),
                &words(),
            ),
            ""
        );
        assert_eq!(
            text(
                &[listed(0x0200, 857, 10.0), listed(0, 868, 10.0)],
                &ctx(1, Difficulty::Bronze, &[]),
                &words(),
            ),
            ""
        );
        // Open wounds (857) passing `Bonus::holds(holder)` still marks alchemy (868).
        assert_eq!(
            text(
                &[listed(0, 857, 10.0), listed(0, 868, 10.0)],
                &ctx(1, Difficulty::Bronze, &[]),
                &words(),
            ),
            "<colorl=FFD8AB30>[UI_RARE_ALCHEMIE]: +10 (+10%)"
        );
        // Unscaled 801–804 resistance is flat (no `%`), matching `tooltip::lines`.
        assert_eq!(
            text(
                &[
                    listed(0x8000, 801, 12.0),
                    listed(0x8000, 801 | (1 << 16), 12.0)
                ],
                &ctx(1, Difficulty::Bronze, &[]),
                &words(),
            ),
            "<colorl=FFFFFFA0>[INVENTAR_RES_PHYSICAL]: +12 <n>\
             <colorl=FFFFFFA0>[INVENTAR_RES_PHYSICAL]: +12% [1090]"
        );
    }

    #[test]
    fn bonus_list_formats_luck_regen_negative_attack_gold_cap_and_art_54() {
        // Luck (840) shows +23 (+23%), not +23 (+2300%).
        assert_eq!(
            text(
                &[listed(0, 840, 23.0)],
                &ctx(1, Difficulty::Bronze, &[]),
                &words(),
            ),
            "<colorl=FFD8AB30>[1124]: +23 (+23%)"
        );
        // 813 and 814 both carry `%`.
        assert_eq!(
            text(
                &[listed(0, 813, 12.0), listed(0, 814, 15.0)],
                &ctx(1, Difficulty::Bronze, &[]),
                &words(),
            ),
            "<colorl=FF449BEA>[1148]: +12%<n><colorl=FF449BEA>[1149]: +15%"
        );
        // Negative 809/810 format as `-10%`, never `+-10%`.
        assert_eq!(
            text(
                &[listed(0, 809, -10.0), listed(0, 810, -5.0)],
                &ctx(1, Difficulty::Bronze, &[]),
                &words(),
            ),
            "<colorl=FF449BEA>-10%  [1110] [1074]<n><colorl=FF449BEA>-5%  [1110] [1075]"
        );
        // 866 (gold for health) is capped by difficulty: 40% Bronze, 80% Niobium.
        assert_eq!(
            text(
                &[listed(0, 866, 65.0)],
                &ctx(1, Difficulty::Bronze, &[]),
                &words(),
            ),
            "<colorl=FFD8AB30>[1134]: +40%"
        );
        assert_eq!(
            text(
                &[listed(0, 866, 65.0)],
                &ctx(1, Difficulty::Niobium, &[]),
                &words(),
            ),
            "<colorl=FFD8AB30>[1134]: +65%"
        );
        // Effect 54 keeps its own ID (no dead remap to 1089).
        assert_eq!(
            text(
                &[listed(0, 54, 2.0)],
                &ctx(1, Difficulty::Bronze, &[]),
                &words(),
            ),
            "<colorl=FF449BEA>[art 54]: +2"
        );
    }

    #[test]
    fn generic_art_bonuses_resolve_by_hero_class_and_omit_inapplicable() {
        let all_four = [
            listed(0, 1000, 1.0),
            listed(0, 1001, 2.0),
            listed(0, 1002, 3.0),
            listed(0, 1009, 4.0),
        ];
        // Dwarf (8): 1078, 1079, 1080; 1009 omitted.
        assert_eq!(
            text(&all_four, &ctx(8, Difficulty::Bronze, &[]), &words()),
            "<colorl=FF449BEA>[art 1078]: +1<n>\
             <colorl=FF449BEA>[art 1079]: +2<n>\
             <colorl=FF449BEA>[art 1080]: +3"
        );
        // Battle Mage (3): all four omitted.
        assert_eq!(
            text(&all_four, &ctx(3, Difficulty::Bronze, &[]), &words()),
            ""
        );
        // Wood Elf (5): 1061, 1062, 1063; 1009 omitted.
        assert_eq!(
            text(&all_four, &ctx(5, Difficulty::Bronze, &[]), &words()),
            "<colorl=FF449BEA>[art 1061]: +1<n>\
             <colorl=FF449BEA>[art 1062]: +2<n>\
             <colorl=FF449BEA>[art 1063]: +3"
        );
        // Daemon (9): 1000 and 1009 omitted; 1001 -> 1091, 1002 -> 1092.
        assert_eq!(
            text(&all_four, &ctx(9, Difficulty::Bronze, &[]), &words()),
            "<colorl=FF449BEA>[art 1091]: +2<n>\
             <colorl=FF449BEA>[art 1092]: +3"
        );
        // Vampiress day (6) vs night (7).
        assert_eq!(
            text(
                &[listed(0, 1000, 1.0)],
                &ctx(6, Difficulty::Bronze, &[]),
                &words(),
            ),
            "<colorl=FF449BEA>[art 1073]: +1"
        );
        assert_eq!(
            text(
                &[listed(0, 1000, 1.0)],
                &ctx(7, Difficulty::Bronze, &[]),
                &words(),
            ),
            "<colorl=FF449BEA>[art 1038]: +1"
        );
    }

    #[test]
    fn bonus_list_omits_dead_844_class_no_ops_unheld_skills_dead_clock_and_unread_opponents() {
        use opensacred_data::tables::{Spell, WeaponArt};

        let spell = |id, classes, dmg: u16| {
            let mut effects = [[0; 2]; 13];
            effects[0] = [dmg, 0];
            Spell {
                id,
                name: 0,
                description: 0,
                short_description: 0,
                icon: String::new(),
                sprites: [0; 3],
                launch: 1,
                regeneration: [10, 0],
                effects,
                values: [[0; 2]; 3],
                caps: [0; 3],
                element: 0,
                classes,
                flags: 0,
            }
        };
        let wa = |id, classes| WeaponArt {
            id,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [10.0, 0.0],
            distance: 130,
            launch: 1,
            factor: [0.0; 2],
            value_58: [0.0; 2],
            value_60: [0; 2],
            value_68: [0; 2],
            classes,
            flags: 0,
        };
        let tables = Arts {
            spells: vec![spell(13, 0x1, 10), spell(18, 0x4, 20)],
            weapon_arts: vec![wa(1078, 0x0040_0000), wa(1049, 0x8)],
        };
        let held = [(1, 5)];
        let mage_ctx = Context {
            holder: 3,
            difficulty: Difficulty::Bronze,
            marked: Some(true),
            clock_rates: [1.0, 0.5],
            skills: Some(&held),
            arts: Some(&tables),
            rules: None,
            chances: &[],
            torch_light: false,
            marks_undead: false,
        };
        let list = [
            listed(0, 844, 2.0),      // dead
            listed(0, 814, 15.0),     // Battle Mage has no weapon arts
            listed(0, 845, 3.0),      // Battle Mage has no weapon arts
            listed(0, 13, 2.0),       // Seraphim spell
            listed(0, 18, 2.0),       // Battle Mage spell
            listed(0, 629, 4.0),      // dead Skill 30
            listed(0, 602, 3.0),      // unheld Skill 3
            listed(0, 600, 2.0),      // held Skill 1
            listed(0, 851, 17.0),     // clock_rates[0] == 1.0 -> omitted
            listed(0, 850, 5.0),      // clock_rates[1] == 0.5 -> +100%
            listed(0x0300, 850, 5.0), // duplicate 850 -> emitted once
            listed(7, 841, 10.0),     // non-859 item_effect -> no opponent prefix
            listed(5, 859, 10.0),     // 859 -> keeps opponent prefix
        ];
        assert_eq!(
            text(&list, &mage_ctx, &words()),
            "<colorl=FF449BEA>[art 18]: +2<n>\
             <colorl=FF449BEA>[9400]: +2<n>\
             <colorl=FFD8AB30>[1141]: +100%<n>\
             <colorl=FFD8AB30>[1125]: +10%<n>\
             <colorl=FFD8AB30>[1161] [1180] [1132]: +10 (+9.9%)"
        );

        // Unmarked hero omits all item_effect rows.
        let unmarked = Context {
            marked: Some(false),
            ..mage_ctx
        };
        assert_eq!(
            text(
                &[listed(7, 841, 10.0), listed(5, 859, 10.0)],
                &unmarked,
                &words()
            ),
            ""
        );

        // Modded `Painkiller` (50 -> 0.5x) and `TollwutFactor` (1.5x) scale 842 and 867.
        let modded_balance = opensacred_data::tables::Balance {
            variables: vec![
                opensacred_data::tables::BalanceVariable {
                    name: "Painkiller".to_owned(),
                    offset: 0,
                    value: opensacred_data::tables::BalanceValue::F32(50.0),
                },
                opensacred_data::tables::BalanceVariable {
                    name: "TollwutFactor".to_owned(),
                    offset: 0,
                    value: opensacred_data::tables::BalanceValue::F32(1.5),
                },
            ],
            ..Default::default()
        };
        let modded_rules = fight::Rules::of(Some(&modded_balance));
        let modded_ctx = Context {
            rules: Some(&modded_rules),
            ..ctx(1, Difficulty::Bronze, &[])
        };
        assert_eq!(
            text(
                &[listed(0, 842, 5.0), listed(0, 867, 10.0)],
                &modded_ctx,
                &words()
            ),
            "<colorl=FFD8AB30>[1127]: +2.5% (+equal bonus damage)<n>\
             <colorl=FFD8AB30>[1135]: +15%"
        );

        // Animals' Foe (864), held lit torch, and undead resurrection halving appear clearly.
        let hidden_ctx = Context {
            torch_light: true,
            marks_undead: true,
            ..ctx(1, Difficulty::Bronze, &[])
        };
        assert_eq!(
            text(&[listed(0, 864, 2.0)], &hidden_ctx, &words()),
            "<colorl=FFD8AB30>[1144] (animals turn hostile)<n>\
             <colorl=FFD8AB30>[1133]: +50% (at night and in dungeons)<n>\
             <colorl=FFD8AB30>Undead resurrection chance: -50%"
        );
    }
}
