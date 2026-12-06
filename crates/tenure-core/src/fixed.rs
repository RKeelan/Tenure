//! Fixed-point amounts of coin, quantity and price.
//!
//! - [`Coin`] is a whole number of the smallest unit of coin the ruleset declares, such as a
//!   quarter of an as or half a denier. Every balance, wage, rent, levy and total is a `Coin`.
//! - [`Quantity`] is a whole number of a good's unit, as the ruleset declares it for that good.
//! - [`Price`] is coin per unit of a good, with 32 fractional bits, so it can be far finer than
//!   the smallest coin. There is one price for each good in the city.
//!
//! All three are signed, so a difference between two balances, totals or prices is a value of
//! the same type.
//!
//! # The rounding rule
//!
//! The coin a price times a quantity comes to, [`Price::cost`], is the exact product rounded to
//! the nearest whole unit of coin, with halves rounded to the even unit (banker's rounding).
//! [`Price::from_ratio`] and [`Price::checked_mul_ratio`] round in the same way to the nearest
//! 2⁻³² of a unit of coin. This is the only rounding in the module:
//!
//! - It is symmetric: the cost of `-q` is minus the cost of `q`, so reversing a movement reverses
//!   its coin exactly.
//! - It is unbiased: across many movements it rounds up as often as down, so totals by period do
//!   not drift from price times quantity, and a price adjusted by a ratio every day does not
//!   creep in one direction.
//! - A purchase of goods worth less than half the smallest coin costs nothing, and one worth
//!   exactly half costs nothing or one unit as the even rule decides.
//!
//! Coin is conserved because a movement computes its cost once and moves that [`Coin`]: the
//! same value leaves one balance and arrives in another. Rounding never creates or destroys
//! coin, but the cost of a movement depends on how it is divided: buying 3 units at a price of
//! half a coin costs 2, while buying them one at a time costs 0 each. A system therefore rounds
//! once for each movement it records, never for parts of it.
//!
//! To divide an amount among several parties, such as stock rationed in proportion to what each
//! buyer sought or a levy apportioned by assessed wealth, use [`Coin::apportion`] or
//! [`Quantity::apportion`], whose shares always sum exactly to the whole.
//!
//! # Overflow
//!
//! `Coin` and `Quantity` are 64-bit, and products are formed in 128 bits before rounding. The
//! operators (`+`, `-`, unary `-`, `* i64`, `Price * Quantity` and `Sum`) panic on overflow in
//! every build profile, since a wrapped balance would silently break the conservation of coin.
//! The `checked_` methods return `None` instead, for code that has a sensible response.
//!
//! The limits are far from anything a city reaches. A 64-bit amount holds up to about 9.2 × 10¹⁸
//! units. At the design ceiling of 250,000 people, an income of 10 million of the smallest unit a
//! year for every person (625,000 sestertii, in quarters of an as) accumulated for a thousand
//! years is 2.5 × 10¹⁵, more than three thousand times below the limit. A price holds up to
//! 2³¹ − 1, about 2.1 billion, of the smallest unit of coin per unit of a good.
//!
//! # Why the price is binary
//!
//! A price has 32 binary fractional bits rather than a decimal scale. Rounding a product to whole
//! coin is then a shift and a mask, with no division, which matters because the cost of a
//! purchase is computed for every household every day. A step of 2⁻³² of a coin lets the daily
//! damped adjustment move even the price of a cheap good by a small fraction, and a price read
//! from a ruleset as a decimal is rounded once, on load, to within 2⁻³³ of a coin, which changes
//! the cost of fewer than 2³² units by less than half a coin.

use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// An amount of coin, as a whole number of the smallest unit of coin the ruleset declares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Coin(pub i64);

/// An amount of a good, as a whole number of the unit the ruleset declares for that good.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Quantity(pub i64);

/// A value that can weight the shares of [`Coin::apportion`] and [`Quantity::apportion`].
pub trait Weight: Copy {
    /// The weight as an integer. A share is in proportion to it.
    fn weight(self) -> i64;
}

impl Weight for i64 {
    fn weight(self) -> i64 {
        self
    }
}

impl Weight for u32 {
    fn weight(self) -> i64 {
        i64::from(self)
    }
}

impl Weight for Coin {
    fn weight(self) -> i64 {
        self.0
    }
}

impl Weight for Quantity {
    fn weight(self) -> i64 {
        self.0
    }
}

macro_rules! integer_amount {
    ($name:ident, $what:literal) => {
        impl $name {
            #[doc = concat!("No ", $what, ".")]
            pub const ZERO: Self = Self(0);
            #[doc = concat!("The largest amount of ", $what, ".")]
            pub const MAX: Self = Self(i64::MAX);
            #[doc = concat!("The most negative amount of ", $what, ".")]
            pub const MIN: Self = Self(i64::MIN);

            /// The sum, or `None` on overflow.
            #[inline]
            #[must_use]
            pub const fn checked_add(self, other: Self) -> Option<Self> {
                match self.0.checked_add(other.0) {
                    Some(v) => Some(Self(v)),
                    None => None,
                }
            }

            /// The difference, or `None` on overflow.
            #[inline]
            #[must_use]
            pub const fn checked_sub(self, other: Self) -> Option<Self> {
                match self.0.checked_sub(other.0) {
                    Some(v) => Some(Self(v)),
                    None => None,
                }
            }

            /// The negation, or `None` on overflow.
            #[inline]
            #[must_use]
            pub const fn checked_neg(self) -> Option<Self> {
                match self.0.checked_neg() {
                    Some(v) => Some(Self(v)),
                    None => None,
                }
            }

            /// The amount times a whole number, or `None` on overflow.
            #[inline]
            #[must_use]
            pub const fn checked_mul(self, factor: i64) -> Option<Self> {
                match self.0.checked_mul(factor) {
                    Some(v) => Some(Self(v)),
                    None => None,
                }
            }

            #[doc = concat!(
                "Divides this amount of ", $what, " into one share for each weight, in ",
                "proportion to the weights, so that the shares sum exactly to the amount.\n\n",
                "Each share is the exact quota, the amount times its weight over the sum of the ",
                "weights, rounded down or up, by the largest-remainder method: every share is ",
                "first rounded down, and the units left over go one each to the shares with the ",
                "largest fractional parts, ties going to the earliest weight. So each share is ",
                "within one unit of its quota, a share with weight zero is zero, and no share ",
                "exceeds its weight when the amount is no more than the sum of the weights, as ",
                "when a short stock is rationed in proportion to what each buyer sought. A ",
                "negative amount is divided as its magnitude is and the shares negated.\n\n",
                "Returns `None` if there are no weights, a weight is negative, or the weights ",
                "sum to zero. It allocates the result, and a second vector when units are left ",
                "over.",
            )]
            #[must_use]
            pub fn apportion<W: Weight>(self, weights: &[W]) -> Option<Vec<Self>> {
                apportion(self.0, weights).map(|shares| shares.into_iter().map(Self).collect())
            }
        }

        impl Add for $name {
            type Output = Self;

            /// # Panics
            ///
            /// On overflow.
            #[inline]
            fn add(self, other: Self) -> Self {
                match self.checked_add(other) {
                    Some(v) => v,
                    None => panic!(concat!($what, " overflowed in addition")),
                }
            }
        }

        impl Sub for $name {
            type Output = Self;

            /// # Panics
            ///
            /// On overflow.
            #[inline]
            fn sub(self, other: Self) -> Self {
                match self.checked_sub(other) {
                    Some(v) => v,
                    None => panic!(concat!($what, " overflowed in subtraction")),
                }
            }
        }

        impl AddAssign for $name {
            #[inline]
            fn add_assign(&mut self, other: Self) {
                *self = *self + other;
            }
        }

        impl SubAssign for $name {
            #[inline]
            fn sub_assign(&mut self, other: Self) {
                *self = *self - other;
            }
        }

        impl Neg for $name {
            type Output = Self;

            /// # Panics
            ///
            /// On overflow, which only the most negative amount causes.
            #[inline]
            fn neg(self) -> Self {
                match self.checked_neg() {
                    Some(v) => v,
                    None => panic!(concat!($what, " overflowed in negation")),
                }
            }
        }

        impl Mul<i64> for $name {
            type Output = Self;

            /// # Panics
            ///
            /// On overflow.
            #[inline]
            fn mul(self, factor: i64) -> Self {
                match self.checked_mul(factor) {
                    Some(v) => v,
                    None => panic!(concat!($what, " overflowed in multiplication")),
                }
            }
        }

        impl Sum for $name {
            /// # Panics
            ///
            /// On overflow.
            fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
                iter.fold(Self::ZERO, Add::add)
            }
        }

        impl<'a> Sum<&'a $name> for $name {
            /// # Panics
            ///
            /// On overflow.
            fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
                iter.copied().sum()
            }
        }
    };
}

integer_amount!(Coin, "coin");
integer_amount!(Quantity, "quantity");

/// Divides `total` into shares in proportion to `weights` by the largest-remainder method.
fn apportion<W: Weight>(total: i64, weights: &[W]) -> Option<Vec<i64>> {
    let mut sum: i128 = 0;
    for w in weights {
        let w = w.weight();
        if w < 0 {
            return None;
        }
        sum += i128::from(w);
    }
    if sum == 0 {
        return None;
    }

    // Shares of a negative total are the negated shares of its magnitude. The magnitude and every
    // product below fit in 128 bits: each is less than 2⁶³ × 2⁶³.
    let sign: i128 = if total < 0 { -1 } else { 1 };
    let magnitude = i128::from(total).abs();
    let mut shares: Vec<i128> = weights
        .iter()
        .map(|w| magnitude * i128::from(w.weight()) / sum)
        .collect();
    let left_over = magnitude - shares.iter().sum::<i128>();

    if left_over > 0 {
        // The fractional parts of the quotas sum to `left_over`, and each is less than one, so
        // more than `left_over` shares have one and every unit left over has a share to go to.
        // Each candidate's key is unique, so which shares are chosen does not depend on the
        // selection algorithm.
        let mut candidates: Vec<(std::cmp::Reverse<i128>, usize)> = weights
            .iter()
            .enumerate()
            .filter_map(|(i, w)| {
                let remainder = magnitude * i128::from(w.weight()) % sum;
                (remainder > 0).then_some((std::cmp::Reverse(remainder), i))
            })
            .collect();
        let count = left_over as usize;
        candidates.select_nth_unstable(count - 1);
        for &(_, i) in &candidates[..count] {
            shares[i] += 1;
        }
    }

    // Each share's magnitude is at most the total's, so it fits in 64 bits.
    Some(shares.into_iter().map(|s| (sign * s) as i64).collect())
}

/// `n / 2³²`, rounded to the nearest integer with halves rounded to even.
#[inline]
const fn shift_round_half_even(n: i128) -> i128 {
    const HALF: i128 = 1 << (Price::FRACTION_BITS - 1);
    let quotient = n >> Price::FRACTION_BITS;
    let remainder = n & ((1 << Price::FRACTION_BITS) - 1);
    // Adding `HALF - 1` carries into the quotient when the remainder is above half; adding the
    // quotient's low bit as well carries at exactly half when the quotient is odd.
    quotient + ((remainder + HALF - 1 + (quotient & 1)) >> Price::FRACTION_BITS)
}

/// `n / d`, rounded to the nearest integer with halves rounded to even, for `d > 0`.
#[inline]
const fn div_round_half_even(n: i128, d: i128) -> i128 {
    let quotient = n.div_euclid(d);
    let remainder = n.rem_euclid(d);
    let above_remainder = d - remainder;
    if remainder > above_remainder || (remainder == above_remainder && quotient & 1 == 1) {
        quotient + 1
    } else {
        quotient
    }
}

/// The 64-bit value of a 128-bit result, or `None` if it does not fit.
#[inline]
const fn narrow(value: i128) -> Option<i64> {
    if value >= i64::MIN as i128 && value <= i64::MAX as i128 {
        Some(value as i64)
    } else {
        None
    }
}

/// Coin per unit of a good, with 32 fractional bits.
///
/// The raw value is the price in the smallest unit of coin times 2³², so a price of one coin per
/// unit has the raw value 2³² ([`Price::ONE`]). Prices compare as the amounts they represent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Price(i64);

impl Price {
    /// The number of fractional bits.
    pub const FRACTION_BITS: u32 = 32;
    /// A price of nothing.
    pub const ZERO: Self = Self(0);
    /// A price of one smallest unit of coin per unit of the good.
    pub const ONE: Self = Self(1 << Self::FRACTION_BITS);
    /// The smallest step between prices: 2⁻³² of the smallest unit of coin per unit.
    pub const EPSILON: Self = Self(1);
    /// The highest price, just under 2³¹ of the smallest unit of coin per unit.
    pub const MAX: Self = Self(i64::MAX);

    /// The price whose raw value, the price in coin times 2³², is `raw`.
    #[inline]
    #[must_use]
    pub const fn from_raw(raw: i64) -> Self {
        Self(raw)
    }

    /// The price in coin times 2³².
    #[inline]
    #[must_use]
    pub const fn raw(self) -> i64 {
        self.0
    }

    /// A price of a whole amount of coin per unit, or `None` if its magnitude is 2³¹ or more.
    #[inline]
    #[must_use]
    pub const fn from_coin(coin: Coin) -> Option<Self> {
        match coin.0.checked_mul(1 << Self::FRACTION_BITS) {
            Some(raw) => Some(Self(raw)),
            None => None,
        }
    }

    /// The price at which `quantity` costs `coin`: their ratio, rounded to the nearest 2⁻³² of a
    /// coin with halves rounded to even. `None` if the quantity is zero or the price is out of
    /// range.
    #[must_use]
    pub const fn from_ratio(coin: Coin, quantity: Quantity) -> Option<Self> {
        Self::ONE.checked_mul_ratio(coin.0, quantity.0)
    }

    /// The sum, or `None` on overflow.
    #[inline]
    #[must_use]
    pub const fn checked_add(self, other: Self) -> Option<Self> {
        match self.0.checked_add(other.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    /// The difference, or `None` on overflow.
    #[inline]
    #[must_use]
    pub const fn checked_sub(self, other: Self) -> Option<Self> {
        match self.0.checked_sub(other.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    /// The coin that `quantity` costs at this price, under the module's rounding rule, or `None`
    /// if it is out of range.
    #[inline]
    #[must_use]
    pub const fn checked_cost(self, quantity: Quantity) -> Option<Coin> {
        let exact = self.0 as i128 * quantity.0 as i128;
        match narrow(shift_round_half_even(exact)) {
            Some(v) => Some(Coin(v)),
            None => None,
        }
    }

    /// The coin that `quantity` costs at this price: the exact product rounded to the nearest
    /// unit of coin, with halves rounded to even. `price * quantity` is the same.
    ///
    /// # Panics
    ///
    /// If the cost is out of range.
    #[inline]
    #[must_use]
    pub const fn cost(self, quantity: Quantity) -> Coin {
        match self.checked_cost(quantity) {
            Some(v) => v,
            None => panic!("coin overflowed in the cost of a quantity"),
        }
    }

    /// The price times `numerator / denominator`, rounded to the nearest 2⁻³² of a coin with
    /// halves rounded to even, as in a damped daily adjustment. `None` if the denominator is
    /// zero or the result is out of range.
    #[must_use]
    pub const fn checked_mul_ratio(self, numerator: i64, denominator: i64) -> Option<Self> {
        if denominator == 0 {
            return None;
        }
        let mut n = self.0 as i128 * numerator as i128;
        let mut d = denominator as i128;
        if d < 0 {
            n = -n;
            d = -d;
        }
        match narrow(div_round_half_even(n, d)) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
}

impl Add for Price {
    type Output = Self;

    /// # Panics
    ///
    /// On overflow.
    #[inline]
    fn add(self, other: Self) -> Self {
        match self.checked_add(other) {
            Some(v) => v,
            None => panic!("price overflowed in addition"),
        }
    }
}

impl Sub for Price {
    type Output = Self;

    /// # Panics
    ///
    /// On overflow.
    #[inline]
    fn sub(self, other: Self) -> Self {
        match self.checked_sub(other) {
            Some(v) => v,
            None => panic!("price overflowed in subtraction"),
        }
    }
}

impl Mul<Quantity> for Price {
    type Output = Coin;

    /// The same as [`Price::cost`].
    ///
    /// # Panics
    ///
    /// If the cost is out of range.
    #[inline]
    fn mul(self, quantity: Quantity) -> Coin {
        self.cost(quantity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::{Purpose, Seed, Stream};

    const HALF_COIN: Price = Price::from_raw(1 << 31);

    /// A deterministic source of test inputs.
    fn inputs(purpose: u32) -> Stream {
        Stream::new(Seed(0), 0, 0, Purpose(purpose))
    }

    /// A value spread over many magnitudes: a random value shifted right by a random amount,
    /// with a random sign.
    fn spread(stream: &mut Stream) -> i64 {
        let shift = stream.below(64) as u32;
        let value = (stream.next_u64() >> shift) as i64;
        if stream.chance(crate::random::Probability::from_ratio(1, 2).unwrap()) {
            value.wrapping_neg()
        } else {
            value
        }
    }

    #[test]
    fn cost_rounds_halves_to_even() {
        let cases = [
            (1, 0),
            (2, 1),
            (3, 2),
            (4, 2),
            (5, 2),
            (7, 4),
            (-1, 0),
            (-3, -2),
            (-5, -2),
        ];
        for (quantity, expected) in cases {
            assert_eq!(
                HALF_COIN.cost(Quantity(quantity)),
                Coin(expected),
                "{quantity}"
            );
        }
    }

    #[test]
    fn cost_rounds_to_the_nearest_coin() {
        let third = Price::from_ratio(Coin(1), Quantity(3)).unwrap();
        assert_eq!(third.cost(Quantity(1)), Coin(0));
        assert_eq!(third.cost(Quantity(2)), Coin(1));
        assert_eq!(third.cost(Quantity(3)), Coin(1));
        assert_eq!(third.cost(Quantity(300)), Coin(100));
        let just_over_half = Price::from_raw((1 << 31) + 1);
        assert_eq!(just_over_half.cost(Quantity(1)), Coin(1));
        let just_under_half = Price::from_raw((1 << 31) - 1);
        assert_eq!(just_under_half.cost(Quantity(1)), Coin(0));
        assert_eq!(Price::from_coin(Coin(7)).unwrap() * Quantity(6), Coin(42));
    }

    #[test]
    fn cost_is_the_nearest_coin_to_the_exact_product() {
        let mut stream = inputs(1);
        for _ in 0..100_000 {
            let price = Price::from_raw(spread(&mut stream));
            let quantity = Quantity(spread(&mut stream));
            let exact = i128::from(price.raw()) * i128::from(quantity.0);
            let Some(cost) = price.checked_cost(quantity) else {
                // The rounded cost is at most one above the floor of the exact one.
                let floor = exact >> 32;
                assert!(floor >= i128::from(i64::MAX) || floor < i128::from(i64::MIN));
                continue;
            };
            let error = exact - (i128::from(cost.0) << 32);
            assert!(error.abs() <= 1 << 31, "{price:?} × {quantity:?}");
            if error.abs() == 1 << 31 {
                assert_eq!(cost.0 & 1, 0, "{price:?} × {quantity:?} is a half");
            }
            if let Some(negated) = quantity.checked_neg() {
                assert_eq!(price.checked_cost(negated), cost.checked_neg());
            }
        }
    }

    #[test]
    fn cost_rises_with_quantity_and_divides_within_a_coin() {
        let mut stream = inputs(2);
        for _ in 0..10_000 {
            let price = Price::from_raw((stream.next_u64() >> 24) as i64);
            let a = Quantity(stream.below(1 << 20) as i64);
            let b = Quantity(stream.below(1 << 20) as i64);
            let whole = price.cost(a + b);
            let parts = price.cost(a) + price.cost(b);
            assert!((whole - parts).0.abs() <= 1);
            assert!(price.cost(a + Quantity(1)) >= price.cost(a));
        }
    }

    #[test]
    fn cost_overflow_is_detected() {
        assert_eq!(Price::ONE.cost(Quantity::MAX), Coin::MAX);
        assert_eq!(Price::ONE.cost(Quantity::MIN), Coin::MIN);
        assert_eq!(Price::MAX.checked_cost(Quantity::MAX), None);
        assert_eq!(Price::from_raw(i64::MIN).checked_cost(Quantity::MIN), None);
        let two = Price::from_coin(Coin(2)).unwrap();
        assert_eq!(
            two.checked_cost(Quantity(i64::MAX / 2)),
            Some(Coin(i64::MAX - 1))
        );
        assert_eq!(two.checked_cost(Quantity(i64::MAX / 2 + 1)), None);
    }

    #[test]
    #[should_panic(expected = "coin overflowed in the cost of a quantity")]
    fn cost_panics_on_overflow() {
        let _ = Price::MAX * Quantity::MAX;
    }

    #[test]
    fn prices_are_made_from_coin_and_ratios() {
        assert_eq!(Price::from_coin(Coin(1)), Some(Price::ONE));
        assert_eq!(
            Price::from_coin(Coin((1 << 31) - 1)).map(Price::raw),
            Some(((1 << 31) - 1) << 32)
        );
        assert_eq!(
            Price::from_coin(Coin(-(1 << 31))).map(Price::raw),
            Some(i64::MIN)
        );
        assert_eq!(Price::from_coin(Coin(1 << 31)), None);
        assert_eq!(
            Price::from_ratio(Coin(1), Quantity(3)).map(Price::raw),
            Some(1_431_655_765)
        );
        assert_eq!(
            Price::from_ratio(Coin(2), Quantity(3)).map(Price::raw),
            Some(2_863_311_531)
        );
        assert_eq!(
            Price::from_ratio(Coin(-1), Quantity(3)).map(Price::raw),
            Some(-1_431_655_765)
        );
        assert_eq!(
            Price::from_ratio(Coin(1), Quantity(-3)).map(Price::raw),
            Some(-1_431_655_765)
        );
        assert_eq!(
            Price::from_ratio(Coin(5), Quantity(2)).map(Price::raw),
            Some(5 << 31)
        );
        assert_eq!(Price::from_ratio(Coin(1), Quantity(0)), None);
        assert_eq!(Price::from_ratio(Coin(1 << 31), Quantity(1)), None);
        // 1 / 2³³ coin is exactly half a step, and rounds to the even step, zero; 3 / 2³³ to 2.
        assert_eq!(
            Price::from_ratio(Coin(1), Quantity(1 << 33)),
            Some(Price::ZERO)
        );
        assert_eq!(
            Price::from_ratio(Coin(3), Quantity(1 << 33)),
            Some(Price::from_raw(2))
        );
    }

    #[test]
    fn a_ratio_scales_a_price_with_the_rounding_rule() {
        let p = Price::ONE;
        assert_eq!(
            p.checked_mul_ratio(9, 10).map(Price::raw),
            Some(3_865_470_566)
        );
        assert_eq!(
            p.checked_mul_ratio(-9, -10).map(Price::raw),
            Some(3_865_470_566)
        );
        assert_eq!(
            p.checked_mul_ratio(11, 10).map(Price::raw),
            Some(4_724_464_026)
        );
        assert_eq!(Price::EPSILON.checked_mul_ratio(1, 2), Some(Price::ZERO));
        assert_eq!(
            Price::from_raw(3).checked_mul_ratio(1, 2),
            Some(Price::from_raw(2))
        );
        assert_eq!(
            Price::from_raw(-3).checked_mul_ratio(1, 2),
            Some(Price::from_raw(-2))
        );
        assert_eq!(
            Price::from_raw(-3).checked_mul_ratio(-1, 2),
            Some(Price::from_raw(2))
        );
        assert_eq!(p.checked_mul_ratio(1, 0), None);
        assert_eq!(Price::MAX.checked_mul_ratio(2, 1), None);
        assert_eq!(
            Price::MAX.checked_mul_ratio(i64::MAX, i64::MAX),
            Some(Price::MAX)
        );
    }

    #[test]
    fn a_ratio_is_the_nearest_price_to_the_exact_product() {
        let mut stream = inputs(3);
        for _ in 0..100_000 {
            let price = Price::from_raw(spread(&mut stream));
            let numerator = spread(&mut stream) >> 32;
            let denominator = (spread(&mut stream) >> 32) | 1;
            let Some(result) = price.checked_mul_ratio(numerator, denominator) else {
                continue;
            };
            // |price × n / d − result| ≤ ½, in integers: |2(price × n − result × d)| ≤ |d|.
            let exact = i128::from(price.raw()) * i128::from(numerator);
            let error = 2 * (exact - i128::from(result.raw()) * i128::from(denominator));
            assert!(error.abs() <= i128::from(denominator).abs());
            if error.abs() == i128::from(denominator).abs() {
                assert_eq!(result.raw() & 1, 0);
            }
        }
    }

    #[test]
    fn prices_add_and_subtract() {
        assert_eq!(Price::ONE + HALF_COIN, Price::from_raw(3 << 31));
        assert_eq!(Price::ONE - HALF_COIN, HALF_COIN);
        assert_eq!(Price::MAX.checked_add(Price::EPSILON), None);
        assert_eq!(Price::from_raw(i64::MIN).checked_sub(Price::EPSILON), None);
        assert!(HALF_COIN < Price::ONE);
    }

    #[test]
    #[should_panic(expected = "price overflowed in addition")]
    fn price_addition_panics_on_overflow() {
        let _ = Price::MAX + Price::EPSILON;
    }

    #[test]
    #[should_panic(expected = "price overflowed in subtraction")]
    fn price_subtraction_panics_on_overflow() {
        let _ = Price::from_raw(i64::MIN) - Price::EPSILON;
    }

    #[test]
    fn amounts_add_subtract_and_multiply() {
        let mut balance = Coin(10);
        balance += Coin(5);
        balance -= Coin(20);
        assert_eq!(balance, Coin(-5));
        assert_eq!(-balance, Coin(5));
        assert_eq!(Coin(3) * 4, Coin(12));
        assert_eq!([Coin(1), Coin(2), Coin(3)].iter().sum::<Coin>(), Coin(6));
        assert_eq!(
            [Quantity(1), Quantity(2)].into_iter().sum::<Quantity>(),
            Quantity(3)
        );
        assert_eq!(Coin::MAX.checked_add(Coin(1)), None);
        assert_eq!(Coin::MIN.checked_sub(Coin(1)), None);
        assert_eq!(Coin::MIN.checked_neg(), None);
        assert_eq!(Coin::MAX.checked_mul(2), None);
        assert_eq!(Quantity::MAX.checked_add(Quantity(1)), None);
        assert_eq!(Quantity(7) - Quantity(9), Quantity(-2));
    }

    #[test]
    #[should_panic(expected = "coin overflowed in addition")]
    fn coin_addition_panics_on_overflow() {
        let _ = Coin::MAX + Coin(1);
    }

    #[test]
    #[should_panic(expected = "coin overflowed in subtraction")]
    fn coin_subtraction_panics_on_overflow() {
        let _ = Coin::MIN - Coin(1);
    }

    #[test]
    #[should_panic(expected = "coin overflowed in negation")]
    fn coin_negation_panics_on_overflow() {
        let _ = -Coin::MIN;
    }

    #[test]
    #[should_panic(expected = "quantity overflowed in multiplication")]
    fn quantity_multiplication_panics_on_overflow() {
        let _ = Quantity::MAX * 2;
    }

    #[test]
    #[should_panic(expected = "coin overflowed in addition")]
    fn a_sum_panics_on_overflow() {
        let _: Coin = [Coin::MAX, Coin(1)].into_iter().sum();
    }

    #[test]
    fn apportion_gives_left_over_units_to_the_largest_remainders() {
        assert_eq!(
            Coin(10).apportion(&[1_i64, 1, 1]),
            Some(vec![Coin(4), Coin(3), Coin(3)])
        );
        assert_eq!(
            Coin(5).apportion(&[1_i64, 1, 4]),
            Some(vec![Coin(1), Coin(1), Coin(3)])
        );
        assert_eq!(
            Coin(5).apportion(&[4_i64, 1, 1]),
            Some(vec![Coin(3), Coin(1), Coin(1)])
        );
        assert_eq!(
            Coin(10).apportion(&[2_i64, 3, 5]),
            Some(vec![Coin(2), Coin(3), Coin(5)])
        );
        assert_eq!(Coin(0).apportion(&[2_i64, 3, 5]), Some(vec![Coin(0); 3]));
    }

    #[test]
    fn apportion_breaks_ties_by_the_earliest_weight() {
        assert_eq!(
            Coin(1).apportion(&[1_u32, 1, 1]),
            Some(vec![Coin(1), Coin(0), Coin(0)])
        );
        assert_eq!(
            Coin(2).apportion(&[1_u32, 1, 1]),
            Some(vec![Coin(1), Coin(1), Coin(0)])
        );
        assert_eq!(
            Coin(2).apportion(&[1_u32, 0, 1, 1]),
            Some(vec![Coin(1), Coin(0), Coin(1), Coin(0)])
        );
    }

    #[test]
    fn apportion_of_a_negative_amount_negates_the_shares() {
        assert_eq!(
            Coin(-10).apportion(&[1_i64, 1, 1]),
            Some(vec![Coin(-4), Coin(-3), Coin(-3)])
        );
        assert_eq!(Coin::MIN.apportion(&[1_i64]), Some(vec![Coin::MIN]));
        assert_eq!(
            Coin::MIN.apportion(&[1_i64, 1]),
            Some(vec![Coin(i64::MIN / 2), Coin(i64::MIN / 2)])
        );
    }

    #[test]
    fn apportion_handles_the_largest_amounts_and_weights() {
        assert_eq!(
            Coin::MAX.apportion(&[i64::MAX, i64::MAX]),
            Some(vec![Coin(i64::MAX / 2 + 1), Coin(i64::MAX / 2)])
        );
        assert_eq!(
            Quantity(3).apportion(&[Quantity::MAX, Quantity(1)]),
            Some(vec![Quantity(3), Quantity(0)])
        );
    }

    #[test]
    fn apportion_refuses_weights_it_cannot_divide_by() {
        assert_eq!(Coin(5).apportion::<i64>(&[]), None);
        assert_eq!(Coin(5).apportion(&[0_i64, 0]), None);
        assert_eq!(Coin(5).apportion(&[2_i64, -1]), None);
        assert_eq!(Coin(5).apportion(&[Coin(1), Coin(-1)]), None);
    }

    #[test]
    fn apportion_sums_exactly_and_stays_within_a_unit_of_each_quota() {
        let mut stream = inputs(4);
        for round in 0..5_000 {
            let count = 1 + stream.below(12) as usize;
            let weights: Vec<Quantity> = (0..count)
                .map(|_| {
                    // A fifth of the weights are zero, to exercise buyers who sought nothing.
                    if stream.below(5) == 0 {
                        Quantity(0)
                    } else {
                        Quantity((stream.next_u64() >> (1 + stream.below(63))) as i64)
                    }
                })
                .collect();
            let total = Quantity(spread(&mut stream));
            let sum: i128 = weights.iter().map(|w| i128::from(w.0)).sum();
            let Some(shares) = total.apportion(&weights) else {
                assert_eq!(sum, 0);
                continue;
            };
            assert_eq!(shares.len(), count);
            assert_eq!(
                shares.iter().map(|s| i128::from(s.0)).sum::<i128>(),
                i128::from(total.0)
            );
            for (share, weight) in shares.iter().zip(&weights) {
                // |share − total × weight / sum| < 1, in integers.
                let error = i128::from(share.0) * sum - i128::from(total.0) * i128::from(weight.0);
                assert!(
                    error.abs() < sum,
                    "round {round}: {share:?} of {total:?} by {weight:?}"
                );
                if weight.0 == 0 {
                    assert_eq!(*share, Quantity(0));
                }
                if total.0 >= 0 && i128::from(total.0) <= sum {
                    assert!(
                        share <= weight,
                        "round {round}: a share exceeded what was sought"
                    );
                }
            }
        }
    }
}
