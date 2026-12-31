//! The list of the sets worn that the equipment window's set icon shows (#1670; docs/re/sets.md,
//! §2): for each set of a piece worn, by its number (`0x5711F0`), its name, each of its
//! pieces green where worn and red where not, and the lines of its bonuses reached
//! (`0x571710`'s text), told as the game applies them (the rule of #1737,
//! `opensacred_rules::set_bonuses::told`), each number of the values that the stats take.
//!
//! The original writes the lines of its switch's formats, some of which tell another value, kind
//! or threshold than the code applies, and some a bonus that nothing applies (docs/re/sets.md §6);
//! these lines are the game's texts of the bonuses as the items' tooltips word them, of the
//! values applied (docs/decisions/interface.md, "Set list of what the code applies"). No line
//! tells a flag whose reader changes nothing (#1727). Before the sets, a line for each kind whose dominance bonus the items reach, its resistance's key and the share
//! its factor gains, as `0x5711F0` writes them first, an empty line after them (#2931; seen).

use opensacred_rules::drops::Difficulty;
use opensacred_rules::fight::{KINDS, Rules, ranged_curves, resistance_curves};
use opensacred_rules::set_bonuses::{self, Array, Bonus, Special, Told, Worn, told};

use super::art::wrapped;
use super::lines::{
    GREY, KIND_COLOURS, KIND_TEXTS, RED, RESISTANCE_KEYS, SET_NAME, SET_PIECE, SKILL_NAMES, Words,
};
use super::{Line, WHITE};

/// The characters of a colour's code (`\c` and eight digits) before the name's and the pieces'
/// lines, which the window's wrap counts (the style `0x8B`'s bit `0x80`).
const CODE: usize = 10;

/// Skill 30 (Two-handed Weapons) is unlearnable by every hero class and unhandled in `0x566070`.
const DEAD_SKILL: u8 = 30;

/// The wearer whose values some bonuses take: its creature type, its level, its attributes `a0` to
/// `a5`, its held skills, whether its class reads spell regeneration and spell damage, and whether
/// it wears its night form.
pub(crate) struct Wearer<'a> {
    pub creature: u32,
    pub level: u32,
    pub attributes: [f32; 6],
    /// Currently held hero skills (`HeroArts::skills`); `Bonus::Skill` applies only to held slots.
    pub skills: &'a [(u8, u32)],
    pub rules: &'a Rules,
    /// Whether it wears its night's form, the Vampiress's type 7 (set 42 at 4, #2930).
    pub night: bool,
    /// Whether the wearer's class uses `Speeds::spells` (`arts::uses_spell_regeneration`).
    pub uses_spell_regen: bool,
    /// Whether the wearer's class has any art reading `Combat::spells` (`arts::uses_spell_damage`).
    pub uses_spell_damage: bool,
}

/// A share in whole per cent, cut as the original's `%d` cuts a float (`0x571710`), a hair
/// over it kept from the float's error below a whole (40 % of the share 0.4).
fn whole_pc(x: f32) -> f64 {
    (f64::from(x) * 100.0 + 1e-4).trunc()
}

/// `x` as a share in per cent, signed, to a tenth where it is not whole.
pub(super) fn share(x: f32) -> String {
    let p = (f64::from(x) * 1000.0).round() / 10.0;
    if p.fract() == 0.0 {
        format!("{p:+}%")
    } else {
        format!("{p:+.1}%")
    }
}

/// A value, signed, to a tenth where it is not whole.
fn tenths(x: f32) -> String {
    let t = (f64::from(x) * 10.0).round() / 10.0;
    if t.fract() == 0.0 {
        format!("{t:+}")
    } else {
        format!("{t:+.1}")
    }
}

/// A whole value, signed.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a set's bonus of a few hundred at most, whole"
)]
fn plus(x: f32) -> String {
    format!("{:+}", x.trunc() as i64)
}

/// The lines of the kinds `dominance` reaches and of the sets of `worn` on `difficulty`: each
/// kind's resistance and its factor's share more, then a set's name (from `set_name`, falling
/// back to `SetName{set}` only where absent), its pieces of `pieces` (each set's types, by its
/// number) and its bonuses' lines, an empty line between two sets and after the kinds.
pub(crate) fn lines(
    (worn, dominance): (&Worn, [bool; KINDS]),
    difficulty: Difficulty,
    pieces: &dyn Fn(u8) -> Vec<u32>,
    set_name: &dyn Fn(u8) -> Option<String>,
    wearer: &Wearer,
    words: &Words,
) -> Vec<Line> {
    let mut lines: Vec<Line> = (0..KINDS)
        .filter(|&kind| dominance[kind])
        .map(|kind| {
            // As `0x5711F0` writes it (`%s %+d%%`), its per cent the share applied.
            Line::of(
                format!(
                    "{} {}",
                    words.of(RESISTANCE_KEYS[kind]),
                    share(set_bonuses::DOMINANCE)
                ),
                WHITE,
            )
        })
        .collect();
    for (set, _) in worn.sets() {
        if !lines.is_empty() {
            lines.push(Line::default());
        }
        let header = set_name(set).unwrap_or_else(|| words.of(&format!("SetName{set}")));
        lines.extend(wrapped(&header, CODE, SET_NAME));
        for item in pieces(set) {
            let colour = if worn.wears(item) { SET_PIECE } else { RED };
            lines.extend(wrapped(&words.of(&item.to_string()), CODE, colour));
        }
        for line in told(set, worn, difficulty, wearer.night) {
            lines.extend(told_lines(line, wearer, words));
        }
        if !worn.is_filled(set)
            && let Some((pieces, sockets)) = set_bonuses::filled_socket_requirement(set)
        {
            lines.push(Line::of(
                format!(
                    "{pieces}-{}: {sockets} {}",
                    crate::own_texts::text("tooltip-set-pieces-bonus"),
                    crate::own_texts::text("tooltip-set-filled-sockets"),
                ),
                GREY,
            ));
        }
    }
    lines
}

/// The lines of `line`, white but the kinds' of the sets 33 to 38.
fn told_lines(line: Told, wearer: &Wearer, words: &Words) -> Vec<Line> {
    let n = |number: u32| words.of(&number.to_string());
    let white = |text: String| vec![Line::of(text, WHITE)];
    let a = wearer.attributes;
    match line {
        Told::WholeDamage(x) => white(format!("{}: {}", n(1076), share(x))),
        // Set 40's line at 6 (`0x571710`'s `%d%% {T1073}`), the most health's per cent more as
        // the code applies it on every difficulty, where the original's tells it times `D`.
        Told::Health(per_cent) => white(format!("{per_cent}% {}", n(1073))),
        // Set 51's line at 6: raises the `pace`/`cast` cap from `from` (220) to `to` (260) without
        // adding flat speed (docs/decisions/interface.md, "Set list of what the code applies").
        Told::FasterCap(from, to) => white(format!("{} (max): {from:.0} -> {to:.0}", n(1098))),
        // The line of sets 43 at 5 and 64 at 4 (`0x571710`'s `{T1128}: +%d%%`), a kill's
        // experience's share more.
        Told::KillExperience(x) => white(format!("{}: {}", n(1128), share(x))),
        // Set 62's line at 4 with its sockets filled (`0x571710`'s
        // `-%d%% {K:UI_STAT_REDUCE_ENEMY_PHY_RES}`), the share of the defender's physical
        // resistance cut away.
        Told::CutsPhysical(x) => white(format!(
            "-{:.0}% {}",
            whole_pc(x),
            words.of("UI_STAT_REDUCE_ENEMY_PHY_RES")
        )),
        Told::Survival(per_cent) => white(format!("{}: {}", n(1159), share(per_cent / 100.0))),
        Told::IntoGold => white(words.of("UI_SET_VERSILBERN")),
        Told::Luck(x) => white(format!("{}: {}", n(1124), share(x))),
        // The text holds a space at its end.
        Told::Exorcism(x) => white(format!(
            "{}: {}",
            words.of("UI_RARE_EXORZIST").trim_end(),
            share(x)
        )),
        Told::Experience(x) => white(format!("{}: {}", n(1071), share(x))),
        Told::Sight(units) => white(format!("{}: {}", n(1130), plus(units))),
        // The critical hit's value, as an item's effect 859 adds to it, to a tenth.
        Told::Critical(value) => white(format!("{}: {}", n(1132), tenths(value))),
        // A per cent of the wounds' value: a hundredth's points (#1779).
        Told::Wounds(points) => white(format!("{}: {points:+.2}%", n(1135))),
        // The per cent chances of the effects 866 and 856, as an item's are worded.
        Told::GoldForHealth(chance) => white(format!("{}: {}%", n(1134), tenths(chance))),
        Told::GoldPile(chance) => white(format!("{}: {}%", n(1143), tenths(chance))),
        // The effect 842's per cent more, as an item's is worded.
        Told::Painkiller(value) => white(format!("{}: {}%", n(1127), tenths(value))),
        // The exorcism's value more, as an item's effect 863 adds to it, to a tenth; the text
        // holds a space at its end.
        Told::Exorcist(value) => white(format!(
            "{}: {}",
            words.of("UI_RARE_EXORZIST").trim_end(),
            tenths(value)
        )),
        // The stun's value more, as an item's effect 862 adds to it, to a hundredth: the sets'
        // terms are a twentieth to near one.
        Told::Stun(value) => white(format!(
            "{}: {value:+.2}",
            words.of("UI_RARE_SCHOCK").trim_end()
        )),
        // The magic defence's value more, as an item's effect 858 adds to it, to a tenth (M17,
        // #2277).
        Told::MagicDefence(value) => white(format!(
            "{}: {}",
            words.of("UI_RARE_MAGIEABWEHR").trim_end(),
            tenths(value)
        )),
        // Set 63's line at 4 (`0x571710`'s `{K:UI_SET_DURCHBOHREN}`), the arrows passing through
        // what they hit (#2276).
        Told::Pierces => white(words.of("UI_SET_DURCHBOHREN")),
        // Set 60's line at 4 with its sockets filled (`0x571710`'s `%d%% {K:UI_SET_ROOTEN}`), the
        // per cent of the melee attacks that cage a ranged fighter or a mage (#2547).
        Told::Binds(per_cent) => white(format!("{per_cent}% {}", words.of("UI_SET_ROOTEN"))),
        // Set 61's line at 4 with its sockets filled (`0x571710`'s `%d%% {T778}`), the per cent of
        // the blows that make a fireball at the struck one.
        Told::Fireballs(per_cent) => white(format!("{per_cent}% {}", n(778))),
        // Set 64's line at 4 with its sockets filled (`0x571710`'s `%d%% {T861}`), the per cent of
        // the blows that make the Daemon's bolts at the struck one (#4898).
        Told::Bolts(per_cent) => white(format!("{per_cent}% {}", n(861))),
        // Set 22's potions at 5, which no text of the game tells: the project's own words that
        // the converter adds (docs/decisions/interface.md, "Set list of what the code applies").
        Told::Potions(per_cent) => white(format!(
            "{}: {per_cent}%",
            words.of(opensacred_data::text::SET_POTIONS)
        )),
        // Set 23's fiery steps at 6, which no text of the game tells: the project's own words that
        // the converter adds (docs/decisions/interface.md, "Set list of what the code applies").
        Told::FierySteps => white(words.of(opensacred_data::text::SET_FIERY_STEPS)),
        // Set 46's line at 5 (`0x571710`'s `{K:GEGNERTELEPORT}`).
        Told::SendsAway => white(words.of("GEGNERTELEPORT")),
        // Set 39's snow line at 6 (`0x571710`'s `{K:SET_SNOWEVER}`).
        Told::Snows => white(words.of("SET_SNOWEVER")),
        // Set 56's line at 7 (`0x571710`'s `{K:NOPOISEN}`).
        Told::NoPoison => white(words.of("NOPOISEN")),
        // Set 52's line at 6 (`0x571710`'s `33% {K:NOROOT}`).
        Told::Uncaged(per_cent) => white(format!("{per_cent}% {}", words.of("NOROOT"))),
        // Set 55's line at 8 (`0x571710`'s `66% {K:NOSTUNN}`).
        Told::Steady(per_cent) => white(format!("{per_cent}% {}", words.of("NOSTUNN"))),
        // Set 43's line at 6 (`0x571710`'s `{T8220}`).
        Told::KeepsBoon => white(n(8220)),
        // Sets 27 at 6 and 31 at 5 (`0x571710`'s `{T788}`).
        Told::MarksForFire => white(n(788)),
        // Set 32's line at 7 (`0x571710`'s `{T835}`).
        Told::KeepsSpring => white(n(835)),
        // The original's own line of set 26 at 7 (`0x571710`), the Dark Elf's stealth.
        Told::Unseen => white(n(783)),
        // Set 3's line at 4 (`0x571710`'s `{K:UI_KNOW_ENEMY}`), the foes' values on their labels.
        Told::KnowEnemy => white(words.of("UI_KNOW_ENEMY")),
        // Set 58's line at 6 (`0x571710`'s `{K:UI_SET_FLUCHT}`), a wounded foe that would flee
        // struck down: the key names no string of the installation's texts, and the converter
        // adds the project's own words under it (docs/decisions/interface.md, "Set list of what
        // the code applies").
        Told::StrikesFleeing => white(words.of("UI_SET_FLUCHT")),
        // Set 55's line at 10 (`0x571710`'s `{T8299}`), the Daemon kept in her form 1097.
        Told::KeptForm => white(n(8299)),
        // Set 42's line at 6 (`0x571710`'s `%d%% {T8225}`), the night form's share more as the
        // executor applies it, `1.4·D − 1`, where the original's tells `0.4·D`
        // (docs/decisions/arts.md, "Vampiress's form's time with set 42 told as applied", #3136).
        Told::NightForm(more) => white(format!("{:.0}% {}", whole_pc(more), n(8225))),
        // Set 59's line at 6 (`0x571710`'s `%+d%% {K:UI_SET_FLIEGEN}`), 1094's share more,
        // `0.4·D` (#3136).
        Told::Flight(more) => white(format!(
            "{:+.0}% {}",
            whole_pc(more),
            words.of("UI_SET_FLIEGEN")
        )),
        // The open wounds' chance of a strike, as the items' effect 857 is worded.
        Told::OpenWounds(chance) => white(format!("{}: {}", n(1151), share(chance))),
        // Set 41's line at 4 (`0x571710`'s `{T1150}: %d%%`), the chance that a swooping flyer's
        // pass sets it down, of `⌊20·D⌋` faces of 101 where the original's tells `⌊20·D⌋` %
        // (#3597).
        Told::Terror(chance) => white(format!("{}: {}", n(1150), share(chance))),
        // Against the ranged fighters, as an item's bonus against them is worded.
        Told::RangedDefence(x) => white(format!(
            "{} {} {}: {}",
            n(1161),
            words.of("RES_GEG_FERNK"),
            n(1075),
            share(x)
        )),
        // Against a class of creatures, as an item's bonus against its opponents is worded.
        Told::Against(class, kinds, x) => {
            let opponents = match class {
                set_bonuses::UNDEAD => n(1180),
                set_bonuses::DRAGONS => n(1181),
                _ => n(1182),
            };
            let named = if kinds.len() == KINDS {
                n(1076)
            } else {
                kinds
                    .iter()
                    .map(|&kind| format!("{} {}", words.of(KIND_TEXTS[kind]), n(1076)))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            white(format!("{} {opponents} {named}: {}", n(1161), share(x)))
        }
        Told::Bonus(bonus) => match bonus {
            Bonus::Attribute(i, v) => white(format!(
                "{}: {}",
                n(1090 + u32::try_from(i).unwrap_or(0)),
                plus(v)
            )),
            Bonus::Skill(skill, v) => {
                if skill == DEAD_SKILL || !wearer.skills.iter().any(|&(id, _)| id == skill) {
                    return Vec::new();
                }
                white(format!("{}: {v:+}", n(SKILL_NAMES + u32::from(skill))))
            }
            Bonus::Arts(arts, v) => arts
                .iter()
                .filter_map(|&art| (words.art)(u32::from(art)))
                .map(|name| Line::of(format!("{name}: {v:+}"), WHITE))
                .collect(),
            // On Vampiress (6/7) and Daemon (9), `Arts::set_bonuses` raises mutually linked art
            // pairs twice (`+2v`) while unpaired arts receive `+v` (docs/decisions/interface.md,
            // "Set list of what the code applies").
            Bonus::AllArts(v) => {
                if matches!(wearer.creature, 6 | 7 | 9) {
                    white(format!("{}: {v:+} / {:+}", n(1137), v.saturating_mul(2)))
                } else {
                    white(format!("{}: {v:+}", n(1137)))
                }
            }
            Bonus::Multiplier(array, kinds, x) => {
                if array == Array::Spells && !wearer.uses_spell_damage {
                    return Vec::new();
                }
                let of = match array {
                    Array::Damage => "1076",
                    Array::Weapon => "1087",
                    Array::Spells => "1088",
                };
                if kinds.len() == KINDS {
                    let named = match array {
                        Array::Damage => n(1076),
                        _ => format!("{} {}", words.of(of), n(1076)),
                    };
                    white(format!("{named}: {}", share(x)))
                } else {
                    kinds
                        .iter()
                        .map(|&kind| {
                            let named = format!("{} {}", words.of(KIND_TEXTS[kind]), words.of(of));
                            Line::of(format!("{named}: {}", share(x)), WHITE)
                        })
                        .collect()
                }
            }
            Bonus::ResistanceFactor(kind, x) => {
                white(format!("{}: {}", words.of(RESISTANCE_KEYS[kind]), share(x)))
            }
            Bonus::Resistance(kind, v) => {
                white(format!("{}: {}", words.of(RESISTANCE_KEYS[kind]), plus(v)))
            }
            Bonus::AttackSpeed(v) => white(format!("{}: {}", n(1100), plus(v))),
            Bonus::AttackTimes(x) => white(format!("{}: {}", n(1074), share(x))),
            Bonus::DefenceTimes(x) => white(format!("{}: {}", n(1075), share(x))),
            Bonus::ArtsSpeed(x) => {
                if !wearer.uses_spell_regen {
                    return Vec::new();
                }
                white(format!("{}: {}", n(1148), share(x)))
            }
            // The pace times the factor, truncated: its share more.
            Bonus::PaceTimes(times) => white(format!("{}: {}", n(1098), share(times - 1.0))),
            // `told` leaves the flags out.
            Bonus::Flag(_) | Bonus::CreatureFlag(_) => Vec::new(),
            Bonus::Special(Special::Festive) => {
                // Each kind's damage `⌊a0/2⌋` to `a0` and its resistance `a1`, in place of the
                // items' (`0x575CA3`).
                let (least, most) = ((a[0] / 2.0).trunc(), a[0].trunc());
                let damages = (0..KINDS).map(|k| {
                    Line::of(
                        format!("{}: {least}-{most}", words.of(KIND_TEXTS[k])),
                        KIND_COLOURS[k],
                    )
                });
                let resistances = (0..KINDS).map(|k| {
                    Line::of(
                        format!("{}: {}", words.of(RESISTANCE_KEYS[k]), a[1].trunc()),
                        KIND_COLOURS[k],
                    )
                });
                damages.chain(resistances).collect()
            }
            // The share of `a0` added to the physical damage's ends, as an item's effect 801 of
            // an attribute is worded.
            Bonus::Special(Special::StrengthPart(per_cent)) => white(format!(
                "{} {}: {}% {}",
                n(1154),
                words.of(KIND_TEXTS[0]),
                plus(per_cent),
                n(1090)
            )),
            Bonus::Special(Special::ResistanceCurves) => {
                let (factors, pace) = resistance_curves(wearer.rules, wearer.level);
                (0..KINDS)
                    .map(|k| {
                        Line::of(
                            format!("{}: {}", words.of(RESISTANCE_KEYS[k]), share(factors[k])),
                            WHITE,
                        )
                    })
                    .chain(std::iter::once(Line::of(
                        format!("{}: {}", n(1098), plus(pace)),
                        WHITE,
                    )))
                    .collect()
            }
            // With a ranged weapon in hand alone (kinds 7, 12, 13 or 14; docs/re/fight.md).
            Bonus::Special(Special::RangedCurves) => {
                let (x, speed) = ranged_curves(wearer.rules, wearer.level);
                let ranged = words.of("EWT_FERNKAMPF");
                vec![
                    Line::of(format!("{ranged} {}: {}", n(1074), share(x)), WHITE),
                    Line::of(format!("{ranged} {}: {}", n(1100), plus(speed)), WHITE),
                ]
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(name: &str) -> Option<String> {
        Some(format!("<{name}>"))
    }

    fn art(id: u32) -> Option<String> {
        Some(format!("<art {id}>"))
    }

    fn words() -> Words<'static> {
        Words {
            text: &text,
            art: &art,
        }
    }

    fn texts(lines: &[Line]) -> Vec<String> {
        lines
            .iter()
            .map(|line| {
                line.0
                    .iter()
                    .map(|piece| match piece {
                        super::super::Piece::Text(text, _) => text.clone(),
                        super::super::Piece::Image(..) => String::new(),
                    })
                    .collect()
            })
            .collect()
    }

    fn make_wearer(rules: &Rules, attributes: [f32; 6]) -> Wearer<'_> {
        Wearer {
            creature: 1,
            level: 1,
            attributes,
            skills: &[],
            rules,
            night: false,
            uses_spell_regen: true,
            uses_spell_damage: true,
        }
    }

    #[test]
    fn a_set_lists_its_name_its_pieces_and_its_bonuses_as_applied() {
        let rules = Rules::default();
        let wearer = make_wearer(&rules, [40.0, 30.0, 0.0, 0.0, 0.0, 0.0]);
        // Three of set 2's pieces of five and one of set 3's, on gold.
        let worn = Worn::of([(4059, 2), (4055, 2), (4057, 2), (4066, 3)]);
        let pieces = |set: u8| match set {
            2 => vec![4059, 4055, 4057, 4056, 4051],
            3 => vec![4066, 4062],
            _ => Vec::new(),
        };
        let lines = lines(
            (&worn, [false; KINDS]),
            Difficulty::Gold,
            &pieces,
            &|_| None,
            &wearer,
            &words(),
        );
        assert_eq!(
            texts(&lines),
            [
                "<SetName2>",
                "<4059>",
                "<4055>",
                "<4057>",
                "<4056>",
                "<4051>",
                "<1091>: +16",
                "<1093>: +16",
                "",
                "<SetName3>",
                "<4066>",
                "<4062>",
            ]
        );
        assert_eq!(lines[0], Line::of("<SetName2>", SET_NAME));
        assert_eq!(lines[3], Line::of("<4057>", SET_PIECE));
        assert_eq!(lines[4], Line::of("<4056>", RED));
    }

    #[test]
    fn the_kinds_dominance_comes_before_the_sets() {
        let rules = Rules::default();
        let wearer = make_wearer(&rules, [0.0; 6]);
        let worn = Worn::of([(4066, 3)]);
        let pieces = |_: u8| vec![4066];
        let listed = lines(
            (&worn, [true, false, false, true]),
            Difficulty::Bronze,
            &pieces,
            &|_| None,
            &wearer,
            &words(),
        );
        assert_eq!(
            texts(&listed),
            [
                "<INVENTAR_RES_PHYSICAL> +15%",
                "<INVENTAR_RES_POISON> +15%",
                "",
                "<SetName3>",
                "<4066>",
            ]
        );
        // The kinds alone, with no set worn.
        let alone = lines(
            (&Worn::default(), [false, true, false, false]),
            Difficulty::Bronze,
            &pieces,
            &|_| None,
            &wearer,
            &words(),
        );
        assert_eq!(texts(&alone), ["<INVENTAR_RES_FIRE> +15%"]);
    }

    #[test]
    fn set_header_uses_resolved_name_when_present() {
        let rules = Rules::default();
        let wearer = make_wearer(&rules, [0.0; 6]);
        let worn = Worn::of([(4066, 3)]);
        let pieces = |_: u8| vec![4066];
        let listed = lines(
            (&worn, [false; KINDS]),
            Difficulty::Bronze,
            &pieces,
            &|set| (set == 3).then(|| "Patched Set Name".to_owned()),
            &wearer,
            &words(),
        );
        assert_eq!(texts(&listed), ["Patched Set Name", "<4066>"]);
        assert_eq!(listed[0], Line::of("Patched Set Name", SET_NAME));
    }

    #[test]
    fn the_bonuses_tell_their_shares_and_the_wearers_values() {
        let rules = Rules::default();
        let wearer = make_wearer(&rules, [41.0, 30.0, 0.0, 0.0, 0.0, 0.0]);
        let told = |line| texts(&told_lines(line, &wearer, &words()));
        assert_eq!(told(Told::WholeDamage(0.34)), ["<1076>: +34%"]);
        assert_eq!(told(Told::Survival(16.7)), ["<1159>: +16.7%"]);
        assert_eq!(told(Told::GoldForHealth(50.1)), ["<1134>: +50.1%"]);
        assert_eq!(told(Told::GoldPile(20.0)), ["<1143>: +20%"]);
        assert_eq!(told(Told::Painkiller(4.02)), ["<1127>: +4%"]);
        assert_eq!(told(Told::OpenWounds(11.0 / 101.0)), ["<1151>: +10.9%"]);
        assert_eq!(told(Told::Exorcist(0.501)), ["<UI_RARE_EXORZIST>: +0.5"]);
        assert_eq!(told(Told::Stun(0.0835)), ["<UI_RARE_SCHOCK>: +0.08"]);
        assert_eq!(
            told(Told::MagicDefence(16.7)),
            ["<UI_RARE_MAGIEABWEHR>: +16.7"]
        );
        assert_eq!(told(Told::Unseen), ["<783>"]);
        assert_eq!(told(Told::Pierces), ["<UI_SET_DURCHBOHREN>"]);
        assert_eq!(told(Told::Fireballs(15)), ["15% <778>"]);
        assert_eq!(told(Told::Bolts(35)), ["35% <861>"]);
        assert_eq!(told(Told::KeptForm), ["<8299>"]);
        assert_eq!(told(Told::StrikesFleeing), ["<UI_SET_FLUCHT>"]);
        // Sets 42's and 59's at 6 on silver: 1.4·1.34 − 1 and 0.4·1.34, cut (#3136).
        assert_eq!(told(Told::NightForm(0.876)), ["87% <8225>"]);
        assert_eq!(told(Told::NightForm(0.4)), ["40% <8225>"]);
        assert_eq!(told(Told::Flight(0.536)), ["+53% <UI_SET_FLIEGEN>"]);
        assert_eq!(told(Told::Binds(30)), ["30% <UI_SET_ROOTEN>"]);
        assert_eq!(told(Told::Potions(10.0)), ["<OPENSACRED_SET_POTIONS>: 10%"]);
        assert_eq!(told(Told::FierySteps), ["<OPENSACRED_SET_FIERY_STEPS>"]);
        assert_eq!(told(Told::SendsAway), ["<GEGNERTELEPORT>"]);
        assert_eq!(told(Told::Snows), ["<SET_SNOWEVER>"]);
        assert_eq!(told(Told::NoPoison), ["<NOPOISEN>"]);
        assert_eq!(told(Told::Uncaged(33)), ["33% <NOROOT>"]);
        assert_eq!(told(Told::Steady(66)), ["66% <NOSTUNN>"]);
        assert_eq!(told(Told::KeepsBoon), ["<8220>"]);
        assert_eq!(told(Told::MarksForFire), ["<788>"]);
        assert_eq!(told(Told::KeepsSpring), ["<835>"]);
        assert_eq!(
            told(Told::Bonus(Bonus::Multiplier(
                Array::Spells,
                &[0, 1, 2, 3],
                0.402
            ))),
            ["<1088> <1076>: +40.2%"]
        );
        assert_eq!(
            told(Told::Bonus(Bonus::Multiplier(Array::Damage, &[2], 0.5))),
            ["<1080> <1076>: +50%"]
        );
        assert_eq!(told(Told::Bonus(Bonus::PaceTimes(1.15))), ["<1098>: +15%"]);
        assert_eq!(
            told(Told::FasterCap(220.0, 260.0)),
            ["<1098> (max): 220 -> 260"]
        );
        assert_eq!(
            told(Told::Bonus(Bonus::Arts(&[1014, 1015], 2))),
            ["<art 1014>: +2", "<art 1015>: +2"]
        );
        assert_eq!(
            told(Told::Bonus(Bonus::Special(Special::Festive)))[..2],
            ["<1078>: 20-41", "<1079>: 20-41"]
        );
        assert_eq!(
            told(Told::Bonus(Bonus::Special(Special::Festive)))[7],
            "<INVENTAR_RES_POISON>: 30"
        );
        assert_eq!(
            told(Told::Bonus(Bonus::Special(Special::StrengthPart(53.0)))),
            ["<1154> <1078>: +53% <1090>"]
        );
    }

    #[test]
    fn set_list_filters_class_spell_bonuses_unheld_skills_and_formats_vampiress_all_arts() {
        let rules = Rules::default();
        let held = [(3, 5), (30, 1)];
        let dwarf = Wearer {
            creature: 8,
            skills: &held,
            uses_spell_regen: false,
            uses_spell_damage: false,
            ..make_wearer(&rules, [0.0; 6])
        };
        let dark_elf = Wearer {
            creature: 4,
            skills: &held,
            uses_spell_regen: false,
            uses_spell_damage: true,
            ..make_wearer(&rules, [0.0; 6])
        };
        let vampiress = Wearer {
            creature: 6,
            skills: &held,
            uses_spell_regen: false,
            uses_spell_damage: false,
            ..make_wearer(&rules, [0.0; 6])
        };

        // ArtsSpeed (Set 65) omitted for Dwarf and Dark Elf; Multiplier(Spells) omitted for Dwarf
        // but kept for Dark Elf (whose traps read combat.spells).
        assert!(told_lines(Told::Bonus(Bonus::ArtsSpeed(0.2)), &dwarf, &words()).is_empty());
        assert!(told_lines(Told::Bonus(Bonus::ArtsSpeed(0.2)), &dark_elf, &words()).is_empty());
        assert!(
            told_lines(
                Told::Bonus(Bonus::Multiplier(Array::Spells, &[0, 1, 2, 3], 0.2)),
                &dwarf,
                &words(),
            )
            .is_empty()
        );
        assert_eq!(
            texts(&told_lines(
                Told::Bonus(Bonus::Multiplier(Array::Spells, &[0, 1, 2, 3], 0.2)),
                &dark_elf,
                &words(),
            )),
            ["<1088> <1076>: +20%"]
        );

        // Held skill 3 kept; unheld skill 7 and dead Skill 30 omitted.
        assert_eq!(
            texts(&told_lines(
                Told::Bonus(Bonus::Skill(3, 2)),
                &dwarf,
                &words()
            )),
            ["<9402>: +2"]
        );
        assert!(told_lines(Told::Bonus(Bonus::Skill(7, 2)), &dwarf, &words()).is_empty());
        assert!(told_lines(Told::Bonus(Bonus::Skill(30, 2)), &dwarf, &words()).is_empty());

        // AllArts shows `+v / +2v` on Vampiress (and Daemon) and `+v` on Dark Elf.
        assert_eq!(
            texts(&told_lines(
                Told::Bonus(Bonus::AllArts(2)),
                &vampiress,
                &words(),
            )),
            ["<1137>: +2 / +4"]
        );
        assert_eq!(
            texts(&told_lines(
                Told::Bonus(Bonus::AllArts(3)),
                &dark_elf,
                &words(),
            )),
            ["<1137>: +3"]
        );
    }

    #[test]
    fn unfilled_sets_60_to_65_show_socket_requirement_hint_until_filled() {
        let rules = Rules::default();
        let wearer = make_wearer(&rules, [0.0; 6]);
        let pieces = |_: u8| vec![7688, 7689, 7690, 7691];
        let hint = "4-piece set bonus: 3 sockets filled with set pieces";
        let unfilled = Worn::of([(7688, 60)]);
        let shown = texts(&lines(
            (&unfilled, [false; KINDS]),
            Difficulty::Bronze,
            &pieces,
            &|_| None,
            &wearer,
            &words(),
        ));
        assert!(shown.contains(&hint.to_owned()), "{shown:?}");
        let filled = Worn::of([(7688, 60), (7689, 60), (7690, 60), (7691, 60)]).filled(60);
        let filled_shown = texts(&lines(
            (&filled, [false; KINDS]),
            Difficulty::Bronze,
            &pieces,
            &|_| None,
            &wearer,
            &words(),
        ));
        assert!(!filled_shown.contains(&hint.to_owned()), "{filled_shown:?}");
    }
}
