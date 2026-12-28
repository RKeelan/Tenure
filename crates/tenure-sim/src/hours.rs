//! The hours that people can work at establishments.
//!
//! "Hours" in `docs/specs/economy.md` specifies the rules. The weekly work of a household says how
//! many minutes a day each of its people with a job can work, and the [`WorkingDay`] of a date how
//! many of them a stoppage leaves.

use tenure_core::document::Id;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::calendar::Mark;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::switch::Switched;
use tenure_core::ruleset::working_time::{Area, Latitude, Stoppage};

use crate::span::Span;
use crate::step::{Rows, Run};
use crate::switches::{is_in_force, value};

/// The minutes of daylight in a day of no date, from which the stocks that a run starts with are
/// worked out.
const USUAL_DAYLIGHT: u32 = 12 * 60;

/// How long a day is worked, and the stoppages that it has in the town.
pub struct WorkingDay<'a> {
    minutes: u16,
    stoppages: Vec<Stopped<'a>>,
}

impl<'a> WorkingDay<'a> {
    /// Reads the day with the date `date`, in days from 1 January 1970 in the modern calendar, for
    /// a settlement of the kind `settlement_kind` at a `latitude`.
    ///
    /// A mark whose days are not worked out is taken not to fall, and a day to be dark if how long
    /// it is light is not known. [`populate`](crate::populate::populate) refuses to start a run in
    /// either case.
    #[must_use]
    pub fn read(
        ruleset: &'a Ruleset,
        settlement_kind: Option<&Id>,
        latitude: Option<Latitude>,
        date: i64,
    ) -> Self {
        let time = &ruleset.mechanisms.time.working_time;
        let light = time.daylight_on(&ruleset.mechanisms.time.calendar, latitude, date);
        let falls = |mark: &Id| falls_on(ruleset, settlement_kind, mark, date) == Some(true);
        let mut seasons = time.seasons.iter();
        let season = seasons.find(|season| falls(&season.mark));
        let allowance = match season {
            Some(season) => Some(&season.allowance),
            None => time.allowance.as_ref(),
        };
        let stoppages = stoppages(ruleset).filter(|stoppage| falls(&stoppage.mark));
        Self {
            minutes: minutes_less(ruleset, light.unwrap_or(0), allowance),
            stoppages: stoppages
                .map(|stoppage| Stopped::read(ruleset, stoppage))
                .collect(),
        }
    }

    /// The minutes that a person has for work, before any stoppage.
    #[must_use]
    pub fn minutes(&self) -> u16 {
        self.minutes
    }

    /// What is left of the `minutes` that a person has for work at a kind of establishment, in an
    /// occupation. If several stoppages bind them, it is what is left by the one that takes most.
    #[must_use]
    pub fn left(&self, minutes: u16, establishment_kind: &Id, occupation: &Id) -> u16 {
        let stoppages = self.stoppages.iter();
        let bind = stoppages.filter(|stopped| stopped.binds(establishment_kind, occupation));
        let left = bind.map(|stopped| stopped.left(minutes)).min();
        left.unwrap_or(minutes)
    }
}

/// A stoppage, and what it takes from the day.
struct Stopped<'a> {
    stoppage: &'a Stoppage,
    /// The minutes cut from the end of the day.
    cut: u32,
    /// The share withdrawn of what is left, in thousandths.
    share: u32,
}

impl<'a> Stopped<'a> {
    fn read(ruleset: &Ruleset, stoppage: &'a Stoppage) -> Self {
        Self {
            stoppage,
            cut: number(ruleset, stoppage.cut.as_ref()),
            share: number(ruleset, stoppage.share.as_ref()),
        }
    }

    fn binds(&self, establishment_kind: &Id, occupation: &Id) -> bool {
        let Stoppage {
            establishment_kinds,
            occupations,
            ..
        } = self.stoppage;
        (establishment_kinds.is_empty() && occupations.is_empty())
            || establishment_kinds.contains(establishment_kind)
            || occupations.contains(occupation)
    }

    /// The minutes left of `minutes`, rounded down.
    fn left(&self, minutes: u16) -> u16 {
        let uncut = u32::from(minutes).saturating_sub(self.cut);
        let left = uncut * 1000_u32.saturating_sub(self.share) / 1000;
        u16::try_from(left).expect("no more is left than there was")
    }
}

/// The stoppages in force in the town, on whatever days they fall.
fn stoppages(ruleset: &Ruleset) -> impl Iterator<Item = &Stoppage> {
    let stoppages = ruleset.mechanisms.time.working_time.stoppages.iter();
    stoppages.filter(|stoppage| {
        stoppage.area != Some(Area::Country) && is_in_force(ruleset, stoppage.when.as_ref())
    })
}

/// Whether a mark applies to the settlement and falls on a date, or `None` if that is not worked
/// out.
fn falls_on(ruleset: &Ruleset, settlement_kind: Option<&Id>, mark: &Id, date: i64) -> Option<bool> {
    let calendar = &ruleset.mechanisms.time.calendar;
    let mark = calendar.marks.get(mark.as_str());
    let mark = mark.filter(|mark| applies(ruleset, settlement_kind, mark));
    mark.map_or(Some(false), |mark| {
        calendar.falls_on(&mark.date, &ruleset.mechanisms.production.crops, date)
    })
}

/// Whether a mark is one of those that a settlement of this kind has.
fn applies(ruleset: &Ruleset, settlement_kind: Option<&Id>, mark: &Mark) -> bool {
    let kinds = &mark.settlement_kinds;
    let is_of_kind = kinds.is_empty() || settlement_kind.is_some_and(|kind| kinds.contains(kind));
    is_of_kind && is_in_force(ruleset, mark.when.as_ref())
}

/// The first mark of a season or a stoppage of the town whose days are not worked out.
pub(crate) fn undated_mark<'a>(ruleset: &'a Ruleset, settlement_kind: &Id) -> Option<&'a Id> {
    let (time, production) = (&ruleset.mechanisms.time, &ruleset.mechanisms.production);
    let seasons = &time.working_time.seasons;
    let marks = seasons.iter().map(|season| &season.mark);
    let mut marks = marks.chain(stoppages(ruleset).map(|stoppage| &stoppage.mark));
    marks.find(|mark| {
        let mark = time.calendar.marks.get(mark.as_str());
        let mark = mark.filter(|mark| applies(ruleset, Some(settlement_kind), mark));
        mark.is_some_and(|mark| !time.calendar.is_dated(&mark.date, &production.crops))
    })
}

/// A number that may be absent, which is 0, and may depend on a switch.
fn number(ruleset: &Ruleset, number: Option<&Switched<Number<u32>>>) -> u32 {
    let number = number.and_then(|number| value(ruleset, number));
    number.map_or(0, |number| number.get())
}

/// The minutes of a working day that is light for `light` minutes, with this allowance.
fn minutes_less(ruleset: &Ruleset, light: u32, allowance: Option<&Switched<Number<u32>>>) -> u16 {
    let minutes = light.saturating_sub(number(ruleset, allowance));
    u16::try_from(minutes).expect("a day has fewer minutes than that")
}

/// The minutes of a working day of no date, which is in no season.
pub(crate) fn usual_minutes(ruleset: &Ruleset) -> u16 {
    let time = &ruleset.mechanisms.time.working_time;
    minutes_less(ruleset, USUAL_DAYLIGHT, time.allowance.as_ref())
}

/// Says how many minutes a day the people of the households whose weekly work is due can work at
/// their jobs until the next. [`populate`](crate::populate::populate) says it for the days before
/// the first weekly work.
pub(crate) fn allot(run: &mut Run, day: u32, rows: &mut Rows) {
    let due = run.households_due(Span::Week, day, rows);
    let kinds = &run.ruleset.mechanisms.settlements.settlement_kinds;
    let kind = run.settlement_kind;
    let kind = kind.and_then(|kind| kinds.iter().nth(kind as usize));
    let date = run.first_day + i64::from(day);
    let working_day = WorkingDay::read(&run.ruleset, kind.map(|kind| &kind.id), run.latitude, date);
    let minutes = working_day.minutes();
    for (_, household) in due {
        for (person, _) in run.population.members(household) {
            rows.add(1);
            if run.jobs.set_minutes(person, minutes) {
                rows.add(1);
            }
        }
    }
}

#[cfg(test)]
mod tests;
