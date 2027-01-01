//! Choices that depend only on a building's seed and on what each is for.

use std::fmt;

use crate::catalogue::Dimension;
use crate::failure::Rejection;
use crate::geometry::between;

/// The part of a building that a choice is for. A place that doesn't apply is `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// Counted from 0
    pub range: Option<usize>,
    /// The number of the footprint's edge
    pub edge: Option<usize>,
    /// Counted from 1
    pub storey: Option<usize>,
    /// Counted from 0
    pub bay: Option<usize>,
}

/// Its numbers as `range/edge/storey/bay`, with `-` for any that is absent
impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, number) in [self.range, self.edge, self.storey, self.bay]
            .iter()
            .enumerate()
        {
            f.write_str(if i > 0 { "/" } else { "" })?;
            match number {
                Some(number) => number.fmt(f)?,
                None => f.write_str("-")?,
            }
        }
        Ok(())
    }
}

/// The number that a building's seed gives for a purpose. It is the low half of
/// `tenure_core::random::text_key` for the text `seed/range/edge/storey/bay/purpose`.
pub fn word(seed: u32, purpose: &str, place: Place) -> u32 {
    text_word(&format!("{seed}/{place}/{purpose}"))
}

/// The low 32 bits of `tenure_core::random::text_key`, for example for a city's visual seeds.
pub fn text_word(key: &str) -> u32 {
    // 64-bit FNV-1a, whose bits are then mixed as SplitMix64 does
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in key.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    (hash ^ (hash >> 31)) as u32
}

/// As [`word`], but from 0 up to 1
pub fn draw(seed: u32, purpose: &str, place: Place) -> f64 {
    f64::from(word(seed, purpose, place)) / 4_294_967_296.0
}

/// The place of the weight that a number from 0 up to 1 falls to. Fails if no weight is above 0.
pub fn weighted(weights: &[f64], u: f64) -> Result<usize, Rejection> {
    let mut target = u * weights.iter().fold(0.0, |sum, w| sum + w);
    for (i, weight) in weights.iter().enumerate() {
        target -= weight;
        if target < 0.0 {
            return Ok(i);
        }
    }
    Err(Rejection("Invalid weight vector".to_owned()))
}

impl Dimension {
    /// The least and the greatest
    pub(crate) fn bounds(self) -> [f64; 2] {
        match self {
            Dimension::Fixed(size) => [size, size],
            Dimension::Between(bounds) => bounds,
        }
    }

    /// The dimension that a number from 0 up to 1 stands for
    pub(crate) fn sample(self, u: f64) -> f64 {
        between(self.bounds(), u)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn words_are_the_low_half_of_the_text_key() {
        let place = Place {
            range: Some(0),
            bay: Some(12),
            ..Place::default()
        };
        for (place, key) in [
            (Place::default(), "517742415/-/-/-/-/façade"),
            (place, "517742415/0/-/-/12/façade"),
        ] {
            let expected = tenure_core::random::text_key(key) as u32;
            assert_eq!(word(517742415, "façade", place), expected, "{key}");
        }
    }
}
