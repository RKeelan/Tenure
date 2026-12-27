//! The days on which date expressions fall.
//!
//! A day is a number of days from 1 January 1970 in the modern calendar, negative before it.

use super::super::mechanisms::Declarations;
use super::super::production::Crop;
use super::{
    Anchor, BaseYear, Calendar, DateExpr, Ordinal, Reckoning, days_from_julian, days_from_modern,
    gregorian_leap, julian_leap, solar_month_length,
};

/// An end of a run of days. A single day is both ends of its own.
#[derive(Clone, Copy)]
enum End {
    First,
    Last,
}

impl Calendar {
    /// The first day of a year of the base calendar, or `None` if that is not the modern one.
    #[must_use]
    pub fn first_day_of(&self, year: i32) -> Option<i64> {
        matches!(self.year, BaseYear::Modern {}).then(|| days_from_modern(year.into(), 1, 1))
    }

    /// The first day, from the day `from` on, on which a harvest or another span of days ends.
    /// `crops` are the ruleset's, whose harvests an expression may name. A range is taken to come
    /// round whenever its last day does.
    ///
    /// It is `None` for an expression that depends on anything but modern and Julian dates: a date
    /// of the declared or lunisolar year, an anchor other than a harvest, or a move to a day of a
    /// cycle. It is also `None` for one that is neither a single day nor a range.
    #[must_use]
    pub fn next_last_day(
        &self,
        span: &DateExpr,
        crops: &Declarations<Crop>,
        from: i64,
    ) -> Option<i64> {
        self.next_end(span, End::Last, crops, from)
    }

    /// The first day from `from` on that is this end of the days of `span`.
    ///
    /// It is a loop and not a recursion, since crops may each be dated by the harvest of the next
    /// in a chain as long as the ruleset.
    fn next_end<'a>(
        &'a self,
        mut span: &'a DateExpr,
        mut end: End,
        crops: &'a Declarations<Crop>,
        from: i64,
    ) -> Option<i64> {
        // The days that the offsets on the way add to the date at its end.
        let mut added = 0;
        loop {
            span = match span {
                DateExpr::Date {
                    reckoning,
                    month: Ordinal::Number(month),
                    day,
                    ..
                } => {
                    let reckoning = reckoning.unwrap_or_else(|| self.default_reckoning());
                    let date = next_date(reckoning, month.get(), day.get(), from - added)?;
                    return Some(date + added);
                }
                DateExpr::Mark { mark } => &self.marks.get(mark.as_str())?.date,
                DateExpr::Range {
                    from: first,
                    to: last,
                } => match end {
                    End::First => first.as_ref(),
                    End::Last => last.as_ref(),
                },
                DateExpr::Offset {
                    from: day,
                    days,
                    moved: None,
                } => {
                    added += days.as_ref().map_or(0, |days| i64::from(days.get()));
                    day.as_ref()
                }
                DateExpr::Anchor { anchor } => {
                    let crop;
                    (crop, end) = match anchor {
                        Anchor::HarvestStart(crop) => (crop, End::First),
                        Anchor::HarvestEnd(crop) => (crop, End::Last),
                        _ => return None,
                    };
                    &crops.get(crop.as_str())?.harvest
                }
                _ => return None,
            };
        }
    }
}

/// The first day from `from` on that is this day of a month of the modern or Julian calendar.
fn next_date(reckoning: Reckoning, month: u32, day: u32, from: i64) -> Option<i64> {
    // The years after which each calendar repeats, and the days in them.
    let (years, days) = match reckoning {
        Reckoning::Modern => (400, 146_097),
        Reckoning::Julian => (4, 1461),
        Reckoning::Declared | Reckoning::Lunisolar => return None,
    };
    let modern = reckoning == Reckoning::Modern;
    // This is the year of `from`, or one next to it. As many as eight years may pass from one
    // 29 February to the next.
    let near = 1970 + from.div_euclid(days) * years + from.rem_euclid(days) * years / days;
    let mut dates = (near - 2..=near + 10).filter_map(|year| {
        let (leap, date) = if modern {
            (gregorian_leap(year), days_from_modern(year, month, day))
        } else {
            (julian_leap(year), days_from_julian(year, month, day))
        };
        (day <= solar_month_length(month, leap)).then_some(date)
    });
    dates.find(|&date| date >= from)
}

#[cfg(test)]
mod tests;
