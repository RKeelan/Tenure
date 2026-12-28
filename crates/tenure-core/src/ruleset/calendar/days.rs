//! The days on which date expressions fall.
//!
//! A day is a number of days from 1 January 1970 in the modern calendar, negative before it.

use super::super::mechanisms::Declarations;
use super::super::production::Crop;
use super::{
    Anchor, BaseYear, Calendar, DateExpr, DatedDay, Direction, Id, Mark, Ordinal, Reckoning,
    days_from_julian, days_from_modern, gregorian_leap, julian_leap, solar_month_length,
};

/// An end of a run of days. A single day is both ends of its own.
#[derive(Clone, Copy)]
enum End {
    First,
    Last,
}

/// Which of the days on which something falls is looked for.
#[derive(Clone, Copy)]
enum Side {
    /// The first of them from a day on.
    From,
    /// The last of them up to a day, that day included.
    UpTo,
}

/// The days on which a day of a cycle falls: one of them, and the days from each to the next.
#[derive(Clone, Copy)]
struct CycleDays {
    one: i64,
    length: i64,
}

impl CycleDays {
    /// The last of them up to `day`, that day included.
    fn up_to(self, day: i64) -> i64 {
        day - (day - self.one).rem_euclid(self.length)
    }

    /// The first day that moves to `after` and not to `before`, the one of them before it.
    fn turn(before: i64, after: i64, direction: Direction) -> i64 {
        match direction {
            Direction::OnOrAfter => before + 1,
            Direction::OnOrBefore => after,
            Direction::Nearest => (before + after + 1).div_euclid(2),
        }
    }

    /// The one of them that `day` moves to.
    fn moved(self, day: i64, direction: Direction) -> i64 {
        let before = self.up_to(day);
        let after = before + self.length;
        if day >= Self::turn(before, after, direction) {
            after
        } else {
            before
        }
    }

    /// The day beside which a day has to be sought, so that what it moves to is the one sought
    /// beside `day`. No later day moves to an earlier one of the cycle, so there is such a day.
    fn unmoved(self, day: i64, direction: Direction, side: Side) -> i64 {
        let before = match side {
            Side::From => self.up_to(day - 1),
            Side::UpTo => self.up_to(day),
        };
        let turn = Self::turn(before, before + self.length, direction);
        match side {
            Side::From => turn,
            Side::UpTo => turn - 1,
        }
    }
}

impl Calendar {
    /// The first day of a year of the base calendar, or `None` if that is not the modern one.
    #[must_use]
    pub fn first_day_of(&self, year: i32) -> Option<i64> {
        self.is_modern()
            .then(|| days_from_modern(year.into(), 1, 1))
    }

    /// The position in the year of the month that `day` is in, from 0, or `None` if the base
    /// calendar is not the modern one.
    pub(crate) fn modern_month_of(&self, day: i64) -> Option<usize> {
        if !self.is_modern() {
            return None;
        }
        let year = modern_year(day);
        (0..12)
            .rev()
            .find(|&month| days_from_modern(year, month + 1, 1) <= day)
            .map(|month| month as usize)
    }

    /// The first day, from the day `from` on, on which a harvest or another span of days ends.
    /// `crops` are the ruleset's, whose harvests an expression may name. A range is taken to come
    /// round whenever its last day does.
    ///
    /// It is `None` for an expression whose days are not worked out: one that depends on a date of
    /// the declared or lunisolar year, or on an anchor other than Easter or a harvest. It is also
    /// `None` for one that is neither a single day nor a range.
    #[must_use]
    pub fn next_last_day(
        &self,
        span: &DateExpr,
        crops: &Declarations<Crop>,
        from: i64,
    ) -> Option<i64> {
        self.end_beside(span, End::Last, crops, Side::From, from)
    }

    /// The last day, up to the day `to`, on which a harvest or another span of days ends. The
    /// rest is as for [`Self::next_last_day`].
    #[must_use]
    pub fn previous_last_day(
        &self,
        span: &DateExpr,
        crops: &Declarations<Crop>,
        to: i64,
    ) -> Option<i64> {
        self.end_beside(span, End::Last, crops, Side::UpTo, to)
    }

    /// The marks that `day` has, of those for which `applies` holds, in the ruleset's order. It is
    /// for the caller to say which apply, by the kind of settlement and the switches. `crops` are
    /// the ruleset's.
    ///
    /// # Errors
    ///
    /// The first of those marks whose days are not worked out ([`Self::falls_on`]).
    pub fn marks_on(
        &self,
        crops: &Declarations<Crop>,
        day: i64,
        applies: impl Fn(&Mark) -> bool,
    ) -> Result<Vec<&Mark>, &Mark> {
        let mut marks = Vec::new();
        for mark in self.marks.iter().filter(|mark| applies(mark)) {
            if self.falls_on(&mark.date, crops, day).ok_or(mark)? {
                marks.push(mark);
            }
        }
        Ok(marks)
    }

    /// Whether an expression falls on `day`. A slot falls on the days of its default, and never if
    /// it has none. `crops` are the ruleset's.
    ///
    /// It is `None` if that is not worked out: for an expression that depends on a date of the
    /// declared or lunisolar year, on an anchor other than Easter or a harvest, on the number of a
    /// year that is not the modern one, or on the start of an obligation.
    #[must_use]
    pub fn falls_on(&self, date: &DateExpr, crops: &Declarations<Crop>, day: i64) -> Option<bool> {
        let mut date = date;
        loop {
            date = match date {
                DateExpr::Mark { mark } => &self.marks.get(mark.as_str())?.date,
                DateExpr::Slot { default: None } => return Some(false),
                DateExpr::Slot {
                    default: Some(default),
                } => default.as_ref(),
                DateExpr::Every {
                    years,
                    offset,
                    date,
                } => {
                    if !self.is_modern() {
                        return None;
                    }
                    let offset = offset.as_ref().map_or(0, |offset| i64::from(offset.get()));
                    if (modern_year(day) - offset).rem_euclid(years.get().into()) != 0 {
                        return Some(false);
                    }
                    date.as_ref()
                }
                DateExpr::CycleDay { cycle, day: of } => {
                    return Some(self.cycle_days(cycle, of)?.up_to(day) == day);
                }
                DateExpr::Range { .. } => {
                    // The day is in the range if one has begun since the last that ended before it.
                    let ended = self.end_beside(date, End::Last, crops, Side::UpTo, day - 1)?;
                    let begins = self.end_beside(date, End::First, crops, Side::From, ended + 1)?;
                    return Some(begins <= day);
                }
                _ => {
                    let next = self.end_beside(date, End::First, crops, Side::From, day)?;
                    return Some(next == day);
                }
            };
        }
    }

    /// Whether the days of an expression are worked out, on whatever days it falls. Those of an
    /// expression that never falls are. `crops` are the ruleset's.
    #[must_use]
    pub fn is_dated(&self, date: &DateExpr, crops: &Declarations<Crop>) -> bool {
        let mut date = date;
        loop {
            date = match date {
                DateExpr::Mark { mark } => match self.marks.get(mark.as_str()) {
                    Some(mark) => &mark.date,
                    None => return false,
                },
                DateExpr::Slot {
                    default: Some(default),
                } => default.as_ref(),
                // Most days are in none of its years, so the date in it is asked about alone.
                DateExpr::Every { date, .. } if self.is_modern() => date.as_ref(),
                _ => return self.falls_on(date, crops, 0).is_some(),
            };
        }
    }

    /// Whether the base year is that of the modern calendar.
    fn is_modern(&self) -> bool {
        matches!(self.year, BaseYear::Modern {})
    }

    /// The days on which a day of a cycle falls, or `None` if the cycle's first day is a date of
    /// the declared year.
    fn cycle_days(&self, cycle: &Id, day: &Ordinal) -> Option<CycleDays> {
        let cycle = self.cycles.get(cycle.as_str())?;
        let DatedDay::Solar(epoch) = self.check_dated_day(&cycle.epoch).ok()? else {
            return None;
        };
        let position = match day {
            Ordinal::Number(number) => i64::from(number.get()) - 1,
            Ordinal::Name(name) => {
                let mut names = cycle.names.iter().flatten();
                i64::try_from(names.position(|of| of == name)?).ok()?
            }
        };
        Some(CycleDays {
            one: epoch + position,
            length: cycle.length.get().into(),
        })
    }

    /// Of the days that are this end of the days of `span`, the one on this side of `day`.
    ///
    /// It is a loop and not a recursion, since crops may each be dated by the harvest of the next
    /// in a chain as long as the ruleset.
    fn end_beside<'a>(
        &'a self,
        mut span: &'a DateExpr,
        mut end: End,
        crops: &'a Declarations<Crop>,
        side: Side,
        mut day: i64,
    ) -> Option<i64> {
        // What the offsets on the way do to the date at its end: the days that each adds, and then
        // its move. The last on the way is done first.
        let mut offsets = Vec::new();
        let date = loop {
            span = match span {
                DateExpr::Date {
                    reckoning,
                    month: Ordinal::Number(month),
                    day: of,
                    ..
                } => {
                    let reckoning = reckoning.unwrap_or_else(|| self.default_reckoning());
                    break date_beside(reckoning, month.get(), of.get(), side, day)?;
                }
                DateExpr::Anchor {
                    anchor: Anchor::Easter,
                } => break yearly_beside(Reckoning::Julian, side, day, |year| Some(easter(year)))?,
                DateExpr::Mark { mark } => &self.marks.get(mark.as_str())?.date,
                DateExpr::Range {
                    from: first,
                    to: last,
                } => match end {
                    End::First => first.as_ref(),
                    End::Last => last.as_ref(),
                },
                DateExpr::Offset { from, days, moved } => {
                    let days = days.as_ref().map_or(0, |days| i64::from(days.get()));
                    let moved = match moved {
                        Some(moved) => {
                            let cycle = self.cycle_days(&moved.cycle, &moved.day)?;
                            day = cycle.unmoved(day, moved.direction, side);
                            Some((cycle, moved.direction))
                        }
                        None => None,
                    };
                    day -= days;
                    offsets.push((days, moved));
                    from.as_ref()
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
        };
        let offsets = offsets.into_iter().rev();
        Some(offsets.fold(date, |date, (days, moved)| {
            let date = date + days;
            moved.map_or(date, |(cycle, direction)| cycle.moved(date, direction))
        }))
    }
}

/// Of the days that are this day of a month of the modern or Julian calendar, the one on this side
/// of `beside`.
fn date_beside(reckoning: Reckoning, month: u32, day: u32, side: Side, beside: i64) -> Option<i64> {
    let modern = match reckoning {
        Reckoning::Modern => true,
        Reckoning::Julian => false,
        Reckoning::Declared | Reckoning::Lunisolar => return None,
    };
    yearly_beside(reckoning, side, beside, |year| {
        let (leap, date) = if modern {
            (gregorian_leap(year), days_from_modern(year, month, day))
        } else {
            (julian_leap(year), days_from_julian(year, month, day))
        };
        (day <= solar_month_length(month, leap)).then_some(date)
    })
}

/// Of the days that `date` gives for the years of the modern or Julian calendar, the one on this
/// side of `day`. It gives a day of the year, and none in a year that lacks the day.
fn yearly_beside(
    reckoning: Reckoning,
    side: Side,
    day: i64,
    date: impl Fn(i64) -> Option<i64>,
) -> Option<i64> {
    let near = year_near(reckoning, day);
    // As many as eight years may pass from one 29 February to the next.
    match side {
        Side::From => {
            let mut dates = (near - 2..=near + 10).filter_map(date);
            dates.find(|&date| date >= day)
        }
        Side::UpTo => {
            let mut dates = (near - 10..=near + 2).rev().filter_map(date);
            dates.find(|&date| date <= day)
        }
    }
}

/// The year of a day in the Julian calendar, or else the modern one, or a year next to it.
fn year_near(reckoning: Reckoning, day: i64) -> i64 {
    // The years after which each calendar repeats, and the days in them.
    let (years, days) = match reckoning {
        Reckoning::Julian => (4, 1461),
        _ => (400, 146_097),
    };
    1970 + day.div_euclid(days) * years + day.rem_euclid(days) * years / days
}

/// The year of a day in the modern calendar.
fn modern_year(day: i64) -> i64 {
    let near = year_near(Reckoning::Modern, day);
    if day < days_from_modern(near, 1, 1) {
        near - 1
    } else if day < days_from_modern(near + 1, 1, 1) {
        near
    } else {
        near + 1
    }
}

/// Easter Sunday of a year of the Julian calendar, by the Julian computus.
fn easter(year: i64) -> i64 {
    // The days from 21 March to the paschal full moon, by the year's place in the cycle of 19.
    let moon = (19 * year.rem_euclid(19) + 15) % 30;
    // The days from the day after the full moon to the first Sunday.
    let sunday = (2 * year.rem_euclid(4) + 4 * year.rem_euclid(7) - moon + 34) % 7;
    days_from_julian(year, 3, 22) + moon + sunday
}

#[cfg(test)]
mod tests;
