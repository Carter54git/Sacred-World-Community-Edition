//! Fixed-width `u32` serialization adapters for `usize` fields in saved rule structures
//! (`PLAN.md` ADR-08), keeping save schemas identical across 32-bit, 64-bit, and WebAssembly
//! targets.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

fn to_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn from_u32<E: serde::de::Error>(value: u32) -> Result<usize, E> {
    usize::try_from(value).map_err(E::custom)
}

/// Serializes a `usize` as a fixed-width `u32` and reads it back.
pub(crate) mod index {
    use super::*;

    pub(crate) fn serialize<S: Serializer>(value: &usize, to: S) -> Result<S::Ok, S::Error> {
        to_u32(*value).serialize(to)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<usize, D::Error> {
        from_u32(u32::deserialize(from)?)
    }
}

/// Serializes a `[usize; 2]` as a fixed-width `[u32; 2]` and reads it back.
pub(crate) mod array2 {
    use super::*;

    pub(crate) fn serialize<S: Serializer>(values: &[usize; 2], to: S) -> Result<S::Ok, S::Error> {
        values.map(to_u32).serialize(to)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<[usize; 2], D::Error> {
        let raw = <[u32; 2]>::deserialize(from)?;
        Ok([from_u32(raw[0])?, from_u32(raw[1])?])
    }
}

/// Serializes a `[usize; 7]` as a fixed-width `[u32; 7]` and reads it back.
pub(crate) mod array7 {
    use super::*;

    pub(crate) fn serialize<S: Serializer>(values: &[usize; 7], to: S) -> Result<S::Ok, S::Error> {
        values.map(to_u32).serialize(to)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<[usize; 7], D::Error> {
        let raw = <[u32; 7]>::deserialize(from)?;
        Ok([
            from_u32(raw[0])?,
            from_u32(raw[1])?,
            from_u32(raw[2])?,
            from_u32(raw[3])?,
            from_u32(raw[4])?,
            from_u32(raw[5])?,
            from_u32(raw[6])?,
        ])
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Sample {
        #[serde(with = "crate::fixed::index")]
        single: usize,
        #[serde(with = "crate::fixed::array2")]
        pair: [usize; 2],
        #[serde(with = "crate::fixed::array7")]
        seven: [usize; 7],
    }

    #[test]
    fn roundtrips_indices_and_arrays_as_fixed_u32() {
        let sample = Sample {
            single: 42,
            pair: [3, 15],
            seven: [1, 19, 37, 55, 73, 91, 109],
        };
        let json = serde_json::to_string(&sample).expect("serializes");
        assert_eq!(
            json,
            r#"{"single":42,"pair":[3,15],"seven":[1,19,37,55,73,91,109]}"#
        );
        let back: Sample = serde_json::from_str(&json).expect("deserializes");
        assert_eq!(back, sample);
    }

    #[test]
    fn saturates_values_past_u32_max_and_rejects_out_of_range_u64() {
        let huge = Sample {
            single: usize::MAX,
            pair: [usize::MAX, 0],
            seven: [usize::MAX, 1, 2, 3, 4, 5, 6],
        };
        let json = serde_json::to_string(&huge).expect("serializes");
        let max = u32::MAX;
        assert_eq!(
            json,
            format!(r#"{{"single":{max},"pair":[{max},0],"seven":[{max},1,2,3,4,5,6]}}"#)
        );
        let overflow = format!(
            r#"{{"single":{},"pair":[0,0],"seven":[0,0,0,0,0,0,0]}}"#,
            u64::from(u32::MAX) + 1
        );
        assert!(serde_json::from_str::<Sample>(&overflow).is_err());
    }
}
