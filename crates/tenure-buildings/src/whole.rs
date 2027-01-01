//! Whole numbers as the format of a tileset has them.

use std::fmt;

use serde::de::{Deserialize, Deserializer, Error, Unexpected, Visitor};

/// The greatest whole number that JavaScript keeps apart from the next: 2⁵³ − 1
pub const SAFE: u64 = (1 << 53) - 1;

/// A whole number from `LEAST` to `MOST`. JSON can write it as any number with the same value, such
/// as `1`, `1.0` or `1e0`, because JavaScript doesn't tell these apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub struct Whole<const LEAST: u64 = 0, const MOST: u64 = SAFE>(u64);

/// A whole number above 0
pub type Count = Whole<1>;

impl<const LEAST: u64, const MOST: u64> Whole<LEAST, MOST> {
    /// `None` if the number is out of range
    pub const fn new(n: u64) -> Option<Self> {
        if LEAST <= n && n <= MOST {
            Some(Self(n))
        } else {
            None
        }
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

impl<'de, const LEAST: u64, const MOST: u64> Deserialize<'de> for Whole<LEAST, MOST> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Number<const LEAST: u64, const MOST: u64>;
        impl<const LEAST: u64, const MOST: u64> Visitor<'_> for Number<LEAST, MOST> {
            type Value = Whole<LEAST, MOST>;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "a whole number from {LEAST} to {MOST}")
            }

            fn visit_u64<E: Error>(self, n: u64) -> Result<Self::Value, E> {
                let refused = || E::invalid_value(Unexpected::Unsigned(n), &self);
                Whole::new(n).ok_or_else(refused)
            }

            fn visit_i64<E: Error>(self, n: i64) -> Result<Self::Value, E> {
                let refused = || E::invalid_value(Unexpected::Signed(n), &self);
                u64::try_from(n)
                    .ok()
                    .and_then(Whole::new)
                    .ok_or_else(refused)
            }

            fn visit_f64<E: Error>(self, n: f64) -> Result<Self::Value, E> {
                let refused = || E::invalid_value(Unexpected::Float(n), &self);
                let whole = n.trunc() == n && (0.0..=SAFE as f64).contains(&n);
                let number = whole.then_some(n as u64).and_then(Whole::new);
                number.ok_or_else(refused)
            }
        }
        deserializer.deserialize_any(Number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::read;

    #[test]
    fn a_whole_number_can_be_written_in_any_way() {
        for text in ["1", "1.0", "1e0", "10e-1"] {
            assert_eq!(read::<Count>(text).unwrap().get(), 1, "{text}");
        }
        for text in ["4294967296", "9007199254740991", "9007199254740991.0"] {
            let expected: f64 = text.parse().unwrap();
            assert_eq!(
                read::<Count>(text).unwrap().get() as f64,
                expected,
                "{text}"
            );
        }
        assert_eq!(read::<Whole>("-0").unwrap().get(), 0);
    }

    #[test]
    fn a_number_that_is_out_of_range_or_not_whole_is_refused() {
        for text in [
            "0",
            "-1",
            "1.5",
            "9007199254740992",
            "9007199254740992.0",
            "1e300",
            "true",
        ] {
            let error = read::<Count>(text).unwrap_err().to_string();
            let expected = "expected a whole number from 1 to 9007199254740991";
            assert!(error.contains(expected), "{text}: {error}");
        }
        assert!(read::<Whole<1, 65535>>("65535").is_ok());
        assert!(read::<Whole<1, 65535>>("65536").is_err());
    }
}
