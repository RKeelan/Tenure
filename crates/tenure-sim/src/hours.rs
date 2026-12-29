//! The hours that people can work at establishments.
//!
//! "Hours" in `docs/specs/economy.md` specifies the rules. The weekly work of a household says how
//! many minutes a day each of its people with a job can work, and the [`WorkingDay`] of a date how
//! many of them a stoppage leaves.

use tenure_core::document::Id;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::calendar::Mark;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::society::Want;
use tenure_core::ruleset::switch::Switched;
use tenure_core::ruleset::working_time::{Area, Latitude, Stoppage};
use tenure_core::table::Handle;

use crate::establishments::{Establishment, Establishments};
use crate::production::maker_kind;
use crate::span::Span;
use crate::step::{Rows, Run};
use crate::switches::{is_in_force, value};

/// The minutes of daylight in a day of no date, from which the stocks that a run starts with are
/// worked out.
const USUAL_DAYLIGHT: u32 = 12 * 60;

/// The least minutes that a day has, before the allowance, at an establishment of a kind that may
/// work after dark.
const LEAST_AFTER_DARK: u32 = 12 * 60;

/// How long a day is worked, and the stoppages that it has in the town.
pub struct WorkingDay<'a> {
    minutes: u16,
    /// The kinds of establishment that may work after dark, and their minutes.
    after_dark: (&'a [Id], u16),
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
        let light = light.unwrap_or(0);
        let after_dark = time.after_dark.as_ref();
        let after_dark = after_dark.and_then(|kinds| value(ruleset, kinds));
        let lit = minutes_less(ruleset, light.max(LEAST_AFTER_DARK), allowance);
        let stoppages = stoppages(ruleset).filter(|stoppage| falls(&stoppage.mark));
        Self {
            minutes: minutes_less(ruleset, light, allowance),
            after_dark: (after_dark.map_or(&[], Vec::as_slice), lit),
            stoppages: stoppages
                .map(|stoppage| Stopped::read(ruleset, stoppage))
                .collect(),
        }
    }

    /// The minutes that a person has for work by daylight, before any stoppage.
    #[must_use]
    pub fn minutes(&self) -> u16 {
        self.minutes
    }

    /// The minutes that a person has for work at a kind of establishment, before any stoppage.
    #[must_use]
    pub fn minutes_at(&self, establishment_kind: &Id) -> u16 {
        let (kinds, minutes) = self.after_dark;
        if kinds.contains(establishment_kind) {
            minutes
        } else {
            self.minutes
        }
    }

    /// The minutes that a person has for work at one of the `establishments`, before any stoppage.
    pub(crate) fn minutes_in(
        &self,
        ruleset: &Ruleset,
        establishments: &Establishments,
        establishment: Handle<Establishment>,
    ) -> u16 {
        let row = establishments.establishments().table().get(establishment);
        let row = row.expect("an establishment where somebody works is there");
        let mut kinds = ruleset.mechanisms.work.establishments.iter();
        let kind = kinds.nth(usize::from(row.kind));
        self.minutes_at(&kind.expect("a position is that of a kind").id)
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
pub(crate) fn falls_on(
    ruleset: &Ruleset,
    settlement_kind: Option<&Id>,
    mark: &Id,
    date: i64,
) -> Option<bool> {
    let calendar = &ruleset.mechanisms.time.calendar;
    let mark = calendar.marks.get(mark.as_str());
    let mark = mark.filter(|mark| applies(ruleset, settlement_kind, mark));
    mark.map_or(Some(false), |mark| {
        calendar.falls_on(&mark.date, &ruleset.mechanisms.production.crops, date)
    })
}

/// Whether a settlement of this kind has a mark. One that it does not have falls on no date.
pub(crate) fn has_mark(ruleset: &Ruleset, settlement_kind: Option<&Id>, mark: &Id) -> bool {
    let mark = ruleset.mechanisms.time.calendar.marks.get(mark.as_str());
    mark.is_some_and(|mark| applies(ruleset, settlement_kind, mark))
}

/// Whether a mark is one of those that a settlement of this kind has.
fn applies(ruleset: &Ruleset, settlement_kind: Option<&Id>, mark: &Mark) -> bool {
    let kinds = &mark.settlement_kinds;
    let is_of_kind = kinds.is_empty() || settlement_kind.is_some_and(|kind| kinds.contains(kind));
    is_of_kind && is_in_force(ruleset, mark.when.as_ref())
}

/// The first mark of a season or a stoppage of the town, of a recipe that its establishments work,
/// of a rate of pay, of a form of market that a run holds, of a need or a good that is forbidden,
/// or of the grazing of a herd, whose days are not worked out.
pub(crate) fn undated_mark<'a>(ruleset: &'a Ruleset, settlement_kind: &Id) -> Option<&'a Id> {
    let (time, production) = (&ruleset.mechanisms.time, &ruleset.mechanisms.production);
    let seasons = &time.working_time.seasons;
    let marks = seasons.iter().map(|season| &season.mark);
    let marks = marks.chain(stoppages(ruleset).map(|stoppage| &stoppage.mark));
    let recipes = production.recipes.iter().filter(|recipe| {
        maker_kind(recipe).is_some() && is_in_force(ruleset, recipe.when.as_ref())
    });
    let marks = marks.chain(recipes.filter_map(|recipe| recipe.season.as_ref()));
    let pay = ruleset.mechanisms.work.terms_of_hire.iter();
    let rates = pay
        .filter_map(|term| term.pay.as_ref())
        .flat_map(|pay| &pay.rates);
    let marks = marks.chain(rates.filter_map(|rate| rate.season.as_ref()));
    let forms = ruleset.mechanisms.markets.forms.iter();
    let held = forms.filter(|form| form.places.is_some());
    let marks = marks.chain(held.filter_map(|form| form.days.as_ref()));
    let classes = ruleset.mechanisms.society.classes.iter();
    let ladders = classes.flat_map(|class| {
        let grades = class.grades.iter();
        let of_grades = grades.filter_map(|grade| grade.ladder.as_ref());
        class.ladder.iter().chain(of_grades)
    });
    let rungs = ladders.flat_map(|ladder| &ladder.rungs);
    let needs = rungs.filter(|rung| matches!(rung.want, Want::Need { .. }));
    let marks = marks.chain(needs.flat_map(|rung| rung.marks.iter()));
    let needs = ruleset.mechanisms.goods.needs.iter();
    let members = needs.flat_map(|need| &need.members);
    let forbidden = members.flat_map(|member| &member.forbidden);
    let marks = marks.chain(forbidden.map(|forbidden| &forbidden.mark));
    let herds = production.herds.iter();
    let herds = herds.filter(|herd| is_in_force(ruleset, herd.when.as_ref()));
    let mut marks = marks.chain(herds.filter_map(|herd| herd.grazing.as_ref()));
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

/// The working day of a day of the run.
pub(crate) fn working_day(run: &Run, day: u32) -> WorkingDay<'_> {
    let date = run.first_day + i64::from(day);
    working_day_on(&run.ruleset, run.settlement_kind, run.latitude, date)
}

/// The working day of a date in a run with this ruleset, whose settlement is at a `latitude` and of
/// the kind at the position `settlement_kind`.
fn working_day_on(
    ruleset: &Ruleset,
    settlement_kind: Option<u32>,
    latitude: Option<Latitude>,
    date: i64,
) -> WorkingDay<'_> {
    let kinds = &ruleset.mechanisms.settlements.settlement_kinds;
    let kind = settlement_kind.and_then(|kind| kinds.iter().nth(kind as usize));
    WorkingDay::read(ruleset, kind.map(|kind| &kind.id), latitude, date)
}

/// Says how many minutes a day the people of the households whose weekly work is due can work at
/// their jobs until the next. [`populate`](crate::populate::populate) says it for the days before
/// the first weekly work.
pub(crate) fn allot(run: &mut Run, day: u32, rows: &mut Rows) {
    let due = run.households_due(Span::Week, day, rows);
    let date = run.first_day + i64::from(day);
    let working_day = working_day_on(&run.ruleset, run.settlement_kind, run.latitude, date);
    for (_, household) in due {
        for (person, _) in run.population.members(household) {
            rows.add(1);
            if let Some(workplace) = run.jobs.workplace(person) {
                let minutes = working_day.minutes_in(&run.ruleset, &run.establishments, workplace);
                run.jobs.set_minutes(person, minutes);
                // The job and the establishment.
                rows.add(2);
            }
        }
    }
}

#[cfg(test)]
mod tests;
