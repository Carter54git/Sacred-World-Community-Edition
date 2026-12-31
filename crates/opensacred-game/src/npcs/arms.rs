//! What an NPC fights with ([`Arms`]): an archer that goes to melee and back changes its weapons
//! ([`Rearms`], [`rearm`]; docs/re/fight.md, "The archers"), a creature disarmed or stripped
//! ([`disarm`], [`throw_hand`], [`strip`], [`disarm_worn`]), and what it holds and wears kept
//! ([`KeptItems`]).

use super::*;

/// What an NPC fights with: its type's values and its model, by which its values and its clips
/// are made anew when its weapons change ([`rearm`]), and the items in its hands with their
/// values, made at its level (`0x5D5080`), which count in its stats from its making
/// (docs/decisions/spawning.md, "Held items count from the making").
#[derive(Component, Clone)]
pub struct Arms {
    pub(super) base: fight::Base,
    /// Whether the object maker alone made it (`Placement::plain`).
    pub(super) plain: bool,
    pub(super) model: String,
    pub(super) holding: Vec<(InHand, Option<fight::ItemValues>)>,
    /// The items it wears, each its type, its category and its values, made at its level
    /// (#2286).
    pub(super) worn: Vec<(u32, u8, Option<fight::ItemValues>)>,
    /// Whether it rides a horse, a fill's rider seated as it is made (`npcs::seat_rider`), whose
    /// riding skill weighs its `A` multiplier (`0x552660`, #2385).
    pub(super) mounted: bool,
}

impl Arms {
    /// Its `Creature.pak` type id (`base.id`).
    pub(crate) fn creature_id(&self) -> u32 {
        self.base.id
    }

    /// Its `Creature.pak` base record, for opponent-class bonuses (`0x568D70`).
    pub(crate) fn base(&self) -> &opensacred_rules::fight::Base {
        &self.base.0
    }

    /// Whether it wears any item whose category fits equipment slot `slot`.
    pub(crate) fn wears_in_slot(&self, slot: u8) -> bool {
        self.worn
            .iter()
            .any(|&(_, category, _)| opensacred_rules::equipment::takes(slot, category))
    }

    /// The class of what it holds (`motions::class`, `0x546F80`).
    pub fn class(&self) -> u8 {
        let in_hands: Vec<InHand> = self.holding.iter().map(|&(held, _)| held).collect();
        class_of(&in_hands)
    }

    /// Whether it holds a ranged weapon in a hand ([`ranged_of`], `0x54A2A0`).
    pub fn ranged(&self) -> bool {
        let in_hands: Vec<InHand> = self.holding.iter().map(|&(held, _)| held).collect();
        ranged_of(&in_hands)
    }

    /// What it holds, for its weapons' sounds ([`Npcs::armed`]); bare hands without the NPCs'
    /// tables.
    pub fn armed(&self, npcs: Option<&Npcs>) -> crate::sfx::Armed {
        let in_hands: Vec<InHand> = self.holding.iter().map(|&(held, _)| held).collect();
        npcs.map_or_else(crate::sfx::Armed::default, |npcs| npcs.armed(&in_hands))
    }

    /// The type of the item in its right hand (slot 13) and its values, if it holds one.
    pub fn right(&self) -> Option<(u32, Option<fight::ItemValues>)> {
        self.holding
            .iter()
            .find(|(held, _)| held.hand == Hand::Right)
            .map(|&(held, values)| (held.item, values))
    }

    /// The type of the item in its left hand (slot 12), if any.
    pub fn left(&self) -> Option<u32> {
        self.holding
            .iter()
            .find(|(held, _)| held.hand == Hand::Left)
            .map(|(held, _)| held.item)
    }

    /// Its attack, defence, damage and resistances at level `grade` (`0x5796A0`), without its
    /// rank's factors, which the strike takes (`fight::resolve`), with its skills and its items'
    /// values: unarmed when what it holds is of
    /// class 0 and its right hand empty (`0x546F80`); and its hits' share of a strike, halved with
    /// two weapons, the class 8 or one in each hand, the left no shield (`0x4EA3F0`), with the
    /// class by which its strikes hit ([`Hits`]).
    pub(super) fn fight(&self, grade: u32, rules: &fight::Rules) -> (fight::Combat, Hits) {
        self.fight_with(grade, rules, &[])
    }

    /// The values of the items in its left hand and its right, of those that have some
    /// ([`hands_of`]).
    pub(crate) fn hands(&self) -> [Option<fight::ItemValues>; 2] {
        hands_of(&self.holding)
    }

    /// The values of the items in its hands, of those that have some.
    pub(crate) fn held_values(&self) -> Vec<fight::ItemValues> {
        self.holding
            .iter()
            .filter_map(|&(_, values)| values)
            .collect()
    }

    /// The type of the first item it wears of the category `category` (a horse's bridle in its
    /// slot 1, #2907).
    pub(crate) fn wears(&self, category: u8) -> Option<u32> {
        self.worn
            .iter()
            .find(|&&(_, worn, _)| worn == category)
            .map(|&(item, ..)| item)
    }

    /// The values of every item it holds and wears, of those that have some, which the getter of
    /// the items' effects sums (`0x570ED0`, #2286).
    pub(crate) fn item_values(&self) -> Vec<fight::ItemValues> {
        self.held_values()
            .into_iter()
            .chain(self.worn.iter().filter_map(|&(_, _, values)| values))
            .collect()
    }

    /// The arms of a creature that holds nothing and wears one item of the values `values`, for
    /// the tests of other modules.
    #[cfg(test)]
    pub(crate) fn wearing_values(values: fight::ItemValues) -> Self {
        Self {
            base: fight::Base::default(),
            plain: false,
            model: String::new(),
            holding: Vec::new(),
            worn: vec![(0, 0, Some(values))],
            mounted: false,
        }
    }

    /// The arms of a creature that holds a bow of the type `item` and wears nothing, for the
    /// tests of other modules.
    #[cfg(test)]
    pub(crate) fn holding_bow(item: u32) -> Self {
        Self {
            base: fight::Base::default(),
            plain: false,
            model: String::new(),
            holding: InHand::of([(item, WEAPON, Some(BOW))])
                .into_iter()
                .map(|held| (held, None))
                .collect(),
            worn: Vec::new(),
            mounted: false,
        }
    }

    /// The arms of a creature with custom `base`, `held` `(item, category, kind)` items, and
    /// `worn` `(item, category)` items, for other modules' tests.
    #[cfg(test)]
    pub(crate) fn for_test(
        base: opensacred_rules::fight::Base,
        held: &[(u32, u8, Option<u8>)],
        worn: &[(u32, u8)],
    ) -> Self {
        Self {
            base: fight::Base(base),
            plain: false,
            model: String::new(),
            holding: InHand::of(held.iter().copied())
                .into_iter()
                .map(|in_hand| (in_hand, None))
                .collect(),
            worn: worn
                .iter()
                .map(|&(item, category)| (item, category, None))
                .collect(),
            mounted: false,
        }
    }

    /// [`Self::for_test`] with per-item [`fight::ItemValues`] attached to each held and worn item.
    #[cfg(test)]
    pub(crate) fn for_test_valued(
        base: opensacred_rules::fight::Base,
        held: &[(u32, u8, Option<u8>, Option<fight::ItemValues>)],
        worn: &[(u32, u8, Option<fight::ItemValues>)],
    ) -> Self {
        let slots = InHand::of(held.iter().map(|&(item, cat, kind, _)| (item, cat, kind)));
        Self {
            base: fight::Base(base),
            plain: false,
            model: String::new(),
            holding: slots
                .into_iter()
                .zip(held.iter().map(|&(_, _, _, values)| values))
                .collect(),
            worn: worn.to_vec(),
            mounted: false,
        }
    }

    /// The arms of a creature that holds a one-handed weapon of the type `item` and the values
    /// `values` in its right hand and wears nothing, for the tests of other modules.
    #[cfg(test)]
    pub(crate) fn holding_valued(item: u32, values: fight::ItemValues) -> Self {
        Self {
            base: fight::Base::default(),
            plain: false,
            model: String::new(),
            holding: InHand::of([(item, WEAPON, None)])
                .into_iter()
                .map(|held| (held, Some(values)))
                .collect(),
            worn: Vec::new(),
            mounted: false,
        }
    }

    /// The item in the hand of the equipment's slot `slot` (12 the left, 13 the right,
    /// `0x556F50`) and its values.
    pub(crate) fn in_hand(&self, slot: u8) -> Option<(u32, Option<fight::ItemValues>)> {
        let hand = Hand::of_slot(slot)?;
        self.holding
            .iter()
            .find(|(held, _)| held.hand == hand)
            .map(|&(held, values)| (held.item, values))
    }

    /// Its level in the skill `skill` at the level `grade` (`0x582450`), with its items' bonus, 0
    /// without it ([`Self::skills`]).
    pub(crate) fn skill_level(&self, grade: u32, skill: u8) -> u32 {
        self.skills(grade)
            .iter()
            .find(|&&(had, _)| had == skill)
            .map_or(0, |&(_, level)| level)
    }

    /// Whether it has the skill of two weapons (6) at the level `grade`, its level in the skill
    /// above 0 with its items' bonus (`0x582450(6)`).
    pub(crate) fn two_weapons(&self, grade: u32) -> bool {
        self.skills(grade)
            .iter()
            .any(|&(skill, level)| skill == 6 && level > 0)
    }

    /// Its skills and their levels at the level `grade`, as its fight counts them
    /// (`fight::skills`: its type's slots at the level's setter's levels, `0x564D60`), each with
    /// its items' bonus, at most 255 (`opensacred_rules::fight::skills_held`, `0x582450`, #2948).
    pub(crate) fn skills(&self, grade: u32) -> Vec<(u8, u32)> {
        opensacred_rules::fight::skills_held(&self.base, grade, self.plain, &self.holds())
    }

    /// [`Self::fight`] with its effects `effects` (#763).
    pub(super) fn fight_with(
        &self,
        grade: u32,
        rules: &fight::Rules,
        effects: &[Effect],
    ) -> (fight::Combat, Hits) {
        let held = self.holds();
        let hits = Hits {
            class: held.class,
            share: held.share(),
        };
        let skills = opensacred_rules::fight::skills_held(&self.base, grade, self.plain, &held);
        let values =
            opensacred_rules::fight::combat_with(&self.base, grade, held, &skills, effects, rules);
        (fight::Combat(values), hits)
    }

    /// Its most health at level `grade`, of its `Creature.pak` class `class` and of the rank's
    /// factor `rank` (`0x5658F0`): by its base, its level, its skill 10 and its items' bonuses
    /// to the attributes `a0` and `a3` (#1365); a crab's or a fish's the stats' own.
    pub(super) fn most_health(
        &self,
        (grade, class): (u32, u8),
        rank: f32,
        rules: &fight::Rules,
    ) -> u32 {
        if self.plain {
            return PLAIN_HEALTH;
        }
        let held = self.holds();
        let skills = opensacred_rules::fight::skills_held(&self.base, grade, self.plain, &held);
        fight::most_health_held(&self.base, (grade, class), &held, &skills, rank, rules)
    }

    /// What it holds as its values take it: unarmed when what it holds is of class 0 and its
    /// right hand empty (`0x546F80`), its items' values, the class of what it holds and whether it
    /// strikes with two weapons ([`two_weapons_of`]).
    pub(crate) fn holds(&self) -> fight::Holds {
        let in_hands: Vec<InHand> = self.holding.iter().map(|&(held, _)| held).collect();
        let class = class_of(&in_hands);
        let holds = |hand, shield: Option<bool>| {
            in_hands.iter().any(|held| {
                held.hand == hand && shield.is_none_or(|s| (held.category == SHIELD) == s)
            })
        };
        let right = holds(Hand::Right, None);
        fight::Holds {
            weapon: class != 0 || right,
            shield: holds(Hand::Left, Some(true)),
            ranged: ranged_of(&in_hands),
            gun: holds_kind(&in_hands, &GUNS),
            // The items in its hands and those it wears (#2286).
            items: self
                .holding
                .iter()
                .filter_map(|&(held, values)| Some((held.category, values?)))
                .chain(
                    self.worn
                        .iter()
                        .filter_map(|&(_, category, values)| Some((category, values?))),
                )
                .map(|(class, values)| fight::ItemValues { class, ..values })
                .collect(),
            hands: hands_of(&self.holding),
            wielded: wielded_of(&self.holding),
            // A creature not a player's takes no set's bonus (`0x57AE56`).
            sets: Default::default(),
            mounted: self.mounted,
            class,
            two: two_weapons_of(&in_hands, class),
            // Worked out of their values: a creature's items have no sockets filled.
            levels: Vec::new(),
            // A creature has no bar.
            art: None,
        }
    }
}

/// An NPC that changes its weapons (#396; docs/re/fight.md, "The archers"): it puts away what
/// its hands `away` hold, and takes the items `takes`, each in its hand, with its values where
/// they are given, else made at its level.
#[derive(Component, Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rearms {
    pub(super) away: Vec<Hand>,
    pub(super) takes: Vec<(u32, Hand, Option<fight::ItemValues>)>,
    /// Whether it is disarmed (`0x4E9900`, #2298): its values made anew keep a share alone
    /// (`opensacred_rules::fight::disarmed`).
    pub(super) disarmed: bool,
    /// The items it puts on that go in no hand, each its type, its category, its model where it
    /// has one (an `EquipNPC`'s, #2756) and its values where they are given, else made at its
    /// level.
    pub(super) wears: Vec<(u32, u8, Option<Held>, Option<fight::ItemValues>)>,
    /// `0x5D5080`'s ninth argument (`1..=4`, 0 for none) when making a minimummy's thrown dagger
    /// 1712 (`0x4D9444`, `0x4FEEC8`), collapsing all four most damages into one damage kind.
    #[serde(default)]
    pub(super) damage_kind: u8,
}

impl MapEntities for Rearms {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

impl crate::doings::Saves for Rearms {
    type Saved = Rearms;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(self.clone())
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

impl Rearms {
    /// An archer's switch to melee (`0x4D4B70`): the bow of its left hand away (slot 12), and
    /// `weapon`, if any, in its right (slot 13).
    pub fn to_melee(weapon: Option<u32>) -> Self {
        Self {
            away: match weapon {
                Some(_) => vec![Hand::Left, Hand::Right],
                None => vec![Hand::Left],
            },
            takes: weapon
                .map(|weapon| (weapon, Hand::Right, None))
                .into_iter()
                .collect(),
            disarmed: false,
            wears: Vec::new(),
            damage_kind: 0,
        }
    }

    /// `item` put into its right hand (slot 13) in place of what it held there, made by the item
    /// maker at its level: the goblin god's child's wand (`0x555E00`, #3225).
    pub fn right(item: u32) -> Self {
        Self {
            away: vec![Hand::Right],
            takes: vec![(item, Hand::Right, None)],
            ..Self::default()
        }
    }

    /// Its right hand emptied (slot 13): the staff of the Seraphim's effect 16 taken out as the
    /// effect goes (`0x586D80`, `bolt_hands`, #3030).
    pub fn empty_right() -> Self {
        Self {
            away: vec![Hand::Right],
            ..Self::default()
        }
    }

    /// Both its hands emptied (slots 12 and 13): the Seraphim's effect 17 come (`0x582D50`,
    /// `bolt_hands`, #3030).
    pub fn empty_hands() -> Self {
        Self {
            away: vec![Hand::Left, Hand::Right],
            ..Self::default()
        }
    }

    /// The bow-taking (`0x4D4A80`): its right hand emptied (slot 13), and `bow` in its left
    /// (slot 12).
    pub fn bow(bow: u32) -> Self {
        Self {
            away: vec![Hand::Right, Hand::Left],
            takes: vec![(bow, Hand::Left, None)],
            ..Self::default()
        }
    }

    /// A guard's or a townsperson's torch by night and by day (`minds::Torch`, #61): a torch
    /// taken into its left hand (slot 12), or what that hand holds put away.
    pub fn torch(torch: opensacred_rules::minds::Torch) -> Self {
        Self {
            away: vec![Hand::Left],
            takes: match torch {
                opensacred_rules::minds::Torch::Takes => {
                    vec![(opensacred_rules::minds::TORCH, Hand::Left, None)]
                }
                opensacred_rules::minds::Torch::PutsAway => Vec::new(),
            },
            ..Self::default()
        }
    }

    /// A minimummy's dagger taken into its empty right hand (slot 13, `0x4D93C1`, `0x4D9444`,
    /// `0x4FEEC8`), its values made at its level with `0x5D5080`'s ninth argument `damage_kind`
    /// (`1..=4`, collapsing all four most damages into one kind).
    pub fn dagger(damage_kind: u8) -> Self {
        Self {
            takes: vec![(opensacred_rules::casts::DAGGER, Hand::Right, None)],
            damage_kind,
            ..Self::default()
        }
    }

    /// The `0x5D5080` ninth-argument elemental collapse kind carried by this rearm (`0` for none).
    #[cfg(test)]
    pub(crate) fn damage_kind(&self) -> u8 {
        self.damage_kind
    }

    /// Whether this rearm applies `fight::disarmed`'s `-1` slot stat multipliers.
    #[cfg(test)]
    pub(crate) fn is_disarmed_penalty(&self) -> bool {
        self.disarmed
    }

    /// The items that `arms` holds and wears, each into its hand or put on with its values, a split
    /// creature's for its new one, whose hands are empty (`0x56F26A`–`0x56F50B`, #4409); the
    /// worn ones of no model.
    pub(crate) fn copying(arms: &Arms) -> Self {
        Self {
            takes: arms
                .holding
                .iter()
                .map(|&(held, values)| (held.item, held.hand, values))
                .collect(),
            wears: arms
                .worn
                .iter()
                .map(|&(item, category, values)| (item, category, None, values))
                .collect(),
            ..Self::default()
        }
    }

    /// A new item of the type `item` and the category `category` put on, made at its level, of no
    /// model (a restocked horse's bridle, `0x538199`, #2907).
    pub(crate) fn wearing(item: u32, category: u8) -> Self {
        Self {
            wears: vec![(item, category, None, None)],
            ..Self::default()
        }
    }

    /// A script's `EquipNPC` on a creature in the world (`0x481D80`, #2756), what it holds and
    /// wears after it `arming`: both hands emptied and its items in their hands taken again, those
    /// it held before with their values, and its items worn that it did not wear put on.
    pub(super) fn equipping(arming: &Arming, worn_before: &[u32]) -> Self {
        Self {
            away: vec![Hand::Left, Hand::Right],
            takes: arming
                .holding
                .iter()
                .map(|held| (held.item, held.hand, None))
                .collect(),
            wears: arming
                .worn
                .iter()
                .filter(|(item, _)| !worn_before.contains(item))
                .map(|&(item, category)| {
                    let model = arming
                        .equipment
                        .iter()
                        .find(|held| held.item == item && !held.mount.handed())
                        .cloned();
                    (item, category, model, None)
                })
                .collect(),
            ..Self::default()
        }
    }

    /// The item of its right hand thrown by the hurled blades (#2575): its hand emptied.
    pub fn throws() -> Self {
        Self {
            away: vec![Hand::Right],
            ..Self::default()
        }
    }

    /// A disarming (`0x4E9900`, slot `-1`, #2298): what `hand` holds thrown away, else nothing
    /// more where it took a worn item off ([`disarm`]), its values made anew of what it holds
    /// then, of which it keeps a share alone.
    pub(super) fn disarm(hand: Option<Hand>) -> Self {
        Self {
            away: hand.into_iter().collect(),
            disarmed: true,
            ..Self::default()
        }
    }

    /// Empties `hand` without applying the `-1` slot `fight::disarmed` stat multipliers
    /// (`0x4E9900(slot)` for explicit hand slots 12/13: melee disarming at `0x4EA7D0` and
    /// limb-severing at `0x550610`/`0x550655`).
    pub(super) fn empty_hand(hand: Hand) -> Self {
        Self {
            away: vec![hand],
            disarmed: false,
            ..Self::default()
        }
    }

    /// Moves the right-hand weapon (slot 13) into the empty left hand (slot 12) for AI state 13
    /// sub-state 4 weapon recovery (`0x531D23`; docs/re/ai.md, "The writers of bit 0").
    pub(crate) fn move_right_to_left(item: u32, values: Option<fight::ItemValues>) -> Self {
        Self {
            away: vec![Hand::Right],
            takes: vec![(item, Hand::Left, values)],
            disarmed: false,
            ..Self::default()
        }
    }

    /// A non-hero creature equipping a picked-up ground item directly (`0x54ACC0`, `sdk_EQUIP`;
    /// docs/re/items.md, "The take"): shields, torches, bows, and crossbows into the left hand,
    /// other weapons into the right hand (or left when right is occupied and left is empty), and
    /// armour/jewels into worn equipment; `None` for non-equippable categories.
    pub(crate) fn equip_picked(
        item: u32,
        category: u8,
        kind: Option<u8>,
        values: Option<fight::ItemValues>,
        (left_occupied, right_occupied): (bool, bool),
    ) -> Option<Self> {
        let hand = match category {
            SHIELD => Some(Hand::Left),
            WEAPON => {
                let prefers_left = opensacred_rules::equipment::TORCHES.contains(&item)
                    || matches!(kind, Some(BOW | CROSSBOW));
                if prefers_left {
                    Some(Hand::Left)
                } else if !right_occupied {
                    Some(Hand::Right)
                } else if !left_occupied {
                    Some(Hand::Left)
                } else {
                    Some(Hand::Right)
                }
            }
            _ => None,
        };
        if let Some(hand) = hand {
            let occupied = match hand {
                Hand::Left => left_occupied,
                Hand::Right => right_occupied,
            };
            return Some(Self {
                away: if occupied { vec![hand] } else { Vec::new() },
                takes: vec![(item, hand, values)],
                ..Self::default()
            });
        }
        opensacred_rules::equipment::slot_for(category, |_| false)?;
        Some(Self {
            wears: vec![(item, category, None, values)],
            ..Self::default()
        })
    }

    /// Puts a picked-up weapon into the empty hand (`left` for slot 12, else right slot 13), for
    /// an inventoryless creature (`id >= 32`) in `0x558080`.
    pub(crate) fn equip_hand(item: u32, left: bool, values: Option<fight::ItemValues>) -> Self {
        let hand = if left { Hand::Left } else { Hand::Right };
        Self {
            takes: vec![(item, hand, values)],
            ..Self::default()
        }
    }

    /// Puts a picked-up non-weapon equipment item onto a creature's worn list, for an
    /// inventoryless creature (`id >= 32`) in `0x558080`.
    pub(crate) fn equip_worn(item: u32, category: u8, values: Option<fight::ItemValues>) -> Self {
        Self {
            wears: vec![(item, category, None, values)],
            ..Self::default()
        }
    }

    /// Combines another [`Rearms`] into this one so multiple picked-up items in one tick apply
    /// together without overwriting each other.
    pub(crate) fn merge(&mut self, other: Self) {
        for hand in other.away {
            if !self.away.contains(&hand) {
                self.away.push(hand);
            }
            self.takes.retain(|&(_, taken, _)| taken != hand);
        }
        self.takes.extend(other.takes);
        self.wears.extend(other.wears);
        self.disarmed |= other.disarmed;
    }

    /// A hireling's hands changed through its portrait or by a put-back (`0x6D6760`, `0x5563D0`,
    /// #1771): the items of the hands' slots `off` (12 the left, 13 the right) taken off, and each
    /// item of `takes` put into its slot, which empties first, with its values where they are
    /// given, else made at its level.
    pub(crate) fn handing(off: &[u8], takes: &[(u32, u8, Option<fight::ItemValues>)]) -> Self {
        let mut away: Vec<Hand> = Vec::new();
        for hand in off
            .iter()
            .chain(takes.iter().map(|(_, slot, _)| slot))
            .filter_map(|&slot| Hand::of_slot(slot))
        {
            if !away.contains(&hand) {
                away.push(hand);
            }
        }
        Self {
            away,
            takes: takes
                .iter()
                .filter_map(|&(item, slot, values)| Some((item, Hand::of_slot(slot)?, values)))
                .collect(),
            ..Self::default()
        }
    }
}

/// Disarms `entity` (`0x4E9900`): an NPC that is no follower of the
/// hero's and that the scripts keep to rise again (`+0x2B7` bit 8, [`RisesAgain`], #3088) throws
/// down what its right hand holds, else its left (the slots 13 and 12), from its
/// model's place, the item with its values ([`crate::drops::throw_disarmed`]); a living one's
/// values are made anew of what it holds then, of which it keeps a share
/// (`opensacred_rules::fight::disarmed`), a dying one's model alone goes. With its hands empty it
/// takes off what it wears of the slot 1, else the slot 0 (the armour, the helmet; #2816), from
/// its neck's bone ([`disarm_worn`]).
pub(crate) fn disarm(world: &mut bevy::prelude::World, entity: Entity) {
    if world.get::<crate::hero::Body>(entity).is_some()
        || world.get::<crate::followers::Follower>(entity).is_some()
        || world.get::<RisesAgain>(entity).is_some()
    {
        return;
    }
    let Some(arms) = world.get::<Arms>(entity) else {
        return;
    };
    let held = |hand: Hand| {
        arms.holding
            .iter()
            .find(|(held, _)| held.hand == hand)
            .map(|&(held, values)| (held, values))
    };
    let Some((held, values)) = held(Hand::Right).or_else(|| held(Hand::Left)) else {
        disarm_worn(world, entity);
        return;
    };
    let _ = throw_held(world, entity, (held, values), true);
}

/// Throws down what `entity`'s hand of the equipment's slot `slot` holds (`0x4E9900(slot)` for
/// melee disarming at `0x4EA7D0` and limb-severing at `0x550580`; docs/re/fight.md, "The
/// disarming"): refuses heroes, player followers, and [`RisesAgain`] creatures, skips the `-1`
/// branch's `fight::disarmed` stat multipliers, and returns the spawned ground item entity when an
/// item was thrown.
pub(crate) fn throw_hand(
    world: &mut bevy::prelude::World,
    entity: Entity,
    slot: u8,
) -> Option<Entity> {
    if world.get::<crate::hero::Body>(entity).is_some()
        || world.get::<crate::followers::Follower>(entity).is_some()
        || world.get::<RisesAgain>(entity).is_some()
    {
        return None;
    }
    let hand = Hand::of_slot(slot)?;
    let held = world.get::<Arms>(entity).and_then(|arms| {
        arms.holding
            .iter()
            .find(|(held, _)| held.hand == hand)
            .map(|&(held, values)| (held, values))
    })?;
    throw_held(world, entity, held, false)
}

/// What a creature holds in its hands and wears, each item with its values, those it is to take
/// or put on still among them, and each worn one's model, which an undead keeps as it rises or
/// changes its type, and a dead as the black magicians raise it, its object the same in the
/// original (`0x555C50` puts its items back, #3402, #3477; `0x523220`), and which the creature made
/// in its place holds and wears in place of its type's ([`KeptItems::give`], `undead::remake`).
#[derive(Clone, Debug, Default)]
pub(crate) struct KeptItems {
    pub(super) held: Vec<(u32, Hand, Option<fight::ItemValues>)>,
    pub(super) worn: Vec<(u32, u8, Option<Held>, Option<fight::ItemValues>)>,
}

impl KeptItems {
    /// What `entity` holds and wears and is to take and put on.
    pub(crate) fn of(world: &mut bevy::prelude::World, entity: Entity) -> Self {
        let mut pieces = world.query::<(&WornBy, &Piece)>();
        let mut models: Vec<Piece> = pieces
            .iter(world)
            .filter(|(by, piece)| by.0 == entity && !piece.mount.handed())
            .map(|(_, piece)| piece.clone())
            .collect();
        let mut shouldered = world.query::<(&Shouldered, &models::OrderedWith, &Piece)>();
        models.extend(
            shouldered
                .iter(world)
                .filter(|(_, by, piece)| by.0 == entity && !piece.mount.handed())
                .map(|(_, _, piece)| piece.clone()),
        );
        if let Some(equipment) = world.get::<Equipment>(entity) {
            models.extend(
                equipment
                    .0
                    .iter()
                    .filter(|equip| !equip.piece.mount.handed())
                    .map(|equip| equip.piece.clone()),
            );
        }
        let (mut held, mut worn) = world.get::<Arms>(entity).map_or_else(
            || (Vec::new(), Vec::new()),
            |arms| {
                let held: Vec<_> = arms
                    .holding
                    .iter()
                    .map(|(held, values)| (held.item, held.hand, *values))
                    .collect();
                let worn: Vec<_> = arms
                    .worn
                    .iter()
                    .map(|&(item, category, values)| {
                        let model = models
                            .iter()
                            .find(|piece| piece.item == item)
                            .map(Held::of_piece);
                        (item, category, model, values)
                    })
                    .collect();
                (held, worn)
            },
        );
        if let Some(rearms) = world.get::<Rearms>(entity) {
            held.retain(|(_, hand, _)| !rearms.away.contains(hand));
            held.extend(rearms.takes.iter().cloned());
            worn.extend(rearms.wears.iter().cloned());
        }
        Self { held, worn }
    }

    /// The items held, then the items worn, each its type.
    #[cfg(test)]
    pub(crate) fn items(&self) -> Vec<u32> {
        let held = self.held.iter().map(|&(item, _, _)| item);
        held.chain(self.worn.iter().map(|&(item, ..)| item))
            .collect()
    }

    /// Has `entity` hold and wear these items alone ([`Rearms`]), once it has a mind: what it held
    /// and wore before goes ([`strip`]).
    pub(crate) fn give(&self, world: &mut bevy::prelude::World, entity: Entity) {
        strip(world, entity);
        if let Ok(mut taker) = world.get_entity_mut(entity) {
            taker.insert(Rearms {
                away: vec![Hand::Left, Hand::Right],
                takes: self.held.clone(),
                wears: self.worn.clone(),
                ..Rearms::default()
            });
        }
    }
}

/// Throws down the item `held` with its values from `entity`'s hand ([`disarm`], [`throw_hand`]).
/// Applies `fight::disarmed`'s `-1` stat multipliers only when `apply_penalty` is true.
pub(super) fn throw_held(
    world: &mut bevy::prelude::World,
    entity: Entity,
    (held, values): (InHand, Option<fight::ItemValues>),
    apply_penalty: bool,
) -> Option<Entity> {
    let level = world.get::<ai::Mind>(entity).map_or(1, |mind| mind.level);
    let floor = world
        .get::<crowd::InTheWay>(entity)
        .and_then(|way| way.level);
    let mut models = world.query::<(Entity, &Wielded, &models::OrderedWith, &GlobalTransform)>();
    let model = models
        .iter(world)
        .find(|(_, wielded, by, _)| by.0 == entity && wielded.0 == held.hand)
        .map(|(model, _, _, at)| (model, at.translation()));
    let at = model.map(|(_, at)| at).or_else(|| {
        world
            .get::<GlobalTransform>(entity)
            .map(GlobalTransform::translation)
    })?;
    bevy::log::debug!("npcs: {entity} is disarmed of {}", held.item);
    if world.get::<Dies>(entity).is_some() {
        unwield_hand(world, entity, held.hand);
    } else if apply_penalty {
        world
            .entity_mut(entity)
            .insert(Rearms::disarm(Some(held.hand)));
    } else {
        world
            .entity_mut(entity)
            .insert(Rearms::empty_hand(held.hand));
    }
    match world.run_system_cached_with(
        crate::drops::throw_disarmed,
        ((held.item, level, values), (at, floor)),
    ) {
        Ok(item) => item,
        Err(error) => {
            bevy::log::warn!("npcs: {entity}'s weapon is not thrown down: {error}");
            None
        }
    }
}

/// Takes what the dead `entity`'s hand of the equipment's slot `slot` holds off its body: the
/// hand's model gone and the item out of its [`Arms`], nothing thrown down, its values left as
/// its death left them (a dead follower's given item thrown down, `mercenaries`, `0x54D380`).
pub(crate) fn unwield(world: &mut bevy::prelude::World, entity: Entity, slot: u8) {
    if let Some(hand) = Hand::of_slot(slot) {
        unwield_hand(world, entity, hand);
    }
}

/// Takes what `entity`'s hand `hand` holds off its body ([`unwield`]).
fn unwield_hand(world: &mut bevy::prelude::World, entity: Entity, hand: Hand) {
    let mut wielded = world.query::<(Entity, &Wielded, &models::OrderedWith)>();
    let models: Vec<Entity> = wielded
        .iter(world)
        .filter(|(_, held, by)| by.0 == entity && held.0 == hand)
        .map(|(model, ..)| model)
        .collect();
    for model in models {
        world.despawn(model);
    }
    if let Some(mut arms) = world.get_mut::<Arms>(entity) {
        arms.holding.retain(|(other, _)| other.hand != hand);
    }
}

/// Destroys every item that `entity` holds and wears, as the changeling's effect 20 does as it
/// changes the creature (`0x5848A8`, #3146): their models gone, out of its [`Arms`] and its
/// [`Equipment`], nothing thrown down; its values made anew without them once it has a mind again
/// ([`Rearms`] of both hands, which waits for it).
pub(crate) fn strip(world: &mut bevy::prelude::World, entity: Entity) {
    let mut wielded = world.query::<(Entity, &Wielded, &models::OrderedWith)>();
    let mut pieces = world.query::<(Entity, &WornBy, &Piece)>();
    let mut shouldered = world.query::<(Entity, &Shouldered, &models::OrderedWith)>();
    let mut models: Vec<Entity> = wielded
        .iter(world)
        .filter(|(_, _, by)| by.0 == entity)
        .map(|(model, ..)| model)
        .chain(
            pieces
                .iter(world)
                .filter(|(_, by, _)| by.0 == entity)
                .map(|(model, ..)| model),
        )
        .chain(
            shouldered
                .iter(world)
                .filter(|(_, _, by)| by.0 == entity)
                .map(|(model, ..)| model),
        )
        .collect();
    models.sort_unstable();
    models.dedup();
    for model in models {
        world.despawn(model);
    }
    if let Some(mut arms) = world.get_mut::<Arms>(entity) {
        bevy::log::debug!(
            "npcs: {entity}'s items go: {:?} held, {:?} worn",
            arms.holding
                .iter()
                .map(|(held, _)| held.item)
                .collect::<Vec<_>>(),
            arms.worn.iter().map(|&(item, ..)| item).collect::<Vec<_>>()
        );
        arms.holding.clear();
        arms.worn.clear();
    }
    if let Some(mut equipment) = world.get_mut::<Equipment>(entity) {
        equipment.0.clear();
    }
    world.entity_mut(entity).insert(Rearms {
        away: vec![Hand::Left, Hand::Right],
        ..Rearms::default()
    });
}

/// The equipment's slots whose worn item the disarming takes off where the hands are empty, in
/// turn: the armour's and the helmet's (`0x4E9900`).
pub(super) const DISARMED_WORN: [u8; 2] = [1, 0];

/// The bone from which the disarming throws an item that has no socket (`0x4E9900`).
pub(super) const DISARMED_FROM: &str = crate::making::NECK;

/// Takes off what `entity` wears of the slot 1, else 0 ([`DISARMED_WORN`]), as its disarming does
/// with its hands empty (`0x4E9900`, #2816): out of its [`Arms`] and its [`Equipment`], its model
/// gone, and thrown down from its neck's bone (else its own place) with its values; a living
/// one's values made anew of what it holds and wears then, of which it keeps a share
/// ([`Rearms::disarm`]).
pub(super) fn disarm_worn(world: &mut bevy::prelude::World, entity: Entity) {
    let Some(arms) = world.get::<Arms>(entity) else {
        return;
    };
    let slot_of = |category: u8| opensacred_rules::equipment::slot_for(category, |_| false);
    let Some((item, values)) = DISARMED_WORN.iter().find_map(|&slot| {
        arms.worn
            .iter()
            .find(|&&(_, category, _)| slot_of(category) == Some(slot))
            .map(|&(item, _, values)| (item, values))
    }) else {
        return;
    };
    let level = world.get::<ai::Mind>(entity).map_or(1, |mind| mind.level);
    let floor = world
        .get::<crowd::InTheWay>(entity)
        .and_then(|way| way.level);
    let Some(at) = bone_place(world, entity, DISARMED_FROM).or_else(|| {
        world
            .get::<GlobalTransform>(entity)
            .map(GlobalTransform::translation)
    }) else {
        return;
    };
    bevy::log::debug!("npcs: {entity} is disarmed of {item}, which it wore");
    let mut pieces = world.query::<(Entity, &WornBy, &Piece)>();
    let models: Vec<Entity> = pieces
        .iter(world)
        .filter(|(_, by, piece)| by.0 == entity && !piece.mount.handed() && piece.item == item)
        .map(|(model, ..)| model)
        .collect();
    for model in models {
        world.despawn(model);
    }
    if let Some(mut arms) = world.get_mut::<Arms>(entity)
        && let Some(index) = arms.worn.iter().position(|&(worn, ..)| worn == item)
    {
        arms.worn.remove(index);
    }
    if let Some(mut equipment) = world.get_mut::<Equipment>(entity) {
        equipment
            .0
            .retain(|equip| equip.piece.mount != Mount::Worn || equip.piece.item != item);
    }
    if world.get::<Dies>(entity).is_none() {
        world.entity_mut(entity).insert(Rearms::disarm(None));
    }
    if let Err(error) = world.run_system_cached_with(
        crate::drops::throw_disarmed,
        ((item, level, values), (at, floor)),
    ) {
        bevy::log::warn!("npcs: {entity}'s worn item is not thrown down: {error}");
    }
}

/// Where the bone `bone` of `entity`'s own skeleton is, not of a model it holds or wears.
pub(super) fn bone_place(world: &bevy::prelude::World, entity: Entity, bone: &str) -> Option<Vec3> {
    let mut stack = vec![entity];
    while let Some(next) = stack.pop() {
        if next != entity && world.get::<Piece>(next).is_some() {
            continue;
        }
        if world
            .get::<Name>(next)
            .is_some_and(|name| name.as_str() == bone)
        {
            return world
                .get::<GlobalTransform>(next)
                .map(GlobalTransform::translation);
        }
        stack.extend(world.get::<Children>(next).into_iter().flatten());
    }
    None
}

/// Changes the weapons of each NPC that rearms ([`Rearms`]): the items it puts away leave its
/// hands and their models go, the new item, made at its level (`0x5D5080`) unless it comes with
/// its values or was held before, goes into its hand with its model, what it puts on that goes
/// in no hand is worn, their models attached once its scene has spawned ([`Equip::taken`]), and
/// its attack, defence, damage and resistances, its hits' share, its
/// clips by the class of what it holds (`motions::Slots::stance`, `attacks`) and whether it
/// fights at range are made anew, a disarmed one keeping a share of its values alone.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(super) fn rearm(
    mut commands: Commands,
    (npcs, rules): (Res<Npcs>, Res<fight::Rules>),
    assets: Res<AssetServer>,
    mut armed: Query<(
        Entity,
        &Rearms,
        &mut Arms,
        &mut Npc,
        &mut ai::Mind,
        &mut fight::Combat,
        (
            Option<&mut Equipment>,
            Option<&WorldInstance>,
            Option<&crate::effects::Effects>,
        ),
        &Transform,
    )>,
    wielded: Query<(Entity, &Wielded, &models::OrderedWith)>,
    spawner: Res<WorldInstanceSpawner>,
) {
    for (
        entity,
        rearms,
        mut arms,
        mut npc,
        mut mind,
        mut combat,
        (equipment, instance, effects),
        transform,
    ) in &mut armed
    {
        commands.entity(entity).remove::<Rearms>();
        let before = arms.holding.clone();
        let gone = |hand: Hand| rearms.away.contains(&hand);
        let put_away: Vec<u32> = arms
            .holding
            .iter()
            .filter(|(held, _)| gone(held.hand))
            .map(|(held, _)| held.item)
            .collect();
        arms.holding.retain(|(held, _)| !gone(held.hand));
        for (model, held, _) in wielded.iter().filter(|(_, _, by)| by.0 == entity) {
            if gone(held.0) {
                commands.entity(model).despawn();
            }
        }
        let mut equipment = equipment;
        if let Some(equipment) = equipment.as_mut() {
            equipment
                .0
                .retain(|item| !item.piece.mount.handed() || !gone(item.piece.hand));
        }
        // Whether its scene has spawned, its bones there for what it takes ([`Equip::taken`]).
        let settled = instance.is_some_and(|instance| spawner.instance_is_ready(**instance));
        let grade = mind.level;
        let mut equips = Vec::new();
        for &(item, hand, given) in &rearms.takes {
            let Some(gear) = npcs.gear.get(&item) else {
                continue;
            };
            // An item it held before keeps its values (an `EquipNPC`'s, #2756), unless a fresh
            // elemental collapse (`damage_kind != 0`, e.g. a minimummy's thrown dagger) asks to
            // make it anew.
            let kept = (rearms.damage_kind == 0)
                .then(|| {
                    before
                        .iter()
                        .find(|(held, _)| held.item == item)
                        .and_then(|&(_, values)| values)
                })
                .flatten();
            let values = given.or(kept).or_else(|| {
                let (x, y) = paths::cell_of(transform.translation.x, transform.translation.z);
                let mut dice = spawning::Rng::of(
                    u32::try_from(x).unwrap_or(0),
                    u32::try_from(y).unwrap_or(0),
                    usize::try_from(item).unwrap_or(0),
                );
                npcs.items.make_or_kept_with_kind(
                    item,
                    grade,
                    (rules.difficulty(), 0),
                    rearms.damage_kind,
                    &mut dice,
                )
            });
            let held = InHand {
                item,
                category: gear.category,
                kind: gear.kind,
                hand,
            };
            arms.holding.push((held, values));
            if let Some(model) = &gear.model {
                let piece = Piece {
                    item,
                    model: model.clone(),
                    texture: gear.texture.clone(),
                    hand,
                    mount: Mount::held(item, gear.parent, gear.category),
                };
                equips.push(Equip::taken(piece, &assets, settled));
            }
        }
        // What it puts on that goes in no hand, with its values given, else made at its level,
        // its model on its skeleton.
        for (item, category, held, given) in &rearms.wears {
            let values = given.or_else(|| {
                let (x, y) = paths::cell_of(transform.translation.x, transform.translation.z);
                let mut dice = spawning::Rng::of(
                    u32::try_from(x).unwrap_or(0),
                    u32::try_from(y).unwrap_or(0),
                    usize::try_from(*item).unwrap_or(0),
                );
                npcs.items
                    .make_or_kept(*item, grade, (rules.difficulty(), 0), &mut dice)
            });
            arms.worn.push((*item, *category, values));
            if let Some(held) = held {
                equips.push(Equip::taken(held.piece(), &assets, settled));
            }
        }
        match equipment {
            Some(mut equipment) => equipment.0.extend(equips),
            None if !equips.is_empty() => {
                commands.entity(entity).insert(Equipment(equips));
            }
            None => {}
        }
        let list = effects
            .map(crate::effects::Effects::list)
            .unwrap_or_default();
        let (values, hits) = arms.fight_with(grade, &npcs.fight, &list);
        // Its pace by what it holds now and its active effects (`0x5796A0`, `0x537160`, #6151).
        let pace = values.0.pace_factor();
        let time = opensacred_rules::fight::time_factor(&list);
        repace(&mut mind, &mut npc, pace, time);
        *combat = values;
        // A disarmed one keeps a share of them (`0x4E9900`, #2298).
        if rearms.disarmed {
            combat.0 = opensacred_rules::fight::disarmed(combat.0);
        }
        npc.hits = hits;
        let in_hands: Vec<InHand> = arms.holding.iter().map(|&(held, _)| held).collect();
        npc.hands_empty = in_hands.is_empty();
        mind.ranged = ranged_of(&in_hands);
        // Its clips by what it holds now, a rider's from the saddle: its graph is made anew
        // (`animate`).
        if let Some(slots) = npcs.slots.get(&arms.model) {
            let class = class_of(&in_hands);
            npc.names = if mind.rides {
                ClipNames::riding(slots, class)
            } else {
                ClipNames::of(slots, class)
            }
            .of_creature(mind.creature);
            if !mind.rides {
                let speeds = npc
                    .names
                    .speeds(npcs.speeds_of(mind.creature).map(f32::from));
                let scale = npc.pace * npc.time;
                if scale <= f32::EPSILON {
                    mind.speed = 0.0;
                    mind.run = 0.0;
                    if let Some((before, ref mut stilled)) = npc.stilled {
                        *stilled = [speeds[0] * before, speeds[1] * before, stilled[2]];
                    }
                } else {
                    mind.speed = speeds[0] * scale;
                    mind.run = speeds[1] * scale;
                }
            }
            npc.graph = None;
            if let Some(player) = npc.player.take() {
                commands
                    .entity(player)
                    .remove::<(AnimationGraphHandle, AnimationTransitions)>();
            }
        }
        bevy::log::debug!(
            "npcs: {entity} of {} puts away {put_away:?} and holds {:?}, of class {}, at range \
             {}, its attack {:.0}",
            arms.base.id,
            in_hands.iter().map(|held| held.item).collect::<Vec<_>>(),
            class_of(&in_hands),
            mind.ranged,
            values.attack,
        );
    }
}
