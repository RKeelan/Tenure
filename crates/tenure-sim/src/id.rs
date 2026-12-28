//! The identifiers of what a run creates.
//!
//! Everything created during a run has a 64-bit identifier that is stored and never used again.
//! Identifiers are what snapshots, commands and scheduled events hold, and what random draws are
//! keyed by. Within the program a row is addressed by its [`Handle`](tenure_core::table::Handle),
//! which does not outlive its table.
//!
//! An identifier has two parts: the number of its [`Kind`] in bits 48 to 52, and a count within
//! the kind, from 1, in the 48 bits below. Each kind counts on its own, so a kind added later
//! leaves the identifiers of the others as they were. Every identifier is below 2⁵³, so a
//! JavaScript number holds it exactly.

use std::cmp::Ordering;
use std::fmt;
use std::marker::PhantomData;

/// The bits of an identifier that hold its count.
const COUNT_BITS: u32 = 48;

/// The kinds of row that have identifiers.
///
/// A kind's number is part of every identifier of the kind and is stored in saved runs, so it is
/// from 1 to 31, never changes and is never given to another kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// A household.
    Household = 1,
    /// A person.
    Person = 2,
    /// A dwelling.
    Dwelling = 3,
    /// A corporate actor.
    Actor = 4,
    /// A fund of an actor.
    Fund = 5,
    /// A holding.
    Holding = 6,
    /// A rural unit.
    RuralUnit = 7,
    /// A holding of land in a rural unit.
    LandHolding = 8,
    /// An establishment.
    Establishment = 9,
    /// A market.
    Market = 10,
}

impl Kind {
    /// Every kind, in the order of their numbers.
    pub const ALL: [Self; 10] = [
        Self::Household,
        Self::Person,
        Self::Dwelling,
        Self::Actor,
        Self::Fund,
        Self::Holding,
        Self::RuralUnit,
        Self::LandHolding,
        Self::Establishment,
        Self::Market,
    ];

    /// The kind of the identifiers that `value` could be the number of, or `None` if there is none.
    pub(crate) fn of(value: u64) -> Option<Self> {
        let mut kinds = Self::ALL.into_iter();
        kinds.find(|&kind| kind as u64 == value >> COUNT_BITS)
    }

    /// Whether `value` is the number of one of the first `given` identifiers of this kind.
    pub(crate) fn has(self, value: u64, given: u64) -> bool {
        let count = value.checked_sub(u64::from(self as u8) << COUNT_BITS);
        count.is_some_and(|count| (1..=given).contains(&count))
    }
}

/// A marker type for rows of one [`Kind`].
pub trait Identified {
    /// The kind of the rows.
    const KIND: Kind;
}

/// The identifier of a row of kind `T`. The type keeps a person's identifier from being used as a
/// household's.
pub struct RunId<T> {
    value: u64,
    kind: PhantomData<fn() -> T>,
}

impl<T> RunId<T> {
    /// The identifier as a number, for storing it and as the key of random draws.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.value
    }
}

impl<T: Identified> RunId<T> {
    /// The identifier with a number that [`get`](RunId::get) gave.
    ///
    /// # Panics
    ///
    /// If the number is that of an identifier of another kind.
    pub(crate) fn from_number(value: u64) -> Self {
        assert!(
            value >> COUNT_BITS == u64::from(T::KIND as u8),
            "the identifier {value:#x} is not that of a {:?}",
            T::KIND
        );
        Self {
            value,
            kind: PhantomData,
        }
    }
}

impl<T> Clone for RunId<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for RunId<T> {}

impl<T> PartialEq for RunId<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T> Eq for RunId<T> {}

impl<T> PartialOrd for RunId<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for RunId<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl<T: Identified> fmt::Debug for RunId<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let count = self.value & ((1 << COUNT_BITS) - 1);
        write!(f, "{:?}({count})", T::KIND)
    }
}

/// Gives the identifiers of one kind, in order. It is part of the run state, so that a run that is
/// saved and loaded goes on from the same count.
pub struct IdAllocator<T> {
    given: u64,
    kind: PhantomData<fn() -> T>,
}

impl<T> Default for IdAllocator<T> {
    fn default() -> Self {
        Self {
            given: 0,
            kind: PhantomData,
        }
    }
}

impl<T: Identified> IdAllocator<T> {
    /// One that has given `given` identifiers.
    pub(crate) const fn resumed(given: u64) -> Self {
        Self {
            given,
            kind: PhantomData,
        }
    }

    /// The identifier with the number `value`, or `None` if this has not given it.
    pub(crate) fn given_id(&self, value: u64) -> Option<RunId<T>> {
        T::KIND.has(value, self.given).then_some(RunId {
            value,
            kind: PhantomData,
        })
    }

    /// The kind, and how many identifiers of it have been given.
    pub(crate) const fn tally(&self) -> (Kind, u64) {
        (T::KIND, self.given)
    }

    /// The next identifier.
    ///
    /// # Panics
    ///
    /// If all 2⁴⁸ − 1 identifiers of the kind have been given, which at a million a day takes
    /// 770,000 years.
    pub fn next_id(&mut self) -> RunId<T> {
        self.given += 1;
        assert!(
            self.given < 1 << COUNT_BITS,
            "a kind has at most 2^48 - 1 identifiers"
        );
        RunId {
            value: (u64::from(T::KIND as u8) << COUNT_BITS) | self.given,
            kind: PhantomData,
        }
    }

    /// How many identifiers have been given.
    #[must_use]
    pub const fn given(&self) -> u64 {
        self.given
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Household;

    impl Identified for Household {
        const KIND: Kind = Kind::Household;
    }

    struct Person;

    impl Identified for Person {
        const KIND: Kind = Kind::Person;
    }

    #[test]
    fn each_kind_counts_on_its_own() {
        let mut households = IdAllocator::<Household>::default();
        let mut people = IdAllocator::<Person>::default();
        let first = households.next_id();
        assert_eq!(people.next_id().get(), (2 << 48) + 1);
        let second = households.next_id();
        assert_eq!(first.get(), (1 << 48) + 1);
        assert_eq!(second.get(), (1 << 48) + 2);
        assert!(first < second);
        assert_eq!(households.given(), 2);
        assert_eq!(format!("{second:?}"), "Household(2)");
    }

    #[test]
    fn only_a_number_that_was_given_is_an_identifier() {
        let mut people = IdAllocator::<Person>::resumed(4);
        assert!(people.given_id((2 << 48) + 5).is_none());
        let fifth = people.next_id();
        assert!(people.given_id(fifth.get()) == Some(fifth));
        for value in [0, 5, 2 << 48, (2 << 48) + 6, (1 << 48) + 5, (3 << 48) + 5] {
            assert!(people.given_id(value).is_none(), "{value:#x}");
        }
    }

    #[test]
    fn every_kind_is_listed_by_its_number() {
        let numbers = Kind::ALL.map(|kind| kind as u8);
        assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    }

    #[test]
    fn a_javascript_number_holds_the_largest_identifier() {
        let mut people = IdAllocator::<Person> {
            given: (1 << 48) - 2,
            kind: PhantomData,
        };
        assert_eq!(people.next_id().get(), (3 << 48) - 1);
        // The largest kind there can be, 31, with the largest count.
        assert_eq!((31_u64 << 48) + (1 << 48) - 1, (1 << 53) - 1);
    }

    #[test]
    #[should_panic(expected = "at most 2^48 - 1")]
    fn the_count_does_not_run_into_the_kind() {
        let mut people = IdAllocator::<Person> {
            given: (1 << 48) - 1,
            kind: PhantomData,
        };
        people.next_id();
    }

    /// Weekly and monthly work is spread over the days by the identifier's remainder.
    #[test]
    fn identifiers_fall_evenly_on_the_days_of_the_week_and_month() {
        let mut people = IdAllocator::<Person>::default();
        let ids: Vec<u64> = (0..2800).map(|_| people.next_id().get()).collect();
        for days in [7, 28] {
            for day in 0..days {
                let due = ids.iter().filter(|&&id| id % days == day).count();
                assert_eq!(due as u64, 2800 / days);
            }
        }
    }
}
