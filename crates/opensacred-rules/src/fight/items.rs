//! The items' values that the fight takes (docs/re/items.md; docs/re/fight.md, "A strike's
//! resolution"): an item's values and bonuses ([`ItemValues`], [`Bonus`]), the items' effects
//! ([`item_effect`]), the knock-downs ([`knocks_down`]), the wounds, the painkiller and the life
//! leech ([`wounded`], [`leech`]), and the bonuses against a class ([`against_class`]).

use super::*;

/// An item's values (its record, docs/re/items.md): each kind's least and most damage, its
/// resistances, its `A` and `D`.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ItemValues {
    pub damage: [[f32; 2]; KINDS],
    pub resistance: [f32; KINDS],
    pub attack: f32,
    pub defence: f32,
    /// Its bonus slots, where its record gives them (a fixed item's, a hero template's).
    pub bonuses: [Bonus; BONUSES],
    /// Its type's category (`items.pak +0x2E`, `0x426220`), by which its level lowers its
    /// holder's attack speed (5 and 27) or pace (6, 13, 17 to 19 and 21 to 25).
    pub class: u8,
    /// The scale of its template (`0x42CA70`, its word 6), 0 without one ([`item_level`]).
    pub scale: u32,
    /// Its record's family (`Weapon.pak +0x85`, the byte `+0x05` of its flags word), by which a
    /// weapon asks its skill ([`weapon_skill`]).
    pub family: u8,
    /// Its sockets' kinds (`+0x0C…+0x13`: 0 none, 1 bronze, 2 silver, 3 gold), which the item
    /// maker's quality pass rolls ([`crate::drops::Sockets`]).
    pub sockets: [u8; SOCKETS],
    /// Its class bits and the bit `0x40` (`+0x04`): its record's, or for a made item those that
    /// [`crate::drops::Catalogue::made_classes`] works out from its triples' (`0x5D5080`); 0
    /// for a value of an old save, which takes its type's record's.
    #[serde(default)]
    pub classes: u32,
    /// A skill that wearing it needs and that skill's level (`+0x1A`, `+0x1B`), its record's or
    /// what its maker's triples wrote; 0 for none.
    #[serde(default)]
    pub skill: [u8; 2],
    /// Its quality (`+0x04` bits 16–19): its record's, or what the item maker's quality pass
    /// gave it (`crate::drops::quality`, #2267), 15 a unique's.
    #[serde(default)]
    pub quality: u8,
    /// The difficulty that its maker made it on, plus one (`+0x04` bits 24–27, the top byte
    /// `0x11` to `0x15` that `0x5D5080` writes, #2807), by which its worth and its tooltip's icon
    /// go; populated from `(word(0x06) >> 8) & 0xF` in [`Self::of_record`], with 0 as the default
    /// for records without difficulty bits or older saves.
    #[serde(default)]
    pub difficulty: u8,
}

impl ItemValues {
    /// Whether this item record carries any non-zero attack, defence, damage, resistance, or
    /// bonus slot (used to tell socketable quest items that grant stats, such as `5100`, `6076`
    /// and `6089`, from empty ones such as `6075`, `6112` and `6113`).
    pub fn has_combat_values(&self) -> bool {
        self.attack != 0.0
            || self.defence != 0.0
            || self.damage.iter().any(|&[l, m]| l != 0.0 || m != 0.0)
            || self.resistance.iter().any(|&r| r != 0.0)
            || self.bonuses.iter().any(|b| b.effect & 0xFFFF != 0)
    }
}

/// How many bonus slots an item's record has.
pub const BONUSES: usize = 8;

/// Default value of `Balance.bin`'s `LongivityCombatFactor` (`0xAD56B0`; docs/re/character.md),
/// the share of the survival bonus that the fight takes when the balance omits it.
pub const LONGEVITY: f32 = 0.5;

/// The factor of the hero's level up to which a container's item maker rolls an item's level
/// (`0x890CA4`, [`Rules::contained_level`]), the float a little below 1.05.
pub(super) const NEAR_HERO: f32 = 1.05;

/// The survival bonus of `minutes` played (`0x6AA062`, `0x565D70(0, m, 120, 50)`):
/// `100·(1 − 1/(1 + (m − 1)/120))`, 0 below a minute.
pub fn survival(minutes: u32) -> f64 {
    if minutes < 1 {
        return 0.0;
    }
    100.0 * (1.0 - 1.0 / (1.0 + (f64::from(minutes) - 1.0) / 120.0))
}

/// The share in per cent by which the survival bonus raises the local hero's damages after
/// `minutes` played, with `factor` (`LongivityCombatFactor`, `0xAD56B0`) and its sets' part `set`
/// (`set_bonuses::Stats::survival`, set 28's `10·D`): `factor·c + set`.
pub fn survival_share(minutes: u32, set: f32, factor: f32) -> f64 {
    f64::from(factor) * survival(minutes) + f64::from(set)
}

/// The factor by which the local hero's four damages, and its strikes' fixed ones, rise after
/// `minutes` played (the attack record `0x56A50F`–`0x56A63D`, the strike's resolution
/// `0x56C156`–`0x56C303`): `1 + (factor·c + s)/100`, `factor` `LongivityCombatFactor`, `c` the
/// [`survival`] curve and `s` the sets' part (`set_bonuses::Stats::survival`, set 28's `10·D`).
pub fn survival_raise(minutes: u32, set: f32, factor: f32) -> f64 {
    1.0 + survival_share(minutes, set, factor) / 100.0
}

/// Whether an item's bonus of the effect `effect` marks its wearer by the stats' `+0x2B7` bit
/// `0x40` (the recomputation's switch, `0x57A5AC`), without which the getter of these effects
/// (`0x570ED0`) answers nothing: 840 to 843, 846, 852 to 859, 861 to 863, 865 to 867 and 869
/// (docs/re/items.md, "The bonus effects that the code reads"; 868, which the getter reads, is not
/// among them).
pub fn marks(effect: u32) -> bool {
    matches!(
        effect,
        840..=843 | 846 | 852..=859 | 861..=863 | 865..=867 | 869
    )
}

/// Whether any bonus slot of `items` admitted for a holder of `Creature.pak` type `holder`
/// ([`Bonus::holds`]) carries one of the twenty marking effects ([`marks`], `0x57A5AC`), setting
/// `+0x2B7` bit `0x40` so `0x570ED0` ([`item_effect`]) answers non-zero.
pub fn is_marked(items: &[ItemValues], holder: u32) -> bool {
    items
        .iter()
        .flat_map(|item| item.bonuses)
        .any(|bonus| bonus.holds(holder) && marks(bonus.effect & 0xFFFF))
}

/// The items' bonus that makes their bearer and the animals foes (`0x360`, docs/re/fight.md,
/// "The animals' foe", #3395).
pub const ANIMALS_FOE: u32 = 864;

/// The low bytes of a bonus slot's condition that name no class of opponents, which the stats'
/// recomputation counts as it counts 0 (`0x5796A0`; docs/re/items.md, "The slots against a class
/// of opponents (`0x568D70`)").
pub const NO_OPPONENTS: [u8; 2] = [0, 13];

/// Whether a bonus slot of the condition `condition` names no class of opponents: its low byte
/// one of [`NO_OPPONENTS`].
pub fn of_no_opponents(condition: u16) -> bool {
    NO_OPPONENTS.contains(&condition.to_le_bytes()[0])
}

/// Whether the items `items` make their bearer of `Creature.pak` type `holder` a foe of the
/// animals: one of their bonus slots admitted for the holder ([`Bonus::holds`]) carries
/// [`ANIMALS_FOE`], whatever its value (the stats' recomputation, `0x57A9AD`; docs/re/items.md,
/// "The bonus slots in the values (`0x5796A0`)").
pub fn foes_of_animals(items: &[ItemValues], holder: u32) -> bool {
    items
        .iter()
        .flat_map(|item| item.bonuses)
        .any(|bonus| bonus.effect & 0xFFFF == ANIMALS_FOE && bonus.holds(holder))
}

/// The items' effects that slow the clock (docs/re/daynight.md, "The clock", #3496): 850 its
/// night's rate, 851 its day's.
pub const NIGHT_SLOWER: u32 = 850;
pub const DAY_SLOWER: u32 = 851;

/// A clock's rate as its setters set it (`0x417640`, `0x417680`): `rate` itself from 0.2 to 5.0,
/// else 1.0.
pub fn clock_rate(rate: f32) -> f32 {
    if (0.2..=5.0).contains(&rate) {
        rate
    } else {
        1.0
    }
}

/// The percentage by which a clock ticking at `rate` ([`clock_rate`]) extends day or night
/// duration (`(1 / rate - 1) * 100`), or `None` when `rate` is effectively `1.0` (no change;
/// docs/decisions/interface.md, "Bonus lines of what the code applies").
pub fn clock_extension_percent(rate: f32) -> Option<f64> {
    if (rate - 1.0).abs() < f32::EPSILON {
        None
    } else {
        Some((1.0 / f64::from(rate) - 1.0) * 100.0)
    }
}

/// The clock's rates of the day and of the night that the local hero of `Creature.pak` type
/// `holder` gets from its items `items` and pre-item stored attributes `attributes` (the stats'
/// recomputation `0x5796A0`; docs/re/items.md, "The bonus slots in the values (`0x5796A0`)"):
/// each 1.0 (`0x579C58`–`0x579C6D`), then each of their bonus slots admitted for the holder
/// ([`Bonus::holds`]) of [`DAY_SLOWER`] takes a tenth of its value off the day's and of
/// [`NIGHT_SLOWER`] off the night's, each through its setter ([`clock_rate`]; `0x57ABC4`,
/// `0x57AB65`).
pub fn clock_rates(items: &[ItemValues], holder: u32, attributes: [f32; 6]) -> [f32; 2] {
    let a = attributes.map(whole);
    let rate = |effect: u32| {
        items
            .iter()
            .flat_map(|item| item.bonuses)
            .filter(|bonus| bonus.effect & 0xFFFF == effect && bonus.holds(holder))
            .fold(1.0, |rate, bonus| clock_rate(rate - 0.1 * bonus.value(a)))
    };
    [rate(DAY_SLOWER), rate(NIGHT_SLOWER)]
}

/// The items' effect of the luck (`0x348`), added to a killer's 100 ([`items_luck`]).
pub const LUCK: u32 = 840;
/// The items' effect of the experience (`0x34B`), its value per cent of a kill's base that the
/// killer earns more ([`items_experience`]).
pub const EXPERIENCE: u32 = 843;

/// The luck of the wearer of type `holder` and items `items` of the stored attributes
/// `attributes` before its sets raise it (`0x564A60`): 100 (the float at `0x890998`) plus their
/// effect 840 of no opponent, truncated toward zero.
pub fn items_luck(items: &[ItemValues], holder: u32, attributes: [f32; 6]) -> f32 {
    (100.0 + item_effect(items, holder, LUCK, attributes, None)).trunc()
}

/// The share of a kill's base experience that the wearer of type `holder` and items `items` of
/// the stored attributes `attributes` earns more: their effect 843 of no opponent times 0.01
/// (`0x57DBCE`–`0x57DBF3`, the float at `0x890CB0`), which [`experience_with`] takes among its
/// `bonus`.
pub fn items_experience(items: &[ItemValues], holder: u32, attributes: [f32; 6]) -> f32 {
    item_effect(items, holder, EXPERIENCE, attributes, None) * 0.01
}

/// The rare effects of the strike: the critical hit and the wounds' damage (#1779).
pub const CRITICAL: u32 = 859;
pub const WOUNDS: u32 = 867;

/// The parameters `[a, b, most]` of a rare effect that the balance's table lacks, which the client
/// appends for it (`0x5F23A0`).
pub const RARE: [f32; 3] = [100.0, 100.0, 90.0];

/// The value of the effect `effect` of the items `items` of a holder of `Creature.pak` type
/// `holder` and stored attributes `attributes` (`0x570ED0`; docs/re/items.md, "The bonus effects
/// that the code reads", #3484): returns `0.0` unless the holder is marked ([`is_marked`]); else
/// sums the matching bonus slots' values, each by the attribute that its effect's byte 2 names
/// (`0x568C40`), a slot whose condition names a class of opponents counted only against an
/// opponent of that class (`against`: its side, `0x80` for one ranged or of the mark 8, `0x81`
/// for one mounted, the attack record's test with no test of the holder's type), every slot
/// without an opponent.
pub fn item_effect(
    items: &[ItemValues],
    holder: u32,
    effect: u32,
    attributes: [f32; 6],
    against: Option<HurledAt>,
) -> f32 {
    if !is_marked(items, holder) {
        return 0.0;
    }
    let a = attributes.map(whole);
    items
        .iter()
        .flat_map(|item| item.bonuses)
        .filter(|bonus| bonus.effect & 0xFFFF == effect)
        .filter(|bonus| {
            let [class, _] = bonus.condition.to_le_bytes();
            of_no_opponents(bonus.condition) || against.is_none_or(|at| at.is_of(class))
        })
        .map(|bonus| bonus.value(a))
        .sum()
}

/// The raw sum of effect 857 ([`OPEN_WOUNDS`]) across `items` (`0x534FAB`–`0x53514A`;
/// docs/re/items.md, "Defects the community reports"): sums signed 16-bit `+0x6A` values for
/// `(effect & 0xFFFF) == OPEN_WOUNDS` with no attribute scaling (`0x568C40`), no condition check
/// (`+0x3A`), and no `+0x2B7` bit `0x40` marks check.
pub fn open_wounds(items: &[ItemValues]) -> f32 {
    items
        .iter()
        .flat_map(|item| item.bonuses)
        .filter(|bonus| bonus.effect & 0xFFFF == OPEN_WOUNDS)
        .map(|bonus| f32::from(bonus.value))
        .sum()
}

/// The chance in per cent of a rare effect of the value `value` and the parameters
/// `[a, b, c]` (`0x56EE3A`…): `(1 − a/(b + v))·100 + 0.5` on the x87 unit, 0 where the value is
/// not above `2⁻²³`, held at most at `c` and at least at 0.
pub fn rare_chance(value: f32, [a, b, c]: [f32; 3]) -> f64 {
    let p = if value > 2f32.powi(-23) {
        (1.0 - f64::from(a) / (f64::from(b) + f64::from(value))) * 100.0 + 0.5
    } else {
        0.0
    };
    p.min(f64::from(c)).max(0.0)
}

/// A strike's critical hit (the effect 859, `0x56E8CC`–`0x56F011`, #1779): of the value `value`
/// (none and no roll at 0), a roll of `R(0, 100)` below its chance ([`rare_chance`]) makes the
/// whole damage `damage` `⌊m·d/10⌋`, `m` of `R(15, 25)`, of `R(15, 30)` where `wider` (a
/// defender both a boss and of a champion's mark); none where the roll fails.
pub fn critical(
    damage: u32,
    value: f32,
    (parameters, wider): ([f32; 3], bool),
    dice: &mut impl Dice,
) -> Option<u32> {
    if value == 0.0 {
        return None;
    }
    let roll = dice.below(CRITICAL_FACES);
    if f64::from(roll) >= rare_chance(value, parameters) {
        return None;
    }
    let m = if wider {
        dice.below(16) + 15
    } else {
        dice.below(11) + 15
    };
    u32::try_from(u64::from(m) * u64::from(damage) / 10).ok()
}

/// How long a knocked-down hero lies (its timer held 5 s from firing, `+0x208` at `+0x204 − 5`,
/// `0x56E74A`), how far it is thrown back from its attacker (`+0x24D` 150 with `+0x200` bit
/// `0x20000`, `0x56E6C6`), and the slot it falls by, at the rate 1.0 (228, its `*_DYING_C`).
pub const KNOCKED_DOWN_SECONDS: f32 = 5.0;
pub const KNOCKED_BACK: f32 = 150.0;
pub const KNOCKED_DOWN_SLOT: u16 = 228;
/// How many knock-downs a hero takes until its marks are cleared (the stats' `+0x2B7` bits `0x80`
/// and `0x100`, the first and the second; with both set none knocks it down).
pub const KNOCK_DOWNS: u8 = 2;

/// Whether a blow knocks a player's hero down (`0x56B130` at `0x56E366`–`0x56E3FB`, #2311): its
/// attacker's level `attacker` above the struck one's `struck` by more than 4 and the roll `roll`
/// (`rand() & 1`, 0 or 1), its damage `damage` at least the struck one's health `health`, and the
/// struck one knocked down fewer than [`KNOCK_DOWNS`] times since its marks were cleared (`marks`);
/// no `+0x2B7` bit 8 spares it (docs/decisions/fight.md, "A knock-down's unconscious line and
/// `+0x2B7` bit 8").
pub fn knocks_down(
    (attacker, struck): (u32, u32),
    roll: u32,
    (damage, health): (u32, u32),
    marks: u8,
) -> bool {
    marks < KNOCK_DOWNS
        && i64::from(attacker) - i64::from(roll) - 4 > i64::from(struck)
        && health <= damage
}

/// The damage of a blow that knocks the hero down (`0x56E6F3`–`0x56E74A`): its health `health`
/// less a ninth of it, one less where that is all of it, at least 1; so that it keeps a ninth, and
/// a hero of 1 to 8 health keeps 1 but of 1 itself.
pub fn knocked_damage(health: u32) -> u32 {
    let damage = health - health / 9;
    let damage = if health <= damage {
        damage.saturating_sub(1)
    } else {
        damage
    };
    damage.max(1)
}

/// A strike's damage raised by its attacker's wounds (the effect 867, `0x56E15D`–`0x56E362`,
/// #1779): of the value `p`, a per cent, and the attacker's health `(current, most)`, the whole
/// damage `damage` becomes `⌊d·(1 + w·p·0.01·TollwutFactor)⌋`, `w` the share of its health lost;
/// as it was where `p` or `w` is 0.
pub fn wounded(damage: u32, p: f32, (current, most): (u32, u32), rules: &Rules) -> u32 {
    if p <= 0.0 || most == 0 {
        return damage;
    }
    let lost = to_f32(most.saturating_sub(current));
    let w = lost / to_f32(most);
    let x = w * p * 0.01;
    if x <= 0.0 {
        return damage;
    }
    let raised = f64::from(damage) * (1.0 + f64::from(x) * f64::from(rules.tollwut));
    whole_u32(raised)
}

/// The effect that raises its wearer's strikes by its own health (842, the text 1127).
pub const PAINKILLER: u32 = 842;
/// The life leech (841, the text 1125).
pub const LEECH: u32 = 841;

/// What the effect 842 of the value `v` adds to a strike's whole damage `damage`, which its
/// attacker pays of its own health (`0x5706F8`–`0x5707F1`, #1366):
/// `⌊⌊d·v·0.01⌋·Painkiller·0.01⌋`, each product on the x87 unit truncated; 0 where `v` is not
/// above 0.
pub fn painkiller(damage: u32, v: f32, rules: &Rules) -> u32 {
    if v <= 0.0 {
        return 0;
    }
    let first = whole_u32(f64::from(damage) * f64::from(v) * f64::from(0.01_f32));
    whole_u32(f64::from(first) * f64::from(rules.painkiller) * f64::from(0.01_f32))
}

/// The attacker's own health after it pays `cost` for its effect 842: at least 1
/// (`0x5707CA`–`0x5707F1`).
pub fn painkiller_paid(current: u32, cost: u32) -> u32 {
    current.saturating_sub(cost).max(1)
}

/// The life that the leech of the value `v` takes back from a strike of the whole damage `damage`
/// against a defender of the health `health` before it, `share` the difficulty's factor of its
/// value (1 on bronze, `crate::drops::Difficulty::leech`) and `distance` the two creatures' ground
/// distance (`0x5708D3`–`0x570A80`, #1366): `min(d, H)·v·share·0.01`, times
/// `Leechfactor[0]/(distance + Leechfactor[1])` where the distance counts (`LeechWithDist`), else
/// `Leechfactor[0]/Leechfactor[1]`, a factor below `Leechfactor[2]` making it 0 (defaults 1300,
/// 1300, and 0.01 by `0x5E0710`, `0x5F1C24`); 0 where `v` is 0.
pub fn leech(
    (damage, health): (u32, u32),
    (v, share): (f32, f32),
    distance: f32,
    rules: &Rules,
) -> f32 {
    if v == 0.0 {
        return 0.0;
    }
    let taken = to_f32(damage.min(health)) * (v * share) * 0.01;
    let distance = if rules.leech_with_distance {
        distance
    } else {
        0.0
    };
    let [numerator, offset, least] = rules.leech_factor;
    let factor = numerator / (distance + offset);
    if factor < least {
        return 0.0;
    }
    factor * taken
}

/// Default distance offset (`+0x12C0`) and minimum factor (`+0x12C4`) of the `Leechfactor` row.
pub(super) const LEECH_DISTANCE: f32 = 1_300.0;
pub(super) const LEECH_LEAST: f32 = 0.01;

/// The attacker's health after its leech takes back `life`: raised by it, at most to its most,
/// truncated (`0x570A0A`–`0x570A80`).
pub fn leeched((current, most): (u32, u32), life: f32) -> u32 {
    let room = to_f32(most.saturating_sub(current));
    let life = if to_f32(current) + life > to_f32(most) {
        room
    } else {
        life
    };
    whole_u32(f64::from(to_f32(current) + life))
}

/// `x` truncated toward zero, held within a `u32`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a strike's damage, not negative, held within a u32"
)]
pub(super) fn whole_u32(x: f64) -> u32 {
    x.clamp(0.0, f64::from(u32::MAX)) as u32
}

/// The modifier of the hero's sight on the maps' lens (the text 1130).
pub(super) const FAR_SIGHT: u32 = 853;

/// The world units by which the sight on the maps' lens of a hero of `Creature.pak` type
/// `holder` and stored attributes `attributes` holding `holds` grows (`0x6CE9B0`, `0x6CEA26`,
/// through `0x570ED0`; docs/re/maps.md; docs/re/items.md, "The bonus effects that the code
/// reads"): 8 for each point of its items' modifier 853 ([`item_effect`]), and its sets'
/// (`set_bonuses::Stats::sight`, #1727).
pub fn sight_bonus(holds: &Holds, holder: u32, attributes: [f32; 6]) -> f32 {
    8.0 * item_effect(&holds.items, holder, FAR_SIGHT, attributes, None) + holds.sets.sight()
}

/// How many sockets an item's record has.
pub const SOCKETS: usize = 8;

/// An entry of the hero's list of bonuses, which the column's "+" shows (#1698): a condition, an
/// effect word and the values of the items' slots of them summed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listed {
    pub condition: u16,
    pub effect: u32,
    pub value: f32,
}

/// Whether an effect ID is read through [`item_effect`] (`0x570ED0`) and therefore returns `0.0`
/// unless the wearer is marked ([`is_marked`]).
pub fn is_item_effect(effect: u32) -> bool {
    matches!(
        effect & 0xFFFF,
        840..=843 | 846 | 852 | 853 | 855 | 856 | 858 | 859 | 861..=863 | 865..=868
    )
}

/// Whether an effect ID filters by the bonus slot's opponent class (`0x568D70` / `Rare::of`):
/// `801..=810` (with `805..=808` outside spell-only `0x2000`) and critical hit `859` (`CRITICAL`);
/// every other [`is_item_effect`] caller passes `None` and applies against all foes once marked
/// (docs/decisions/interface.md, "Bonus lines of what the code applies").
pub fn reads_against_opponent(effect: u32) -> bool {
    matches!(effect & 0xFFFF, 801..=810 | CRITICAL)
}

/// The hero's list of bonuses of the items `items` for a holder of `Creature.pak` type `holder`
/// with pre-item `grown` attributes and post-item `combat` attributes (`0x5796A0` at `0x57A42D`,
/// sorted by `0x55E5E0`, filtered by [`Bonus::admits`] and [`counts_against_class`], gating
/// [`is_item_effect`] entries on [`is_marked`], evaluating attribute-scaled slots via
/// [`Bonus::value`], and stripping unread opponent bytes on non-`859` [`item_effect`] slots;
/// docs/decisions/interface.md, "Bonus lines of what the code applies"): the entries of the
/// effect 0 (and non-`864` entries summing to `0.0`) left out, the rest by their effects, 800 to
/// 999 first, then those from 1000, 600 to 799 and those below 200 (the effect's key 1800 more
/// below 600, then 800 more below 800).
pub fn listed_bonuses(
    items: &[ItemValues],
    holder: u32,
    grown: [f32; 6],
    combat: [f32; 6],
) -> Vec<Listed> {
    let marked = is_marked(items, holder);
    let grown = grown.map(whole);
    let combat = combat.map(whole);
    let mut list: Vec<Listed> = Vec::new();
    for bonus in items
        .iter()
        .flat_map(|item| item.bonuses)
        .filter(|bonus| bonus.admits(holder))
    {
        let id = bonus.effect & 0xFFFF;
        if id == 0 || !counts_against_class(bonus.condition, bonus.effect) {
            continue;
        }
        if is_item_effect(id) && !marked {
            continue;
        }
        let condition = if (801..=804).contains(&id) {
            bonus.condition & !0x6000
        } else if is_item_effect(id) && id != CRITICAL {
            bonus.condition & !0x00FF
        } else {
            bonus.condition
        };
        let attrs = if is_item_effect(id) || !of_no_opponents(bonus.condition) {
            combat
        } else {
            grown
        };
        let raw = bonus.value(attrs);
        let value = match id {
            1..200 | 600..=798 | 811 | 812 | 815..=820 | 845 | 1000.. => raw.trunc(),
            _ => raw,
        };
        match list
            .iter_mut()
            .find(|listed| listed.condition == condition && listed.effect == id)
        {
            Some(listed) => listed.value += value,
            None => list.push(Listed {
                condition,
                effect: id,
                value,
            }),
        }
    }
    list.retain(|listed| {
        let id = listed.effect & 0xFFFF;
        id != 0 && (id == ANIMALS_FOE || listed.value != 0.0)
    });
    list.sort_by_key(|listed| {
        let mut key = listed.effect & 0xFFFF;
        if key < 600 {
            key += 1800;
        }
        if key < 800 {
            key += 800;
        }
        key
    });
    list
}

/// Whether any bonus slot in `bonuses` marks an undead that its holder of type `holder` fights
/// (`+0x2B7` bit `0x80`; `0x568D70` at `0x569095`, `0x56ACD0` at `0x56AE38`; docs/re/fight.md,
/// "The undead that rise again", #3385): its condition's low byte is [`crate::undead::CLASS`] and
/// its bits 8 to 11 admit `holder`, regardless of effect ID.
pub fn bonuses_mark_undead(bonuses: &[Bonus], holder: u32) -> bool {
    bonuses.iter().any(|bonus| {
        bonus.condition.to_le_bytes()[0] == crate::undead::CLASS && bonus.admits(holder)
    })
}

/// Whether the items `items` of a holder of the type `holder` mark an undead that it fights
/// (`+0x2B7` bit `0x80`; `0x568D70` at `0x569095`, `0x56ACD0` at `0x56AE38`; docs/re/fight.md,
/// "The undead that rise again", #3385): one of their bonus slots against the undead's class, its
/// condition's low byte [`crate::undead::CLASS`], whose bits 8 to 11 admit the holder, whatever
/// its effect.
pub fn marks_undead(items: &[ItemValues], holder: u32) -> bool {
    items
        .iter()
        .any(|item| bonuses_mark_undead(&item.bonuses, holder))
}

/// A bonus slot of an item's record (docs/re/items.md): its condition word (`+0x3A`), its effect
/// (`+0x4A`, the effect in the low 16 bits, the attribute that scales it in byte 2) and its value
/// (`+0x6A`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bonus {
    pub condition: u16,
    pub effect: u32,
    pub value: i16,
}

impl Bonus {
    /// Whether it counts in the values of a creature of type `holder` (`0x5796A0`): its
    /// condition's low byte 0 or 13, of no opponent's class, and its bits 8 to 11 0 or 7, or
    /// the holder's type (6 the Vampiress's both, 6 and 7; `0x568B30`).
    pub fn holds(self, holder: u32) -> bool {
        of_no_opponents(self.condition) && self.admits(holder)
    }

    /// Whether its condition's bits 8 to 11 admit a holder of the type `holder` (`0x568B30`): 0
    /// or 7, else the holder's type, 6 the Vampiress's both, 6 and 7; the Dwarf's 8 and the
    /// Daemon's 9 their own type alone, where the original admits every holder for 8 to 15
    /// (docs/decisions/items.md, "A class's bonus for its own type alone").
    pub(super) fn admits(self, holder: u32) -> bool {
        let [_, kind] = self.condition.to_le_bytes();
        let kind = u32::from(kind & 0xF);
        kind == 0 || kind == 7 || kind == holder || (kind == 6 && holder == 7)
    }

    /// Its value, times one of the attributes `a` over 100 by the effect's byte 2 (`0x568C40`:
    /// 1 `a0`, 2 `a2`, 3 `a1`, 4 `a3`, 5 `a4`, 6 `a5`), the product whole before the hundredth.
    pub(super) fn value(self, a: [u32; 6]) -> f32 {
        let scale = match (self.effect >> 16) & 0xFF {
            1 => a[0],
            2 => a[2],
            3 => a[1],
            4 => a[3],
            5 => a[4],
            6 => a[5],
            _ => return f32::from(self.value),
        };
        let product = i64::from(self.value) * i64::from(scale);
        #[expect(
            clippy::cast_precision_loss,
            reason = "the client's product of a value and an attribute, a few thousand at most"
        )]
        let product = product as f32;
        product * 0.01
    }

    /// Its value scaled by `attributes` (truncated toward zero into whole attributes, as
    /// `0x568C40` reads the stats words `+0x10`…).
    pub fn scaled_value(self, attributes: [f32; 6]) -> f32 {
        self.value(attributes.map(whole))
    }
}

/// The class of opponents `0x80` of a bonus slot's condition: a creature with a ranged weapon in a
/// hand (`0x54A2A0`) or of the type's mark 8 (docs/re/arts.md, "The art lines by id").
pub(super) const AGAINST_RANGED: u8 = 0x80;
/// The class of opponents `0x81`: a creature with another at its `+0x1EC`, its mount or its rider.
pub(super) const AGAINST_MOUNTED: u8 = 0x81;

/// The creature that a hurled item strikes, as the hurl's resolution weighs the item's bonus
/// slots against it (`0x56ACD0` with an attacker, docs/re/arts.md, "The art lines by id", the
/// damages of a hurled item): the thrower's type, whose bits `0x568B30` tests, and of the struck
/// one its side (`+0x1F0`), whether it holds a ranged weapon or is of the type's mark 8, and
/// whether it rides or is ridden.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HurledAt {
    pub thrower: u32,
    pub side: u8,
    pub ranged: bool,
    pub mounted: bool,
}

impl HurledAt {
    /// Whether a slot against a class of opponents counts against it: its condition's low byte
    /// its side, `0x80` for one ranged, `0x81` for one mounted, where its bits 8 to 11 admit the
    /// thrower.
    pub(super) fn counts(self, bonus: Bonus) -> bool {
        let [class, _] = bonus.condition.to_le_bytes();
        bonus.admits(self.thrower) && self.is_of(class)
    }

    /// Whether a slot's class of opponents `class` names it: its side, `0x80` for one ranged,
    /// `0x81` for one mounted.
    pub(super) fn is_of(self, class: u8) -> bool {
        class == self.side
            || (class == AGAINST_RANGED && self.ranged)
            || (class == AGAINST_MOUNTED && self.mounted)
    }
}

/// What the bonus slots of a creature's items against a class of opponents add in a strike's
/// attack record (`0x568D70` with an opponent; docs/re/items.md, "The slots against a class of
/// opponents (`0x568D70`)", #3417): to each kind's ends (801 to 804) and resistance (with the
/// condition's bit 15), to its damage multipliers (805 to 808 of no bit or of the bit 14) and its
/// resistance's factor (of the bit 15), and to `A`'s (809) and `D`'s (810) multipliers; those of
/// the bit 13, the spells', count in no strike.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AgainstClass {
    pub ends: [f32; KINDS],
    pub resistance: [f32; KINDS],
    pub multipliers: [f32; KINDS],
    pub resistance_factors: [f32; KINDS],
    pub attack_factor: f32,
    pub defence_factor: f32,
    /// What an undead's damage multipliers and resistances' factors are multiplied by against a
    /// bearer of the purple potion ([`Self::with_potions`]), none otherwise.
    pub lowered: Option<f32>,
}

impl AgainstClass {
    /// Applies `Creature.pak`'s six opponent-class bonus slots (`0x43AD80`, `0x43ADC0`, `0x568D70`;
    /// docs/re/items.md, "The slots against a class of opponents (`0x568D70`)"): matches
    /// `bonus_class[i] == opponent_class` strictly and skips `[0, 0]`; kind 0 adds/subtracts
    /// `val * 0.01` on damage multipliers (targets 1–4 / 9–12) and resistance factors (5–8 / 13–16);
    /// kinds 8–14 (unarmed/melee, `!ranged`) add `val * stat * 0.0001` on targets 1–8; kind 15
    /// (`ranged`) adds `val * 0.01` to all four damage multipliers; kinds 16–22 (`ranged`) add
    /// `val * stat * 0.0001` on targets 1–4. Kinds 1–7 are overwritten in `0x568D70` and do nothing.
    #[must_use]
    pub fn with_creature_bonuses(
        mut self,
        base: &Base,
        (attributes, level, ranged): ([f32; 6], u32, bool),
        opponent_class: u8,
    ) -> Self {
        let ten_thousandth = f64::from(0.0001_f32);
        let a = attributes.map(whole);
        let stat = |offset: u8| -> f64 {
            match offset {
                0 => f64::from(a[0]),
                1 => f64::from(a[1]),
                2 => f64::from(a[3]),
                3 => f64::from(a[4]),
                4 => f64::from(a[2]),
                5 => f64::from(a[5]),
                6 => f64::from(level),
                _ => 0.0,
            }
        };
        for i in 0..6 {
            if base.bonus_class[i] != opponent_class {
                continue;
            }
            let [kind, target] = base.bonus[i];
            let val = f64::from(base.bonus_value[i]);
            match kind {
                0 => {
                    let delta = stored(val * HUNDREDTH);
                    match target {
                        1..=4 => self.multipliers[usize::from(target - 1)] += delta,
                        5..=8 => self.resistance_factors[usize::from(target - 5)] += delta,
                        9..=12 => self.multipliers[usize::from(target - 9)] -= delta,
                        13..=16 => self.resistance_factors[usize::from(target - 13)] -= delta,
                        _ => {}
                    }
                }
                8..=14 if !ranged => {
                    let delta = val * stat(kind - 8) * ten_thousandth;
                    match target {
                        1..=4 => {
                            let slot = &mut self.multipliers[usize::from(target - 1)];
                            *slot = stored(f64::from(*slot) + delta);
                        }
                        5..=8 => {
                            let slot = &mut self.resistance_factors[usize::from(target - 5)];
                            *slot = stored(f64::from(*slot) + delta);
                        }
                        _ => {}
                    }
                }
                15 if ranged => {
                    let delta = val * HUNDREDTH;
                    for slot in &mut self.multipliers {
                        *slot = stored(f64::from(*slot) + delta);
                    }
                }
                16..=22 if ranged && (1..=4).contains(&target) => {
                    let delta = val * stat(kind - 16) * ten_thousandth;
                    let slot = &mut self.multipliers[usize::from(target - 1)];
                    *slot = stored(f64::from(*slot) + delta);
                }
                _ => {}
            }
        }
        self
    }

    /// These slots with the purple potions' part in the record (`0x569A29`–`0x569D72`;
    /// docs/re/items.md, "The slots against a class of opponents (`0x568D70`)", #3483): a holder
    /// that bears the potions of the values `own` against an undead, `opponent_undead`, takes
    /// their sum more on each damage multiplier and resistance's factor; an undead holder,
    /// `holder_undead`, against a bearer of the potions of the values `opponent` takes its
    /// multipliers and factors times their product, where the original divides them by each, a
    /// repair (docs/decisions/fight.md, "The purple potion lowers the undead").
    #[must_use]
    pub fn with_potions(
        mut self,
        own: &[f32],
        opponent_undead: bool,
        opponent: &[f32],
        holder_undead: bool,
    ) -> Self {
        if opponent_undead {
            let more: f32 = own.iter().sum();
            for kind in 0..KINDS {
                self.multipliers[kind] += more;
                self.resistance_factors[kind] += more;
            }
        }
        if holder_undead && !opponent.is_empty() {
            self.lowered = Some(opponent.iter().product());
        }
        self
    }
}

/// Whether a bonus slot of the condition `condition` and the effect word `effect` counts anywhere
/// (docs/re/items.md, "The slots against a class of opponents (`0x568D70`)", #3485;
/// docs/decisions/interface.md, "Bonus lines of what the code applies"): one of no class of
/// opponents, its condition's low byte 0 or 13, wherever its effect is read; one against a class
/// only in a strike's attack record, 801 to 810 but 805 to 808 of the spells' bit 13 alone
/// ([`against_class`]), and in the rare effects' getter ([`is_item_effect`], [`item_effect`]),
/// excluding `0x5796A0`-only effects such as `845`, `847`–`851`, `860` and `864` whose `Bonus::holds`
/// check rejects opponent conditions.
pub fn counts_against_class(condition: u16, effect: u32) -> bool {
    match effect & 0xFFFF {
        _ if of_no_opponents(condition) => true,
        801..=804 | 809 | 810 => true,
        805..=808 => condition & 0x8000 != 0 || condition & 0x6000 != 0x2000,
        id => is_item_effect(id),
    }
}

/// What the slots against a class of the items `items` add against the opponent `at`
/// ([`AgainstClass`]): each slot whose condition's low byte is not 0 or 13 and that counts
/// against `at` ([`HurledAt`], its `thrower` the holder's type), its value by the holder's
/// stored attributes `attributes` (`0x568C40`), in the order of the items and their slots.
pub fn against_class(items: &[ItemValues], attributes: [f32; 6], at: HurledAt) -> AgainstClass {
    let a = attributes.map(whole);
    let mut add = AgainstClass::default();
    for bonus in items.iter().flat_map(|item| item.bonuses) {
        if of_no_opponents(bonus.condition) || !at.counts(bonus) {
            continue;
        }
        let value = bonus.value(a);
        let effect = bonus.effect & 0xFFFF;
        let kind = |first: u32| {
            effect
                .checked_sub(first)
                .and_then(|kind| usize::try_from(kind).ok())
        };
        match effect {
            801..=804 => {
                if let Some(kind) = kind(801) {
                    if bonus.condition & 0x8000 != 0 {
                        add.resistance[kind] += value;
                    } else {
                        add.ends[kind] += value;
                    }
                }
            }
            805..=808 => {
                if let Some(kind) = kind(805) {
                    // The first of the bits 15, 14 and 13 that it holds: the resistance's factor,
                    // the multipliers (as of no bit), or the spells' alone, which count in no strike.
                    let share = value * 0.01;
                    let condition = bonus.condition;
                    if condition & 0x8000 != 0 {
                        add.resistance_factors[kind] += share;
                    } else if condition & 0x6000 != 0x2000 {
                        add.multipliers[kind] += share;
                    }
                }
            }
            809 => add.attack_factor += value * 0.01,
            810 => add.defence_factor += value * 0.01,
            _ => {}
        }
    }
    add
}

impl ItemValues {
    /// Each kind's least and most damage of the item as a hurl deals it (`0x56ACD0`, #3372): its
    /// record's own, then its bonus slots in their order that count, their condition's low byte 0
    /// or 13 with no test of the thrower's type, and with the struck creature `at` those against
    /// its class that admit the thrower ([`HurledAt`], #3383; none without it, the tooltip's
    /// case): 801 to 804 without the condition's bit 15 add their value to both ends of their
    /// kind, 805 to 808 with its bit 14 multiply both by `(value + 100)·0.01`, each value by the
    /// thrower's attribute that its effect's byte 2 names, `attributes` the stats' words
    /// `+0x10`… ([`Combat::attributes`]).
    pub fn hurled_damage(&self, attributes: [f32; 6], at: Option<HurledAt>) -> [[f32; 2]; KINDS] {
        let a = attributes.map(whole);
        let mut damage = self.damage;
        for bonus in self.bonuses {
            let [class, _] = bonus.condition.to_le_bytes();
            if class != 0 && class != 13 && !at.is_some_and(|at| at.counts(bonus)) {
                continue;
            }
            let effect = bonus.effect & 0xFFFF;
            let Some(kind) = (match effect {
                801..=804 if bonus.condition & 0x8000 == 0 => effect.checked_sub(801),
                805..=808 if bonus.condition & 0x4000 != 0 => effect.checked_sub(805),
                _ => None,
            })
            .and_then(|kind| usize::try_from(kind).ok()) else {
                continue;
            };
            let value = bonus.value(a);
            let Some(ends) = damage.get_mut(kind) else {
                continue;
            };
            if effect <= 804 {
                ends[0] += value;
                ends[1] += value;
            } else {
                let times = (value + 100.0) * 0.01;
                ends[0] *= times;
                ends[1] *= times;
            }
        }
        damage
    }

    /// The values of an item's record, given as its `u16` words from its `+4`, as `Weapon.pak
    /// +0x84` holds a fixed item's and a hero template its items' (docs/re/items.md): each kind's
    /// least damage at `+0x1C`, its most at `+0x24`, `A` at `+0x2C`, `D` at `+0x2E` and the
    /// resistances at `+0x32`, its bonus slots ([`Bonus`]), its family (`+0x05`), its sockets
    /// (`+0x0C`), its classes, its skill, its quality and its difficulty (`+0x04` bits 24–27); a
    /// word past the end is 0. Its class and its template's scale are its type's,
    /// not its record's: none here.
    pub fn of_record(words: &[u16]) -> Self {
        let word = |offset: usize| words.get((offset - 4) / 2).copied().unwrap_or(0);
        let at = |offset: usize| f32::from(word(offset));
        let mut sockets = [0; SOCKETS];
        for (pair, offset) in sockets
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip((0x0C..).step_by(2))
        {
            *pair = word(offset).to_le_bytes();
        }
        Self {
            damage: std::array::from_fn(|kind| [at(0x1C + 2 * kind), at(0x24 + 2 * kind)]),
            resistance: std::array::from_fn(|kind| at(0x32 + 2 * kind)),
            attack: at(0x2C),
            defence: at(0x2E),
            bonuses: std::array::from_fn(|slot| Bonus {
                condition: word(0x3A + 2 * slot),
                effect: u32::from(word(0x4A + 4 * slot)) | (u32::from(word(0x4C + 4 * slot)) << 16),
                value: i16::from_le_bytes(word(0x6A + 2 * slot).to_le_bytes()),
            }),
            class: 0,
            scale: 0,
            family: u8::try_from(word(0x04) >> 8).unwrap_or(0),
            sockets,
            classes: (u32::from(word(0x04)) | (u32::from(word(0x06)) << 16))
                & (crate::equipment::CLASSES | crate::equipment::NO_CLASS),
            skill: word(0x1A).to_le_bytes(),
            quality: u8::try_from(word(0x06) & 0xF).unwrap_or(0),
            difficulty: u8::try_from((word(0x06) >> 8) & 0xF).unwrap_or(0),
        }
    }
}
