//! The fixed spans over which weekly and monthly work is spread.
//!
//! A span is 7 or 28 days counted from the start of the run, whatever the ruleset's calendar says.
//! A row does the work of a span on the days whose remainder by the span's length is that of the
//! row's identifier: once in any 7 days, or once in any 28. Rows are given consecutive
//! identifiers, so the work of a day is close to an equal share of the whole.
//!
//! Since 28 is a multiple of 7, the day of a row's monthly work is always one of its weekly work.

use crate::id::RunId;

/// A span over which work is spread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    /// Seven days.
    Week,
    /// Twenty-eight days.
    Month,
}

impl Span {
    /// The number of days in the span.
    #[must_use]
    pub const fn days(self) -> u32 {
        match self {
            Self::Week => 7,
            Self::Month => 28,
        }
    }

    /// Whether the row with the identifier `row` does the work of the span on `day`.
    #[must_use]
    pub fn is_due<T>(self, row: RunId<T>, day: u32) -> bool {
        row.get() % u64::from(self.days()) == u64::from(day % self.days())
    }

    /// The first day, from `day` on, that is the last before the row with the identifier `row` does
    /// the work of the span again.
    #[must_use]
    pub fn last_day<T>(self, row: RunId<T>, day: u32) -> u32 {
        let days = u64::from(self.days());
        let left = (row.get() % days + days - 1 - u64::from(day) % days) % days;
        day.saturating_add(u32::try_from(left).expect("it is less than the days of the span"))
    }

    /// The last day, up to `day`, on which the row with the identifier `row` did the work of the
    /// span, or day 0 if that day has not come.
    #[must_use]
    pub fn latest_day<T>(self, row: RunId<T>, day: u32) -> u32 {
        let days = self.days();
        let turn = u32::try_from(row.get() % u64::from(days));
        let turn = turn.expect("it is less than the days of the span");
        day.saturating_sub((day % days + days - turn) % days)
    }
}
