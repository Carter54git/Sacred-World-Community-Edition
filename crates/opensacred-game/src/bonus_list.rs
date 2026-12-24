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

use opensacred_data::tables::EffectChance;
use opensacred_rules::fight::{self, Listed};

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

/// The list's text of the entries `list`, the difficulty's life leech factor `leech`
/// (`Difficulty::leech`), and the rare effects' chances of `chances`: a line each, coloured by the
/// tags of the game's texts, omitting entries against an unread opponent class
/// (`opensacred_rules::fight::counts_against_class`), dead open wounds (857), and unmarked alchemy
/// (868), and scaling life leech (841) by `leech` (docs/decisions/interface.md, "Bonus lines of
/// what the code applies").
pub(crate) fn text(list: &[Listed], leech: f32, words: &Words, chances: &[EffectChance]) -> String {
    let marked = list
        .iter()
        .any(|listed| fight::marks(listed.effect & 0xFFFF));
    list.iter()
        .filter(|listed| fight::counts_against_class(listed.condition, listed.effect))
        .filter_map(|listed| line(listed, (leech, marked), words, chances))
        .collect::<Vec<_>>()
        .join("<n>")
}

/// The line of the entry `listed`, none of an effect of no text.
fn line(
    listed: &Listed,
    (leech, marked): (f32, bool),
    words: &Words,
    chances: &[EffectChance],
) -> Option<String> {
    let c = u32::from(listed.condition);
    let mut e = listed.effect & 0xFFFF;
    if e == 54 {
        e = 1089;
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
    let params = chances
        .iter()
        .find(|chance| chance.effect == e)
        .map_or(fight::RARE, |chance| [chance.a, chance.b, chance.most]);
    // The share of the effect's rolls of `faces` faces that hold, to a tenth
    // (docs/decisions/interface.md, "Rare effects' odds in the bonuses list").
    let odds = |name: String, faces: u32| {
        let odds = fight::rare_odds(listed.value, params, faces);
        format!("{name}: {v:+} ({})", per_cent(odds))
    };
    let body = match e {
        0..200 | 1000.. => format!("{}: {v:+}", (words.art)(e)?),
        600..=798 => named(e + 8800),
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
                "+{v}% {space}{name} {} {}",
                words.n(1110),
                words.n(if e == 809 { 1074 } else { 1075 })
            )
        }
        811 => named(1100),
        812 => named(1098),
        813 => named(1148),
        814 => named(1149),
        815 => named(1090),
        816 => named(1092),
        817 => named(1091),
        818 => named(1093),
        819 => named(1094),
        820 => named(1095),
        840 => format!("{}: {v:+} ({:+}%)", words.n(1124), v * 100),
        // Scaled by the difficulty's life leech factor (docs/decisions/interface.md, "Bonus lines
        // of what the code applies").
        841 => format!(
            "{}: {}",
            words.n(1125),
            per_cent(f64::from(listed.value.trunc()) * f64::from(leech))
        ),
        842 => per_cent_of(1127),
        843 => per_cent_of(1128),
        844 => named(1138),
        845 => named(1137),
        846 => per_cent_of(1238),
        847 => per_cent_of(1139),
        848 => per_cent_of(1140),
        849 => named(1136),
        850 => per_cent_of(1141),
        851 => per_cent_of(1142),
        853 => named(1130),
        856 => per_cent_of(1143),
        // Open wounds on worn items do nothing (docs/decisions/interface.md, "Bonus lines of what
        // the code applies").
        857 => return None,
        // The magic defence's chance is its caster's (M17, #1727): the value alone.
        858 => format!("{}: {v:+}", words.of("UI_RARE_MAGIEABWEHR")),
        859 => odds(words.n(1132), fight::CRITICAL_FACES),
        860 => format!("{}: {v:+}%", words.of("UI_RARE_SCHADEN")),
        861 => odds(words.of("UI_RARE_STONEWALL"), fight::STONEWALL_FACES),
        862 => odds(words.of("UI_RARE_SCHOCK"), fight::STUN_FACES),
        863 => odds(
            words.of("UI_RARE_EXORZIST"),
            opensacred_rules::undead::EXORCISM_FACES,
        ),
        864 => format!("{} ", words.n(1144)),
        865 => per_cent_of(1133),
        866 => per_cent_of(1134),
        867 => per_cent_of(1135),
        // Alchemy requires a marking effect on worn items (docs/decisions/interface.md, "Bonus
        // lines of what the code applies").
        868 => {
            if !marked {
                return None;
            }
            odds(words.of("UI_RARE_ALCHEMIE"), fight::ALCHEMY_FACES)
        }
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
    // The opponent by the condition's low byte, as an item's tooltip names it (`0x43D0E0`).
    let opponent = match c & 0xFF {
        0x80 => Some("RES_GEG_FERNK"),
        0x81 => Some("RES_GEG_REITER"),
        low => usize::try_from(low)
            .ok()
            .and_then(|low| low.checked_sub(1))
            .and_then(|k| crate::tooltip::lines::OPPONENTS.get(k))
            .copied(),
    };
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
        let text = text(&list, 1.0, &words(), &chances);
        let lines: Vec<&str> = text.split("<n>").collect();
        assert_eq!(
            lines,
            [
                "<colorl=FFFFFFA0>[1154] [1078]: +35% [1092]",
                "<colorl=FFFFFFA0>[1161] [RES_GEG_FERNK] [1078] [1076]: +80%",
                "<colorl=FF449BEA>[1148]: +25",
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
            text(&[listed(0, 841, 10.0)], 0.8, &words(), &[]),
            "<colorl=FFD8AB30>[1125]: +8%"
        );
        assert_eq!(
            text(&[listed(0, 841, 5.0)], 0.7, &words(), &[]),
            "<colorl=FFD8AB30>[1125]: +3.5%"
        );
        // Open wounds (857) is omitted, and alchemy (868) alone is omitted.
        assert_eq!(text(&[listed(0, 857, 10.0)], 1.0, &words(), &[]), "");
        assert_eq!(text(&[listed(0, 868, 5.0)], 1.0, &words(), &[]), "");
        // Open wounds (857) still marks alchemy (868) since `fight::marks(857)` holds.
        assert_eq!(
            text(
                &[listed(0, 857, 10.0), listed(0, 868, 10.0)],
                1.0,
                &words(),
                &[],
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
                1.0,
                &words(),
                &[],
            ),
            "<colorl=FFFFFFA0>[INVENTAR_RES_PHYSICAL]: +12 <n>\
             <colorl=FFFFFFA0>[INVENTAR_RES_PHYSICAL]: +12% [1090]"
        );
    }
}
