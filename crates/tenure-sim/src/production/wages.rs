//! The wages of a day's work.
//!
//! "Wages" in `docs/specs/economy.md` specifies the rules. A wage is entered in the ledger on the
//! day on which it is earned, as a debt of the establishment to the household of whoever earned it.

use std::collections::BTreeMap;

use tenure_core::document::Id;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::calendar::DateExpr;
use tenure_core::ruleset::work::{Length, TermOfHire};

use super::plan::{Hire, Pay, Plan};
use crate::accounts::Owner;
use crate::debts::{Cause, Debt, DebtKey, Party};
use crate::establishments::EstablishmentId;
use crate::population::{HouseholdId, Position};
use crate::span::Span;
use crate::step::{Rows, Run};

/// The most days for which the next day of pay of a term is looked for. A day that comes every year
/// but in some years only, as 29 February does, comes at least once in eight.
const MOST_DAYS_AHEAD: u32 = 8 * 366;

/// The days after which the modern calendar repeats, which are those of 400 years.
const DAYS_OF_THE_CALENDAR: u32 = 146_097;

/// The quarter days in a year.
const QUARTER_DAYS_IN_A_YEAR: u64 = 1461;

/// Somebody hired by the day or the piece, and what they have done on a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Call {
    /// Who called them.
    pub(super) establishment: EstablishmentId,
    /// The household that is paid.
    pub(super) household: HouseholdId,
    /// The term on which they are hired.
    pub(super) term: Position,
    pub(super) work: Work,
}

/// What somebody who was called has done on a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Work {
    /// A day's work, however much there was to do.
    Day,
    /// The batches that were finished that day, with others.
    Batches {
        /// How many were finished.
        finished: i128,
        /// The place of the worker among those of the occupation who worked that day, from 0.
        place: usize,
        /// How many of the occupation worked that day.
        among: usize,
    },
}

impl Work {
    /// What it earns at so much a day or a batch. The base units left when the pay for the batches
    /// is divided go one each to the first who worked.
    fn earns(self, amount: i64) -> i64 {
        match self {
            Self::Day => amount,
            Self::Batches {
                finished,
                place,
                among,
            } => {
                let all = finished.saturating_mul(amount.into());
                let (place, among) = (place as i128, among as i128);
                let part = all / among + i128::from(place < all % among);
                i64::try_from(part).unwrap_or(i64::MAX)
            }
        }
    }
}

/// Enters what the establishments owe for the work of `day`: the pay of those who were called, and a
/// day's pay for everybody hired for a term by an establishment that somebody runs.
///
/// The pay of those who were called falls due on the last day of the establishment's week.
pub(super) fn enter(run: &mut Run, day: u32, plan: &Plan<'_>, calls: &[Call], rows: &mut Rows) {
    let mut debts = Vec::with_capacity(calls.len());
    for call in calls {
        if let Some(pay) = plan.pays[call.term.get()] {
            let due = Span::Week.last_day(call.establishment, day);
            let earned = Pay {
                amount: call.work.earns(pay.amount),
                ..pay
            };
            let (establishment, household) = (call.establishment, call.household);
            debts.push(wage(establishment, household, call.term, earned, due));
        }
    }
    let pay_for_a_term = |term: Position| {
        let is_for_a_term = matches!(plan.hires[term.get()], Some(Hire::Term | Hire::Retained));
        plan.pays[term.get()].filter(|_| is_for_a_term)
    };
    let mut terms = (0..plan.pays.len()).filter_map(Position::new);
    if terms.any(|term| pay_for_a_term(term).is_some()) {
        let establishments = run.establishments.establishments();
        let operators = &establishments.table().columns().operator;
        // The day on which the pay of each term falls due.
        let mut due = BTreeMap::new();
        for (&id, establishment) in establishments.index().iter() {
            if operators[establishment.slot()].is_none() {
                continue;
            }
            for job in run.jobs.at(establishment) {
                rows.add(1);
                let Some(term) = job.term else {
                    continue;
                };
                if let Some(pay) = pay_for_a_term(term) {
                    let due = due.entry(term);
                    let due = *due.or_insert_with(|| next_pay_day(run, term, day));
                    debts.push(wage(id, job.household, term, pay, due));
                }
            }
        }
    }
    rows.add(debts.len());
    run.debts.enter(debts);
}

/// What an establishment owes a household for work on a term of hire.
fn wage(
    establishment: EstablishmentId,
    household: HouseholdId,
    term: Position,
    pay: Pay,
    due: u32,
) -> Debt {
    let instance = u16::try_from(term.get()).expect("a position takes a byte");
    let key = DebtKey {
        debtor: Party::Holder(Owner::Establishment(establishment)),
        creditor: Party::Holder(Owner::Household(household)),
        cause: Cause::Wage,
        instance,
        asset: pay.asset,
        due,
    };
    Debt {
        key,
        amount: pay.amount,
    }
}

/// The first day after `day` on which the pay of the term of hire at a position falls due.
///
/// A term that gives no days of pay is paid at its end. If no day of the calendar says when that
/// is, its terms follow one another from the first day of the run. A term of office is taken to
/// last for a year.
fn next_pay_day(run: &Run, term: Position, day: u32) -> u32 {
    let mechanisms = &run.ruleset.mechanisms;
    let bonds = mechanisms.society.bonds.len();
    let mut terms = mechanisms.work.terms_of_hire.iter();
    let term = terms.nth(term.get() - bonds);
    let term = term.expect("a term that pays is a term of hire");
    let found = pay_days(term).and_then(|days| {
        let (calendar, crops) = (&mechanisms.time.calendar, &mechanisms.production.crops);
        let date = run.first_day + i64::from(day);
        let falls = |ahead: &u32| {
            let falls = calendar.falls_on(&days, crops, date + i64::from(*ahead));
            falls == Some(true)
        };
        (1..=MOST_DAYS_AHEAD).find(falls)
    });
    if let Some(ahead) = found {
        return day.saturating_add(ahead);
    }
    // A length in quarter days.
    let length = match term.period.length() {
        Some(Length::Days { days }) => u64::from(days.get()) * 4,
        Some(Length::Years { years }) => u64::from(years.get()) * QUARTER_DAYS_IN_A_YEAR,
        _ => QUARTER_DAYS_IN_A_YEAR,
    };
    let ended = u64::from(day) * 4 / length;
    let end = ((ended + 1) * length).div_ceil(4);
    u32::try_from(end).unwrap_or(u32::MAX)
}

/// The days on which the pay of a term of hire falls due, or `None` if no day of the calendar says
/// it.
fn pay_days(term: &TermOfHire) -> Option<DateExpr> {
    let paid = term.pay.as_ref()?.paid.clone();
    paid.or_else(|| match term.period.length()? {
        Length::Marks { to, .. } => Some(DateExpr::Mark { mark: to.clone() }),
        _ => None,
    })
}

/// The first term of hire that is paid on days that are not worked out, or that are further apart
/// than [`next_pay_day`] looks, in a run that starts on `first_day`.
pub(crate) fn undated_term(ruleset: &Ruleset, first_day: i64) -> Option<&Id> {
    let mechanisms = &ruleset.mechanisms;
    let (calendar, crops) = (&mechanisms.time.calendar, &mechanisms.production.crops);
    let mut terms = mechanisms.work.terms_of_hire.iter();
    let term = terms.find(|term| {
        pay_days(term).is_some_and(|days| {
            !calendar.is_dated(&days, crops) || !comes_often(ruleset, &days, first_day)
        })
    });
    term.map(|term| &term.id)
}

/// Whether some day of `days` is always among the next [`MOST_DAYS_AHEAD`], for as long after
/// `first_day` as the calendar takes to repeat.
fn comes_often(ruleset: &Ruleset, days: &DateExpr, first_day: i64) -> bool {
    let mechanisms = &ruleset.mechanisms;
    let (calendar, crops) = (&mechanisms.time.calendar, &mechanisms.production.crops);
    let mut day = 0;
    while day < DAYS_OF_THE_CALENDAR {
        // The last of them that is near enough, since any before it are near enough too.
        let falls = |ahead: &u32| {
            let date = first_day + i64::from(day + ahead);
            calendar.falls_on(days, crops, date) == Some(true)
        };
        match (1..=MOST_DAYS_AHEAD).rev().find(falls) {
            Some(ahead) => day += ahead,
            None => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests;
