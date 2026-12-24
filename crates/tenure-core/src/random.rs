//! The keyed random function, which derives a number from a seed, an entity, a day, a purpose and
//! a counter, and the stable hash of a text identifier.
//!
//! The simulation has no shared random generator. Every random number is a pure function of five
//! inputs:
//!
//! - the run's [`Seed`];
//! - the 64-bit identifier of the entity the draw is about, such as a person, a household or a
//!   shipment, or for a feature of the city document the [`text_key`] of its text identifier;
//! - the day, counted from the start of the run's calendar;
//! - the [`Purpose`] of the draw, such as a death, a birth or a harvest's yield;
//! - a counter, for when one entity needs several draws for one purpose on one day.
//!
//! The result therefore does not depend on how many other draws were made before it, on the order
//! rows are stored in, or on which thread asks. Two draws whose inputs differ in only one of the
//! five are never equal.
//!
//! # Use
//!
//! [`random`] gives one 64-bit draw. For several draws, or for the derived draws, make a
//! [`Stream`] for the entity, day and purpose and take values from it; its `n`th value is
//! `random(seed, id, day, purpose, n)`.
//!
//! ```
//! use tenure_core::random::{Probability, Purpose, Seed, Stream, random};
//!
//! const DEATH: Purpose = Purpose(1);
//! let seed = Seed(42);
//! let mut stream = Stream::new(seed, 1001, 365, DEATH);
//! let dies = stream.chance(Probability::from_ratio(1, 10_000).unwrap());
//! let age_in_days = stream.below(36_500);
//! assert_eq!(Stream::new(seed, 1001, 365, DEATH).next_u64(), random(seed, 1001, 365, DEATH, 0));
//! # let _ = (dies, age_in_days);
//! ```
//!
//! To resolve competing claims in a random order, sort them by
//! `random(seed, id, day, purpose, counter)`, where `id` is the claimant's identifier, with the
//! identifier as the tie-break, so that the order depends on nothing but the claims. Where claims
//! of one kind are settled apart on the same day, the counter is the identifier of the thing that
//! is short, so that a claimant's luck with one is no guide to its luck with another. Otherwise it
//! is 0.
//!
//! # Algorithm
//!
//! The mixing function is Stafford's Mix13 variant of the MurmurHash3 64-bit finaliser
//! (`fmix64`), the one SplitMix64 uses (Steele, Lea and Flood, "Fast Splittable Pseudorandom
//! Number Generators", OOPSLA 2014). It is a bijection on 64-bit words with full avalanche.
//!
//! A draw is computed in two steps:
//!
//! - The stream key. Starting from a fixed constant, three words are absorbed in turn: the seed,
//!   the identifier, and the day and purpose packed as `day << 32 | purpose`. Absorbing a word `w`
//!   into the state `h` gives `mix13((h ^ w) + γ)`, where γ is SplitMix64's increment, the odd
//!   integer nearest 2⁶⁴ divided by the golden ratio. Each step is a bijection in `w`, so two keys
//!   built from inputs that differ in exactly one word never collide, and inputs that differ in
//!   several collide only by chance, with probability 2⁻⁶⁴. The day and the purpose occupy
//!   separate halves of one word, and the counter is not part of the key, so no input can stand
//!   in for another.
//! - The draw. The `n`th draw is `mix13(key + γ·(n + 1))`, which is the `n`th output of SplitMix64
//!   seeded with the key. Within a stream, distinct counters below 2⁶⁴ never give the same draw.
//!
//! A [`Stream`] computes the key once, so each further draw costs one multiply-add and one Mix13:
//! two multiplications, three shifts and no branches.
//!
//! [`text_key`] is 64-bit FNV-1a over the UTF-8 bytes of the identifier, followed by Mix13.
//! FNV-1a is simple, stable and specified independently of any toolchain, but its low bits mix
//! poorly for short inputs that differ only in their last characters, such as `house-17` and
//! `house-18`; Mix13 spreads every input bit over every output bit and, being a bijection, adds
//! no collisions. Among 100,000 identifiers the chance that any two share a key is about
//! n²/2⁶⁵, or 3 in 10 billion, and a collision would only make two features share their random
//! draws. The key is not an identity: nothing looks features up by it.
//!
//! The test vectors in this module's tests pin every function's output, so a change to the
//! algorithm, or to a toolchain that altered integer arithmetic, fails them.
//!
//! # Derived draws
//!
//! - [`Stream::below`] gives an integer uniformly below a bound by Lemire's multiply-and-reject
//!   method ("Fast Random Integer Generation in an Interval", ACM TOMACS, 2019), with no modulo
//!   bias. It almost always uses one draw; it rejects and draws again with probability
//!   `bound / 2⁶⁴`, so the number of draws it takes is itself deterministic.
//! - [`Stream::chance`] is a Bernoulli trial against a [`Probability`], a fixed-point fraction
//!   with 32 fractional bits, and always uses one draw.
//!
//! Nothing here uses floating point.

/// SplitMix64's increment: the odd integer nearest 2⁶⁴ divided by the golden ratio.
const GAMMA: u64 = 0x9e37_79b9_7f4a_7c15;

/// The state the stream key starts from, before the seed is absorbed. It is the first 64 bits of
/// the fractional part of π, a constant chosen to be free of structure.
const KEY_ORIGIN: u64 = 0x243f_6a88_85a3_08d3;

/// The seed of a run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Seed(pub u64);

/// What a draw is for.
///
/// Each kind of random event has its own code, so that, for example, whether a person dies today
/// and whether they marry today are independent even though they are drawn for the same person on
/// the same day. The codes are defined as named constants by the systems that draw, and each code
/// must be used by one purpose only: two purposes sharing a code would draw the same numbers.
/// Codes are stable across versions, since changing one changes every run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Purpose(pub u32);

/// Stafford's Mix13 finaliser, as used by SplitMix64: a bijection on 64-bit words in which every
/// input bit affects every output bit.
#[inline]
#[must_use]
pub const fn mix13(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Absorbs one word into a key: `mix13((h ^ w) + γ)`, a bijection in `w` for any `h`.
#[inline]
const fn absorb(h: u64, w: u64) -> u64 {
    mix13((h ^ w).wrapping_add(GAMMA))
}

/// The key of the stream of draws for one entity, day and purpose.
#[inline]
#[must_use]
const fn stream_key(seed: Seed, id: u64, day: u32, purpose: Purpose) -> u64 {
    let h = absorb(KEY_ORIGIN, seed.0);
    let h = absorb(h, id);
    absorb(h, ((day as u64) << 32) | purpose.0 as u64)
}

/// The `counter`th draw of the stream with the given key.
#[inline]
const fn draw(key: u64, counter: u64) -> u64 {
    mix13(key.wrapping_add(GAMMA.wrapping_mul(counter.wrapping_add(1))))
}

/// The random 64-bit value for a seed, an entity's identifier, a day, a purpose and a counter.
///
/// Every bit is uniformly distributed. To take several values for one entity, day and purpose,
/// [`Stream`] is cheaper, since it computes the part that depends on those once.
#[inline]
#[must_use]
pub const fn random(seed: Seed, id: u64, day: u32, purpose: Purpose, counter: u64) -> u64 {
    draw(stream_key(seed, id, day, purpose), counter)
}

/// 64-bit FNV-1a over a byte string, as specified by Fowler, Noll and Vo: offset basis
/// `0xcbf29ce484222325`, prime `0x100000001b3`.
#[must_use]
pub const fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    hash
}

/// The stable 64-bit key of a text identifier, such as a feature's identifier in the city
/// document, for use as the identifier argument of [`random`] and [`Stream::new`].
///
/// It is [`mix13`] of [`fnv1a_64`] over the identifier's UTF-8 bytes, and it is the same on every
/// system and in every version of the game.
#[inline]
#[must_use]
pub const fn text_key(text: &str) -> u64 {
    mix13(fnv1a_64(text.as_bytes()))
}

/// A probability, as a fixed-point fraction with 32 fractional bits, from 0 to 1 inclusive.
///
/// The raw value is the probability times 2³², so the smallest probability above zero is 2⁻³²,
/// about one in 4.3 billion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Probability(u64);

impl Probability {
    /// The number of fractional bits.
    pub const FRACTION_BITS: u32 = 32;
    /// Probability zero: the event never happens.
    pub const ZERO: Self = Self(0);
    /// Probability one: the event always happens.
    pub const ONE: Self = Self(1 << Self::FRACTION_BITS);

    /// The probability whose raw value, the probability times 2³², is `raw`, or `None` if `raw`
    /// is greater than 2³².
    #[must_use]
    pub const fn from_raw(raw: u64) -> Option<Self> {
        if raw <= Self::ONE.0 {
            Some(Self(raw))
        } else {
            None
        }
    }

    /// The probability `numerator / denominator`, rounded to the nearest multiple of 2⁻³², with
    /// halves rounded to even. `None` if the denominator is zero or the ratio is greater than 1.
    #[must_use]
    pub const fn from_ratio(numerator: u64, denominator: u64) -> Option<Self> {
        if denominator == 0 || numerator > denominator {
            return None;
        }
        let n = (numerator as u128) << Self::FRACTION_BITS;
        let d = denominator as u128;
        let mut q = n / d;
        let r = n % d;
        if 2 * r > d || (2 * r == d && q & 1 == 1) {
            q += 1;
        }
        Some(Self(q as u64))
    }

    /// The probability times 2³².
    #[must_use]
    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// The draws for one entity, day and purpose, in counter order.
///
/// A stream is a cursor over [`random`]: its `n`th value is `random(seed, id, day, purpose, n)`.
/// Creating one costs three Mix13 rounds and each value one more. It holds two words and is
/// cheap to copy, but copying it makes a second cursor that repeats the same values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    key: u64,
    counter: u64,
}

impl Stream {
    /// The stream for an entity's identifier, a day and a purpose, starting at counter 0.
    #[inline]
    #[must_use]
    pub const fn new(seed: Seed, id: u64, day: u32, purpose: Purpose) -> Self {
        Self::at(seed, id, day, purpose, 0)
    }

    /// The stream for an entity's identifier, a day and a purpose, starting at `counter`.
    #[inline]
    #[must_use]
    pub const fn at(seed: Seed, id: u64, day: u32, purpose: Purpose, counter: u64) -> Self {
        Self {
            key: stream_key(seed, id, day, purpose),
            counter,
        }
    }

    /// The counter of the next value the stream will give.
    #[must_use]
    pub const fn counter(&self) -> u64 {
        self.counter
    }

    /// The next 64-bit value, every bit uniformly distributed.
    #[inline]
    pub const fn next_u64(&mut self) -> u64 {
        let value = draw(self.key, self.counter);
        self.counter = self.counter.wrapping_add(1);
        value
    }

    /// An integer uniformly distributed in `0..bound`, without modulo bias, by Lemire's method.
    ///
    /// It takes one value from the stream, and with probability `bound / 2⁶⁴` rejects it and takes
    /// another.
    ///
    /// # Panics
    ///
    /// If `bound` is zero.
    #[inline]
    pub fn below(&mut self, bound: u64) -> u64 {
        assert!(bound != 0, "Stream::below needs a bound above zero");
        let mut product = u128::from(self.next_u64()) * u128::from(bound);
        // The low half of the product is below `2⁶⁴ mod bound` for exactly those draws that
        // would make some results more likely than others. Testing against `bound` first skips
        // the division in all but a fraction `bound / 2⁶⁴` of calls.
        if (product as u64) < bound {
            let threshold = bound.wrapping_neg() % bound;
            while (product as u64) < threshold {
                product = u128::from(self.next_u64()) * u128::from(bound);
            }
        }
        (product >> 64) as u64
    }

    /// Whether an event with probability `p` happens: true with probability exactly
    /// `p.raw() / 2³²`. It takes one value from the stream.
    #[inline]
    pub const fn chance(&mut self, p: Probability) -> bool {
        (self.next_u64() >> (64 - Probability::FRACTION_BITS)) < p.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Reference outputs of SplitMix64 seeded with 1234567, from the reference implementation.
    #[test]
    fn draws_are_the_outputs_of_splitmix64_seeded_with_the_key() {
        let expected = [
            6_457_827_717_110_365_317,
            3_203_168_211_198_807_973,
            9_817_491_932_198_370_423,
            4_593_380_528_125_082_431,
            16_408_922_859_458_223_821,
        ];
        for (counter, value) in expected.into_iter().enumerate() {
            assert_eq!(draw(1_234_567, counter as u64), value);
        }
    }

    /// Reference outputs of FNV-1a 64 from the FNV test suite.
    #[test]
    fn fnv1a_matches_the_reference_vectors() {
        assert_eq!(fnv1a_64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a_64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a_64(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn random_matches_the_test_vectors() {
        let cases: [(u64, u64, u32, u32, u64, u64); 8] = [
            (0, 0, 0, 0, 0, 4986637327344839075),
            (1, 0, 0, 0, 0, 3987694606390485725),
            (0, 1, 0, 0, 0, 113559107651716757),
            (0, 0, 1, 0, 0, 17842259480576942077),
            (0, 0, 0, 1, 0, 11879933818886285356),
            (0, 0, 0, 0, 1, 13963355588112397079),
            (42, 1001, 365, 7, 3, 4335646723799989279),
            (
                u64::MAX,
                u64::MAX,
                u32::MAX,
                u32::MAX,
                u64::MAX,
                17162957110610518211,
            ),
        ];
        for (seed, id, day, purpose, counter, expected) in cases {
            let value = random(Seed(seed), id, day, Purpose(purpose), counter);
            assert_eq!(
                value, expected,
                "random({seed}, {id}, {day}, {purpose}, {counter})"
            );
        }
    }

    #[test]
    fn text_key_matches_the_test_vectors() {
        let cases = [
            ("", 17665956581633026203),
            ("forum", 2386418799308369007),
            ("house-17", 11168685136849909508),
            ("house-18", 13771314212870890192),
            ("rue Saint-Denis", 1755560295829091552),
            ("Sainte-Chapelle", 14751254665916976207),
        ];
        for (text, expected) in cases {
            assert_eq!(text_key(text), expected, "text_key({text:?})");
        }
    }

    #[test]
    fn derived_draws_match_the_test_vectors() {
        let mut stream = Stream::new(Seed(42), 1001, 365, Purpose(7));
        let below: Vec<u64> = [1, 2, 6, 10, 1000, u64::MAX]
            .into_iter()
            .map(|bound| stream.below(bound))
            .collect();
        assert_eq!(below, [0, 1, 2, 2, 876, 1242276176184263349]);
        let p = Probability::from_ratio(1, 3).unwrap();
        let chances: Vec<bool> = (0..8).map(|_| stream.chance(p)).collect();
        assert_eq!(
            chances,
            [true, false, false, false, true, false, true, false]
        );
    }

    #[test]
    fn a_stream_gives_the_keyed_function_in_counter_order() {
        let seed = Seed(9);
        let mut stream = Stream::new(seed, 77, 12, Purpose(3));
        for counter in 0..100 {
            assert_eq!(stream.counter(), counter);
            assert_eq!(stream.next_u64(), random(seed, 77, 12, Purpose(3), counter));
        }
        let mut later = Stream::at(seed, 77, 12, Purpose(3), 50);
        assert_eq!(later.next_u64(), random(seed, 77, 12, Purpose(3), 50));
    }

    #[test]
    fn small_inputs_never_collide() {
        let mut seen = BTreeSet::new();
        let mut count = 0;
        for seed in 0..4 {
            for id in 0..8 {
                for day in 0..8 {
                    for purpose in 0..8 {
                        for counter in 0..8 {
                            seen.insert(random(Seed(seed), id, day, Purpose(purpose), counter));
                            count += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(seen.len(), count);
    }

    #[test]
    fn similar_text_identifiers_have_distinct_keys() {
        let keys: BTreeSet<u64> = (0..100_000)
            .map(|i| text_key(&format!("house-{i}")))
            .collect();
        assert_eq!(keys.len(), 100_000);
    }

    /// Requires each of the 64 output bits to be set in close to half of `values`: within eight
    /// standard deviations, which a working mixer fails with negligible probability and a broken
    /// one, such as one that ignores an input, fails at once.
    fn assert_bits_balanced(values: &[u64]) {
        let n = values.len() as i64;
        // One standard deviation of the count of ones is √n / 2.
        let limit = 8 * isqrt(n) / 2;
        for bit in 0..64 {
            let ones = values.iter().filter(|v| (*v >> bit) & 1 == 1).count() as i64;
            assert!(
                (2 * ones - n).abs() <= 2 * limit,
                "bit {bit} was set {ones} times in {n}"
            );
        }
    }

    fn isqrt(n: i64) -> i64 {
        let mut root = 0;
        while (root + 1) * (root + 1) <= n {
            root += 1;
        }
        root
    }

    #[test]
    fn every_input_moves_every_output_bit() {
        const N: u64 = 1 << 14;
        let seed = Seed(5);
        let by_counter: Vec<u64> = (0..N).map(|c| random(seed, 1, 2, Purpose(3), c)).collect();
        let by_id: Vec<u64> = (0..N).map(|i| random(seed, i, 2, Purpose(3), 0)).collect();
        let by_day: Vec<u64> = (0..N)
            .map(|d| random(seed, 1, d as u32, Purpose(3), 0))
            .collect();
        let by_purpose: Vec<u64> = (0..N)
            .map(|p| random(seed, 1, 2, Purpose(p as u32), 0))
            .collect();
        let by_seed: Vec<u64> = (0..N)
            .map(|s| random(Seed(s), 1, 2, Purpose(3), 0))
            .collect();
        let by_text: Vec<u64> = (0..N).map(|i| text_key(&format!("parcel-{i}"))).collect();
        for values in [by_counter, by_id, by_day, by_purpose, by_seed, by_text] {
            assert_bits_balanced(&values);
        }
    }

    #[test]
    fn flipping_one_input_bit_flips_half_the_output_bits() {
        let base = (Seed(11), 12_345_u64, 400_u32, Purpose(9), 2_u64);
        let reference = random(base.0, base.1, base.2, base.3, base.4);
        let mut flips = Vec::new();
        for bit in 0..64 {
            flips.push(random(
                Seed(base.0.0 ^ (1 << bit)),
                base.1,
                base.2,
                base.3,
                base.4,
            ));
            flips.push(random(base.0, base.1 ^ (1 << bit), base.2, base.3, base.4));
            flips.push(random(base.0, base.1, base.2, base.3, base.4 ^ (1 << bit)));
        }
        for bit in 0..32 {
            flips.push(random(base.0, base.1, base.2 ^ (1 << bit), base.3, base.4));
            flips.push(random(
                base.0,
                base.1,
                base.2,
                Purpose(base.3.0 ^ (1 << bit)),
                base.4,
            ));
        }
        // On average, close to 32 of the 64 output bits change.
        let changed: usize = flips
            .iter()
            .map(|v| (v ^ reference).count_ones() as usize)
            .sum();
        assert!((30 * flips.len()..34 * flips.len()).contains(&changed));
        for value in flips {
            let changed = (value ^ reference).count_ones();
            assert!((10..=54).contains(&changed), "only {changed} bits changed");
        }
    }

    /// Pearson's chi-square statistic times the expected count, for counts that each expect
    /// `expected`.
    fn chi_square_times_expected(counts: &[u64], expected: u64) -> u64 {
        counts
            .iter()
            .map(|&c| c.abs_diff(expected) * c.abs_diff(expected))
            .sum()
    }

    #[test]
    fn below_is_uniform() {
        // Ten buckets have nine degrees of freedom; the 0.999 quantile of chi-square is 27.9.
        const PER_BUCKET: u64 = 10_000;
        let mut counts = [0_u64; 10];
        let mut stream = Stream::new(Seed(3), 4, 5, Purpose(6));
        for _ in 0..10 * PER_BUCKET {
            counts[stream.below(10) as usize] += 1;
        }
        assert!(chi_square_times_expected(&counts, PER_BUCKET) < 28 * PER_BUCKET);
    }

    #[test]
    fn below_rejects_the_biased_draws_of_a_large_bound() {
        // With this bound, nearly half of all draws fall in the rejected range, and without
        // rejection the lower half of the results would be twice as likely as the upper half.
        let bound = (1 << 63) + 1;
        let mut stream = Stream::new(Seed(1), 2, 3, Purpose(4));
        let draws = 20_000;
        let mut upper = 0_u64;
        for _ in 0..draws {
            let value = stream.below(bound);
            assert!(value < bound);
            upper += u64::from(value >= bound / 2);
        }
        assert!(stream.counter() > draws + draws / 4);
        assert!(
            upper.abs_diff(draws / 2) < 600,
            "{upper} of {draws} in the upper half"
        );
    }

    #[test]
    fn below_one_is_always_zero() {
        let mut stream = Stream::new(Seed(1), 2, 3, Purpose(4));
        assert!((0..100).all(|_| stream.below(1) == 0));
    }

    #[test]
    #[should_panic(expected = "bound above zero")]
    fn below_zero_panics() {
        Stream::new(Seed(1), 2, 3, Purpose(4)).below(0);
    }

    #[test]
    fn chance_happens_at_its_probability() {
        let mut stream = Stream::new(Seed(8), 9, 10, Purpose(11));
        assert!((0..1000).all(|_| stream.chance(Probability::ONE)));
        assert!((0..1000).all(|_| !stream.chance(Probability::ZERO)));
        let p = Probability::from_ratio(3, 10).unwrap();
        let trials = 100_000;
        let hits = (0..trials).filter(|_| stream.chance(p)).count() as u64;
        // One standard deviation is √(100,000 × 0.3 × 0.7), about 145.
        assert!(hits.abs_diff(30_000) < 1_000, "{hits} hits in {trials}");
    }

    #[test]
    fn probabilities_round_to_the_nearest_raw_value() {
        assert_eq!(Probability::from_ratio(0, 5), Some(Probability::ZERO));
        assert_eq!(Probability::from_ratio(5, 5), Some(Probability::ONE));
        assert_eq!(Probability::from_ratio(1, 2).unwrap().raw(), 1 << 31);
        assert_eq!(Probability::from_ratio(1, 3).unwrap().raw(), 1_431_655_765);
        assert_eq!(Probability::from_ratio(2, 3).unwrap().raw(), 2_863_311_531);
        // 2⁻³³ is exactly half a step; it rounds to the even value 0, and 3 × 2⁻³³ to 2.
        assert_eq!(Probability::from_ratio(1, 1 << 33).unwrap().raw(), 0);
        assert_eq!(Probability::from_ratio(3, 1 << 33).unwrap().raw(), 2);
        assert_eq!(Probability::from_ratio(1, 0), None);
        assert_eq!(Probability::from_ratio(6, 5), None);
        assert_eq!(Probability::from_raw(1 << 32), Some(Probability::ONE));
        assert_eq!(Probability::from_raw((1 << 32) + 1), None);
    }
}
