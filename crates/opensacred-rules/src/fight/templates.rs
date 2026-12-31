//! The templates of the items' values (docs/re/items.md): their words and their rolls
//! ([`Templates`], [`TemplateWords`]) and the raw values normalised to a budget ([`normalised`]).

use super::*;

/// The words of a template of the items' values (`wpmod.bin`, docs/re/items.md).
pub(super) type TemplateWords = [u32; 53];

/// The templates of the items' values by the item types they serve, the first in the file's
/// order for a type (`0x42CA70`), and the types' parents (`Weapon.pak +0x24`).
#[derive(Clone, Debug)]
pub struct Templates {
    pub(super) by_type: HashMap<u32, TemplateWords>,
    /// The entries of the magic bonus of each type's template (`magic::bonus`).
    pub(super) entries: HashMap<u32, Vec<[u32; 6]>>,
    pub(super) parents: HashMap<u32, u32>,
    /// The effects' records of the balance (`opensacred_data::tables::Balance::effect_norms_table`),
    /// which hold a magic
    /// bonus's value; none without the balance.
    pub(super) norms: Vec<[f32; 6]>,
    /// The types' records' words from `+4` (`Weapon.pak +0x84`), which an item that the maker
    /// leaves as it is keeps ([`Self::make_or_kept`]).
    pub(super) records: HashMap<u32, Vec<u16>>,
    /// The level's factor's ends (`SpawnWeaponMin`, `SpawnWeaponMax`), which an item's own level
    /// takes ([`own_level`]).
    pub(super) spawn: [f32; 2],
    /// `Balance.bin`'s `MinLevelFactor` (`0xAD55AC`, default `0.8`), which sets the item maker's
    /// level cap (`216 / MinLevelFactor`) and word-39 floor (`0x5D5080`).
    pub(super) min_level_factor: f32,
    /// Item slots of category 16 (books/scrolls) or 28 (runes), which `0x5D5080` step 2 leaves
    /// unchanged even when a template exists for them.
    pub(super) unmade: std::collections::HashSet<u32>,
}

impl Default for Templates {
    fn default() -> Self {
        Self {
            by_type: HashMap::new(),
            entries: HashMap::new(),
            parents: HashMap::new(),
            norms: Vec::new(),
            records: HashMap::new(),
            spawn: [25.0, 275.0],
            min_level_factor: crate::equipment::MIN_LEVEL_FACTOR,
            unmade: std::collections::HashSet::new(),
        }
    }
}

/// The constant 0.01 of the item maker and of the skills (`0x890CB0`), a single-precision float a
/// little below it.
pub(crate) const HUNDREDTH: f64 = 0.009_999_999_776_482_582;

/// A value stored as a single-precision float.
pub(super) fn single(value: f64) -> f64 {
    f64::from(stored(value))
}

/// A double stored as a float, as the x87 unit stores a result: the nearest float.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the original stores the value as a float"
)]
pub(crate) fn stored(value: f64) -> f32 {
    value as f32
}

/// A per cent `value` added to a multiplier `times` as the world's x87 unit adds it, at 53 bits
/// (#589), and stored as a float (`0x566070`, `0x5796A0`): `value` times the float 0.01
/// (`0x890CB0`) plus `times` (#593).
pub(super) fn raised(times: f32, value: f32) -> f32 {
    stored(f64::from(value) * HUNDREDTH + f64::from(times))
}

/// The whole part of a double, 0 below 0.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "an item's value, whole and positive, far below the integers' range"
)]
pub(super) fn whole_f64(value: f64) -> u32 {
    value.max(0.0).floor() as u32
}

/// A word of a template read as signed.
pub(super) fn signed(word: u32) -> i64 {
    i64::from(i32::from_ne_bytes(word.to_ne_bytes()))
}

/// The game's roll of a whole number between `least` and `most` ([`drops::between`]), as a float.
pub(super) fn roll_between(least: i64, most: i64, rng: &mut impl Dice) -> f64 {
    f64::from(u32::try_from(drops::between(least, most, rng)).unwrap_or(0))
}

impl Templates {
    /// The templates of `modifiers` and the parents of `weapons`.
    pub fn new(modifiers: &[WeaponModifier], weapons: &[Weapon]) -> Self {
        let mut by_type = HashMap::new();
        let mut entries = HashMap::new();
        for modifier in modifiers {
            let Ok(words) = TemplateWords::try_from(modifier.words.as_slice()) else {
                continue;
            };
            let count = usize::try_from(words[5]).unwrap_or(0).min(5);
            for &item in &words[..count] {
                by_type.entry(item).or_insert(words);
                entries
                    .entry(item)
                    .or_insert_with(|| modifier.entries.clone());
            }
        }
        let parents = weapons
            .iter()
            .filter(|w| w.parent != 0)
            .map(|w| (w.id, w.parent))
            .collect();
        let records = weapons.iter().map(|w| (w.id, w.words_84.clone())).collect();
        Self {
            by_type,
            entries,
            parents,
            norms: Vec::new(),
            records,
            spawn: [25.0, 275.0],
            min_level_factor: crate::equipment::MIN_LEVEL_FACTOR,
            unmade: std::collections::HashSet::new(),
        }
    }

    /// Marks item types of category 16 (books/scrolls) and 28 (runes) from `items.pak` so
    /// [`Self::make`] and [`Self::make_or_kept`] leave them unchanged (`0x5D5080` step 2).
    #[must_use]
    pub fn with_items(mut self, items: &[opensacred_data::tables::Item]) -> Self {
        self.unmade = items
            .iter()
            .filter(|item| matches!(item.words_14[6].to_le_bytes()[2], 16 | 28))
            .map(|item| item.slot)
            .collect();
        self
    }

    /// The templates with the effects' records of `balance`, which the magic bonus holds its
    /// values by (#2265), `SpawnWeaponMin`/`SpawnWeaponMax`, and `MinLevelFactor` (`0xAD55AC`).
    #[must_use]
    pub fn with_balance(mut self, balance: Option<&Balance>) -> Self {
        self.norms = balance.map_or_else(Vec::new, Balance::effect_norms_table);
        if let Some(b) = balance {
            self.spawn = [
                b.f32("SpawnWeaponMin").unwrap_or(self.spawn[0]),
                b.f32("SpawnWeaponMax").unwrap_or(self.spawn[1]),
            ];
            self.min_level_factor = b
                .f32("MinLevelFactor")
                .filter(|&v| v > 0.0)
                .unwrap_or(self.min_level_factor);
        }
        self
    }

    /// `Balance.bin`'s `MinLevelFactor` (`0xAD55AC`, default `0.8`).
    pub fn min_level_factor(&self) -> f32 {
        self.min_level_factor
    }

    /// Maximum item level in `0x5D5080` step 1 (`216 / MinLevelFactor`, 270 at default `0.8`).
    pub fn level_cap(&self) -> u32 {
        whole_f64(f64::from(216.0_f32 / self.min_level_factor)).max(1)
    }

    /// Effective item level for triples, magic bonus, and quality pass (`0x5D5080` steps 1 & 5;
    /// docs/re/items.md, "The item maker `0x5D5080`"): clamps `level` to [`Self::level_cap`], then
    /// raises any level below `word 39 * MinLevelFactor` to `word 39 / MinLevelFactor` (truncated,
    /// capped at [`Self::level_cap`]).
    pub fn effective_level(&self, item: u32, level: u32) -> u32 {
        let cap = self.level_cap();
        let clamped = level.min(cap);
        let Some(words) = self.of(item) else {
            return clamped;
        };
        if let Ok(min_level) = u32::try_from(signed(words[39])) {
            let min_f = to_f32(min_level);
            if to_f32(clamped) < min_f * self.min_level_factor {
                return whole_f64(f64::from(min_f / self.min_level_factor)).min(cap);
            }
        }
        clamped
    }

    /// The values of a unique's or a set piece's record `values` of the type `item` and its own
    /// level `own` raised to `level` on `difficulty` (`0x5C2210`, docs/re/items.md, "A pass:
    /// making the item"; #2268), with its new own level; none where the type itself has no
    /// template (no parent taken), which leaves the record as it stands.
    /// The level is held at its own at least; its damage, resistances, `A` and `D` are each
    /// rescaled by `r = (S·f·0.01)/V₀`, the template's budget at the level (its scale `S`,
    /// `f = SpawnWeaponMin + (SpawnWeaponMax − SpawnWeaponMin)·level·0.01`) over the record's own
    /// sum `V₀` (half the damage's ends and the resistances; 1 where it is 0), `⌊v·r + 0.5⌋`; what
    /// the new sum falls short of the budget by goes, rounded, to the first kind's most that has
    /// any, else to the first resistance; its own level is then worked out anew ([`own_level`])
    /// and its difficulty nibble is set (`difficulty.index() + 1`). A bonus of no effect, of an
    /// attribute's scaling or of a record's third float below `10⁻⁵` takes `⌊v·d + 0.5⌋` by the
    /// difficulty's `d` (1.0, 1.33, 1.66, 2.0, 2.33); another, by its record's third and fifth
    /// floats `f₃` and `f₅`, `min((ℓ₁ + 9)·f₃, (ℓ₁ + 9)·k·f₅)·d` of its steps
    /// `k = ⌊v/((ℓ₀ + 9)·f₅) + 0.5⌋`, at least 1, truncated, where that is more.
    pub fn raise(
        &self,
        item: u32,
        values: &ItemValues,
        (own, level, difficulty): (u32, u32, Difficulty),
    ) -> Option<(ItemValues, u32)> {
        let words = self.by_type.get(&item)?;
        let mut values = *values;
        let level = level.max(own);
        let scale = f64::from(words[6]);
        let sum = |values: &ItemValues| {
            let ends: f64 = values
                .damage
                .iter()
                .map(|[least, most]| f64::from(*least) + f64::from(*most))
                .sum();
            let resistances: f64 = values.resistance.iter().copied().map(f64::from).sum();
            (0.5 * ends, resistances)
        };
        let (half, resistances) = sum(&values);
        let before = half + resistances;
        let f = single(
            f64::from(self.spawn[0])
                + f64::from(self.spawn[1] - self.spawn[0]) * f64::from(level) * HUNDREDTH,
        );
        let budget = scale * f * HUNDREDTH;
        let r = if before > f64::from(2f32.powi(-23)) {
            budget / before
        } else {
            1.0
        };
        let rescaled = |v: f32| to_f32(whole_f64((f64::from(v) * r + 0.5).max(0.0)));
        for ends in &mut values.damage {
            *ends = ends.map(rescaled);
        }
        values.resistance = values.resistance.map(rescaled);
        values.attack = rescaled(values.attack);
        values.defence = rescaled(values.defence);
        let target = single(budget);
        let (half, resistances) = sum(&values);
        if half + resistances + 0.5 < target {
            let rest = to_f32(whole_f64(target - (half + resistances) + 0.5));
            if half != 0.0 {
                if let Some(ends) = values.damage.iter_mut().find(|ends| ends[1] != 0.0) {
                    ends[1] += rest;
                }
            } else if let Some(resistance) = values.resistance.iter_mut().find(|r| **r != 0.0) {
                *resistance += rest;
            }
        }
        values.scale = words[6];
        values.difficulty = u8::try_from(difficulty.index() + 1).unwrap_or(0);
        let raised = own_level(&values, self.spawn).max(1);
        let d = f64::from(match difficulty {
            Difficulty::Bronze => 1.0_f32,
            Difficulty::Silver => 1.33,
            Difficulty::Gold => 1.66,
            Difficulty::Platinum => 2.0,
            Difficulty::Niobium => 2.33,
        });
        let inverse = single(1.0 / d);
        for bonus in &mut values.bonuses {
            let v = f64::from(bonus.value);
            let record = crate::drops::norm(&self.norms, bonus.effect & 0xFFFF);
            let (f3, f5) = record.map_or((0.0, 0.0), |record| (record[2], record[4]));
            if bonus.effect & 0xFFFF == 0 || bonus.effect & 0xFF_0000 != 0 || f3 < 1e-5 {
                bonus.value = short((v * d + 0.5).trunc());
            } else {
                let steps = (v / ((f64::from(own) + 9.0) * f64::from(f5)) + 0.5).trunc();
                let span = f64::from(raised) + 9.0;
                let by_cap = single(span) * f64::from(f3);
                let by_steps = single(span * steps) * f64::from(f5);
                let x = by_cap.min(by_steps) / inverse;
                let new = whole_f64(x.max(1.0));
                let old = u32::from(u16::from_le_bytes(bonus.value.to_le_bytes()));
                if new > old {
                    bonus.value = short(f64::from(new));
                }
            }
        }
        Some((values, raised))
    }

    /// The effects' records of the balance's image, which the quality pass weighs the bonuses by.
    pub(crate) fn norms(&self) -> &[[f32; 6]] {
        &self.norms
    }

    /// The words 38 to 40 of the template of an item of type `item`, read as signed
    /// (docs/re/items.md, "The template"): a byte of the item's flags, 29 for "make nothing" and
    /// −1 for a type that the drops never make; the item's least level; and the least quality a
    /// drop takes the type at. The template is resolved through the maker's chain of parents
    /// (`0x5D5080`; compare [`Self::looked_up`] for `0x42CA70`'s single-parent lookup).
    pub fn limits(&self, item: u32) -> Option<[i64; 3]> {
        self.of(item)
            .map(|words| [38, 39, 40].map(|i| signed(words[i])))
    }

    /// The type that the item maker's namer takes for an item of type `item` (`0x5C3130`): its
    /// parent's while the type lies within 2000–2999 or 6500–7999, at most six times; `None`
    /// where a type of the chain has no parent.
    pub fn root(&self, item: u32) -> Option<u32> {
        let mut item = item;
        for _ in 0..6 {
            if !matches!(item, 2000..=2999 | 6500..=7999) {
                break;
            }
            item = *self.parents.get(&item)?;
        }
        Some(item)
    }

    /// The word 38 of the template of type `item` itself (without the one-parent lookup of
    /// [`Self::looked_up`]), read as signed: the byte of the made item's flags, which names its
    /// family, and its class for the namer.
    pub fn word_38(&self, item: u32) -> Option<i64> {
        self.by_type.get(&item).map(|words| signed(words[38]))
    }

    /// The word 40 of the template of type `item` itself (without the one-parent lookup of
    /// [`Self::looked_up`]), read as signed: the quality of its family's items, 15 a unique's.
    pub fn word_40(&self, item: u32) -> Option<i64> {
        self.by_type.get(&item).map(|words| signed(words[40]))
    }

    /// The low byte of the word 38 of the template that the item maker takes for an item of type
    /// `item` (through its parents, as [`Self::make`]), the key of its family's list of sockets
    /// (`0x440470`); none without a template.
    pub fn made_family(&self, item: u32) -> Option<u8> {
        self.of(item).map(|words| words[38].to_le_bytes()[0])
    }

    /// The words 38 to 40 of the template that the drops' lookup `0x42CA70` finds for an item of
    /// type `item` (#596): its parent's, once, for a type within 2001–2998 or 6501–7998, none
    /// where that parent lies within 2000–2999 or 6500–7999 itself, else its own. Words 38 and 39
    /// are signed; word 40 is unsigned (`u32`, as `0x5C7FA0` compares it unsigned).
    pub fn looked_up(&self, item: u32) -> Option<[i64; 3]> {
        let item = if matches!(item, 2001..=2998 | 6501..=7998) {
            match self.parents.get(&item) {
                Some(2000..=2999 | 6500..=7999) => return None,
                Some(&parent) => parent,
                None => item,
            }
        } else {
            item
        };
        self.by_type
            .get(&item)
            .map(|words| [signed(words[38]), signed(words[39]), i64::from(words[40])])
    }

    /// The scale of the template of an item of type `item` (its word 6), 0 without one: the
    /// level's estimate takes it ([`item_level`], `0x5D3AB0`).
    pub fn scale(&self, item: u32) -> u32 {
        self.of(item).map_or(0, |words| words[6])
    }

    /// The own level of the type `item` of the record's words `words` (`Weapon.pak +0x84`), of
    /// its values at its template's scale ([`own_level`]), as the client works it out for every
    /// type as it loads them (`0x5D3AB0` at `0x425AEB`, docs/re/items.md, "The level an item
    /// asks").
    pub fn loaded_level(&self, item: u32, words: &[u16]) -> u32 {
        let values = ItemValues {
            scale: self.scale(item),
            ..ItemValues::of_record(words)
        };
        own_level(&values, self.spawn)
    }

    /// The template of an item of type `item`, its parent's while the type lies within 2000–2999
    /// or 6500–7999, at most six times (`0x5D5080`).
    pub(super) fn of(&self, item: u32) -> Option<&TemplateWords> {
        self.by_type.get(&self.resolved(item))
    }

    /// The type whose template an item of type `item` takes ([`Self::of`]).
    pub(super) fn resolved(&self, item: u32) -> u32 {
        let mut item = item;
        for _ in 0..6 {
            if !matches!(item, 2000..=2999 | 6500..=7999) {
                break;
            }
            match self.parents.get(&item) {
                Some(&parent) => item = parent,
                None => break,
            }
        }
        item
    }

    /// The values of an item of type `item` made at `level` on `difficulty` (`0x5D5080`,
    /// docs/re/items.md), none without a template or for its word 38 of 29: the level's factor
    /// `f = SpawnWeaponMin + (SpawnWeaponMax − SpawnWeaponMin)·level·0.01`; the damage's budget
    /// `p = max(S·f/100 + 0.5, 1)` by the scale `S`, its kinds rolled by their chances, the
    /// elements' shares moved by the difficulty's term ([`Difficulty::term`]), normalised to `p`
    /// and split by the spread `w` into a least and a most; the resistances likewise, unsplit and
    /// without the term; `A` and `D` by their chances times `f`; then its three triples
    /// ([`triples`], #2266) and its magic bonus in its first slot (`magic::bonus`, #2265), its
    /// class byte for an item of every class: its record's class bits that the maker keeps, `kept`
    /// (0 for a weapon, a shield or a ring, [`crate::drops::Catalogue::kept_classes`]), with the
    /// triples'; its family from template word 38; and the difficulty plus one
    /// ([`ItemValues::difficulty`]).
    pub fn make<D: Dice>(
        &self,
        item: u32,
        level: u32,
        (difficulty, kept): (Difficulty, u32),
        rng: &mut D,
    ) -> Option<ItemValues> {
        self.make_with_kind(item, level, (difficulty, kept), 0, rng)
    }

    /// [`Self::make`] with `0x5D5080`'s ninth argument `damage_kind` (`0x5D5345`–`0x5D538E`):
    /// when non-zero, sums all four most damages, zeroes all four, and writes the sum into one
    /// kind's most damage (2 fire, 3 magic, 4 poison, else physical), leaving least damages and
    /// resistances untouched (minimummies' thrown dagger 1712 at `0x4D9444`, `0x4FEEC8`).
    pub fn make_with_kind<D: Dice>(
        &self,
        item: u32,
        level: u32,
        (difficulty, kept): (Difficulty, u32),
        damage_kind: u8,
        rng: &mut D,
    ) -> Option<ItemValues> {
        // `0x5D5080` step 2 leaves category 16 (books/scrolls) and 28 (runes) unchanged.
        if self.unmade.contains(&item) || self.unmade.contains(&self.resolved(item)) {
            return None;
        }
        let words = self.of(item)?;
        if words[38] == 29 {
            return None;
        }
        let w = |i: usize| signed(words[i]);
        let clamped_level = level.min(self.level_cap());
        let eff_level = self.effective_level(item, clamped_level);
        let level = f64::from(clamped_level);
        let f = single(
            f64::from(self.spawn[0]) + f64::from(self.spawn[1] - self.spawn[0]) * level * HUNDREDTH,
        );
        let p = single((f64::from(words[6]) * f * HUNDREDTH + 0.5).max(1.0));
        let chance = |i: usize, rng: &mut D| i64::from(rng.below(100)) < w(i);
        // A triple's least and most, the most above the least.
        let rolled = |i: usize, rng: &mut D| {
            let (least, most) = (w(i + 1), w(i + 2));
            roll_between(least, most.max(least + 1), rng)
        };
        let mut values = ItemValues {
            scale: words[6],
            family: words[38].to_le_bytes()[0],
            difficulty: u8::try_from(difficulty.index() + 1).unwrap_or(0),
            ..ItemValues::default()
        };
        // The damage: fire, then magic and poison (unless both others) moved by the difficulty's
        // term `d`, each element adding `⌊a·d⌋` to a sum `s`, then physical less `s`.
        let d = f64::from(difficulty.term());
        if [8, 11, 14, 17].iter().any(|&i| w(i) > 0) {
            let mut a = [0_u32; KINDS];
            let mut s = 0_u32;
            for (kind, i) in [(1, 11), (2, 14), (3, 17)] {
                if kind == 3 && a[1] > 0 && a[2] > 0 {
                    continue;
                }
                if chance(i, rng) {
                    let moved = if kind == 1 { 1.0 } else { 1.0 + d };
                    a[kind] = whole_f64((moved * rolled(i, rng) * p * HUNDREDTH).max(1.0));
                    s += whole_f64(f64::from(a[kind]) * d);
                }
            }
            if chance(8, rng) {
                a[0] = if a[1..].iter().all(|&v| v == 0) {
                    whole_f64(p)
                } else {
                    whole_f64((rolled(8, rng) * p * HUNDREDTH - f64::from(s)).max(0.0))
                };
            }
            let n = normalised(a, p);
            let q = (f64::from(words[7]) * HUNDREDTH).min(100.0);
            for (ends, &n) in values.damage.iter_mut().zip(&n) {
                if n > 0 {
                    let n = f64::from(n);
                    *ends = [
                        to_f32(whole_f64((n - n * q).max(1.0))),
                        to_f32(whole_f64((q + 1.0) * n)),
                    ];
                }
            }
        }
        if damage_kind != 0 {
            let sum: f32 = values.damage.iter().map(|&[_, most]| most).sum();
            for [_, most] in &mut values.damage {
                *most = 0.0;
            }
            let target = match damage_kind {
                2 => 1,
                3 => 2,
                4 => 3,
                _ => 0,
            };
            values.damage[target][1] = sum;
        }
        // The resistances: 1, 2, 3 (unless both others), then 0.
        if [20, 23, 26, 29].iter().any(|&i| w(i) > 0) {
            let mut a = [0_u32; KINDS];
            for (kind, i) in [(1, 23), (2, 26), (3, 29)] {
                if kind == 3 && a[1] > 0 && a[2] > 0 {
                    continue;
                }
                if chance(i, rng) {
                    a[kind] = whole_f64((rolled(i, rng) * p * HUNDREDTH).max(1.0));
                }
            }
            if chance(20, rng) {
                a[0] = if a[1..].iter().all(|&v| v == 0) {
                    whole_f64(p)
                } else {
                    whole_f64(rolled(20, rng) * p * HUNDREDTH)
                };
            }
            values.resistance = normalised(a, p).map(to_f32);
        }
        for (value, i) in [(&mut values.attack, 32), (&mut values.defence, 35)] {
            if chance(i, rng) {
                let (least, most) = (w(i + 1), w(i + 2));
                *value = to_f32(whole_f64(roll_between(least, most, rng) * f * HUNDREDTH));
            }
        }
        (values.classes, values.skill) = triples(words, eff_level, rng);
        let every =
            (kept | values.classes) & crate::equipment::CLASSES == crate::equipment::CLASSES;
        if let Some(entries) = self.entries.get(&self.resolved(item)) {
            values.bonuses[0] =
                magic::bonus(entries, &self.norms, (eff_level, difficulty, every), rng)
                    .unwrap_or_default();
        }
        Some(values)
    }

    /// The values of an item of type `item` made at `level` on `difficulty` ([`Self::make`]), or
    /// its own record's where the maker leaves the record as it is, of no template or of its
    /// word 38 of 29 (`0x5D5080`'s second step, [`ItemValues::of_record`]; docs/re/items.md,
    /// "The item maker `0x5D5080`"), as a creature's items are made (docs/re/spawning.md,
    /// "`MakeGroup`"); none for a type of no record.
    pub fn make_or_kept<D: Dice>(
        &self,
        item: u32,
        level: u32,
        (difficulty, kept): (Difficulty, u32),
        rng: &mut D,
    ) -> Option<ItemValues> {
        self.make_or_kept_with_kind(item, level, (difficulty, kept), 0, rng)
    }

    /// The static `Weapon.pak` values of `item` (`ItemValues::of_record`), none for a type with
    /// no record (`0x434030`).
    pub fn record(&self, item: u32) -> Option<ItemValues> {
        self.records
            .get(&item)
            .map(|words| ItemValues::of_record(words))
    }

    /// [`Self::make_or_kept`] passing `0x5D5080`'s ninth argument `damage_kind`
    /// ([`Self::make_with_kind`]).
    pub fn make_or_kept_with_kind<D: Dice>(
        &self,
        item: u32,
        level: u32,
        (difficulty, kept): (Difficulty, u32),
        damage_kind: u8,
        rng: &mut D,
    ) -> Option<ItemValues> {
        self.make_with_kind(item, level, (difficulty, kept), damage_kind, rng)
            .or_else(|| self.record(item))
    }
}

/// The class bits of the triples' ids 10 to 17 (`0x5D5500`'s cases): the Gladiator's, the
/// Seraphim's, the Wood Elf's, the Dark Elf's, the Mage's, the Vampiress's, the Dwarf's and the
/// Daemon's.
pub(super) const TRIPLE_CLASSES: [u32; 8] = [0x2, 0x1, 0x10, 0x8, 0x4, 0x20, 0x40_0000, 0x80_0000];

/// The three triples of a template's words 41 to 52 at `level` (`0x5D5080`, #2266): each of a
/// chance below 101 (its words `41 + 3i`) and an id not 0 (`50 + i`) holds by a roll
/// `rand() % 100` below its chance, drawn only then, its value the level over its divisor
/// (`42 + 3i`, 5 where 0), truncated; an id of 10 to 17 gives the item a class's bit
/// ([`TRIPLE_CLASSES`]), one above 100 the skill `id − 100` that wearing it needs at that value
/// (`+0x1A`, `+0x1B`). The class bits and the skill.
pub(super) fn triples<D: Dice>(words: &TemplateWords, level: u32, rng: &mut D) -> (u32, [u8; 2]) {
    let mut classes = 0;
    let mut skill = [0; 2];
    for i in 0..3 {
        let (chance, divisor, id) = (words[41 + 3 * i], words[42 + 3 * i], words[50 + i]);
        if chance >= 101 || id == 0 || rng.below(100) >= chance {
            continue;
        }
        let value = u8::try_from(level / if divisor == 0 { 5 } else { divisor }).unwrap_or(u8::MAX);
        match id {
            10..=17 => {
                classes |= usize::try_from(id - 10)
                    .ok()
                    .and_then(|k| TRIPLE_CLASSES.get(k))
                    .copied()
                    .unwrap_or(0);
            }
            101.. => skill = [u8::try_from(id - 100).unwrap_or(u8::MAX), value],
            _ => {}
        }
    }
    (classes, skill)
}

/// The raw values `a` normalised to the budget `p` (`0x5D0280`): each `⌊a·p/T⌋` of their total
/// `T`, the physical `⌊p⌋` when the total is 0, the remainder `⌊p − Σ + 0.5⌋` to the first that
/// has any.
pub(super) fn normalised(mut a: [u32; KINDS], p: f64) -> [u32; KINDS] {
    if a.iter().all(|&v| v == 0) {
        a[0] = whole_f64(p);
    }
    let total = f64::from(a.iter().sum::<u32>());
    if total <= 0.0 {
        return a;
    }
    let mut n = a.map(|v| whole_f64(f64::from(v) * p / total));
    let rest = whole_f64(p - f64::from(n.iter().sum::<u32>()) + 0.5);
    if let Some(first) = n.iter_mut().find(|v| **v > 0) {
        *first += rest;
    }
    n
}
