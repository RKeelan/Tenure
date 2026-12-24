//! Fixed-point amounts of money, quantity and price.
//!
//! - [`Money`] is a whole number of the base unit of money the ruleset declares, a fraction of
//!   its money of account such as a hundredth of a denier or of an as. Every balance, wage, rent,
//!   levy and total is a `Money`.
//! - [`Quantity`] is an amount of a good. A good measured in an SI unit, such as the kilogram,
//!   litre or cubic metre, is counted in thousandths of that unit, so a daily ration of 0.65 kg
//!   is 650 and nothing is lost to rounding. A good that is counted, such as livestock or shoes,
//!   is a whole number of items.
//! - [`Price`] is money per unit of [`Quantity`], a thousandth of a unit or one item, with 32
//!   fractional bits, so it can be far finer than the base unit of money. There is one price for
//!   each good in the city. A ruleset states a price as whole base units for a number of SI units
//!   or items, one unless it says otherwise, and it is divided into a `Price` once, on load.
//!
//! All three are signed, so a difference between two balances, totals or prices is a value of
//! the same type.
//!
//! The simulation keeps accounts in money of account and does not model coins. The base unit is
//! finer than any coin a ruleset's period used, so rounding a payment to it changes the cost of
//! even a small daily purchase by a negligible fraction.
//!
//! # The rounding rule
//!
//! The money a price times a quantity comes to, [`Price::cost`], is the exact product rounded to
//! the nearest whole base unit, with halves rounded to the even unit (banker's rounding).
//! [`Price::from_ratio`] and [`Price::checked_mul_ratio`] round in the same way to the nearest
//! 2⁻³² of a base unit. This is the only rounding in the module:
//!
//! - It is symmetric: the cost of `-q` is minus the cost of `q`, so reversing a movement reverses
//!   its money exactly.
//! - It is unbiased: across many movements it rounds up as often as down, so totals by period do
//!   not drift from price times quantity, and a price adjusted by a ratio every day does not
//!   creep in one direction.
//! - A purchase of goods worth less than half a base unit costs nothing, and one worth exactly
//!   half costs nothing or one unit as the even rule decides.
//!
//! Money is conserved because a movement computes its cost once and moves that [`Money`]: the
//! same value leaves one balance and arrives in another. Rounding never creates or destroys
//! money, but the cost of a movement depends on how it is divided: buying 3 units at a price of
//! half a base unit costs 2, while buying them one at a time costs 0 each. A system therefore
//! rounds once for each movement it records, never for parts of it.
//!
//! To make a single division of an amount among several parties, such as a levy by assessed wealth,
//! use [`Money::apportion`] or [`Quantity::apportion`], whose shares always sum exactly to the
//! whole. When the same division is repeated, the units left over from rounding always go to the
//! same parties. So a short stock is not rationed among its buyers this way, but by the
//! simulation's rule for competing claims, which leaves to chance who gets those units each time.
//!
//! # Overflow
//!
//! `Money` and `Quantity` are 64-bit, and products are formed in 128 bits before rounding. The
//! operators (`+`, `-`, unary `-`, `* i64`, `Price * Quantity` and `Sum`) panic on overflow in
//! every build profile, since a wrapped balance would silently break the conservation of money.
//! The `checked_` methods return `None` instead, for code that has a sensible response.
//!
//! The limits are far from anything a city reaches. A 64-bit amount holds up to about 9.2 × 10¹⁸
//! units. At the design ceiling of 250,000 people, an income of 100,000 sestertii a year for
//! every person (40 million units, in hundredths of an as) accumulated for a thousand years is
//! 10¹⁶, more than 900 times below the limit. A quantity in thousandths holds up to about 9.2 ×
//! 10¹² tonnes. A price holds up to 2³¹ − 1, about 2.1 billion, base units of money per unit of
//! quantity: about 89 million livres parisis a kilogram, or 89,000 livres an item.
//!
//! # Why the price is binary
//!
//! A price has 32 binary fractional bits rather than a decimal scale. Rounding a product to whole
//! money is then a shift and a mask, with no division, which matters because the cost of a
//! purchase is computed for every household every day. A step of 2⁻³² of a base unit lets the
//! daily damped adjustment move even the price of a cheap good by a small fraction. A price read
//! from a ruleset, whole base units for a number of units, is divided by the number of units of
//! [`Quantity`] they make and rounded once, on load, to within 2⁻³³ of a base unit, which changes
//! the cost of fewer than 2³² units by less than half a base unit.
//!
//! Most prices are below one base unit of money, because they are per thousandth of a unit:
//! wheat at a denier parisis a kilogram is 0.1 base units a gram. The step stays below a
//! millionth of the price for any price of at least 2⁻¹² base units per unit of quantity, about
//! a quarter of a base unit per kilogram or litre, which is far below the price of the cheapest
//! good a ruleset trades.

use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// An amount of money, as a whole number of the base unit of money the ruleset declares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(pub i64);

/// An amount of a good: thousandths of its SI unit, or whole items for a good that is counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Quantity(pub i64);

/// A value that can weight the shares of [`Money::apportion`] and [`Quantity::apportion`].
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

impl Weight for Money {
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
                "exceeds its weight when the amount is no more than the sum of the weights. A ",
                "negative amount is divided as its magnitude is and the shares negated.\n\n",
                "This is for a single division, such as a levy by assessed wealth. Repeating the ",
                "same division always favours the same parties, so a stock that runs short day ",
                "after day is rationed by the simulation's rule for competing claims instead.\n\n",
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

integer_amount!(Money, "money");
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

/// Money per unit of a good, with 32 fractional bits.
///
/// The raw value is the price in base units times 2³², so a price of one base unit per
/// unit has the raw value 2³² ([`Price::ONE`]). Prices compare as the amounts they represent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Price(i64);

impl Price {
    /// The number of fractional bits.
    pub const FRACTION_BITS: u32 = 32;
    /// A price of nothing.
    pub const ZERO: Self = Self(0);
    /// A price of one base unit of money per unit of the good.
    pub const ONE: Self = Self(1 << Self::FRACTION_BITS);
    /// The smallest step between prices: 2⁻³² of a base unit per unit.
    pub const EPSILON: Self = Self(1);
    /// The highest price, just under 2³¹ base units per unit.
    pub const MAX: Self = Self(i64::MAX);

    /// The price whose raw value, the price in base units times 2³², is `raw`.
    #[inline]
    #[must_use]
    pub const fn from_raw(raw: i64) -> Self {
        Self(raw)
    }

    /// The price in base units times 2³².
    #[inline]
    #[must_use]
    pub const fn raw(self) -> i64 {
        self.0
    }

    /// A price of a whole amount of money per unit, or `None` if its magnitude is 2³¹ or more.
    #[inline]
    #[must_use]
    pub const fn from_money(money: Money) -> Option<Self> {
        match money.0.checked_mul(1 << Self::FRACTION_BITS) {
            Some(raw) => Some(Self(raw)),
            None => None,
        }
    }

    /// The price at which `quantity` costs `money`: their ratio, rounded to the nearest 2⁻³² of
    /// a base unit with halves rounded to even. `None` if the quantity is zero or the price is
    /// out of range.
    #[must_use]
    pub const fn from_ratio(money: Money, quantity: Quantity) -> Option<Self> {
        Self::ONE.checked_mul_ratio(money.0, quantity.0)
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

    /// The money that `quantity` costs at this price, under the module's rounding rule, or `None`
    /// if it is out of range.
    #[inline]
    #[must_use]
    pub const fn checked_cost(self, quantity: Quantity) -> Option<Money> {
        let exact = self.0 as i128 * quantity.0 as i128;
        match narrow(shift_round_half_even(exact)) {
            Some(v) => Some(Money(v)),
            None => None,
        }
    }

    /// The money that `quantity` costs at this price: the exact product rounded to the nearest
    /// base unit, with halves rounded to even. `price * quantity` is the same.
    ///
    /// # Panics
    ///
    /// If the cost is out of range.
    #[inline]
    #[must_use]
    pub const fn cost(self, quantity: Quantity) -> Money {
        match self.checked_cost(quantity) {
            Some(v) => v,
            None => panic!("money overflowed in the cost of a quantity"),
        }
    }

    /// The price times `numerator / denominator`, rounded to the nearest 2⁻³² of a base unit
    /// with halves rounded to even, as in a damped daily adjustment. `None` if the denominator
    /// is zero or the result is out of range.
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
    type Output = Money;

    /// The same as [`Price::cost`].
    ///
    /// # Panics
    ///
    /// If the cost is out of range.
    #[inline]
    fn mul(self, quantity: Quantity) -> Money {
        self.cost(quantity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::{Purpose, Seed, Stream};

    const HALF_UNIT: Price = Price::from_raw(1 << 31);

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
                HALF_UNIT.cost(Quantity(quantity)),
                Money(expected),
                "{quantity}"
            );
        }
    }

    #[test]
    fn cost_rounds_to_the_nearest_unit() {
        let third = Price::from_ratio(Money(1), Quantity(3)).unwrap();
        assert_eq!(third.cost(Quantity(1)), Money(0));
        assert_eq!(third.cost(Quantity(2)), Money(1));
        assert_eq!(third.cost(Quantity(3)), Money(1));
        assert_eq!(third.cost(Quantity(300)), Money(100));
        let just_over_half = Price::from_raw((1 << 31) + 1);
        assert_eq!(just_over_half.cost(Quantity(1)), Money(1));
        let just_under_half = Price::from_raw((1 << 31) - 1);
        assert_eq!(just_under_half.cost(Quantity(1)), Money(0));
        assert_eq!(
            Price::from_money(Money(7)).unwrap() * Quantity(6),
            Money(42)
        );
    }

    #[test]
    fn cost_is_the_nearest_unit_to_the_exact_product() {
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
    fn cost_rises_with_quantity_and_divides_within_a_unit() {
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
        assert_eq!(Price::ONE.cost(Quantity::MAX), Money::MAX);
        assert_eq!(Price::ONE.cost(Quantity::MIN), Money::MIN);
        assert_eq!(Price::MAX.checked_cost(Quantity::MAX), None);
        assert_eq!(Price::from_raw(i64::MIN).checked_cost(Quantity::MIN), None);
        let two = Price::from_money(Money(2)).unwrap();
        assert_eq!(
            two.checked_cost(Quantity(i64::MAX / 2)),
            Some(Money(i64::MAX - 1))
        );
        assert_eq!(two.checked_cost(Quantity(i64::MAX / 2 + 1)), None);
    }

    #[test]
    #[should_panic(expected = "money overflowed in the cost of a quantity")]
    fn cost_panics_on_overflow() {
        let _ = Price::MAX * Quantity::MAX;
    }

    #[test]
    fn prices_are_made_from_money_and_ratios() {
        assert_eq!(Price::from_money(Money(1)), Some(Price::ONE));
        assert_eq!(
            Price::from_money(Money((1 << 31) - 1)).map(Price::raw),
            Some(((1 << 31) - 1) << 32)
        );
        assert_eq!(
            Price::from_money(Money(-(1 << 31))).map(Price::raw),
            Some(i64::MIN)
        );
        assert_eq!(Price::from_money(Money(1 << 31)), None);
        assert_eq!(
            Price::from_ratio(Money(1), Quantity(3)).map(Price::raw),
            Some(1_431_655_765)
        );
        assert_eq!(
            Price::from_ratio(Money(2), Quantity(3)).map(Price::raw),
            Some(2_863_311_531)
        );
        assert_eq!(
            Price::from_ratio(Money(-1), Quantity(3)).map(Price::raw),
            Some(-1_431_655_765)
        );
        assert_eq!(
            Price::from_ratio(Money(1), Quantity(-3)).map(Price::raw),
            Some(-1_431_655_765)
        );
        assert_eq!(
            Price::from_ratio(Money(5), Quantity(2)).map(Price::raw),
            Some(5 << 31)
        );
        assert_eq!(Price::from_ratio(Money(1), Quantity(0)), None);
        assert_eq!(Price::from_ratio(Money(1 << 31), Quantity(1)), None);
        // 1 / 2³³ of a unit is half a step, and rounds to the even step, zero; 3 / 2³³ to 2.
        assert_eq!(
            Price::from_ratio(Money(1), Quantity(1 << 33)),
            Some(Price::ZERO)
        );
        assert_eq!(
            Price::from_ratio(Money(3), Quantity(1 << 33)),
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
        assert_eq!(Price::ONE + HALF_UNIT, Price::from_raw(3 << 31));
        assert_eq!(Price::ONE - HALF_UNIT, HALF_UNIT);
        assert_eq!(Price::MAX.checked_add(Price::EPSILON), None);
        assert_eq!(Price::from_raw(i64::MIN).checked_sub(Price::EPSILON), None);
        assert!(HALF_UNIT < Price::ONE);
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
        let mut balance = Money(10);
        balance += Money(5);
        balance -= Money(20);
        assert_eq!(balance, Money(-5));
        assert_eq!(-balance, Money(5));
        assert_eq!(Money(3) * 4, Money(12));
        assert_eq!(
            [Money(1), Money(2), Money(3)].iter().sum::<Money>(),
            Money(6)
        );
        assert_eq!(
            [Quantity(1), Quantity(2)].into_iter().sum::<Quantity>(),
            Quantity(3)
        );
        assert_eq!(Money::MAX.checked_add(Money(1)), None);
        assert_eq!(Money::MIN.checked_sub(Money(1)), None);
        assert_eq!(Money::MIN.checked_neg(), None);
        assert_eq!(Money::MAX.checked_mul(2), None);
        assert_eq!(Quantity::MAX.checked_add(Quantity(1)), None);
        assert_eq!(Quantity(7) - Quantity(9), Quantity(-2));
    }

    #[test]
    #[should_panic(expected = "money overflowed in addition")]
    fn money_addition_panics_on_overflow() {
        let _ = Money::MAX + Money(1);
    }

    #[test]
    #[should_panic(expected = "money overflowed in subtraction")]
    fn money_subtraction_panics_on_overflow() {
        let _ = Money::MIN - Money(1);
    }

    #[test]
    #[should_panic(expected = "money overflowed in negation")]
    fn money_negation_panics_on_overflow() {
        let _ = -Money::MIN;
    }

    #[test]
    #[should_panic(expected = "quantity overflowed in multiplication")]
    fn quantity_multiplication_panics_on_overflow() {
        let _ = Quantity::MAX * 2;
    }

    #[test]
    #[should_panic(expected = "money overflowed in addition")]
    fn a_sum_panics_on_overflow() {
        let _: Money = [Money::MAX, Money(1)].into_iter().sum();
    }

    #[test]
    fn apportion_gives_left_over_units_to_the_largest_remainders() {
        assert_eq!(
            Money(10).apportion(&[1_i64, 1, 1]),
            Some(vec![Money(4), Money(3), Money(3)])
        );
        assert_eq!(
            Money(5).apportion(&[1_i64, 1, 4]),
            Some(vec![Money(1), Money(1), Money(3)])
        );
        assert_eq!(
            Money(5).apportion(&[4_i64, 1, 1]),
            Some(vec![Money(3), Money(1), Money(1)])
        );
        assert_eq!(
            Money(10).apportion(&[2_i64, 3, 5]),
            Some(vec![Money(2), Money(3), Money(5)])
        );
        assert_eq!(Money(0).apportion(&[2_i64, 3, 5]), Some(vec![Money(0); 3]));
    }

    #[test]
    fn apportion_breaks_ties_by_the_earliest_weight() {
        assert_eq!(
            Money(1).apportion(&[1_u32, 1, 1]),
            Some(vec![Money(1), Money(0), Money(0)])
        );
        assert_eq!(
            Money(2).apportion(&[1_u32, 1, 1]),
            Some(vec![Money(1), Money(1), Money(0)])
        );
        assert_eq!(
            Money(2).apportion(&[1_u32, 0, 1, 1]),
            Some(vec![Money(1), Money(0), Money(1), Money(0)])
        );
    }

    #[test]
    fn apportion_of_a_negative_amount_negates_the_shares() {
        assert_eq!(
            Money(-10).apportion(&[1_i64, 1, 1]),
            Some(vec![Money(-4), Money(-3), Money(-3)])
        );
        assert_eq!(Money::MIN.apportion(&[1_i64]), Some(vec![Money::MIN]));
        assert_eq!(
            Money::MIN.apportion(&[1_i64, 1]),
            Some(vec![Money(i64::MIN / 2), Money(i64::MIN / 2)])
        );
    }

    #[test]
    fn apportion_handles_the_largest_amounts_and_weights() {
        assert_eq!(
            Money::MAX.apportion(&[i64::MAX, i64::MAX]),
            Some(vec![Money(i64::MAX / 2 + 1), Money(i64::MAX / 2)])
        );
        assert_eq!(
            Quantity(3).apportion(&[Quantity::MAX, Quantity(1)]),
            Some(vec![Quantity(3), Quantity(0)])
        );
    }

    #[test]
    fn apportion_refuses_weights_it_cannot_divide_by() {
        assert_eq!(Money(5).apportion::<i64>(&[]), None);
        assert_eq!(Money(5).apportion(&[0_i64, 0]), None);
        assert_eq!(Money(5).apportion(&[2_i64, -1]), None);
        assert_eq!(Money(5).apportion(&[Money(1), Money(-1)]), None);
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
