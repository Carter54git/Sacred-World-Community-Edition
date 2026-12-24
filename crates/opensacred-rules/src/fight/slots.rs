//! The skill slots' form in a save ([`super::Base::skills`], [`super::Base::levels`]): a tuple up
//! to the last slot that holds a value, read back at any length up to [`super::SLOTS`], the rest
//! empty, so that a save of the original's eight slots reads as one of more (PLAN.md ADR-08).

use std::fmt;

use serde::de::{self, SeqAccess, Visitor};
use serde::ser::SerializeTuple;
use serde::{Deserializer, Serializer};

use super::SLOTS;

/// Writes `slots` as a tuple of its values up to its last that is not 0.
pub fn serialize<S: Serializer>(slots: &[u8; SLOTS], serializer: S) -> Result<S::Ok, S::Error> {
    let len = slots
        .iter()
        .rposition(|&value| value != 0)
        .map_or(0, |at| at + 1);
    let mut tuple = serializer.serialize_tuple(len)?;
    for value in &slots[..len] {
        tuple.serialize_element(value)?;
    }
    tuple.end()
}

/// Reads a tuple of at most [`SLOTS`] values into the first slots, the others 0.
pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[u8; SLOTS], D::Error> {
    deserializer.deserialize_tuple(SLOTS, Slots)
}

/// The visitor of [`deserialize`].
struct Slots;

impl<'de> Visitor<'de> for Slots {
    type Value = [u8; SLOTS];

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "at most {SLOTS} skill slots")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut slots = [0; SLOTS];
        for (at, slot) in slots.iter_mut().enumerate() {
            match seq.next_element()? {
                Some(value) => *slot = value,
                None => return Ok(slots),
            }
            // A slot past the last is refused, not dropped.
            if at + 1 == SLOTS && seq.next_element::<u8>()?.is_some() {
                return Err(de::Error::invalid_length(SLOTS + 1, &self));
            }
        }
        Ok(slots)
    }
}
