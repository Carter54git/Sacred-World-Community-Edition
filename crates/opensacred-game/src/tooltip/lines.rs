//! The lines of an item's tooltip (#1273; docs/re/inventory.md, §9), as the grid asks for them
//! (the flags `0x5F`, or fewer, [`NAME`], [`PRICE`] and [`HINT`] each kept where it is asked):
//! the name by the item's class (its virtual `+0x44`: a weapon's, an armour's
//! and a shield's with its difficulty's icon, its colour and its class, a weapon's lore and hands;
//! a ring's, an amulet's and a rune's, each with its sockets filled over its sockets; any other
//! plain), then `0x5C5360`'s: the set's name, the refusal of the class, the price, the damage and
//! the protection as the hero would deal and take them, the hands' and the pace's slowing, the
//! item's level, `A` and `D`, each kind of damage with its bonuses, the requirements red where
//! the hero falls short, the resistances, the other bonuses (`0x5C4450`) and the hint of its use;
//! then each socket's item's own lines (#1691).
//!
//! The price's place factor is 1.0 offline, which a network game's message alone changes (#1728).
//! The extra text of the item's `+0xFC` after a weapon's name is never written but 0 (#1819).

use opensacred_rules::equipment::Takers;
use opensacred_rules::equipment::{Asks, CLASSES, NO_CLASS};
use opensacred_rules::fight::{Bonus, ItemValues, KINDS};
use opensacred_rules::potions::Drink;

use super::{Line, Piece, WHITE};
use crate::drops::Record;

pub(crate) const RED: u32 = 0xFFFF_0000;
const GREY: u32 = 0xFFAF_AFAF;
const GREEN: u32 = 0xFF30_FF30;
const PROTECTION: u32 = 0xFF00_7700;
const GOLD: u32 = 0xFFD8_AB30;
const BLUE: u32 = 0xFF44_9BEA;
/// The kinds' colours and texts: physical, fire, magic and poison.
pub(super) const KIND_COLOURS: [u32; KINDS] = [0xFFFF_FFA0, 0xFFFF_A0A0, 0xFFA0_A0FF, 0xFFA0_FFA0];
pub(super) const KIND_TEXTS: [&str; KINDS] = ["1078", "1079", "1080", "1081"];
pub(super) const RESISTANCE_KEYS: [&str; KINDS] = [
    "INVENTAR_RES_PHYSICAL",
    "INVENTAR_RES_FIRE",
    "INVENTAR_RES_MAGIC",
    "INVENTAR_RES_POISON",
];
/// The images of the kinds' shares in the damage's and the protection's lines, of the
/// resistances' line, and of the difficulties.
const SHARE_ICONS: u32 = 205;
const RESISTANCE_ICONS: u32 = 209;
const DIFFICULTY_ICONS: u32 = 414;
/// The categories (`items.pak +0x2E`).
const WEAPON: u8 = 5;
const RING: u8 = 8;
const POTION: u8 = 9;
const SHIELD: u8 = 13;
const BOOK: u8 = 16;
const AMULET: u8 = 20;
const NO_DAMAGE: u8 = 26;
const RUNE: u8 = 28;
const BRIDLE: u8 = 29;
const ARMOUR: [u8; 10] = [6, 17, 18, 19, 21, 22, 23, 24, 25, 33];
/// The skills of the lores' names (`9399 +` the skill) and of the armour's pace.
pub(super) const SKILL_NAMES: u32 = 9399;
const ARMOUR_LORE: u8 = 11;
/// The classes' bits of a record's word `+0x04` and their indices, the index the name's text
/// (`crate::game::class_colour`).
const CLASS_BITS: [(u32, u32); 8] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 4),
    (4, 5),
    (5, 6),
    (22, 8),
    (23, 9),
];
/// The plain colour of a name and of every class.
pub(crate) const PLAIN: u32 = 0xFFEF_EFEF;

/// What a tooltip tells of an item: its type, its name, its category, its type's record, its
/// price (its record's, a made item's worth) and whether the hero would buy it (a merchant's), its
/// quality, its values, its level and the level it asks, what drinking it does, of a potion (the
/// rules' own, by which its hint tells it), its sockets filled and its sockets, and its set's
/// name where it is a set's piece.
pub(crate) struct Item<'a> {
    pub item: u32,
    pub name: &'a str,
    pub category: u8,
    pub record: Record,
    pub price: i64,
    pub buying: bool,
    pub quality: u8,
    pub values: ItemValues,
    pub level: u32,
    pub asked: u32,
    pub drink: Option<Drink>,
    pub sockets: (usize, usize),
    pub set: Option<String>,
    /// The takers of its class's variants, where it has some (#1516).
    pub takers: Option<Takers>,
}

impl Item<'_> {
    /// What it asks of the hero that would use it by its classes and its weapon's kind alone, as
    /// the equipment's slots weigh them; its record's classes a made item's own
    /// (`drops::Tables::record_of`).
    fn asks(&self) -> Asks {
        Asks {
            item: self.item,
            category: self.category,
            kind: self.record.kind,
            classes: self.record.word,
            takers: self.takers,
            ..Asks::default()
        }
    }
}

/// The name's colour of a set's piece, and its set's name's (`0x5C13C0`, `0x5C5360`).
pub(super) const SET_PIECE: u32 = 0xFF15_FF25;
pub(super) const SET_NAME: u32 = 0xFFFF_D070;

/// The hero that the tooltip weighs the item for: its creature type, its level, its attributes
/// with its items' bonuses (the stats' words `+0x10`…), its skills and their levels, its
/// damage's multipliers (the stats' `+0x96` and `+0xA6`) and its resistances' factors (the
/// stats' `+0xD6`).
pub(crate) struct Hero<'a> {
    pub creature: u32,
    pub level: u32,
    pub attributes: [f32; 6],
    pub skills: &'a [(u8, u32)],
    pub multipliers: [f32; KINDS],
    pub resistance_factors: [f32; KINDS],
    /// Whether what it holds and wears marks it for the special effects' getter
    /// (`opensacred_rules::fight::marks`), which the alchemy's line asks.
    pub marked: bool,
    /// The life leech's factor of the game's difficulty (`Difficulty::leech`).
    pub leech: f32,
}

impl Hero<'_> {
    /// The level of its skill `skill`, 0 without it.
    fn skill(&self, skill: u8) -> u32 {
        self.skills
            .iter()
            .find(|&&(id, _)| id == skill)
            .map_or(0, |&(_, level)| level)
    }
}

/// The game's texts by name, and the combat arts' names by their ids.
pub(crate) struct Words<'a> {
    pub text: &'a dyn Fn(&str) -> Option<String>,
    pub art: &'a dyn Fn(u32) -> Option<String>,
}

impl Words<'_> {
    /// The text named `name`, empty without it.
    pub(super) fn of(&self, name: &str) -> String {
        (self.text)(name).unwrap_or_default()
    }
}

/// The flags of an item's text that its tooltip asks for (the virtual `+0x44`'s): 2 its name's
/// lines, 4 its price and its damage's and protection's lines, 8 the hint of its use; each ask
/// here has the details too (`0x10`).
pub(crate) const NAME: u16 = 2;
pub(crate) const PRICE: u16 = 4;
pub(crate) const HINT: u16 = 8;
/// The grid's ask (`0x5F`), and the smith's window's of the lines of what waits for the sockets
/// (`0x11`, `0x6A33A0`).
pub(crate) const GRID_ASK: u16 = 0x5F;
pub(crate) const WAITING_ASK: u16 = 0x11;
/// The level's line red (`0x100`): the smith's grid's item that the Dwarf's check refuses
/// (`0x15F`, `0x6A33A0`).
pub(crate) const LEVEL_RED: u16 = 0x100;

/// The tooltip's lines of `item` for `hero` (none: the name alone, as the original without a
/// hero), of those that `flags` asks; a potion's class adds its price (`0x5CBA30`).
pub(crate) fn lines(item: &Item, hero: Option<&Hero>, words: &Words, flags: u16) -> Vec<Line> {
    let flags = if item.category == POTION {
        flags | PRICE
    } else {
        flags
    };
    let mut lines = if flags & NAME != 0 {
        name_lines(item, words)
    } else {
        Vec::new()
    };
    let Some(hero) = hero else {
        return lines;
    };
    if let Some(set) = &item.set {
        lines.push(Line::of(set.clone(), SET_NAME));
    }
    if refused(&item.asks(), hero.creature) {
        lines.push(Line::of(words.of("UI_ITEM_CANTUSE"), RED));
    }
    if flags & PRICE != 0 {
        lines.extend(price_lines(item, hero, words));
    }
    lines.extend(slowing(item, hero, words));
    if item.level != 0 {
        lines.push(Line::of(
            format!("{}: {}", words.of("1070"), item.level),
            if flags & LEVEL_RED != 0 { RED } else { WHITE },
        ));
    }
    lines.extend(details(item, hero, words));
    if flags & HINT != 0 {
        lines.extend(hint(item, words));
    }
    lines
}

/// The price's line, as the hero would sell it, or buy it from a merchant (`0x59FE80`), then,
/// but of an upgrade, the damage's and the protection's as the hero would deal and take them
/// (the flag 4).
fn price_lines(item: &Item, hero: &Hero, words: &Words) -> Vec<Line> {
    let values = &item.values;
    let mut lines = Vec::new();
    if item.price > 0 {
        let trading = hero.skill(opensacred_rules::trade::TRADING);
        let price = opensacred_rules::trade::shown(
            item.price,
            hero.level,
            trading,
            f64::from(hero.attributes[5]),
            item.buying,
            1.0,
        );
        let text = if trading > 0 {
            format!("{}: {price} ({})", words.of("1055"), item.price)
        } else {
            format!("{}: {price}", words.of("1055"))
        };
        lines.push(Line::of(text, WHITE));
    }
    if item.category != NO_DAMAGE {
        let most = values.damage.map(|[_, most]| most);
        if most.iter().any(|&most| most != 0.0) {
            let (least, most) = (0..KINDS).fold((0.0_f32, 0.0_f32), |(l, m), k| {
                let factor = hero.multipliers[k];
                let [least, most] = values.damage[k];
                (l + (least * factor).trunc(), m + (most * factor).trunc())
            });
            let mut pieces = shares(&values.damage.map(|[_, most]| most));
            pieces.push(Piece::Text(
                format!("{}: {least}-{most}", words.of("1176")),
                GREEN,
            ));
            lines.push(Line(pieces));
        }
        // Each kind's resistance, a word, times the hero's factor of it, truncated as it is
        // summed (`0x5C5DA7`).
        if values.resistance.iter().any(|&r| r != 0.0) {
            let sum: f32 = values
                .resistance
                .iter()
                .zip(hero.resistance_factors)
                .map(|(r, factor)| (r.trunc() * factor).trunc())
                .sum();
            let mut pieces = shares(&values.resistance);
            pieces.push(Piece::Text(format!("{}: {sum}", words.of("1177")), GREEN));
            lines.push(Line(pieces));
        }
    }
    lines
}

/// The lines of an item in a socket of the item whose tooltip shows it, after that item's (the
/// flags `0x30`): its refusal of the hero's class, then its details, of what its socket's
/// merging left of it (`0x5C4220`), its bonuses alone.
pub(crate) fn socket_lines(item: &Item, hero: &Hero, words: &Words) -> Vec<Line> {
    let mut lines = Vec::new();
    if refused(&item.asks(), hero.creature) {
        lines.push(Line::of(words.of("UI_ITEM_CANTUSE"), RED));
    }
    lines.extend(details(item, hero, words));
    lines
}

/// An item's details (the flag `0x10`): its `A` and `D`, each kind of damage with its bonuses,
/// its requirements, its resistances with their bonuses, then its other bonuses in their slots'
/// order.
fn details(item: &Item, hero: &Hero, words: &Words) -> Vec<Line> {
    let values = &item.values;
    let mut lines = Vec::new();
    for (value, text) in [(values.attack, "1074"), (values.defence, "1075")] {
        if value != 0.0 {
            lines.push(Line::of(format!("{}: {value}", words.of(text)), WHITE));
        }
    }
    // The bonuses listed, each taken where a line before claims it; but the open wounds (857),
    // which the code reads on the struck creature's own items, and the alchemy (868) where
    // neither this item nor what the hero wears marks it for the getter, whose lines would tell
    // what never happens (#1759; docs/decisions/interface.md, "Bonus lines of what the code
    // applies").
    let marked = hero.marked
        || values
            .bonuses
            .iter()
            .any(|bonus| opensacred_rules::fight::marks(bonus.effect & 0xFFFF));
    let mut listed: Vec<Bonus> = values
        .bonuses
        .iter()
        .copied()
        .filter(|bonus| match bonus.effect & 0xFFFF {
            0 | 857 => false,
            868 => marked,
            _ => true,
        })
        .collect();
    let mut claim = |test: &dyn Fn(&Bonus) -> bool, lines: &mut Vec<Line>| {
        let (taken, kept): (Vec<Bonus>, Vec<Bonus>) =
            listed.iter().copied().partition(|bonus| test(bonus));
        listed = kept;
        lines.extend(
            taken
                .iter()
                .filter_map(|bonus| bonus_line(bonus, hero.leech, words)),
        );
    };
    for (k, &[least, most]) in values.damage.iter().enumerate() {
        if most == 0.0 {
            continue;
        }
        let text = if most > least {
            format!("{}: {least}-{most}", words.of(KIND_TEXTS[k]))
        } else {
            format!("{}: {most}", words.of(KIND_TEXTS[k]))
        };
        lines.push(Line::of(text, KIND_COLOURS[k]));
        let effects = kind_effects(k);
        claim(
            &|bonus: &Bonus| {
                effects.contains(&(bonus.effect & 0xFFFF))
                    && (k == 0 || bonus.condition == 0 || bonus.condition & 0x4000 != 0)
            },
            &mut lines,
        );
    }
    lines.extend(requirements(item, hero, words));
    if values.resistance.iter().any(|&r| r != 0.0) {
        let mut pieces = vec![
            Piece::Text(format!("{}:", words.of("1195")), PROTECTION),
            Piece::Text(" ".into(), WHITE),
        ];
        let mut sum = 0.0;
        for ((k, &resistance), icon) in values.resistance.iter().enumerate().zip(RESISTANCE_ICONS..)
        {
            if resistance != 0.0 {
                pieces.push(Piece::Image(icon, WHITE));
                pieces.push(Piece::Text(format!("{resistance}"), KIND_COLOURS[k]));
                sum += resistance;
            }
        }
        pieces.push(Piece::Text(format!(" [{sum}]"), WHITE));
        lines.push(Line(pieces));
        for (k, &resistance) in values.resistance.iter().enumerate() {
            if resistance == 0.0 {
                continue;
            }
            let effects = kind_effects(k);
            claim(
                &|bonus: &Bonus| {
                    bonus.condition & 0x8000 != 0 && effects.contains(&(bonus.effect & 0xFFFF))
                },
                &mut lines,
            );
        }
    }
    claim(&|_| true, &mut lines);
    lines
}

/// The name's lines by the item's class (its virtual `+0x44`): a weapon's, an armour's and a
/// shield's (`0x5CED90`, `0x5BA5F0`, `0x5CC3C0`) its difficulty's icon and its name in its
/// colour, a ring's (`0x5CBC20`) the same with no space, an amulet's and a rune's
/// (**hypothesis**: `0x5CC780`) its name in its colour, each then its class where one alone may
/// use it, a weapon's then its lore and its hands; any other's its name plain (`0x5CBA30`).
fn name_lines(item: &Item, words: &Words) -> Vec<Line> {
    let word = item.record.word;
    let colour = name_colour(item);
    let icon = Piece::Image(DIFFICULTY_ICONS + difficulty_step(word), WHITE);
    let armoury =
        item.category == WEAPON || item.category == SHIELD || ARMOUR.contains(&item.category);
    // The sockets filled over the sockets after the name, where it has some (`0x5BE990`,
    // `0x5BE9C0`).
    let name = match item.sockets {
        (_, 0) => item.name.to_owned(),
        (filled, sockets) => format!("{} ({filled}/{sockets})", item.name),
    };
    let mut lines = match item.category {
        _ if armoury => vec![Line(vec![icon, Piece::Text(format!(" {name}"), colour)])],
        RING => vec![Line(vec![icon, Piece::Text(name, colour)])],
        AMULET | RUNE => vec![Line::of(name, colour)],
        _ => return vec![Line::of(item.name, WHITE)],
    };
    if let Some(index) = single_class(word) {
        lines.push(Line::of(
            words.of(&index.to_string()),
            crate::game::class_colour(index),
        ));
    }
    if item.category == WEAPON {
        let family = item.values.family;
        let skill = opensacred_rules::fight::weapon_skill(
            1,
            &opensacred_rules::fight::Wielded {
                right: Some(family),
                weapons: vec![(family, item.record.kind)],
            },
        );
        let lore = words.of(&(SKILL_NAMES + u32::from(skill)).to_string());
        if !lore.is_empty() {
            lines.push(Line::of(lore, WHITE));
        }
        // The kinds held in both hands, the muskets among them, and the fist weapons, a derived
        // one's by its record's parent (`0x5CECD0`; docs/decisions/items.md, "Muskets held in
        // both hands").
        let grip = opensacred_rules::sets::grip_type(item.item, item.record.parent);
        if opensacred_rules::sets::two_handed(item.record.kind, grip) {
            lines.push(Line::of(words.of("EWX_TWOHANDED"), WHITE));
        }
    }
    lines
}

/// The name's colour (`0x5C13C0`): a set's piece's green; else a rune's its class's, any other's
/// its quality's (the setting `UNIQUE_COLOR` taken as on): 0 to 4 plain, 5 to 11 blue, 12 to 14
/// gold and 15 bronze.
fn name_colour(item: &Item) -> u32 {
    name_colour_of(
        item.set.is_some(),
        item.category,
        item.record.word,
        item.quality,
    )
}

/// [`name_colour`] of an item of a set or not, its category, its record's word and its quality,
/// which the name beside the cursor takes too (`0x611E70`, the item's query 2; #1777).
pub(super) fn name_colour_of(set: bool, category: u8, word: u32, quality: u8) -> u32 {
    if set {
        return SET_PIECE;
    }
    if category == RUNE {
        return class_colour(word);
    }
    match quality {
        5..=11 => 0xFFA0_A0FF,
        12..=14 => 0xFFF0_E040,
        15 => 0xFFC1_9A33,
        _ => PLAIN,
    }
}

/// The colour of a record's classes (`0x5C12F0`): plain for every class, else the last class's.
fn class_colour(word: u32) -> u32 {
    if word & CLASSES == CLASSES {
        return PLAIN;
    }
    CLASS_BITS
        .iter()
        .rev()
        .find(|&&(bit, _)| word & (1 << bit) != 0)
        .map_or(PLAIN, |&(_, index)| crate::game::class_colour(index))
}

/// The index of a record's one class, none for a record of several or none (`0x5C14C0`).
fn single_class(word: u32) -> Option<u32> {
    let mut classes = CLASS_BITS
        .iter()
        .filter(|&&(bit, _)| word & (1 << bit) != 0);
    let (_, index) = *classes.next()?;
    classes.next().is_none().then_some(index)
}

/// The step of the difficulty's icon from the record's bits 24 to 27 (`0x5C8C20`): 2 to 5 the
/// icons 415 to 418, any other 414.
fn difficulty_step(word: u32) -> u32 {
    match (word >> 24) & 0xF {
        step @ 2..=5 => step - 1,
        _ => 0,
    }
}

/// Whether the hero of the creature type `creature` is told that its class may not use an item
/// that `asks` so: where the equipment's own test of the classes and the weapons' kinds refuses
/// it, its requirements aside (`opensacred_rules::equipment::class_allows`), so that the line
/// tells what the slots do; the requirements have their own lines, red where the hero falls
/// short. The original's tooltip (`0x5C5360`) names an item of one other class rather than
/// refusing it, and refuses one of no class's bit, which every class may use
/// (docs/decisions/interface.md, "Class refusal as the slots refuse").
fn refused(asks: &Asks, creature: u32) -> bool {
    !opensacred_rules::equipment::class_allows(creature, asks)
}

/// The icons of the kinds' shares of `values` (each its value over the greatest, `⌊255·v/m⌋`,
/// above 5) at that alpha.
fn shares(values: &[f32; KINDS]) -> Vec<Piece> {
    let most = values.iter().copied().fold(0.0_f32, f32::max);
    if most <= 0.0 {
        return Vec::new();
    }
    values
        .iter()
        .zip(SHARE_ICONS..)
        .filter_map(|(&value, icon)| {
            let share = (255.0 * value / most).trunc();
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a share of 0 to 255"
            )]
            let alpha = share.clamp(0.0, 255.0) as u32;
            (alpha > 5).then_some(Piece::Image(icon, (alpha << 24) | 0x00FF_FFFF))
        })
        .collect()
}

/// The slowing of a weapon's hands or an armour's pace that a level above the hero's and its
/// lore makes (`0x5C8B00`, `0x579140`, `0x579470`), each `− x %` of 100 where it is not about 0
/// or 100 per cent.
fn slowing(item: &Item, hero: &Hero, words: &Words) -> Vec<Line> {
    let (v, r) = (f64::from(hero.level), f64::from(item.level));
    let shortfall = |skill: u8| {
        let s = f64::from(hero.skill(skill));
        (r != 0.0 && r > v + s).then(|| ((s + v + 9.0) / (r + 9.0)).powi(2))
    };
    let factor = if item.category == WEAPON {
        let family = item.values.family;
        let skill = opensacred_rules::fight::weapon_skill(
            1,
            &opensacred_rules::fight::Wielded {
                right: Some(family),
                weapons: vec![(family, item.record.kind)],
            },
        );
        Some(("1169", shortfall(skill).unwrap_or(1.0)))
    } else if opensacred_rules::fight::slows(item.category) {
        // Only what lowers the pace, which a cannon does not, though the original's line shows
        // its slowing (#2520; docs/decisions/interface.md, "No slowing line for a cannon").
        let scale = f64::from(item.values.scale);
        let x = shortfall(ARMOUR_LORE)
            .filter(|_| (1.0..=999.0).contains(&scale))
            .map_or(1.0, |y| 1.0 - (1.0 - y) * scale * 0.01);
        Some(("1168", x))
    } else {
        None
    };
    factor
        .filter(|&(_, f)| f.abs() > 0.01 && (f - 1.0).abs() > 0.01)
        .map(|(text, f)| {
            Line::of(
                format!("{}: - {:5.2}%", words.of(text), 100.0 - 100.0 * f),
                WHITE,
            )
        })
        .into_iter()
        .collect()
}

/// The requirements that are not 0, white where the hero meets them and red where it does not:
/// the level it asks, the strength, the dexterity, the charisma and the endurance, then the
/// skill at its level (`0x5C5360`).
fn requirements(item: &Item, hero: &Hero, words: &Words) -> Vec<Line> {
    let [strength, dexterity, charisma, endurance, skill, skill_level] = item.record.requirements;
    let a = hero.attributes;
    let mut lines: Vec<Line> = [
        (item.asked, f64::from(hero.level), "INVENTAR_MIN_LEVEL"),
        (u32::from(strength), f64::from(a[0]), "INVENTAR_MIN_FORCE"),
        (u32::from(dexterity), f64::from(a[2]), "INVENTAR_MIN_DEX"),
        (
            u32::from(charisma),
            f64::from(a[5]),
            "INVENTAR_MIN_CHARISMA",
        ),
        (u32::from(endurance), f64::from(a[1]), "INVENTAR_MIN_END"),
    ]
    .into_iter()
    .filter(|&(asked, ..)| asked != 0)
    .map(|(asked, has, key)| {
        let colour = if has < f64::from(asked) { RED } else { WHITE };
        Line::of(format!("{}: {asked}", words.of(key)), colour)
    })
    .collect();
    if skill != 0 && skill_level != 0 {
        let colour = if hero.skill(skill) < u32::from(skill_level) {
            RED
        } else {
            WHITE
        };
        lines.push(Line::of(
            format!(
                "{} {}: {skill_level}",
                words.of("1108"),
                words.of(&(SKILL_NAMES + u32::from(skill)).to_string())
            ),
            colour,
        ));
    }
    lines
}

/// The bonuses' effects of the kind `k`: its damage's and its resistance's (801 + k, 805 + k).
fn kind_effects(k: usize) -> [u32; 2] {
    let k = u32::try_from(k).unwrap_or(0);
    [801 + k, 805 + k]
}

/// The attributes' texts by a bonus's byte 2 (`a0` 1090, `a2` 1092, `a1` 1091, `a3` 1093, `a4`
/// 1094, `a5` 1095).
fn attribute_text(a: u32) -> Option<&'static str> {
    match a {
        1 => Some("1090"),
        2 => Some("1092"),
        3 => Some("1091"),
        4 => Some("1093"),
        5 => Some("1094"),
        6 => Some("1095"),
        _ => None,
    }
}

/// The bonuses' texts of the form `name: +v` and of the form `name: +v%` by their effects.
const PLUS: [(u32, &str); 20] = [
    (811, "1100"),
    (812, "1098"),
    (815, "1090"),
    (816, "1092"),
    (817, "1091"),
    (818, "1093"),
    (819, "1094"),
    (820, "1095"),
    (840, "1124"),
    (844, "1138"),
    (845, "1137"),
    (849, "1136"),
    (853, "1130"),
    (858, "UI_RARE_MAGIEABWEHR"),
    (859, "1132"),
    (861, "UI_RARE_STONEWALL"),
    (862, "UI_RARE_SCHOCK"),
    (863, "UI_RARE_EXORZIST"),
    (865, "1133"),
    (868, "UI_RARE_ALCHEMIE"),
];
const PER_CENT: [(u32, &str); 16] = [
    (813, "1148"),
    (814, "1149"),
    (841, "1125"),
    (842, "1127"),
    (843, "1128"),
    (846, "1238"),
    (847, "1139"),
    (848, "1140"),
    (850, "1141"),
    (851, "1142"),
    (852, "1129"),
    (856, "1143"),
    (857, "1151"),
    (860, "UI_RARE_SCHADEN"),
    (866, "1134"),
    (867, "1135"),
];

/// The texts of the creatures' classes 1 to 12 that a bonus holds against (`0x8EB79C`, the
/// records `{index, name, text}` of `CL_HERO` to `CL_ELF`).
pub(crate) const OPPONENTS: [&str; 12] = [
    "1184", "1187", "1178", "1196", "1180", "1179", "1185", "1186", "1182", "1181", "1188", "1189",
];

/// A bonus's line (`0x5C4450`): the class it holds for, in the class's colour, then in the
/// effect's colour (the kinds' for 801 to 808, gold for 840 to 868 but 854, else blue) the
/// opponent it holds against and its text by the effect; none for an effect of no text. The
/// life leech's (841) at the value that the strike takes on the game's difficulty, `leech` its
/// factor, where the original's shows its face value (#1759); none for a slot against a class of
/// opponents that counts nowhere, which the original's lists
/// (`opensacred_rules::fight::counts_against_class`, #3485).
fn bonus_line(bonus: &Bonus, leech: f32, words: &Words) -> Option<Line> {
    if !opensacred_rules::fight::counts_against_class(bonus.condition, bonus.effect) {
        return None;
    }
    let (c, e, a) = (
        u32::from(bonus.condition),
        bonus.effect & 0xFFFF,
        (bonus.effect >> 16) & 0xFF,
    );
    let v = i32::from(bonus.value);
    let attribute = attribute_text(a).map(|text| words.of(text));
    let kind = |offset: u32| usize::try_from(e - offset).unwrap_or(0).min(KINDS - 1);
    let body = match e {
        0..200 | 1000.. => format!("{}: {v:+}", (words.art)(e)?),
        600..=798 => format!("{}: {v:+}", words.of(&(e + 8800).to_string())),
        801..=804 if c & 0x8000 == 0 => {
            let (sign, name) = attribute.as_deref().map_or(("", ""), |name| ("%", name));
            format!(
                "{} {}: {v:+}{sign} {name}",
                words.of("1154"),
                words.of(KIND_TEXTS[kind(801)])
            )
        }
        801..=804 => {
            // Unscaled 801–804 adds flat resistance, not a percentage (`fight::combat`,
            // `fight::items`; docs/decisions/interface.md, "Bonus lines of what the code applies").
            let (sign, name) = attribute.as_deref().map_or(("", ""), |name| ("%", name));
            format!(
                "{}: {v:+}{sign} {name}",
                words.of(RESISTANCE_KEYS[kind(801)])
            )
        }
        805..=808 if c & 0x8000 != 0 => {
            format!("{}: {v:+}%", words.of(RESISTANCE_KEYS[kind(805)]))
        }
        805..=808 => {
            let of = if c & 0x4000 != 0 {
                "1087"
            } else if c & 0x2000 != 0 {
                "1088"
            } else {
                "1076"
            };
            format!(
                "{} {}: {v:+}%",
                words.of(KIND_TEXTS[kind(805)]),
                words.of(of)
            )
        }
        809 | 810 => {
            let (space, name) = attribute.as_deref().map_or(("", ""), |name| (" ", name));
            format!(
                "+{v}% {space}{name} {} {}",
                words.of("1110"),
                words.of(if e == 809 { "1074" } else { "1075" })
            )
        }
        864 => format!("{} ", words.of("1144")),
        841 => {
            // To a tenth, the float factors' last bits aside.
            let taken = (f64::from(v) * f64::from(leech) * 10.0).round() / 10.0;
            let shown = if taken.fract() == 0.0 {
                format!("{taken:+}")
            } else {
                format!("{taken:+.1}")
            };
            format!("{}: {shown}%", words.of("1125"))
        }
        // The trap of the flyers: the chance that a swooping flyer's pass at the bearer cages it,
        // of the faces of the roll's 101 below the value, where the original's line shows the value
        // as a per cent (#3597).
        opensacred_rules::fight::CAGING => format!(
            "{}: {}",
            words.of("1150"),
            super::set::share(opensacred_rules::fight::caging_chance(f32::from(
                bonus.value
            )))
        ),
        _ => {
            if let Some((_, text)) = PLUS.iter().find(|&&(effect, _)| effect == e) {
                format!("{}: {v:+}", words.of(text))
            } else if let Some((_, text)) = PER_CENT.iter().find(|&&(effect, _)| effect == e) {
                format!("{}: {v:+}%", words.of(text))
            } else {
                return None;
            }
        }
    };
    let colour = match e {
        801..=808 => KIND_COLOURS[usize::try_from((e - 801) % 4).unwrap_or(0)],
        840..=868 if e != 854 => GOLD,
        _ => BLUE,
    };
    let mut pieces = Vec::new();
    match (c >> 8) & 0xF {
        0 => {}
        15 => pieces.push(Piece::Text(format!("{} ", words.of("1183")), WHITE)),
        class => pieces.push(Piece::Text(
            format!("{} ", words.of(&class.to_string())),
            crate::game::class_colour(class),
        )),
    }
    // The opponent by the condition's low byte: a class of creatures of the table at `0x8EB79C`
    // (`0x43D0E0`), but 0, `CL_ALLENEMY` and the classes of no text; else the ranged ones and
    // the riders.
    let opponent = match c & 0xFF {
        0x80 => Some("RES_GEG_FERNK"),
        0x81 => Some("RES_GEG_REITER"),
        low => usize::try_from(low)
            .ok()
            .and_then(|low| low.checked_sub(1))
            .and_then(|k| OPPONENTS.get(k))
            .copied(),
    };
    if let Some(key) = opponent {
        pieces.push(Piece::Text(
            format!("{} {} ", words.of("1161"), words.of(key)),
            colour,
        ));
    }
    pieces.push(Piece::Text(body, colour));
    Some(Line(pieces))
}

/// The hint of the item's use, grey (the flag 8): a potion's effect and the right button's line
/// (1012), a rune's (1010) but of the bit 6, a book's (1011), a bridle's.
fn hint(item: &Item, words: &Words) -> Vec<Line> {
    let grey = |text: String| Line::of(text, GREY);
    match item.category {
        POTION => {
            let effect = match (item.drink, potion_key(item.item)) {
                (Some(Drink::Heals(share)), _) => {
                    Some(format!("{}: {share}%", words.of("POTION_GENERIC_RED_USE")))
                }
                // A yellow potion's hint by what its cocktail fills (`combos::refilled`), the
                // large one's where it fills every combo, where the original names its size's,
                // a quarter or a part for the small and the medium ones, though every cocktail
                // of the balance fills them all (docs/decisions/interface.md, "Yellow potions'
                // hint by their fill").
                (Some(Drink::Refills(factor)), _) => Some(words.of(if factor >= 1.0 {
                    "POTION_L_YELLOW_USE"
                } else {
                    "POTION_M_YELLOW_USE"
                })),
                (_, Some(key)) => Some(words.of(&key)),
                (_, None) => None,
            };
            effect
                .into_iter()
                .chain([words.of("1012")])
                .map(grey)
                .collect()
        }
        RUNE if item.record.word & NO_CLASS == 0 => vec![grey(words.of("1010"))],
        BOOK => vec![grey(words.of("1011"))],
        BRIDLE => vec![grey(words.of("UI_HORSE_BRIDDLE_USE"))],
        _ => Vec::new(),
    }
}

/// The text's name of the effect of a potion of the type `item` that does not heal
/// (`POTION_<size>_<colour>_USE`, `0x43F860`), none for one of none.
fn potion_key(item: u32) -> Option<String> {
    let (size, colour) = match item {
        5137 => ("L", "BLACK"),
        5142 => ("M", "BLACK"),
        5168 => ("S", "BLACK"),
        5138 => ("L", "BLUE"),
        5143 => ("M", "BLUE"),
        5169 => ("S", "BLUE"),
        5139 => ("L", "GREEN"),
        5144 => ("M", "GREEN"),
        5170 => ("S", "GREEN"),
        5141 => ("L", "YELLOW"),
        5146 => ("M", "YELLOW"),
        5172 => ("S", "YELLOW"),
        _ => return None,
    };
    Some(format!("POTION_{size}_{colour}_USE"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The texts by their names, as themselves in brackets.
    fn words() -> Words<'static> {
        Words {
            text: &|name| Some(format!("<{name}>")),
            art: &|id| Some(format!("<art {id}>")),
        }
    }

    fn texts(line: &Line) -> String {
        line.0
            .iter()
            .map(|piece| match piece {
                Piece::Text(text, _) => text.clone(),
                Piece::Image(index, _) => format!("[{index}]"),
            })
            .collect()
    }

    #[test]
    fn a_two_handed_weapon_and_a_fist_weapon_say_so() {
        let weapon = |item, kind, parent| Item {
            item,
            name: "Weapon",
            category: WEAPON,
            record: Record {
                word: CLASSES,
                kind,
                parent,
                ..Record::default()
            },
            price: 0,
            buying: false,
            quality: 0,
            values: ItemValues::default(),
            level: 0,
            asked: 0,
            drink: None,
            sockets: (0, 0),
            takers: None,
            set: None,
        };
        let two_handed = |item, kind, parent| {
            name_lines(&weapon(item, kind, parent), &words())
                .iter()
                .any(|line| texts(line) == "<EWX_TWOHANDED>")
        };
        // A sword's kind is held in one hand, a staff's in both, and the fist weapons 4067 to
        // 4072 in both whatever their kind, a derived one by its record's parent.
        assert!(!two_handed(4000, 0, 0));
        assert!(two_handed(4000, 2, 0));
        assert!(two_handed(4067, 0, 0));
        assert!(two_handed(4072, 0, 0));
        assert!(!two_handed(4073, 0, 0));
        assert!(two_handed(2885, 0, 4067));
        assert!(!two_handed(2804, 0, 1210));
        // A musket in both hands, a pistol in one.
        assert!(two_handed(1853, 14, 0));
        assert!(!two_handed(1855, 13, 0));
    }

    #[test]
    fn a_bonus_names_the_class_of_its_opponents() {
        let line = |condition: u16| {
            let bonus = Bonus {
                condition,
                effect: 805,
                value: 80,
            };
            bonus_line(&bonus, 1.0, &words()).map(|line| texts(&line))
        };
        // The sword 1712's against the monsters (seen 2026-11-01, #1708).
        assert_eq!(
            line(2).as_deref(),
            Some("<1161> <1187> <1078> <1076>: +80%")
        );
        assert_eq!(
            line(12).as_deref(),
            Some("<1161> <1189> <1078> <1076>: +80%")
        );
        // No class, `CL_ALLENEMY` and the classes of no text name none.
        for condition in [0, 13, 14, 15] {
            assert_eq!(line(condition).as_deref(), Some("<1078> <1076>: +80%"));
        }
        assert_eq!(
            line(0x80).as_deref(),
            Some("<1161> <RES_GEG_FERNK> <1078> <1076>: +80%")
        );
    }

    #[test]
    fn the_bonus_lines_tell_what_the_code_applies() {
        let ring = |bonuses: &[(u32, i16)]| {
            let mut values = ItemValues::default();
            for (slot, &(effect, value)) in bonuses.iter().enumerate() {
                values.bonuses[slot] = Bonus {
                    condition: 0,
                    effect,
                    value,
                };
            }
            Item {
                item: 7000,
                name: "Ring",
                category: RING,
                record: Record {
                    word: CLASSES,
                    ..Record::default()
                },
                price: 0,
                buying: false,
                quality: 0,
                values,
                level: 0,
                asked: 0,
                drink: None,
                sockets: (0, 0),
                takers: None,
                set: None,
            }
        };
        let shown = |item: &Item, hero: &Hero| -> Vec<String> {
            details(item, hero, &words()).iter().map(texts).collect()
        };
        // The open wounds, read on the struck creature's own items, show no line (#1759).
        assert!(shown(&ring(&[(857, 10)]), &hero(&[])).is_empty());
        // The trap of the flyers, the chance of 20 faces of 101 that a swooping flyer's pass is
        // caged (#3597).
        assert_eq!(shown(&ring(&[(855, 20)]), &hero(&[])), ["<1150>: +19.8%"]);
        // The alchemy alone, unmarked, none; beside a marked effect, or on a marked hero, its own.
        assert!(shown(&ring(&[(868, 5)]), &hero(&[])).is_empty());
        assert_eq!(
            shown(&ring(&[(868, 5), (843, 4)]), &hero(&[])),
            ["<UI_RARE_ALCHEMIE>: +5", "<1128>: +4%"]
        );
        let marked = Hero {
            marked: true,
            ..hero(&[])
        };
        assert_eq!(
            shown(&ring(&[(868, 5)]), &marked),
            ["<UI_RARE_ALCHEMIE>: +5"]
        );
        // The leech at the strike's value on silver, 0.8 of its face.
        let silver = Hero {
            leech: 0.8,
            ..hero(&[])
        };
        assert_eq!(shown(&ring(&[(841, 10)]), &silver), ["<1125>: +8%"]);
        assert_eq!(shown(&ring(&[(841, 5)]), &silver), ["<1125>: +4%"]);
        let gold = Hero {
            leech: 0.7,
            ..hero(&[])
        };
        assert_eq!(shown(&ring(&[(841, 5)]), &gold), ["<1125>: +3.5%"]);
        // Unscaled 801–804 with `0x8000` adds flat resistance (no `%`), while attribute-scaled
        // adds a percentage of that attribute.
        let mut flat_res = ring(&[]);
        flat_res.values.bonuses[0] = Bonus {
            condition: 0x8000,
            effect: 801,
            value: 12,
        };
        flat_res.values.bonuses[1] = Bonus {
            condition: 0x8000,
            effect: 801 | (1 << 16),
            value: 12,
        };
        assert_eq!(
            shown(&flat_res, &hero(&[])),
            [
                "<INVENTAR_RES_PHYSICAL>: +12 ",
                "<INVENTAR_RES_PHYSICAL>: +12% <1090>"
            ]
        );
    }

    fn hero(skills: &[(u8, u32)]) -> Hero<'_> {
        Hero {
            creature: 1,
            level: 1,
            attributes: [10.0, 10.0, 10.0, 10.0, 10.0, 15.0],
            skills,
            multipliers: [1.0; KINDS],
            resistance_factors: [1.0; KINDS],
            marked: false,
            leech: 1.0,
        }
    }

    #[test]
    fn the_expected_protection_takes_the_heros_resistance_factors() {
        let item = Item {
            item: 4000,
            name: "Helmet",
            category: 17,
            record: Record::default(),
            price: 0,
            buying: false,
            quality: 0,
            values: ItemValues {
                resistance: [27.0, 0.0, 18.0, 0.0],
                ..ItemValues::default()
            },
            level: 20,
            asked: 14,
            drink: None,
            sockets: (0, 0),
            takers: None,
            set: None,
        };
        // The Seraphim's factors at her start, as the original's `stats` shows them: 32 and 21
        // where the original's tooltip shows 53 (seen 2026-11-01, #1706).
        let hero = Hero {
            resistance_factors: [1.202_701_4, 1.202_701_4, 1.177_363_8, 1.218_293_9],
            ..hero(&[])
        };
        let shown: Vec<String> = lines(&item, Some(&hero), &words(), GRID_ASK)
            .iter()
            .map(texts)
            .collect();
        assert!(
            shown.contains(&"[205][207]<1177>: 53".to_owned()),
            "{shown:?}"
        );
    }

    #[test]
    fn a_potion_shows_its_name_price_effect_and_use() {
        let item = Item {
            item: 5171,
            name: "Potion",
            category: POTION,
            record: Record {
                word: CLASSES,
                price: 400,
                ..Record::default()
            },
            price: 400,
            buying: false,
            quality: 0,
            values: ItemValues::default(),
            level: 0,
            asked: 0,
            drink: Some(Drink::Heals(100)),
            sockets: (0, 0),
            takers: None,
            set: None,
        };
        let lines: Vec<String> = lines(&item, Some(&hero(&[])), &words(), GRID_ASK)
            .iter()
            .map(texts)
            .collect();
        assert_eq!(
            lines,
            [
                "Potion",
                "<1055>: 125",
                "<POTION_GENERIC_RED_USE>: 100%",
                "<1012>"
            ]
        );
    }

    #[test]
    fn a_yellow_potions_hint_tells_what_its_cocktail_fills() {
        let potion = |item, drink| Item {
            item,
            name: "Potion",
            category: POTION,
            record: Record {
                word: CLASSES,
                ..Record::default()
            },
            price: 0,
            buying: false,
            quality: 0,
            values: ItemValues::default(),
            level: 0,
            asked: 0,
            drink,
            sockets: (0, 0),
            takers: None,
            set: None,
        };
        let hint = |item: &Item| texts(&hint(item, &words())[0]);
        // The small one's cocktail of the balance fills every combo, as the large one's does
        // (#1740): the large one's hint, where the original names a quarter.
        let rules = opensacred_rules::potions::Potions::default();
        for small_to_large in [5172, 5146, 5141] {
            let drink = rules.drink(small_to_large);
            assert!(matches!(drink, Some(Drink::Refills(_))), "{drink:?}");
            assert_eq!(
                hint(&potion(small_to_large, drink)),
                "<POTION_L_YELLOW_USE>"
            );
        }
        // A cocktail short of a combo's time would fill a part of it.
        assert_eq!(
            hint(&potion(5172, Some(Drink::Refills(0.5)))),
            "<POTION_M_YELLOW_USE>"
        );
    }

    #[test]
    fn gloves_of_another_class_show_their_class_refusal_protection_slowing_and_bonus() {
        let mut values = ItemValues {
            resistance: [3.0, 2.0, 0.0, 0.0],
            scale: 15,
            ..ItemValues::default()
        };
        values.bonuses[0] = Bonus {
            condition: 0,
            effect: 816,
            value: 3,
        };
        let item = Item {
            item: 1221,
            name: "Gauntlets",
            category: 24,
            record: Record {
                word: 1 << 23,
                ..Record::default()
            },
            price: 0,
            buying: false,
            quality: 0,
            values,
            level: 3,
            asked: 1,
            drink: None,
            sockets: (0, 0),
            takers: None,
            set: None,
        };
        let lines = lines(&item, Some(&hero(&[])), &words(), GRID_ASK);
        let shown: Vec<String> = lines.iter().map(texts).collect();
        assert_eq!(
            shown,
            [
                "[414] Gauntlets",
                "<9>",
                "<UI_ITEM_CANTUSE>",
                "[205][206]<1177>: 5",
                "<1168>: -  4.58%",
                "<1070>: 3",
                "<INVENTAR_MIN_LEVEL>: 1",
                "<1195>: [209]3[210]2 [5]",
                "<1092>: +3",
            ]
        );
        // The Daemon's orange, the refusal's red (#1740), the bonus's blue.
        assert_eq!(lines[1].0[0], Piece::Text("<9>".into(), 0xFFFF_6C00));
        assert_eq!(lines[2], Line::of("<UI_ITEM_CANTUSE>", RED));
        assert!(matches!(lines[8].0[0], Piece::Text(_, BLUE)));
    }

    #[test]
    fn a_weapons_kind_lines_take_their_bonuses_and_the_level_turns_red() {
        let mut values = ItemValues {
            damage: [[21.0, 23.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            attack: 5.0,
            defence: 2.0,
            family: 1,
            ..ItemValues::default()
        };
        values.bonuses[0] = Bonus {
            condition: 0,
            effect: 811,
            value: 14,
        };
        values.bonuses[1] = Bonus {
            condition: 0,
            effect: 801,
            value: 4,
        };
        let item = Item {
            item: 7901,
            name: "Blade",
            category: WEAPON,
            record: Record {
                word: CLASSES,
                kind: 1,
                price: 1120,
                ..Record::default()
            },
            price: 1120,
            buying: false,
            quality: 0,
            values,
            level: 1,
            asked: 2,
            drink: None,
            sockets: (0, 0),
            takers: None,
            set: None,
        };
        let shown: Vec<String> = lines(&item, Some(&hero(&[])), &words(), GRID_ASK)
            .iter()
            .map(texts)
            .collect();
        assert_eq!(
            shown,
            [
                "[414] Blade",
                "<9403>",
                "<1055>: 200",
                "[205]<1176>: 21-23",
                "<1070>: 1",
                "<1074>: 5",
                "<1075>: 2",
                "<1078>: 21-23",
                "<1154> <1078>: +4 ",
                "<INVENTAR_MIN_LEVEL>: 2",
                "<1100>: +14",
            ]
        );
        // The smith's lines of what waits (`0x11`): no name's lines, no price, no damage's line.
        let waiting: Vec<String> = lines(&item, Some(&hero(&[])), &words(), WAITING_ASK)
            .iter()
            .map(texts)
            .collect();
        assert_eq!(waiting, shown[4..]);
    }

    #[test]
    fn a_potion_shows_its_price_whatever_is_asked() {
        let item = Item {
            item: 5171,
            name: "Potion",
            category: POTION,
            record: Record {
                word: CLASSES,
                ..Record::default()
            },
            price: 400,
            buying: false,
            quality: 0,
            values: ItemValues::default(),
            level: 0,
            asked: 0,
            drink: None,
            sockets: (0, 0),
            takers: None,
            set: None,
        };
        let shown: Vec<String> = lines(&item, Some(&hero(&[])), &words(), WAITING_ASK)
            .iter()
            .map(texts)
            .collect();
        assert_eq!(shown, ["<1055>: 125"]);
    }

    #[test]
    fn a_socketed_items_name_counts_its_sockets_and_a_sockets_item_shows_its_bonuses() {
        let item = |name, category, word, sockets| Item {
            item: 1712,
            name,
            category,
            record: Record {
                word,
                ..Record::default()
            },
            price: 0,
            buying: false,
            quality: 0,
            values: ItemValues::default(),
            level: 0,
            asked: 0,
            drink: None,
            sockets,
            set: None,
            takers: None,
        };
        let name = |item: &Item| texts(&name_lines(item, &words())[0]);
        assert_eq!(
            name(&item("Dagger", WEAPON, CLASSES, (1, 2))),
            "[414] Dagger (1/2)"
        );
        assert_eq!(
            name(&item("Ring", RING, CLASSES, (0, 1))),
            "[414]Ring (0/1)"
        );
        assert_eq!(
            name(&item("Dagger", WEAPON, CLASSES, (0, 0))),
            "[414] Dagger"
        );
        // A socket's item of no class's bit, which every class may use: what is left of its
        // bonuses, with no refusal (#1740), where the original refuses it.
        let mut socket = item("Upgrade", 26, 0, (0, 0));
        socket.values.bonuses[2] = Bonus {
            condition: 0,
            effect: 811,
            value: 7,
        };
        let shown: Vec<String> = socket_lines(&socket, &hero(&[]), &words())
            .iter()
            .map(texts)
            .collect();
        assert_eq!(shown, ["<1100>: +7"]);
    }

    #[test]
    fn a_sets_piece_shows_its_name_in_green_and_its_sets_name_after_it() {
        let item = Item {
            item: 1221,
            name: "Gauntlets",
            category: 24,
            record: Record {
                word: CLASSES,
                ..Record::default()
            },
            price: 0,
            buying: false,
            quality: 15,
            values: ItemValues::default(),
            level: 0,
            asked: 0,
            drink: None,
            sockets: (0, 0),
            takers: None,
            set: Some("The Set".into()),
        };
        let lines = lines(&item, Some(&hero(&[])), &words(), GRID_ASK);
        // The set's green before the quality's bronze, the set's name after the name.
        assert_eq!(lines[0].0[1], Piece::Text(" Gauntlets".into(), SET_PIECE));
        assert_eq!(lines[1], Line::of("The Set", SET_NAME));
    }

    #[test]
    fn a_rune_takes_its_class_colour_and_the_refusal_follows_the_slots() {
        assert_eq!(class_colour(1 << 2), 0xFF6C_4CE5);
        assert_eq!(single_class(1 << 2), Some(3));
        assert_eq!(single_class(0b11), None);
        let asks = |classes, kind| Asks {
            classes,
            kind,
            ..Asks::default()
        };
        // One other class's item is refused too, as the slots refuse the Daemon's gloves to the
        // Seraphim (#1740), and one of no class's bit, which every class may use, is not.
        assert!(refused(&asks(1 << 23, 0), 1) && refused(&asks(0b10, 0), 9));
        assert!(refused(&asks(0b110, 0), 1) && !refused(&asks(0b11, 0), 1));
        assert!(!refused(&asks(0, 0), 1) && refused(&asks(NO_CLASS | CLASSES, 0), 1));
        // A weapon's kind that the class may not hold: the Daemon's bow.
        assert!(refused(&asks(CLASSES, 7), 9) && !refused(&asks(CLASSES, 7), 1));
        assert_eq!(difficulty_step(3 << 24), 2);
    }
}
