//! Terms of hire (mechanism M31): the contracts under which a person works for another's
//! establishment, household or office and is paid, each attached to an occupation.
//! `docs/specs/ruleset.md` specifies the encoding.
//!
//! A term says how long the worker is hired for, what is paid and when, whether the worker eats
//! or lives with the employer, any advance or premium, to whom the pay goes, and the legal
//! maximum for the pay. A ration or a place at table given for holding a post is pay.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::WorkSection;
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::{Calendar, DateExpr, check_unique};
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::markets::MarketsSection;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::{Denomination, ObligationTerms, TermsContext};
use crate::ruleset::production::ProductionSection;
use crate::ruleset::society::{SocietySection, check_dates};
use crate::ruleset::switch::{SwitchCondition, at_most, check_when};

/// A term of hire (M31), attached to an occupation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TermOfHire {
    /// The term's identifier.
    pub id: Id,
    /// The occupation it hires for.
    pub occupation: Id,
    /// How long the worker is hired for, and how the work is reckoned.
    pub period: Period,
    /// What is paid. Absent, with no attached income, the worker works for keep alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pay: Option<Pay>,
    /// In place of pay, the yield of a holding or a fund tied to the post.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attached: Option<Attached>,
    /// Whether the worker lives or eats with the employer. Absent, neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep: Option<Keep>,
    /// The share of the pay paid at the start of a term, and to whom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advance: Option<Advance>,
    /// The premium the worker's household pays the employer for a term.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premium: Option<Premium>,
    /// Whether the employer holds the pay until the worker leaves; false if absent, when the pay
    /// goes to the worker's household, or to the master of a worker whose status does not
    /// receive its own wages.
    #[serde(default, skip_serializing_if = "is_false")]
    pub held: bool,
    /// Goods the employer supplies, whose value is deducted from the pay.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deductions: Vec<Deduction>,
    /// The days of a term on which the worker does not work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_off: Option<DateExpr>,
    /// Whether the worker may leave before the end of a term; true if absent.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub may_leave: bool,
    /// A status (M25) the worker holds for the term.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Id>,
    /// A legal maximum for the pay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maximum: Option<Maximum>,
}

impl Declared for TermOfHire {
    fn id(&self) -> &Id {
        &self.id
    }
}

fn yes() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

/// How long a worker is hired for, and how the work is reckoned.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Period {
    /// By the day, matched weekly.
    Day {},
    /// By the piece or the job.
    Piece {},
    /// For a term, working every day of it.
    Term {
        /// The length of the term.
        length: Length,
    },
    /// Retained for a term, paid by the term and called only on summons.
    Retained {
        /// The length of the term.
        length: Length,
    },
}

impl Period {
    /// The length of a term, for a period that has one.
    #[must_use]
    pub fn length(&self) -> Option<&Length> {
        match self {
            Self::Term { length } | Self::Retained { length } => Some(length),
            Self::Day {} | Self::Piece {} => None,
        }
    }
}

/// The length of a term.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Length {
    /// A number of days, at least 1.
    Days {
        /// The days.
        days: Number<u32>,
    },
    /// From a hiring mark to the next day of another, or of the same mark for a year.
    Marks {
        /// The mark on which the term begins, a single day.
        from: Id,
        /// The mark on which it ends, a single day.
        to: Id,
    },
    /// A number of years, as an apprenticeship is, at least 1.
    Years {
        /// The years.
        years: Number<u32>,
    },
    /// A term of office (M36).
    Office {},
    /// The worker's life.
    Life {},
}

impl Length {
    /// Whether the term comes to an end other than at the worker's death.
    #[must_use]
    pub fn ends(&self) -> bool {
        !matches!(self, Self::Life {})
    }
}

/// What a term of hire pays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pay {
    /// The terms on which it is stated and paid (M7), which are not in days of labour.
    pub terms: ObligationTerms,
    /// The rates, tried in order: the pay is at the first whose conditions hold. The last has no
    /// condition.
    pub rates: Vec<Rate>,
    /// For a term, the days on which its pay is paid. Absent, it is paid at the end of the term.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid: Option<DateExpr>,
    /// The share the payer pays short, which becomes arrears, in thousandths, from 1 to 999.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short: Option<Number<u32>>,
}

/// A rate of pay, for the days or the work that meet its conditions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rate {
    /// The mark (M1) whose days are the season of the rate. Absent, any day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<Id>,
    /// The kinds of settlement in which it is paid, each given once. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlement_kinds: Vec<Id>,
    /// The pay in the unit of the terms' denomination, at least 1: for each day worked by the
    /// day, for each batch of a recipe whose labour of the occupation the worker does by the
    /// piece, and for each day of a term.
    pub amount: Number<i64>,
}

impl Rate {
    /// Whether the rate gives no condition, so that it holds on every day.
    fn is_unconditional(&self) -> bool {
        self.season.is_none() && self.settlement_kinds.is_empty()
    }
}

/// An income attached to a post in place of pay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Attached {
    /// The yield of a holding tied to the post, such as a benefice or a field held for service.
    Holding {
        /// The tenure (M38) under which the holding is held.
        tenure: Id,
    },
    /// The income of a fund tied to the post.
    Fund {
        /// The kind of actor (M35) whose fund it is.
        actor: Id,
        /// The kind of fund (M37).
        fund: Id,
    },
}

/// Whether a worker lives or eats with the employer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Keep {
    /// The worker lives in the employer's household as a resident dependant.
    Resident,
    /// The worker eats at the employer's table on the days worked.
    Table,
}

/// The share of the pay paid at the start of a term, set against later pay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Advance {
    /// The share of the term's pay, in thousandths, from 1 to 1000.
    pub share: Number<u32>,
    /// To whom it is paid.
    pub to: AdvanceRecipient,
}

/// To whom an advance is paid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AdvanceRecipient {
    /// The worker's household.
    Worker,
    /// The worker's parents' household.
    Parents,
    /// Whoever supplied the worker.
    Supplier,
}

/// The premium a worker's household pays the employer for a term, as for an apprenticeship.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Premium {
    /// The premium in base units of the money of account, at least 1.
    pub amount: Number<i64>,
    /// The years of a term in years that it buys off, at least 1 and fewer than the term's.
    /// Absent, it buys off none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub years: Option<Number<u32>>,
}

/// A good the employer supplies, whose value at its market price is deducted from the pay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Deduction {
    /// The good, which is not a flow good.
    pub good: Id,
    /// The quantity a day worked, at least 1, in thousandths of its SI unit or in items.
    pub quantity: Number<u32>,
}

/// A legal maximum for the pay of a term of hire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Maximum {
    /// The condition on a switch under which the maximum is in force. Absent, always.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<SwitchCondition>,
    /// The most the pay may be, in the unit and for the work of the pay's rates, at least 1 and
    /// below some rate.
    pub amount: Number<i64>,
    /// The share of hirings that keep to it, in thousandths, from 1 to 1000. The rest pay the
    /// rate.
    pub share: Number<u32>,
}

impl WorkSection {
    /// The declared term of hire `id`, or an error in the field `field` if there is none.
    ///
    /// # Errors
    ///
    /// No term of hire is declared with the identifier `id`.
    pub fn term_of_hire(&self, id: &Id, field: &str) -> Result<&TermOfHire, FieldError> {
        self.terms_of_hire
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no term of hire `{id}`")))
    }

    /// Resolves the kinds of store (M20) that the terms of the pay of terms of hire deliver to
    /// against `markets.json`.
    ///
    /// # Errors
    ///
    /// The first kind of store that is not declared, with its path from the top of `work.json`.
    pub fn resolve_store_kinds(&self, markets: &MarketsSection) -> Result<(), FieldError> {
        for term in &self.terms_of_hire {
            if let Some(pay) = &term.pay {
                for (field, store_kind) in pay.terms.store_kinds() {
                    markets.store_kind(
                        store_kind,
                        &format!("terms_of_hire[{}].pay.terms.{field}", term.id),
                    )?;
                }
            }
        }
        Ok(())
    }

    /// Checks the term of hire `term`, after the occupations.
    pub(super) fn check_term_of_hire(
        &self,
        term: &TermOfHire,
        context: &TermsContext<'_>,
        society: &SocietySection,
        production: &ProductionSection,
    ) -> Result<(), FieldError> {
        self.occupation(&term.occupation, "occupation")?;
        check_period(&term.period, context.calendar).map_err(|error| error.within("period"))?;
        let length = term.period.length();
        let for_a_term = |field: &str, what: &str| {
            if length.is_none() {
                Err(FieldError::new(
                    field,
                    format!(
                        "{what} belongs to a term, and the worker is hired by the day or the piece"
                    ),
                ))
            } else {
                Ok(())
            }
        };
        match (&term.pay, &term.attached) {
            (Some(_), Some(_)) => {
                return Err(FieldError::new(
                    "attached",
                    "an attached income is in place of pay, and the term has pay",
                ));
            }
            (Some(pay), None) => {
                check_pay(pay, length, context, production).map_err(|error| error.within("pay"))?
            }
            (None, Some(_)) => for_a_term("attached", "an attached income")?,
            (None, None) => {}
        }
        if term.keep == Some(Keep::Resident) {
            for_a_term("keep", "living in the employer's household")?;
        }
        if let Some(advance) = &term.advance {
            for_a_term("advance", "an advance")?;
            if term.pay.is_none() {
                return Err(FieldError::new(
                    "advance",
                    "an advance is a share of the pay, and the term has none",
                ));
            }
            let within = |error: FieldError| error.within("advance.share");
            at_least_one(&advance.share, "a share of the pay").map_err(within)?;
            at_most(&advance.share, 1000, "a share in thousandths").map_err(within)?;
        }
        if let Some(premium) = &term.premium {
            check_premium(premium, length).map_err(|error| error.within("premium"))?;
        }
        if term.held {
            for_a_term("held", "pay held until the worker leaves")?;
            if term.pay.is_none() {
                return Err(FieldError::new(
                    "held",
                    "the employer holds the pay, and the term has none",
                ));
            }
        }
        if !term.deductions.is_empty() && term.pay.is_none() {
            return Err(FieldError::new(
                "deductions",
                "goods are deducted from the pay, and the term has none",
            ));
        }
        for (at, deduction) in term.deductions.iter().enumerate() {
            let field = format!("deductions[{at}]");
            check_deduction(term, at, deduction, context).map_err(|error| error.within(&field))?;
        }
        if let Some(days_off) = &term.days_off {
            for_a_term("days_off", "days off")?;
            check_dates(days_off, context, production).map_err(|error| error.within("days_off"))?;
        }
        if !term.may_leave {
            for_a_term("may_leave", "staying to the end")?;
        }
        if let Some(status) = &term.status {
            for_a_term("status", "a status held for the term")?;
            if society.status(status, "status")?.bondable {
                return Err(FieldError::new(
                    "status",
                    format!(
                        "`{status}` is bondable, and a person holds a bondable status only under a \
                         bond"
                    ),
                ));
            }
        }
        if let Some(maximum) = &term.maximum {
            let Some(pay) = &term.pay else {
                return Err(FieldError::new(
                    "maximum",
                    "a maximum limits the pay, and the term has none",
                ));
            };
            check_maximum(maximum, pay, context).map_err(|error| error.within("maximum"))?;
        }
        Ok(())
    }
}

/// Checks a period: a term's days or years are at least 1, and its hiring marks are declared
/// marks of a single day.
fn check_period(period: &Period, calendar: &Calendar) -> Result<(), FieldError> {
    let Some(length) = period.length() else {
        return Ok(());
    };
    let within = |error: FieldError| error.within("length");
    match length {
        Length::Days { days } => at_least_one(days, "a term in days")
            .map_err(|error| error.within("days"))
            .map_err(within),
        Length::Years { years } => at_least_one(years, "a term in years")
            .map_err(|error| error.within("years"))
            .map_err(within),
        Length::Marks { from, to } => {
            for (field, mark) in [("from", from), ("to", to)] {
                if calendar.marks.get(mark.as_str()).is_none() {
                    return Err(within(FieldError::new(
                        field,
                        format!("there is no mark `{mark}`"),
                    )));
                }
                if !calendar.is_single_day(&DateExpr::Mark { mark: mark.clone() }) {
                    return Err(within(FieldError::new(
                        field,
                        format!(
                            "a term begins and ends on a day, and the mark `{mark}` is not one"
                        ),
                    )));
                }
            }
            Ok(())
        }
        Length::Office {} | Length::Life {} => Ok(()),
    }
}

/// Checks the pay of a term whose period has the length `length`, if any.
fn check_pay(
    pay: &Pay,
    length: Option<&Length>,
    context: &TermsContext<'_>,
    production: &ProductionSection,
) -> Result<(), FieldError> {
    if matches!(pay.terms.denomination, Denomination::Labour { .. }) {
        return Err(FieldError::new(
            "terms.denomination",
            "pay is paid, and days of labour are served, not paid",
        ));
    }
    pay.terms
        .check(context)
        .map_err(|error| error.within("terms"))?;
    if pay.rates.is_empty() {
        return Err(FieldError::new("rates", "the pay gives no rate"));
    }
    for (at, rate) in pay.rates.iter().enumerate() {
        let field = format!("rates[{at}]");
        check_rate(rate, at, &pay.rates, context).map_err(|error| error.within(&field))?;
    }
    if let Some(paid) = &pay.paid {
        match length {
            None => {
                return Err(FieldError::new(
                    "paid",
                    "pay by the day or the piece is paid at the end of the day or the week, so it \
                     has no days of its own",
                ));
            }
            Some(_) => {
                check_dates(paid, context, production).map_err(|error| error.within("paid"))?
            }
        }
    } else if length.is_some_and(|length| !length.ends()) {
        return Err(FieldError::new(
            "paid",
            "a term for life has no end at which to pay, so it gives the days its pay is paid",
        ));
    }
    if let Some(short) = &pay.short {
        let within = |error: FieldError| error.within("short");
        at_least_one(short, "a share paid short").map_err(within)?;
        at_most(short, 999, "a share paid short").map_err(within)?;
    }
    Ok(())
}

/// Checks the rate at `at` among `rates`.
fn check_rate(
    rate: &Rate,
    at: usize,
    rates: &[Rate],
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if rate.is_unconditional() != (at + 1 == rates.len()) {
        return Err(FieldError::new(
            "",
            if rate.is_unconditional() {
                "a rate without a condition holds on every day, so it can only be the last"
            } else {
                "the last rate has no condition, so that every day has a rate"
            },
        ));
    }
    if rates[..at].iter().any(|earlier| {
        earlier.season == rate.season && earlier.settlement_kinds == rate.settlement_kinds
    }) {
        return Err(FieldError::new(
            "",
            "an earlier rate has the same conditions, so no day reaches this one",
        ));
    }
    if let Some(season) = &rate.season
        && context.calendar.marks.get(season.as_str()).is_none()
    {
        return Err(FieldError::new(
            "season",
            format!("there is no mark `{season}`"),
        ));
    }
    check_unique(&rate.settlement_kinds, "settlement_kinds")?;
    if rate.amount.get() < 1 {
        return Err(FieldError::new("amount", "a rate is at least 1"));
    }
    Ok(())
}

/// Checks a premium of a term whose period has the length `length`, if any.
fn check_premium(premium: &Premium, length: Option<&Length>) -> Result<(), FieldError> {
    if length.is_none() {
        return Err(FieldError::new(
            "",
            "a premium buys a term, and the worker is hired by the day or the piece",
        ));
    }
    if premium.amount.get() < 1 {
        return Err(FieldError::new("amount", "a premium is at least 1"));
    }
    if let Some(years) = &premium.years {
        at_least_one(years, "the years bought off").map_err(|error| error.within("years"))?;
        let Some(Length::Years { years: term }) = length else {
            return Err(FieldError::new(
                "years",
                "a premium buys off years of a term in years, and the term is not one",
            ));
        };
        if years.get() >= term.get() {
            return Err(FieldError::new(
                "years",
                format!(
                    "the premium buys off {} years of a term of {}, which leaves none to serve",
                    years.get(),
                    term.get()
                ),
            ));
        }
    }
    Ok(())
}

/// Checks the deduction at `at` of the term `term`.
fn check_deduction(
    term: &TermOfHire,
    at: usize,
    deduction: &Deduction,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    if context.goods.good(&deduction.good, "good")?.is_flow() {
        return Err(FieldError::new(
            "good",
            format!(
                "`{}` is a flow good, which has a fee but no market price to deduct",
                deduction.good
            ),
        ));
    }
    if term.deductions[..at]
        .iter()
        .any(|earlier| earlier.good == deduction.good)
    {
        return Err(FieldError::new(
            "good",
            format!("`{}` is deducted twice", deduction.good),
        ));
    }
    at_least_one(&deduction.quantity, "a quantity").map_err(|error| error.within("quantity"))
}

/// Checks a maximum of the pay `pay`.
fn check_maximum(
    maximum: &Maximum,
    pay: &Pay,
    context: &TermsContext<'_>,
) -> Result<(), FieldError> {
    check_when(maximum.when.as_ref(), context.switches)?;
    let amount = maximum.amount.get();
    if amount < 1 {
        return Err(FieldError::new("amount", "a maximum is at least 1"));
    }
    if pay.rates.iter().all(|rate| rate.amount.get() <= amount) {
        return Err(FieldError::new(
            "amount",
            format!("no rate is above {amount}, so the maximum changes nothing"),
        ));
    }
    let within = |error: FieldError| error.within("share");
    at_least_one(&maximum.share, "a share of hirings").map_err(within)?;
    at_most(&maximum.share, 1000, "a share in thousandths").map_err(within)
}

#[cfg(test)]
mod tests;
