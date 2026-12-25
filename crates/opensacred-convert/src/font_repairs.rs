//! The repair of the fonts' line metrics that `ui` makes as it copies them (docs/02 §11;
//! docs/decisions/interface.md, "Descent of the Russian font below the line"): the Russian
//! release's `ANTQS__.TTF` gives its descent as a height above the base line, by which a line's
//! box ends over its letters' tails and cuts them off; `CAROLING.TTF` its typographic one alone.

use anyhow::{Context, Result};

/// Where the table directory of a font begins, and the size of its entries.
const DIRECTORY: usize = 12;
const ENTRY: usize = 16;
/// The tables that hold a descent, and its place in each: `hhea`'s and `OS/2`'s typographic one.
const DESCENTS: [(&[u8; 4], usize); 2] = [(b"hhea", 6), (b"OS/2", 70)];
/// The place in `head` of the adjustment that brings the font's sum to [`WHOLE`].
const ADJUSTMENT: usize = 8;
const WHOLE: u32 = 0xB1B0_AFBA;

fn array<const N: usize>(font: &[u8], at: usize) -> Result<[u8; N]> {
    font.get(at..at + N)
        .and_then(|bytes| bytes.try_into().ok())
        .with_context(|| format!("the font ends before its byte {}", at + N))
}

fn word(font: &[u8], at: usize) -> Result<u32> {
    array(font, at).map(u32::from_be_bytes)
}

/// The directory's entry of the table `tag`, and the table's place and length.
fn table(font: &[u8], tag: &[u8; 4]) -> Result<(usize, usize, usize)> {
    let count = usize::from(u16::from_be_bytes(array(font, 4)?));
    for entry in (0..count).map(|k| DIRECTORY + k * ENTRY) {
        if &array::<4>(font, entry)? == tag {
            let place = usize::try_from(word(font, entry + 8)?)?;
            return Ok((entry, place, usize::try_from(word(font, entry + 12)?)?));
        }
    }
    anyhow::bail!("the font has no table `{}`", tag.escape_ascii())
}

/// The sum of `bytes` as big-endian words, the last filled up with zeros.
fn sum(bytes: &[u8]) -> u32 {
    bytes.chunks(4).fold(0, |sum, chunk| {
        let mut word = [0; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

/// Turns the descents of `font` that stand above the base line to below it, with the font's
/// sums; whether there were any.
pub fn repair(font: &mut [u8]) -> Result<bool> {
    let mut repaired = false;
    for (tag, field) in DESCENTS {
        let (entry, place, length) = table(font, tag)?;
        let descent = i16::from_be_bytes(array(font, place + field)?);
        if descent <= 0 {
            continue;
        }
        font[place + field..place + field + 2].copy_from_slice(&(-descent).to_be_bytes());
        let bytes = font
            .get(place..place + length)
            .context("a table ends past the font")?;
        let sum = sum(bytes);
        font[entry + 4..entry + 8].copy_from_slice(&sum.to_be_bytes());
        repaired = true;
    }
    if repaired {
        let at = table(font, b"head")?.1 + ADJUSTMENT;
        array::<4>(font, at)?;
        font[at..at + 4].fill(0);
        let adjustment = WHOLE.wrapping_sub(sum(font));
        font[at..at + 4].copy_from_slice(&adjustment.to_be_bytes());
    }
    Ok(repaired)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A font of the tables `head`, `hhea` and `OS/2`, all zeros but the two descents.
    fn font(descent: i16) -> Vec<u8> {
        let tables: [(&[u8; 4], usize); 3] = [(b"OS/2", 80), (b"head", 56), (b"hhea", 36)];
        let mut font = vec![0; DIRECTORY + tables.len() * ENTRY];
        font[5] = 3;
        for (k, (tag, length)) in tables.into_iter().enumerate() {
            let entry = DIRECTORY + k * ENTRY;
            let place = u32::try_from(font.len()).unwrap();
            font[entry..entry + 4].copy_from_slice(tag);
            font[entry + 8..entry + 12].copy_from_slice(&place.to_be_bytes());
            let size = u32::try_from(length).unwrap();
            font[entry + 12..entry + 16].copy_from_slice(&size.to_be_bytes());
            font.resize(font.len() + length, 0);
        }
        for (tag, field) in DESCENTS {
            let at = table(&font, tag).unwrap().1 + field;
            font[at..at + 2].copy_from_slice(&descent.to_be_bytes());
        }
        font
    }

    #[test]
    fn a_descent_above_the_line_goes_below_it() {
        let mut font = font(210);
        assert!(repair(&mut font).unwrap());
        for (tag, field) in DESCENTS {
            let (entry, place, length) = table(&font, tag).unwrap();
            let descent = i16::from_be_bytes(array(&font, place + field).unwrap());
            assert_eq!(descent, -210);
            assert_eq!(
                word(&font, entry + 4).unwrap(),
                sum(&font[place..place + length])
            );
        }
        assert_eq!(sum(&font), WHOLE);
        assert!(!repair(&mut font).unwrap(), "once is enough");
    }

    #[test]
    fn a_sound_font_stays_as_it_is_and_a_short_one_is_an_error() {
        let sound = font(-210);
        let mut same = sound.clone();
        assert!(!repair(&mut same).unwrap());
        assert_eq!(same, sound);
        assert!(repair(&mut font(210)[..100]).is_err());
    }
}
