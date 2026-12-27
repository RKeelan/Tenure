//! The events that are to come, each filed under its day.
//!
//! What will happen to a person or a household on a day that is already known, such as the end of
//! an illness, is filed under that day, so that no system looks at everyone every day to find those
//! it concerns. An event is a day, an [`EventKind`] and the identifier of its subject. Anything
//! else there is to know is on the subject's row.
//!
//! The events of a day are sorted by kind and then by identifier when the day begins, so the order
//! in which they were filed has no effect. Each system takes the events of its own kinds in its
//! turn.
//!
//! An event filed twice under a day, as when it is put off and then brought back, happens once.
//!
//! An event is not withdrawn when its subject dies or ends, or when it no longer applies. It is
//! taken on its day like any other, and the system that takes it finds from the subject's row that
//! there is nothing to do. Identifiers are never used again, so it cannot reach another subject.

use std::collections::BTreeMap;
use std::marker::PhantomData;

use crate::digest::Digest;
use crate::id::{Identified, Kind, RunId};
use crate::step::Rows;

mod saved;

/// The bits of a packed event that hold its subject's identifier. The kind's number is in the 11
/// bits above.
const SUBJECT_BITS: u32 = 53;

/// The last day of a run, since a day of birth is an `i32`.
const LAST_DAY: u32 = i32::MAX.cast_unsigned();

/// The numbers of the kinds of event.
///
/// Every kind is listed here, so that no two have the same number. A number is stored in saved
/// runs, so it is from 1 to 2047, never changes and is never given to another kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventNumber {
    /// The death of a person, in tests.
    #[cfg(test)]
    TestDeath = 1,
    /// The division of a household, in tests.
    #[cfg(test)]
    TestDivision = 2,
    /// The highest number there can be, in tests.
    #[cfg(test)]
    TestHighest = 2047,
    /// A number too high for a kind, in tests.
    #[cfg(test)]
    TestTooHigh = 2048,
}

/// The kinds of event, each with the kind of the rows that it happens to. Loading a run refuses an
/// event of a kind that is not here.
const KINDS: &[(EventNumber, Kind)] = &[
    #[cfg(test)]
    (EventNumber::TestDeath, Kind::Person),
    #[cfg(test)]
    (EventNumber::TestDivision, Kind::Household),
    #[cfg(test)]
    (EventNumber::TestHighest, Kind::Person),
];

/// A kind of event that happens to rows of kind `T`. The systems that file events define their
/// kinds as constants.
pub struct EventKind<T> {
    number: u16,
    subject: PhantomData<fn() -> T>,
}

impl<T: Identified> EventKind<T> {
    /// The kind with the given number.
    ///
    /// # Panics
    ///
    /// If the number is not from 1 to 2047, or `KINDS` does not have it with the kind of `T`.
    #[cfg_attr(not(test), expect(dead_code, reason = "no system files events"))]
    pub(crate) const fn new(number: EventNumber) -> Self {
        let number = number as u16;
        assert!(
            number >= 1 && number < 1 << (u64::BITS - SUBJECT_BITS),
            "the number of a kind of event is from 1 to 2047"
        );
        let mut listed = false;
        let mut at = 0;
        while at < KINDS.len() {
            if KINDS[at].0 as u16 == number {
                listed = KINDS[at].1 as u8 == T::KIND as u8;
            }
            at += 1;
        }
        assert!(
            listed,
            "a kind of event is listed with the rows that it happens to"
        );
        Self {
            number,
            subject: PhantomData,
        }
    }
}

/// The events that are to come, and the count of days.
#[derive(Default)]
pub struct EventQueue {
    /// The first day that has not begun.
    next_day: u32,
    /// The events of each day that has not begun, in the order in which they were filed. An event
    /// is packed in one word, whose order is that of the kinds and then of the identifiers.
    filed: BTreeMap<u32, Vec<u64>>,
    /// The events of the day in progress that no system has taken yet, in order.
    today: Vec<u64>,
}

impl EventQueue {
    /// The first day that has not begun. Between steps, it is the day that the next step runs.
    #[must_use]
    pub const fn next_day(&self) -> u32 {
        self.next_day
    }

    /// Files an event of a kind under `day`. One that is already filed under it changes nothing.
    ///
    /// # Panics
    ///
    /// If `day` has begun, since the system that takes the event may have had its turn. What is due
    /// on the day in progress is done at once, not filed. Also if `day` is after the last day of a
    /// run, which is 2³¹ − 1.
    pub fn file<T: Identified>(&mut self, day: u32, kind: EventKind<T>, subject: RunId<T>) {
        assert!(
            day >= self.next_day,
            "an event cannot be filed under day {day}, which has begun"
        );
        assert!(day <= LAST_DAY, "a run has no day {day}");
        let event = (u64::from(kind.number) << SUBJECT_BITS) | subject.get();
        self.filed.entry(day).or_default().push(event);
    }

    /// Takes the day's events of a kind, adds their number to `rows`, and returns their subjects by
    /// identifier.
    ///
    /// All of them are then taken, whatever the caller does with them. A subject may be gone, or
    /// may have changed so that the event no longer applies, and the caller has to check.
    pub fn take<T: Identified>(&mut self, kind: EventKind<T>, rows: &mut Rows) -> Vec<RunId<T>> {
        let number = u64::from(kind.number);
        let start = self
            .today
            .partition_point(|event| event >> SUBJECT_BITS < number);
        let end = self
            .today
            .partition_point(|event| event >> SUBJECT_BITS <= number);
        rows.add(end - start);
        self.today
            .drain(start..end)
            .map(|event| RunId::from_number(event & ((1 << SUBJECT_BITS) - 1)))
            .collect()
    }

    /// Adds the next day and the events that are to come to `digest`.
    ///
    /// # Panics
    ///
    /// If the day in progress has events that no system has taken. A digest is taken between days.
    pub fn add_to_digest(&self, digest: &mut Digest) {
        self.check_all_taken();
        digest.add("run.day", 0, u64::from(self.next_day));
        for (&day, events) in &self.filed {
            for event in in_order(events.clone()) {
                digest.add("events.day", event, u64::from(day) + 1);
            }
        }
    }

    /// Begins the next day and returns it. Its events can then be taken.
    ///
    /// # Panics
    ///
    /// If the day before has events that no system took, or was the last day of a run.
    pub(crate) fn begin_day(&mut self) -> u32 {
        self.check_all_taken();
        let day = self.next_day;
        assert!(day <= LAST_DAY, "a run has no day {day}");
        self.next_day = day + 1;
        self.today = in_order(self.filed.remove(&day).unwrap_or_default());
        day
    }

    /// Checks that every event of the day in progress has been taken.
    ///
    /// # Panics
    ///
    /// If one has not, which at the end of the day means that no system takes its kind.
    pub(crate) fn check_all_taken(&self) {
        if let Some(event) = self.today.first() {
            panic!(
                "no system took the day's events of kind {}",
                event >> SUBJECT_BITS
            );
        }
    }
}

/// A day's events by kind and then by identifier, each once.
fn in_order(mut events: Vec<u64>) -> Vec<u64> {
    events.sort_unstable();
    events.dedup();
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::IdAllocator;
    use crate::population::{Household, Person, PersonId};

    const FIRST: EventKind<Person> = EventKind::new(EventNumber::TestDeath);
    const SECOND: EventKind<Household> = EventKind::new(EventNumber::TestDivision);
    const LAST: EventKind<Person> = EventKind::new(EventNumber::TestHighest);

    fn people() -> [PersonId; 4] {
        let mut ids = IdAllocator::default();
        std::array::from_fn(|_| ids.next_id())
    }

    fn take<T: Identified>(events: &mut EventQueue, kind: EventKind<T>) -> Vec<RunId<T>> {
        events.take(kind, &mut Rows::default())
    }

    #[test]
    fn a_kind_is_taken_by_identifier_and_leaves_the_others() {
        let people = people();
        let household = IdAllocator::default().next_id();
        let mut events = EventQueue::default();
        events.file(0, LAST, people[1]);
        events.file(0, FIRST, people[2]);
        events.file(1, FIRST, people[3]);
        events.file(0, SECOND, household);
        events.file(0, FIRST, people[0]);
        events.file(0, LAST, people[0]);
        assert_eq!(events.begin_day(), 0);
        assert_eq!(take(&mut events, LAST), [people[0], people[1]]);
        assert_eq!(take(&mut events, FIRST), [people[0], people[2]]);
        assert!(take(&mut events, FIRST).is_empty());
        assert_eq!(take(&mut events, SECOND), [household]);
        events.check_all_taken();
        assert_eq!(events.begin_day(), 1);
        assert_eq!(take(&mut events, FIRST), [people[3]]);
        events.check_all_taken();
        assert!(events.filed.is_empty());
    }

    #[test]
    fn an_event_can_be_filed_under_the_next_day_while_a_day_is_in_progress() {
        let people = people();
        let mut events = EventQueue::default();
        events.begin_day();
        events.file(1, FIRST, people[0]);
        assert!(take(&mut events, FIRST).is_empty());
        events.check_all_taken();
        events.begin_day();
        assert_eq!(take(&mut events, FIRST), [people[0]]);
    }

    #[test]
    #[should_panic(expected = "day 0, which has begun")]
    fn an_event_cannot_be_filed_under_the_day_in_progress() {
        let mut events = EventQueue::default();
        events.begin_day();
        events.file(0, FIRST, people()[0]);
    }

    /// An illness is to end on day 5, then on day 8, and then on day 5 again.
    #[test]
    fn an_event_that_is_moved_away_and_back_happens_once() {
        let person = people()[0];
        let digest = |days: &[u32]| {
            let mut events = EventQueue::default();
            for &day in days {
                events.file(day, FIRST, person);
            }
            let mut digest = Digest::default();
            events.add_to_digest(&mut digest);
            (events, digest)
        };
        let (mut events, moved) = digest(&[5, 8, 5]);
        assert_eq!(moved, digest(&[8, 5]).1);
        assert_ne!(moved, digest(&[8]).1);
        for day in 0..10 {
            assert_eq!(events.begin_day(), day);
            let expected = usize::from(day == 5 || day == 8);
            assert_eq!(take(&mut events, FIRST).len(), expected);
        }
    }

    #[test]
    #[should_panic(expected = "events of kind 1")]
    fn a_digest_is_not_taken_while_the_day_has_events_left() {
        let mut events = EventQueue::default();
        events.file(0, FIRST, people()[0]);
        events.begin_day();
        events.add_to_digest(&mut Digest::default());
    }

    #[test]
    #[should_panic(expected = "events of kind 1")]
    fn a_day_does_not_begin_while_the_last_has_events_left() {
        let mut events = EventQueue::default();
        events.file(0, FIRST, people()[0]);
        events.begin_day();
        events.begin_day();
    }

    #[test]
    #[should_panic(expected = "no day 2147483648")]
    fn a_run_ends_with_the_last_day_that_a_birth_can_have() {
        let mut events = EventQueue {
            next_day: LAST_DAY,
            ..EventQueue::default()
        };
        assert_eq!(events.begin_day(), 2_147_483_647);
        events.begin_day();
    }

    #[test]
    #[should_panic(expected = "no day 2147483648")]
    fn an_event_cannot_be_filed_after_the_last_day() {
        EventQueue::default().file(LAST_DAY + 1, FIRST, people()[0]);
    }

    #[test]
    #[should_panic(expected = "not that of a Household")]
    fn an_identifier_is_not_read_as_one_of_another_kind() {
        RunId::<Household>::from_number(people()[0].get());
    }

    #[test]
    #[should_panic(expected = "from 1 to 2047")]
    fn a_kind_does_not_run_past_its_bits() {
        let _ = EventKind::<Person>::new(EventNumber::TestTooHigh);
    }
}
