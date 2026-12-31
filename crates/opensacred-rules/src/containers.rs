//! What a container gives as it opens (#1381; docs/re/containers.md, "The contents"): the
//! scripts' `FillChest` (78, `0x4A02A0`), which its `Take:` function runs as it opens. With a
//! value, 16 cases in 101 give nothing (a grave or a shrine raises a ghost or a noble instead);
//! else a run of random items of about the hero's level, each in 19 of 101 rolls and each taking
//! its price off the value, and then a pile of gold by the hero's level held to its sector's; or
//! the books, or the type it names, or its count of random items (#1412). Each item is made at the
//! level and of the quality key that the item maker of the contents gives it (`0x5D57C0`, #2858):
//! the hero's level or a little above, held at most at the container's sector's lowest, and a key
//! that the survival counter and the opener's luck raise.

use crate::drops::{self, Catalogue, Hero, Kind, Wanted, between};
use crate::fight;
use crate::spawning::{Dice, SpawnValues};

/// Default `BalanceSpawnItem` (107, `0x4614CB`, updated at runtime by `0x475EBE`; the
/// interpreter's `+0x7684` to `+0x76A0`): the share in 101 that gives nothing, the share below
/// which the run makes no more items, the gold's per cent of the value, the share that raises an
/// item's level, and the shares of the weapons, the armour, the runes and the jewels.
pub const DEFAULT_SPAWN_ITEM: [i64; 8] = [25, 45, 30, 10, 50, 50, 50, 50];

/// The categories of the run's armour and jewels (`0x4A08D7`…, `0x4A0945`…), and the weapons'
/// and the runes'.
const ARMOUR: [u8; 10] = [6, 13, 17, 18, 19, 21, 22, 23, 24, 25];
const JEWELS: [u8; 9] = [7, 8, 9, 15, 16, 20, 29, 30, 31];
const WEAPONS: u8 = 5;
const RUNES: u8 = 28;
/// The quality that the run asks of its types (`0x4A0AAC`).
const RUN_QUALITY: i64 = 14;
/// The containers that raise a creature where the value gives nothing: the shrines and the
/// graves (the table `0x4A158C`).
const RAISING: [u32; 9] = [5214, 5215, 5216, 5217, 5219, 5223, 5224, 5225, 5226];
/// The creatures they raise: the ghost, and the nobles (`0x4A0786`…).
const GHOST: u32 = 46;
const NOBLE: [u32; 2] = [597, 598];
/// The icons, the potion that stands in for one, and the instruments (`0x4A0B35`, `0x4A04A0`…).
const ICONS: [u32; 6] = [5101, 5102, 5103, 5104, 5105, 5106];
const ICON_POTION: u32 = 5171;
const INSTRUMENTS: [u32; 5] = [5108, 5109, 5110, 5111, 5112];
/// The piles of gold by the value (`0x4A0CE5`).
const PILES: [u32; 4] = [5132, 5133, 5134, 5135];
/// The books' types (`0x4A0F86`…).
const BOOKS: i64 = 4100;
const BOOK_SPAN: i64 = 202;
const SCROLLS: i64 = 4613;
const SCROLL_SPAN: i64 = 26;
const GAMEBOXES: i64 = 5150;
const GAMEBOX_SPAN: i64 = 10;

/// A `FillChest`'s operands: the value (`0x53`), a type (`0x02`), a count of books (`0x86`), a
/// count of random items (`0x57`), whether it names its container (`0x01`), and whether it gives
/// its run's items the item maker's key 15 (`0x9E`, [`drops::UNIQUE_KEY`]), which no record of the
/// trees does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fill {
    pub value: Option<i32>,
    pub item: Option<u32>,
    pub books: u32,
    pub randoms: u32,
    pub named: bool,
    pub forced: bool,
}

/// What a container gives: an item of a type made at a level by the item maker's key
/// ([`drops::contained`]), gold of a pile and an amount, or a creature raised.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Content {
    Item { item: u32, level: u32, key: u8 },
    Gold { pile: u32, amount: u32 },
    Creature(u32),
}

/// Who opens the container and what it is: the hero; the level for the gold, the hero's held to
/// its sector's highest ([`fight::Rules::gold_level`]); the levels of the container's sector, none
/// for a sector without them, and the rules that raise them by the difficulty
/// ([`fight::Rules::contained_level`]); the opener's bonus of the survival counter and the luck
/// ([`drops::Rules::opener_bonus`]); the drops' rules; the live `BalanceSpawnItem` weights
/// ([`DEFAULT_SPAWN_ITEM`]); whether the container raises a creature, whether an icon lies in the
/// world, and the count of the class's runes given (`drops::Rules::rune_range`).
pub struct Opening<'a> {
    pub hero: &'a Hero,
    pub gold_level: u32,
    pub sector: Option<&'a SpawnValues>,
    pub levels: &'a fight::Rules,
    pub bonus: Option<u32>,
    pub rules: &'a drops::Rules,
    pub spawn_item: [i64; 8],
    pub raises: bool,
    pub icon_in_world: bool,
    pub given: &'a mut u32,
}

impl Opening<'_> {
    /// Whether the container of the type `kind` raises a creature where its value gives nothing.
    pub fn raising(kind: u32) -> bool {
        RAISING.contains(&kind)
    }

    /// The item of type `item` as the item maker of the contents makes it (`0x5D57C0`): at the
    /// level that it rolls about the hero's ([`fight::Rules::contained_level`]), by the key `key`
    /// or, where none is given, the key that it rolls ([`drops::Rules::contained_key`]); a pile
    /// of gold as its record holds it, its price its amount.
    fn made(
        &self,
        item: u32,
        key: Option<u8>,
        price: &impl Fn(u32) -> i64,
        dice: &mut impl Dice,
    ) -> Content {
        if drops::GOLD.contains(&item) {
            return Content::Gold {
                pile: item,
                amount: u32::try_from(price(item)).unwrap_or(0),
            };
        }
        let level = self
            .levels
            .contained_level(self.hero.level, self.sector, dice);
        let key = key.unwrap_or_else(|| self.rules.contained_key(self.bonus, dice));
        Content::Item { item, level, key }
    }
}

/// The seed of a container's rolls (`0x4A0705`): the sum of the hero's type, its id and its
/// experience, and the container's point and id, so that a container gives a hero the same until
/// its experience changes.
pub fn seed(hero: (u32, u32, u64), container: (i32, i32, u32)) -> u64 {
    let (kind, id, experience) = hero;
    let (x, y, object) = container;
    let sum = i64::from(kind)
        + i64::from(id)
        + i64::try_from(experience).unwrap_or(i64::MAX)
        + i64::from(x)
        + i64::from(y)
        + i64::from(object);
    u64::from_ne_bytes(sum.to_ne_bytes())
}

/// What one `FillChest` of `fill` puts in its container (`0x4A02A0`), in order, using `global`
/// for the pre-seed `0x02` rune check (`0x4A03AF`–`0x4A05E0`) and chest-seeded `rolls` for
/// everything after `0x4A0705`: a value `v + R(0, ⌊v/10⌋ + 1)`, or without a value, books or type
/// the hero's level times 800; for a value above 0, nothing in `opening.spawn_item[0] + 1` cases of
/// 101 (a creature raised by a raising container), else the run of items (each made via `make`
/// with `rolls` and deducting its made `+0x08` worth from `value`, `0x4A08BE`) and its gold; then
/// the books; then the resolved `0x02` type, where there is no value and it names no container;
/// then the random items ([`random_items`]). Each item is the item maker's ([`Opening::made`]):
/// the run's of the key 15 where the fill gives it, the others' of a key rolled.
pub fn fill<T, R: Dice>(
    fill: &Fill,
    opening: &mut Opening<'_>,
    catalogue: &Catalogue,
    (rolls, global): (&mut R, &mut impl Dice),
    gold_price: impl Fn(u32) -> i64,
    mut make: impl FnMut(Content, &mut R) -> Option<(T, i64)>,
) -> Vec<T> {
    // `0x4A03AF`–`0x4A05E0` runs during tag `0x02` operand parsing before container lookup and
    // before `0x4A0705` seeds `srand`, using global `rand()` even when `0x01` or `0x53` is also
    // present (initializing `given` if 0 or > 10,000 and advancing global `rand()`).
    let resolved_item = fill
        .item
        .map(|item| replaced_rune(item, opening, catalogue, global));
    let mut made = Vec::new();
    let hero = opening.hero;
    let mut value = match fill.value {
        Some(v) => i64::from(v) + between(0, i64::from(v) / 10 + 1, rolls),
        None if fill.books == 0 && fill.item.is_none() => i64::from(hero.level) * 800,
        None => 0,
    };
    if value > 0 {
        if between(0, 100, rolls) <= opening.spawn_item[0] {
            if opening.raises
                && let Some((built, _)) = make(Content::Creature(raised(rolls)), rolls)
            {
                made.push(built);
            }
        } else {
            run(
                (&mut value, fill.forced),
                &mut made,
                opening,
                catalogue,
                (&gold_price, &mut make),
                rolls,
            );
        }
    }
    for _ in 0..fill.books {
        if let Some(book) = book(catalogue, rolls) {
            let content = opening.made(book, None, &gold_price, rolls);
            if let Some((built, _)) = make(content, rolls) {
                made.push(built);
            }
        }
    }
    if let Some(item) = resolved_item.filter(|_| !fill.named && fill.value.is_none()) {
        let content = opening.made(item, None, &gold_price, rolls);
        if let Some((built, _)) = make(content, rolls) {
            made.push(built);
        }
    }
    random_items(
        fill.randoms,
        opening,
        catalogue,
        (&gold_price, &mut make, &mut made),
        rolls,
    );
    made
}

/// The level of a random item of a `FillChest`'s `0x57` for the hero's level `level` and the roll
/// `rand()`, `roll`: `⌊rand()/32768·(L − 1) + 1⌋`, 1 to `L`.
fn random_level(level: u32, roll: u32) -> u32 {
    let share = f64::from(roll) / 32_768.0;
    let level = (share * f64::from(level.saturating_sub(1)) + 1.0).floor();
    u32::try_from(crate::fight::truncated(level)).unwrap_or(1)
}

/// The random items of a `FillChest`'s `0x57`, `count` of them (#1412; docs/re/containers.md,
/// "The contents (`FillChest`)"): each of a random category ([`drops::random_category`],
/// `0x43B090(0)`), its type chosen at the level `⌊rand()/32768·(L − 1) + 1⌋` of the hero's level
/// `L` for the hero's class (`0x5C7FA0` with the hero's luck, type, run quality 14, and not
/// loose), and made by the item maker ([`Opening::made`]); none of no category or of no type.
fn random_items<T, R: Dice>(
    count: u32,
    opening: &Opening<'_>,
    catalogue: &Catalogue,
    (gold_price, make, made): (
        &impl Fn(u32) -> i64,
        &mut impl FnMut(Content, &mut R) -> Option<(T, i64)>,
        &mut Vec<T>,
    ),
    dice: &mut R,
) {
    let hero = opening.hero;
    for _ in 0..count {
        let category = drops::random_category(dice);
        let level = random_level(hero.level, dice.below(32_768));
        if category == 0 {
            continue;
        }
        let wanted = Wanted {
            category,
            level,
            class: hero.creature,
            loose: false,
            quality: RUN_QUALITY,
            kind: None,
        };
        if let Some(item) = catalogue.choose(wanted, hero, dice) {
            let content = opening.made(item, None, gold_price, dice);
            if let Some((built, _)) = make(content, dice) {
                made.push(built);
            }
        }
    }
}

/// The creature that a raising container raises (`0x4A0786`): the ghost in 2 cases of 3, else a
/// noble, the man in 2 of 3.
fn raised(dice: &mut impl Dice) -> u32 {
    if dice.below(3) != 0 {
        GHOST
    } else if dice.below(3) != 0 {
        NOBLE[0]
    } else {
        NOBLE[1]
    }
}

/// The run of items and its gold (`0x4A08BE`): while `R(0, 100)` is at least
/// `opening.spawn_item[1]`, an item of a category rolled anew until a type of it is found at the
/// hero's level, 1 or 2 above in `opening.spawn_item[3]` cases of 101, made by the item maker
/// ([`Opening::made`]), of the key 15
/// where `forced`, its made `+0x08` worth (`0x4A08BE`) off the value, the run ending without gold
/// at a value of 0 or less; at the run's end the gold. The type stays as it is chosen: the switch
/// to the hero's class's variant (`0x43CA20`) gives a hero's type, below 32, none.
fn run<T, R: Dice>(
    (value, forced): (&mut i64, bool),
    made: &mut Vec<T>,
    opening: &Opening<'_>,
    catalogue: &Catalogue,
    (gold_price, make): (
        &impl Fn(u32) -> i64,
        &mut impl FnMut(Content, &mut R) -> Option<(T, i64)>,
    ),
    dice: &mut R,
) {
    let hero = opening.hero;
    let key = forced.then_some(drops::UNIQUE_KEY);
    // `0x4A061B`/`0x4A08BE` initializes `[ESP + 0x13]` once before the loop and assigns it in
    // `WEAPONS` and `ARMOUR` alone, carrying its value over into `RUNES` and `JEWELS`.
    let mut loose = false;
    let spawn = opening.spawn_item;
    while between(0, 100, dice) >= spawn[1] {
        let item = loop {
            let category = loop {
                if between(0, 100, dice) < spawn[4] {
                    loose = dice.below(3) != 0;
                    break WEAPONS;
                }
                if between(0, 100, dice) < spawn[5] {
                    let category = ARMOUR[pick(ARMOUR.len(), dice)];
                    loose = dice.below(3) != 0;
                    break category;
                }
                if between(0, 100, dice) < spawn[6] {
                    break RUNES;
                }
                if between(0, 100, dice) < spawn[7] {
                    break JEWELS[pick(JEWELS.len(), dice)];
                }
            };
            let level = if between(0, 100, dice) < spawn[3] {
                hero.level + dice.below(2) + 1
            } else {
                hero.level
            };
            let wanted = Wanted {
                category,
                level,
                class: 0,
                loose,
                quality: RUN_QUALITY,
                kind: None,
            };
            if let Some(item) = catalogue.choose(wanted, hero, dice) {
                break item;
            }
        };
        // In 2 cases of 1,001 an icon, where none lies in the world (`0x4A08BE`).
        let item = if dice.below(1001) < 2 && !opening.icon_in_world {
            ICONS[pick(ICONS.len(), dice)]
        } else {
            item
        };
        let content = opening.made(item, key, gold_price, dice);
        if let Some((built, worth)) = make(content, dice) {
            made.push(built);
            *value -= worth;
            if *value <= 0 {
                return;
            }
        }
    }
    let pile = match *value {
        v if v >= 1_000_000 => PILES[3],
        v if v >= 100_000 => PILES[2],
        v if v >= 10_000 => PILES[1],
        _ => PILES[0],
    };
    let g = opening.rules.gold_by_level(opening.gold_level);
    let amount = between(g / 2, g + g / 2, dice);
    let gold = Content::Gold {
        pile,
        amount: u32::try_from(amount.max(1)).unwrap_or(1),
    };
    if let Some((built, _)) = make(gold, dice) {
        made.push(built);
    }
}

/// A book of the container's books (`0x4A0F86`): `4100 + R(0, 202)`, in a case of 3 a scroll
/// `4613 + R(0, 26)`, in one of 91 a game box `5150 + R(0, 10)`; none of a type the catalogue
/// does not hold.
fn book(catalogue: &Catalogue, dice: &mut impl Dice) -> Option<u32> {
    let mut book = BOOKS + between(0, BOOK_SPAN, dice);
    if dice.below(3) == 0 {
        book = SCROLLS + between(0, SCROLL_SPAN, dice);
    }
    if dice.below(91) == 0 {
        book = GAMEBOXES + between(0, GAMEBOX_SPAN, dice);
    }
    u32::try_from(book)
        .ok()
        .filter(|&book| catalogue.slot(book).is_some())
}

/// The type `item` named, a rune of which a hero above level 2 may find replaced (`0x4A03AF`–
/// `0x4A05E0`): where `R(0, r) > UpgradeDrop` (`drops::Rules::chest_rune_kept`), `r =
/// 0x5595A0(1000, 1)` (`drops::Rules::quest_rune_range`), in a case of 26 an icon, or the potion
/// 5171 where one lies in the world, else an instrument.
fn replaced_rune(
    item: u32,
    opening: &mut Opening<'_>,
    catalogue: &Catalogue,
    dice: &mut impl Dice,
) -> u32 {
    if catalogue.kind(item) != Some(Kind::Rune) || opening.hero.level <= 2 {
        return item;
    }
    let range = opening.rules.quest_rune_range(opening.hero, opening.given);
    if opening.rules.chest_rune_kept(range, dice) {
        return item;
    }
    if dice.below(26) == 0 {
        if opening.icon_in_world {
            ICON_POTION
        } else {
            ICONS[pick(ICONS.len(), dice)]
        }
    } else {
        INSTRUMENTS[pick(INSTRUMENTS.len(), dice)]
    }
}

/// An index below `len` at random.
fn pick(len: usize, dice: &mut impl Dice) -> usize {
    let len = u32::try_from(len).unwrap_or(1);
    usize::try_from(dice.below(len)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dice that give the numbers of `rolls` in turn, 0 after them (panicking if an infinite loop
    /// pulls more than 512 trailing zeros so mutation tests fail fast instead of timing out).
    struct Rolls(Vec<u32>);

    impl Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            const EXHAUSTED: u32 = 0xDEAD_BEEF;
            if self.0.is_empty() {
                self.0.push(EXHAUSTED);
                0
            } else if self.0[0] == EXHAUSTED {
                assert!(self.0.len() < 512, "Rolls exhausted in infinite loop");
                self.0.push(EXHAUSTED);
                0
            } else {
                self.0.remove(0).min(n.saturating_sub(1))
            }
        }
    }

    fn hero(level: u32) -> Hero {
        Hero {
            creature: 1,
            level,
            arts: 1,
            ..Hero::default()
        }
    }

    /// The fight's rules of bronze, whose sectors' levels the difficulty raises by nothing.
    fn levels() -> fight::Rules {
        fight::Rules::default()
    }

    /// An opening by `hero` of a container that raises a creature where `raises`, in a sector
    /// without levels, by an opener of no bonus.
    fn opening<'a>(
        hero: &'a Hero,
        (rules, levels): (&'a drops::Rules, &'a fight::Rules),
        raises: bool,
        given: &'a mut u32,
    ) -> Opening<'a> {
        Opening {
            hero,
            gold_level: hero.level,
            sector: None,
            levels,
            bonus: Some(0),
            rules,
            spawn_item: [15, 82, 20, 1, 40, 40, 1, 1],
            raises,
            icon_in_world: false,
            given,
        }
    }

    /// Helper calling [`fill`] collecting `Content` with a fixed `worth` per item.
    fn fill_plain(
        spec: &Fill,
        opening: &mut Opening<'_>,
        catalogue: &Catalogue,
        worth: impl Fn(u32) -> i64,
        rolls: &mut Rolls,
        global: &mut Rolls,
    ) -> Vec<Content> {
        fill(
            spec,
            opening,
            catalogue,
            (rolls, global),
            &worth,
            |content, _| {
                let w = match content {
                    Content::Item { item, .. } => worth(item),
                    Content::Gold { pile, .. } => worth(pile),
                    Content::Creature(_) => 0,
                };
                Some((content, w))
            },
        )
    }

    #[test]
    fn a_value_gives_gold_where_the_run_makes_no_item() {
        let (rules, levels) = (drops::Rules::default(), levels());
        let hero = hero(1);
        let mut given = 0;
        let mut opening = opening(&hero, (&rules, &levels), false, &mut given);
        // 200 plus 0; the roll 50 above 15 gives; the run's roll 10 below 82 makes no item;
        // the gold of level 1, `20 + 19.8` whole 39... at its least.
        let made = fill_plain(
            &Fill {
                value: Some(200),
                ..Fill::default()
            },
            &mut opening,
            &Catalogue::default(),
            |_| 600,
            &mut Rolls(vec![0, 50, 10, 0]),
            &mut Rolls(vec![]),
        );
        assert_eq!(made.len(), 1);
        let Content::Gold { pile, amount } = made[0] else {
            panic!("{made:?}");
        };
        assert_eq!(pile, 5132);
        // `g = gold_by_level(1) = 39`: `between(g / 2, g + g / 2, dice)` spans `19..=58`.
        let g = rules.gold_by_level(1);
        assert_eq!(amount, u32::try_from(g / 2).unwrap());

        let mut given = 0;
        let mut opening = self::opening(&hero, (&rules, &levels), false, &mut given);
        let max_gold = fill_plain(
            &Fill {
                value: Some(200),
                ..Fill::default()
            },
            &mut opening,
            &Catalogue::default(),
            |_| 600,
            &mut Rolls(vec![0, 50, 10, u32::MAX]),
            &mut Rolls(vec![]),
        );
        assert_eq!(
            max_gold,
            [Content::Gold {
                pile: 5132,
                amount: u32::try_from(g + g / 2).unwrap()
            }]
        );

        // Initial value `v + between(0, v / 10 + 1, rolls)`: for `v = 25` and max roll,
        // `25 + (25 / 10 + 1) = 28`; worth 28 stops with no gold, worth 27 continues to gold.
        let catalogue = Catalogue::any_class(&[(1712, WEAPONS)]);
        let rolls = || Rolls(vec![u32::MAX, 50, 90, 0, 0, 50, 0, 50, 0, 0, 10, 0]);
        let run_with_worth = |worth: i64| {
            let mut given = 0;
            let mut op = Opening {
                icon_in_world: true,
                ..self::opening(&hero, (&rules, &levels), false, &mut given)
            };
            fill(
                &Fill {
                    value: Some(25),
                    ..Fill::default()
                },
                &mut op,
                &catalogue,
                (&mut rolls(), &mut Rolls(vec![])),
                |_| 0,
                |content, _| Some((content, worth)),
            )
            .len()
        };
        assert_eq!(run_with_worth(28), 1);
        assert_eq!(run_with_worth(27), 2);
    }

    #[test]
    fn a_value_gives_nothing_or_a_ghost_in_16_cases_of_101() {
        let (rules, levels) = (drops::Rules::default(), levels());
        let hero = hero(1);
        let mut given = 0;
        let fill_of = |raises: bool, given: &mut u32| {
            let mut opening = opening(&hero, (&rules, &levels), raises, given);
            fill_plain(
                &Fill {
                    value: Some(200),
                    ..Fill::default()
                },
                &mut opening,
                &Catalogue::default(),
                |_| 600,
                &mut Rolls(vec![0, 15, 1]),
                &mut Rolls(vec![]),
            )
        };
        assert!(fill_of(false, &mut given).is_empty());
        assert_eq!(fill_of(true, &mut given), [Content::Creature(GHOST)]);
    }

    #[test]
    fn without_a_value_the_hero_s_level_times_800_fills_it_and_a_type_named_comes_as_it_is() {
        let (rules, levels) = (drops::Rules::default(), levels());
        let hero = hero(1);
        let mut given = 0;
        let mut opening = opening(&hero, (&rules, &levels), false, &mut given);
        // A type named and no value: the type alone, made by the item maker at the hero's level
        // and of the key 0 that its draw of no bonus passes no key for.
        let named = |item| Fill {
            item: Some(item),
            ..Fill::default()
        };
        let made = fill_plain(
            &named(2149),
            &mut opening,
            &Catalogue::default(),
            |_| 600,
            &mut Rolls(vec![9_999]),
            &mut Rolls(vec![]),
        );
        assert_eq!(
            made,
            [Content::Item {
                item: 2149,
                level: 1,
                key: 0
            }]
        );
        // A pile of gold named as its record holds it: its price its amount, no roll.
        let made = fill_plain(
            &named(5135),
            &mut opening,
            &Catalogue::default(),
            |_| 600,
            &mut Rolls(vec![]),
            &mut Rolls(vec![]),
        );
        assert_eq!(
            made,
            [Content::Gold {
                pile: 5135,
                amount: 600
            }]
        );
    }

    #[test]
    fn the_item_maker_holds_an_items_level_at_the_sectors_lowest_and_rolls_its_key() {
        let (rules, levels) = (drops::Rules::default(), levels());
        let hero = hero(30);
        let mut given = 0;
        let sector = SpawnValues {
            density: 50,
            lowest: 18,
            highest: 31,
        };
        let mut opening = Opening {
            sector: Some(&sector),
            ..opening(&hero, (&rules, &levels), false, &mut given)
        };
        // As the original's chest of `fillchest_chestR13_120` for a hero of level 30: the roll of
        // 30 to 31, held at 18; the key's draw 0, the first sum, the key 0 and so the maker's 0.
        let content = opening.made(2149, None, &|_| 600, &mut Rolls(vec![1, 0]));
        assert_eq!(
            content,
            Content::Item {
                item: 2149,
                level: 18,
                key: 0
            }
        );
        // A key given is kept, with no draw for it.
        let content = opening.made(2149, Some(15), &|_| 600, &mut Rolls(vec![0]));
        assert_eq!(
            content,
            Content::Item {
                item: 2149,
                level: 18,
                key: 15
            }
        );
        // An opener of a luck below 100 makes the key 0, with no draw.
        opening.bonus = None;
        let content = opening.made(2149, None, &|_| 600, &mut Rolls(vec![0]));
        assert!(matches!(content, Content::Item { key: 0, .. }));
    }

    #[test]
    fn the_random_items_are_chosen_and_made_by_the_item_maker() {
        let (rules, levels) = (drops::Rules::default(), levels());
        let hero = hero(1);
        let mut given = 0;
        let mut opening = opening(&hero, (&rules, &levels), false, &mut given);
        // A value of 0 fills nothing; the rolls 0 then: the weapons, the level 1, the dagger, made
        // at the hero's level of the key 0.
        let made = fill_plain(
            &Fill {
                value: Some(0),
                randoms: 2,
                ..Fill::default()
            },
            &mut opening,
            &Catalogue::any_class(&[(1712, WEAPONS)]),
            |_| 600,
            &mut Rolls(vec![]),
            &mut Rolls(vec![]),
        );
        let dagger = Content::Item {
            item: 1712,
            level: 1,
            key: 0,
        };
        assert_eq!(made, [dagger, dagger]);
    }

    #[test]
    fn run_deducts_made_worth_instead_of_static_price_and_stops_at_zero() {
        // `0x4A08BE` (#6789): subtracting made worth 200 from value 200 hits 0 and ends the run
        // without a second item or gold, whereas worth 199 continues and emits gold.
        let (rules, levels) = (drops::Rules::default(), levels());
        let hero = hero(1);
        let catalogue = Catalogue::any_class(&[(1712, WEAPONS)]);
        // Rolls: value bonus 0 (-> 200), nothing roll 50 (> 15), run roll 90 (>= 82),
        // category WEAPONS roll 0 (< 40), loose roll 0, level bump roll 50 (>= 1),
        // choose index 0, icon roll 50 (>= 2), made level/key rolls 0, 0,
        // next run roll 10 (< 82 -> exit to gold if value > 0), gold amount roll 0.
        let rolls = || Rolls(vec![0, 50, 90, 0, 0, 50, 0, 50, 0, 0, 10, 0]);

        let mut given = 0;
        let mut op = Opening {
            icon_in_world: true,
            ..opening(&hero, (&rules, &levels), false, &mut given)
        };
        let stopped = fill(
            &Fill {
                value: Some(200),
                ..Fill::default()
            },
            &mut op,
            &catalogue,
            (&mut rolls(), &mut Rolls(vec![])),
            |_| 50,
            |content, _| Some((content, 200)),
        );
        assert_eq!(stopped.len(), 1);
        assert!(matches!(stopped[0], Content::Item { item: 1712, .. }));

        let mut given = 0;
        let mut op = Opening {
            icon_in_world: true,
            ..opening(&hero, (&rules, &levels), false, &mut given)
        };
        let continued = fill(
            &Fill {
                value: Some(200),
                ..Fill::default()
            },
            &mut op,
            &catalogue,
            (&mut rolls(), &mut Rolls(vec![])),
            |_| 50,
            |content, _| Some((content, 199)),
        );
        assert_eq!(continued.len(), 2);
        assert!(matches!(continued[0], Content::Item { item: 1712, .. }));
        assert!(matches!(continued[1], Content::Gold { pile: 5132, .. }));
    }

    #[test]
    fn fillchest_rune_replacement_uses_fifth_power_inclusive_threshold_and_global_dice() {
        // `0x4A03AF`–`0x4A05E0` (#6806):
        // (1) Power x^5: creature 8 (`per_level = 1.0`), level 4, arts = 2, runes = 0 ->
        // v = 0.5, x^5 * 1000 = 31 (<= 50) vs x^4 * 1000 = 62 (> 50). Roll 60 clamps to 31
        // under x^5 (keeps rune) whereas x^4 would roll 60 > 50 (replaces rune).
        let (rules, levels) = (drops::Rules::default(), levels());
        let catalogue = Catalogue::any_class(&[(5394, RUNES)]);
        let under_runed = Hero {
            creature: 8,
            level: 4,
            arts: 2,
            runes: 0,
            ..Hero::default()
        };
        let mut given = 0;
        let mut op = opening(&under_runed, (&rules, &levels), false, &mut given);
        let kept = fill_plain(
            &Fill {
                item: Some(5394),
                ..Fill::default()
            },
            &mut op,
            &catalogue,
            |_| 0,
            &mut Rolls(vec![]),
            &mut Rolls(vec![60, 1, 0]),
        );
        assert_eq!(
            kept,
            [Content::Item {
                item: 5394,
                level: 4,
                key: 0
            }]
        );

        // (2) Threshold `<= UpgradeDrop` (50): creature 8, level 3, arts = 2 ->
        // v = 2/3, x^5 * 1000 = 131 (>= 51). Roll 50 keeps in FillChest while `rune_given`
        // (`0x45FC60`) stays strict `< 50` (false); roll 51 replaces with an instrument.
        let mid = Hero {
            creature: 8,
            level: 3,
            arts: 2,
            runes: 0,
            ..Hero::default()
        };
        assert!(!rules.rune_given(131, &mut Rolls(vec![50])));
        assert!(rules.chest_rune_kept(131, &mut Rolls(vec![50])));
        assert!(!rules.chest_rune_kept(131, &mut Rolls(vec![51])));
        assert!(rules.chest_rune_kept(0, &mut Rolls(vec![99])));

        let mut given = 0;
        let mut op = opening(&mid, (&rules, &levels), false, &mut given);
        let at_50 = fill_plain(
            &Fill {
                item: Some(5394),
                ..Fill::default()
            },
            &mut op,
            &catalogue,
            |_| 0,
            &mut Rolls(vec![]),
            &mut Rolls(vec![50, 1, 0]),
        );
        assert!(matches!(at_50[0], Content::Item { item: 5394, .. }));

        let mut given = 0;
        let mut op = opening(&mid, (&rules, &levels), false, &mut given);
        let at_51 = fill_plain(
            &Fill {
                item: Some(5394),
                ..Fill::default()
            },
            &mut op,
            &catalogue,
            |_| 0,
            &mut Rolls(vec![]),
            &mut Rolls(vec![51, 1, 2]),
        );
        assert!(matches!(at_51[0], Content::Item { item, .. } if item == INSTRUMENTS[2]));

        // Icon vs potion when below(26) == 0.
        let mut given = 0;
        let mut op = opening(&mid, (&rules, &levels), false, &mut given);
        let icon = fill_plain(
            &Fill {
                item: Some(5394),
                ..Fill::default()
            },
            &mut op,
            &catalogue,
            |_| 0,
            &mut Rolls(vec![]),
            &mut Rolls(vec![51, 0, 3]),
        );
        assert!(matches!(icon[0], Content::Item { item, .. } if item == ICONS[3]));

        let mut given = 0;
        let mut op = Opening {
            icon_in_world: true,
            ..opening(&mid, (&rules, &levels), false, &mut given)
        };
        let potion = fill_plain(
            &Fill {
                item: Some(5394),
                ..Fill::default()
            },
            &mut op,
            &catalogue,
            |_| 0,
            &mut Rolls(vec![]),
            &mut Rolls(vec![51, 0]),
        );
        assert!(matches!(potion[0], Content::Item { item, .. } if item == ICON_POTION));

        // (3) Pre-seed global dice runs even when `value` or `named` suppresses emitting `item`,
        // initializing `given` from 0 to `carried` (`arts = 2`) without touching `rolls`.
        let mut given = 0;
        let mut op = opening(&mid, (&rules, &levels), false, &mut given);
        let mut global = Rolls(vec![50]);
        let suppressed = fill_plain(
            &Fill {
                value: Some(0),
                item: Some(5394),
                ..Fill::default()
            },
            &mut op,
            &catalogue,
            |_| 0,
            &mut Rolls(vec![99]),
            &mut global,
        );
        assert!(suppressed.is_empty());
        assert_eq!(given, 2);
        assert!(global.0.is_empty());

        // Hero level <= 2 never replaces and never touches `given`.
        let low = Hero { level: 2, ..mid };
        let mut given = 0;
        let mut op = opening(&low, (&rules, &levels), false, &mut given);
        let kept_low = fill_plain(
            &Fill {
                item: Some(5394),
                ..Fill::default()
            },
            &mut op,
            &catalogue,
            |_| 0,
            &mut Rolls(vec![]),
            &mut Rolls(vec![99]),
        );
        assert!(matches!(kept_low[0], Content::Item { item: 5394, .. }));
        assert_eq!(given, 0);
    }

    #[test]
    fn a_random_items_level_is_one_to_the_heros() {
        assert_eq!(random_level(21, 0), 1);
        assert_eq!(random_level(21, 16_384), 11);
        assert_eq!(random_level(21, 32_767), 20);
        assert_eq!(random_level(1, 32_767), 1);
    }

    #[test]
    fn a_containers_seed_follows_the_heros_experience() {
        assert_eq!(seed((1, 1, 0), (10, 20, 5)), 37);
        assert_ne!(seed((1, 1, 0), (10, 20, 5)), seed((1, 1, 30), (10, 20, 5)));
    }

    #[test]
    fn the_shrines_and_the_graves_raise_where_a_value_gives_nothing() {
        assert!(Opening::raising(5216));
        assert!(!Opening::raising(5201));
    }

    #[test]
    fn default_spawn_item_matches_engine_init_and_live_weights_govern_fill() {
        assert_eq!(DEFAULT_SPAWN_ITEM, [25, 45, 30, 10, 50, 50, 50, 50]);

        let (rules, levels) = (drops::Rules::default(), levels());
        let hero = hero(10);
        let catalogue = Catalogue::any_class(&[
            (2149, WEAPONS),
            (3005, ARMOUR[0]),
            (5394, RUNES),
            (4001, JEWELS[0]),
        ]);

        // Raising `spawn_item[0]` to 25 makes roll 20 yield nothing (whereas 15 would proceed).
        let mut given = 0;
        let mut op = Opening {
            spawn_item: DEFAULT_SPAWN_ITEM,
            ..opening(&hero, (&rules, &levels), false, &mut given)
        };
        let empty = fill_plain(
            &Fill {
                value: Some(500),
                ..Fill::default()
            },
            &mut op,
            &catalogue,
            |_| 100,
            &mut Rolls(vec![0, 20]),
            &mut Rolls(vec![]),
        );
        assert!(empty.is_empty());

        // `spawn_item[1] = 101` ends the item loop immediately and falls through to gold.
        let mut given = 0;
        let mut stop_now = Opening {
            spawn_item: [0, 101, 20, 0, 50, 50, 50, 50],
            icon_in_world: true,
            ..opening(&hero, (&rules, &levels), false, &mut given)
        };
        let gold_only = fill_plain(
            &Fill {
                value: Some(500),
                ..Fill::default()
            },
            &mut stop_now,
            &catalogue,
            |_| 100,
            &mut Rolls(vec![0, 1, 100, 0]),
            &mut Rolls(vec![]),
        );
        assert_eq!(gold_only.len(), 1);
        assert!(matches!(gold_only[0], Content::Gold { .. }));

        // Each category slot `[4..=7]` (`WEAPONS`, `ARMOUR`, `RUNES`, `JEWELS`) can be enabled
        // individually via `opening.spawn_item`.
        for (weights, rolls, expected) in [
            (
                [0, 0, 20, 0, 1, 0, 0, 0],
                vec![0, 1, 0, 0, 0, 0, 0, 2, 0, 0],
                2149_u32,
            ),
            (
                [0, 0, 20, 0, 0, 1, 0, 0],
                vec![0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0],
                3005_u32,
            ),
            (
                [0, 0, 20, 0, 0, 0, 1, 0],
                vec![0, 1, 0, 0, 0, 0, 0, 0, 2, 0, 0],
                5394_u32,
            ),
            (
                [0, 0, 20, 0, 0, 0, 0, 1],
                vec![0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0],
                4001_u32,
            ),
        ] {
            let mut given = 0;
            let mut op = Opening {
                spawn_item: weights,
                icon_in_world: true,
                ..opening(&hero, (&rules, &levels), false, &mut given)
            };
            let got = fill_plain(
                &Fill {
                    value: Some(100),
                    ..Fill::default()
                },
                &mut op,
                &catalogue,
                |_| 200,
                &mut Rolls(rolls),
                &mut Rolls(vec![]),
            );
            assert!(
                matches!(got.as_slice(), [Content::Item { item, .. }] if *item == expected),
                "weights {weights:?} yielded {got:?}"
            );
        }

        // Boundary test for `spawn_item[7]` (`JEWELS`, `<` vs `<=` and `>`): with `WEAPONS = 10`
        // and `JEWELS = 20`, roll 19 (< 20) takes `JEWELS` (4001), whereas roll 20 (not < 20)
        // wraps to the next pass where roll 0 (< 10) takes `WEAPONS` (2149).
        for (jewel_roll, expected) in [(19_u32, 4001_u32), (20_u32, 2149_u32)] {
            let mut given = 0;
            let mut op = Opening {
                spawn_item: [0, 0, 20, 0, 10, 0, 0, 20],
                icon_in_world: true,
                ..opening(&hero, (&rules, &levels), false, &mut given)
            };
            let got = fill_plain(
                &Fill {
                    value: Some(100),
                    ..Fill::default()
                },
                &mut op,
                &catalogue,
                |_| 200,
                // Pass 1: value=0, empty=1, run=0, W=50, A=50, R=50, J=jewel_roll.
                // If J matches: jewel_pick=0, level_roll=0, choose=0, icon=2, made=0,0.
                // If J misses (pass 2): W=0 (<10), loose=0, level_roll=0, choose=0, icon=2, made=0,0.
                &mut Rolls(vec![0, 1, 0, 50, 50, 50, jewel_roll, 0, 0, 0, 2, 0, 0]),
                &mut Rolls(vec![]),
            );
            assert!(
                matches!(got.as_slice(), [Content::Item { item, .. }] if *item == expected),
                "jewel_roll {jewel_roll} yielded {got:?}"
            );
        }

        // Boundary test for `spawn_item[3]` (level bump `<` vs `==`, `>`, `<=`): when the bump
        // triggers, `dice.below(2)` consumes the `1` roll before `catalogue.choose` sees `0`
        // (`2149`); when it does not trigger, `catalogue.choose` sees `1` (`2150`).
        let two_weapons = Catalogue::any_class(&[(2149, WEAPONS), (2150, WEAPONS)]);
        let bump_hero = Hero { level: 1, ..hero };
        for (level_roll, expected) in [(10_u32, 2149_u32), (50_u32, 2150_u32)] {
            let mut given = 0;
            let mut bump_op = Opening {
                spawn_item: [0, 0, 20, 50, 100, 0, 0, 0],
                icon_in_world: true,
                ..opening(&bump_hero, (&rules, &levels), false, &mut given)
            };
            let got = fill_plain(
                &Fill {
                    value: Some(100),
                    ..Fill::default()
                },
                &mut bump_op,
                &two_weapons,
                |_| 200,
                &mut Rolls(vec![0, 1, 0, 0, 0, level_roll, 1, 0, 2, 0, 0]),
                &mut Rolls(vec![]),
            );
            assert!(
                matches!(got.as_slice(), [Content::Item { item, .. }] if *item == expected),
                "level_roll {level_roll} yielded {got:?}"
            );
        }
    }
}
