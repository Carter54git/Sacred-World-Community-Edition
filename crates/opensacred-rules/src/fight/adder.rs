//! The effects' adder (`0x582D50`; docs/re/arts.md, "The effects"): [`TimedEffect`] over an
//! entry of a creature's list of timed effects, and its cases by the effect's id
//! ([`takes_effect`], [`add_effect`], [`add_poison`], [`add_wound`], [`add_spare`],
//! [`add_alone`], [`add_knock_out`], [`last_keyed`]).

use super::*;

/// An entry of a creature's list of timed effects (`0x582D50`): its [`Effect`], the seconds it
/// still holds, and the creature that gave it, if any.
pub trait TimedEffect {
    /// How the caller identifies the creature that gave an effect.
    type Source: Copy + PartialEq;

    /// Constructs a new entry of `effect` for `left` seconds from `source`.
    fn new(effect: Effect, left: f32, source: Option<Self::Source>) -> Self;

    /// The entry's effect.
    fn effect(&self) -> &Effect;

    /// The entry's effect, mutable.
    fn effect_mut(&mut self) -> &mut Effect;

    /// The seconds it still holds.
    fn left(&self) -> f32;

    /// The seconds it still holds, mutable.
    fn left_mut(&mut self) -> &mut f32;

    /// The creature that gave it, if any.
    fn source(&self) -> Option<Self::Source>;

    /// The creature that gave it, mutable.
    fn source_mut(&mut self) -> &mut Option<Self::Source>;
}

/// Whether the adder appends `effect` for `seconds` (`0x582D50`): where one of its id held alone
/// holds, it renews that one's seconds to `seconds` or is refused ([`alone`]), and where none
/// holds a 40 of less than a second is refused ([`refused_first`]).
pub fn takes_effect<E: TimedEffect>(list: &mut [E], effect: Effect, seconds: f32) -> bool {
    let held = list.iter_mut().find(|timed| timed.effect().id == effect.id);
    match (alone(effect.id), held) {
        (Some(Alone::Renewed), Some(held)) => {
            *held.left_mut() = seconds;
            false
        }
        (Some(Alone::Refused), Some(_)) => false,
        (_, None) => !refused_first(effect.id, seconds),
        (None, Some(_)) => true,
    }
}

/// Adds `effect` from `source` for `seconds` at the list's end (`0x582D50`), held alone as
/// [`takes_effect`] holds it; whether a new entry was appended.
pub fn add_effect<E: TimedEffect>(
    list: &mut Vec<E>,
    effect: Effect,
    seconds: f32,
    source: Option<E::Source>,
) -> bool {
    if takes_effect(list, effect, seconds) {
        list.push(E::new(effect, seconds, source));
        true
    } else {
        false
    }
}

/// Adds a strike's poison from `source` as `0x582D50` adds the effect 30 (`0x583E40`): to the
/// first effect 30 that holds, unless `source` gave it, both doses spread over the longer time and
/// the source the larger dose's, its whole value as it was ([`poison_added`],
/// [`poison_outweighs`]); else at the list's end, slowing by its whole value and gathering from
/// its key (`Effect::art`, `+0x1C`). Whether it changed the list.
pub fn add_poison<E: TimedEffect>(list: &mut Vec<E>, poison: Poison, source: E::Source) -> bool {
    let held = list
        .iter_mut()
        .find(|timed| timed.effect().id == effects::SLOWS);
    let Some(timed) = held else {
        list.push(E::new(
            Effect {
                whole: poison.whole,
                art: poison.gathered,
                ..Effect::new(effects::SLOWS, poison.value)
            },
            poison.seconds,
            Some(source),
        ));
        return true;
    };
    if timed.source() == Some(source) {
        return false;
    }
    let was = (timed.effect().value, timed.left());
    let added = (poison.value, poison.seconds);
    if poison_outweighs(was, added) {
        *timed.source_mut() = Some(source);
    }
    let (value, left) = poison_added(was, added);
    timed.effect_mut().value = value;
    *timed.left_mut() = left;
    true
}

/// Adds a strike's open wound from `source` ([`open_wound`]): the effect [`crate::arts::BLEEDS`]
/// of the value `value` for `seconds`, unless it bleeds already. Whether it went.
pub fn add_wound<E: TimedEffect>(
    list: &mut Vec<E>,
    value: f32,
    seconds: f32,
    source: E::Source,
) -> bool {
    if list
        .iter()
        .any(|timed| timed.effect().id == crate::arts::BLEEDS)
    {
        return false;
    }
    list.push(E::new(
        Effect::new(crate::arts::BLEEDS, value),
        seconds,
        Some(source),
    ));
    true
}

/// Adds a strike's effect [`SPARED_BY_FIRE`] from `source` as `0x582D50` adds case 38
/// (`0x583173`–`0x583480`; docs/re/sets.md, "Sets 27 and 31's burn (effect 38)"): an existing
/// effect 38 from the same `source` discards the new call (`false`); one from another source
/// merges both doses over the longer time and takes the larger dose's source (`true`, keeping its
/// whole value and gathered key; [`poison_added`], [`poison_outweighs`]); else appends a new
/// entry at the list's end (`true`).
pub fn add_spare<E: TimedEffect>(list: &mut Vec<E>, spare: Spared, source: E::Source) -> bool {
    let held = list
        .iter_mut()
        .find(|timed| timed.effect().id == SPARED_BY_FIRE);
    let Some(timed) = held else {
        list.push(E::new(
            Effect {
                whole: spare.whole,
                art: spare.gathered,
                ..Effect::new(SPARED_BY_FIRE, spare.value)
            },
            spare.seconds,
            Some(source),
        ));
        return true;
    };
    if timed.source() == Some(source) {
        return false;
    }
    let was = (timed.effect().value, timed.left());
    let added = (spare.value, spare.seconds);
    if poison_outweighs(was, added) {
        *timed.source_mut() = Some(source);
    }
    let (value, left) = poison_added(was, added);
    timed.effect_mut().value = value;
    *timed.left_mut() = left;
    true
}

/// Adds a potion's effect 33 for `seconds` as `0x582D50` does (`0x584328`): one of the same whole
/// value alone, which keeps its place and value and takes the longer time.
pub fn add_alone<E: TimedEffect>(list: &mut Vec<E>, effect: Effect, seconds: f32) {
    let held = list
        .iter_mut()
        .find(|timed| timed.effect().id == effect.id && timed.effect().whole == effect.whole);
    match held {
        Some(timed) => *timed.left_mut() = timed.left().max(seconds),
        None => {
            add_effect(list, effect, seconds, None);
        }
    }
}

/// Adds the butterflies' effect [`effects::KNOCKOUT`] `effect` for `seconds` as `0x582D50` does
/// (`0x58437C`): to the first that holds, its seconds then `seconds`, its art grown by `effect`'s
/// where that is the larger, its value the larger of the two; else at the list's end. The art
/// that its butterflies then take (`0x584528`): the one that holds, else `effect`'s.
pub fn add_knock_out<E: TimedEffect>(list: &mut Vec<E>, effect: Effect, seconds: f32) -> u32 {
    let held = list.iter_mut().find(|timed| timed.effect().id == effect.id);
    let Some(timed) = held else {
        add_effect(list, effect, seconds, None);
        return effect.art;
    };
    *timed.left_mut() = seconds;
    if timed.effect().art < effect.art {
        timed.effect_mut().art = timed.effect().art.saturating_add(effect.art);
    }
    timed.effect_mut().value = timed.effect().value.max(effect.value);
    timed.effect().art
}

/// The place of the last effect of `id` keyed by `art`, the latest given.
pub fn last_keyed<E: TimedEffect>(list: &[E], id: u32, art: u32) -> Option<usize> {
    list.iter()
        .rposition(|timed| timed.effect().id == id && timed.effect().art == art)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Entry {
        effect: Effect,
        left: f32,
        source: Option<u32>,
    }

    impl TimedEffect for Entry {
        type Source = u32;

        fn new(effect: Effect, left: f32, source: Option<u32>) -> Self {
            Self {
                effect,
                left,
                source,
            }
        }

        fn effect(&self) -> &Effect {
            &self.effect
        }

        fn effect_mut(&mut self) -> &mut Effect {
            &mut self.effect
        }

        fn left(&self) -> f32 {
            self.left
        }

        fn left_mut(&mut self) -> &mut f32 {
            &mut self.left
        }

        fn source(&self) -> Option<u32> {
            self.source
        }

        fn source_mut(&mut self) -> &mut Option<u32> {
            &mut self.source
        }
    }

    #[test]
    fn takes_and_add_effect_renew_refuse_and_stack_by_id() {
        let mut list: Vec<Entry> = Vec::new();
        // A first effect 40 of less than a second is refused; at 1.0 s it is taken.
        assert!(!add_effect(
            &mut list,
            Effect::new(effects::KEPT, 0.2),
            0.9,
            None
        ));
        assert!(list.is_empty());
        assert!(add_effect(
            &mut list,
            Effect::new(effects::KEPT, 0.2),
            1.0,
            Some(1)
        ));
        // A second 40 renews the first's seconds alone and keeps its value and source.
        assert!(!add_effect(
            &mut list,
            Effect::new(effects::KEPT, 0.8),
            4.0,
            Some(2)
        ));
        assert_eq!(list.len(), 1);
        assert_eq!(
            (list[0].effect.value, list[0].left, list[0].source),
            (0.2, 4.0, Some(1))
        );
        // A second 28 is refused, keeping the first's seconds.
        assert!(add_effect(
            &mut list,
            Effect::new(effects::SPEEDS, 1.5),
            8.0,
            None
        ));
        assert!(!add_effect(
            &mut list,
            Effect::new(effects::SPEEDS, 2.0),
            20.0,
            None
        ));
        assert_eq!(list.len(), 2);
        assert_eq!((list[1].effect.value, list[1].left), (1.5, 8.0));
        // Ordinary effects stack as they come.
        assert!(add_effect(
            &mut list,
            Effect::new(effects::ATTACK, 0.3),
            10.0,
            None
        ));
        assert!(add_effect(
            &mut list,
            Effect::new(effects::ATTACK, 0.5),
            15.0,
            Some(7)
        ));
        assert_eq!(list.len(), 4);
        assert_eq!(list[3].source, Some(7));
    }

    #[test]
    fn add_poison_merges_only_from_another_source_and_keeps_the_larger_doses_giver() {
        let poison = |whole, value, seconds, gathered| Poison {
            whole,
            value,
            seconds,
            gathered,
        };
        let mut list: Vec<Entry> = Vec::new();
        // Other effects before poison stay untouched.
        add_effect(&mut list, Effect::new(effects::ATTACK, 0.1), 5.0, None);
        assert!(add_poison(&mut list, poison(10, 2.0, 3.0, 7), 1));
        assert_eq!(list.len(), 2);
        assert_eq!(
            (
                list[1].effect.id,
                list[1].effect.whole,
                list[1].effect.art,
                list[1].source
            ),
            (effects::SLOWS, 10, 7, Some(1))
        );
        // Same source adds nothing.
        assert!(!add_poison(&mut list, poison(20, 9.0, 9.0, 0), 1));
        assert_eq!((list[1].effect.value, list[1].left), (2.0, 3.0));
        // Smaller dose from another source merges without taking over the source.
        assert!(add_poison(&mut list, poison(99, 1.0, 2.0, 0), 2));
        assert_eq!(list[1].source, Some(1));
        assert_eq!(list[1].effect.whole, 10);
        // Larger dose from another source takes over the source.
        assert!(add_poison(&mut list, poison(99, 5.0, 6.0, 0), 3));
        assert_eq!(list[1].source, Some(3));
        assert_eq!(list[1].left, 6.0);
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn add_wound_adds_once_until_bleeding_ends() {
        let mut list: Vec<Entry> = Vec::new();
        add_effect(&mut list, Effect::new(effects::ATTACK, 0.1), 5.0, None);
        assert!(add_wound(&mut list, 12.0, 6.0, 4));
        assert!(!add_wound(&mut list, 30.0, 10.0, 5));
        assert_eq!(list.len(), 2);
        assert_eq!(
            (
                list[1].effect.id,
                list[1].effect.value,
                list[1].left,
                list[1].source
            ),
            (crate::arts::BLEEDS, 12.0, 6.0, Some(4))
        );
    }

    #[test]
    fn add_spare_discards_same_source_and_merges_another() {
        let spare = |whole, value, seconds, gathered| Spared {
            whole,
            value,
            seconds,
            gathered,
        };
        let mut list: Vec<Entry> = Vec::new();
        add_effect(&mut list, Effect::new(effects::ATTACK, 0.1), 5.0, Some(1));
        assert!(add_spare(&mut list, spare(18, 2.0, 3.0, 3), 1));
        assert_eq!(list.len(), 2);
        assert_eq!(
            (
                list[1].effect.id,
                list[1].effect.whole,
                list[1].effect.value,
                list[1].effect.art,
                list[1].left,
                list[1].source,
            ),
            (SPARED_BY_FIRE, 18, 2.0, 3, 3.0, Some(1))
        );
        // Same source is discarded without refreshing seconds or value.
        assert!(!add_spare(&mut list, spare(99, 9.0, 9.0, 9), 1));
        assert_eq!(list.len(), 2);
        assert_eq!(
            (list[1].effect.value, list[1].left, list[1].source),
            (2.0, 3.0, Some(1))
        );
        // Smaller dose from another source merges without replacing source or whole.
        assert!(add_spare(&mut list, spare(99, 1.0, 2.0, 9), 2));
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].source, Some(1));
        assert_eq!(list[1].effect.whole, 18);
        assert_eq!(list[1].effect.art, 3);
        assert!((list[1].effect.value - (2.0 + 2.0 / 3.0)).abs() < 1e-6);
        assert_eq!(list[1].left, 3.0);
        // Larger dose from another source takes over source and lengthens time.
        assert!(add_spare(&mut list, spare(77, 5.0, 6.0, 5), 3));
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].source, Some(3));
        assert_eq!(list[1].left, 6.0);
        assert_eq!(list[1].effect.whole, 18);
        assert!((list[1].effect.value - ((2.0 + 2.0 / 3.0) * 0.5 + 5.0)).abs() < 1e-5);
    }

    #[test]
    fn add_alone_keeps_one_per_id_and_whole_with_the_longer_time() {
        let potion = |whole, value| Effect {
            whole,
            ..Effect::new(effects::DAMAGE_OF, value)
        };
        let mut list: Vec<Entry> = Vec::new();
        add_effect(
            &mut list,
            Effect {
                whole: 5,
                ..Effect::new(effects::ATTACK, 0.1)
            },
            5.0,
            None,
        );
        add_alone(&mut list, potion(5, 0.5), 60.0);
        add_alone(&mut list, potion(4, 0.8), 30.0);
        add_alone(&mut list, potion(5, 0.9), 90.0);
        add_alone(&mut list, potion(4, 0.9), 10.0);
        assert_eq!(list.len(), 3);
        assert_eq!(
            (list[1].effect.whole, list[1].effect.value, list[1].left),
            (5, 0.5, 90.0)
        );
        assert_eq!(
            (list[2].effect.whole, list[2].effect.value, list[2].left),
            (4, 0.8, 30.0)
        );
    }

    #[test]
    fn add_knock_out_renews_seconds_grows_larger_art_and_keeps_larger_value() {
        let of = |art, value| Effect {
            art,
            ..Effect::new(effects::KNOCKOUT, value)
        };
        let mut list: Vec<Entry> = Vec::new();
        add_effect(&mut list, Effect::new(effects::ATTACK, 0.1), 5.0, None);
        assert_eq!(add_knock_out(&mut list, of(500, 10.0), 10.0), 500);
        assert_eq!(list.len(), 2);
        list[1].left = 3.0;
        // Equal or smaller art does not grow it; larger value replaces the smaller.
        assert_eq!(add_knock_out(&mut list, of(500, 15.0), 8.0), 500);
        assert_eq!(
            (list[1].left, list[1].effect.art, list[1].effect.value),
            (8.0, 500, 15.0)
        );
        assert_eq!(add_knock_out(&mut list, of(400, 5.0), 6.0), 500);
        assert_eq!(
            (list[1].left, list[1].effect.art, list[1].effect.value),
            (6.0, 500, 15.0)
        );
        // Strictly larger art adds onto the held art.
        assert_eq!(add_knock_out(&mut list, of(600, 20.0), 12.0), 1100);
        assert_eq!(
            (list[1].left, list[1].effect.art, list[1].effect.value),
            (12.0, 1100, 20.0)
        );
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn last_keyed_returns_the_latest_entry_matching_id_and_art() {
        let keyed = |id, art| Effect {
            art,
            ..Effect::new(id, 0.0)
        };
        let mut list: Vec<Entry> = Vec::new();
        add_effect(&mut list, keyed(1, 10), 5.0, None);
        add_effect(&mut list, keyed(2, 10), 5.0, None);
        add_effect(&mut list, keyed(1, 20), 5.0, None);
        add_effect(&mut list, keyed(1, 10), 5.0, None);
        assert_eq!(last_keyed(&list, 1, 10), Some(3));
        assert_eq!(last_keyed(&list, 2, 10), Some(1));
        assert_eq!(last_keyed(&list, 1, 20), Some(2));
        assert_eq!(last_keyed(&list, 1, 99), None);
        assert_eq!(last_keyed(&list, 99, 10), None);
    }
}
