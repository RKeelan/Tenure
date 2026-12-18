//! Default (M49): what a creditor may do when an obligation is not met, as rules that kinds of
//! loan, farmers' debts and dues in arrears name. A rule says how long after the obligation
//! falls due the debtor is in default, and the steps the creditor then takes, in order.

use std::mem::discriminant;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Sections;
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::holdings::may_be_granted;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::society::Entry;
use crate::ruleset::switch::at_most;

/// A rule of default (M49): when a debtor is in default, and the steps the creditor takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DefaultRule {
    /// The rule's identifier.
    pub id: Id,
    /// How long after what is owed falls due, unpaid, the debtor is in default.
    pub after: DefaultAfter,
    /// The steps the creditor takes, at least one, each kind given once, in order, each as far as
    /// the one before leaves the debt unpaid.
    pub steps: Vec<DefaultStep>,
}

impl Declared for DefaultRule {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// How long after what is owed falls due, unpaid, a debtor is in default.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DefaultAfter {
    /// A number of days after the day it falls due.
    Days {
        /// The days, at least 1.
        days: Number<u32>,
    },
    /// A number of the obligation's terms left unpaid: a due's terms, or the dates of a loan's
    /// periodic charge.
    Terms {
        /// The terms, at least 1.
        terms: Number<u32>,
    },
}

/// A step a creditor takes on default.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DefaultStep {
    /// A penalty added to what is owed.
    Penalty {
        /// The penalty, in thousandths of what is owed, from 1 to 1000.
        share: Number<u32>,
    },
    /// Payment by the guarantors or sureties of the security (M49), who then hold the claim.
    Guarantors {},
    /// Seizure of the debtor's goods, and of its holdings where their tenure lets a creditor
    /// seize them, at a valuation, the debt reduced by it.
    Seizure {
        /// Whether holdings are seized as well as goods; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        holdings: bool,
        /// The valuation, in thousandths of the worth of what is seized, from 1 to 1000. Absent,
        /// its whole worth.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        valuation: Option<Number<u32>>,
    },
    /// The creditor keeps what was pledged, and the debt is struck out.
    Keep {
        /// Whether the creditor returns what the pledge is worth beyond the debt; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        excess: bool,
    },
    /// A member of the debtor's household, or the debtor, taken into the creditor's service
    /// under a bond (M26), whose term says how long they serve and whether the debt is then void
    /// or must be repaid.
    Service {
        /// The bond, which is entered by default.
        bond: Id,
    },
    /// Eviction from a dwelling whose rent is owed.
    Eviction {},
    /// Nothing: the debtor cannot be compelled.
    Nothing {},
}

impl DefaultStep {
    /// The step's kind, as it is written.
    fn kind(&self) -> &'static str {
        match self {
            Self::Penalty { .. } => "penalty",
            Self::Guarantors {} => "guarantors",
            Self::Seizure { .. } => "seizure",
            Self::Keep { .. } => "keep",
            Self::Service { .. } => "service",
            Self::Eviction {} => "eviction",
            Self::Nothing {} => "nothing",
        }
    }
}

impl DefaultRule {
    pub(super) fn check_single_sum(&self, debt: &str) -> Result<(), FieldError> {
        if matches!(self.after, DefaultAfter::Terms { .. }) {
            return Err(FieldError::new(
                "",
                format!(
                    "`{}` counts terms left unpaid, and {debt} is one sum",
                    self.id
                ),
            ));
        }
        Ok(())
    }

    pub(super) fn check_unsecured(&self, debt: &str) -> Result<(), FieldError> {
        if let Some((at, _)) = self.step_of(&["guarantors", "keep"]) {
            return Err(FieldError::new(
                "",
                format!(
                    "`{}` calls on guarantors or keeps a pledge at `steps[{at}]`, and {debt} has no security",
                    self.id
                ),
            ));
        }
        Ok(())
    }

    pub(super) fn check_no_service_or_eviction(&self, reason: &str) -> Result<(), FieldError> {
        if let Some((at, _)) = self.step_of(&["service", "eviction"]) {
            return Err(FieldError::new(
                "",
                format!(
                    "`{}` takes a person into service or evicts at `steps[{at}]`, and {reason}",
                    self.id
                ),
            ));
        }
        Ok(())
    }

    /// The first step, with its index, that is of one of the kinds `kinds`.
    pub(super) fn step_of(&self, kinds: &[&str]) -> Option<(usize, &DefaultStep)> {
        self.steps
            .iter()
            .enumerate()
            .find(|(_, step)| kinds.contains(&step.kind()))
    }

    /// Whether the rule seizes holdings.
    #[must_use]
    pub fn seizes_holdings(&self) -> bool {
        self.steps
            .iter()
            .any(|step| matches!(step, DefaultStep::Seizure { holdings: true, .. }))
    }

    /// Whether the rule takes a person into service under the bond `bond`.
    #[must_use]
    pub fn serves_under(&self, bond: &Id) -> bool {
        self.steps
            .iter()
            .any(|step| matches!(step, DefaultStep::Service { bond: named } if named == bond))
    }
}

/// Checks a rule of default against the sections before credit: a delay of at least one day or
/// term; at least one step, each kind given once, and nothing only alone; a penalty and a
/// valuation from 1 to 1000; holdings seized only where some tenure's may be seized under some
/// value; and service under a declared bond entered by default.
pub(super) fn check_default(rule: &DefaultRule, sections: &Sections<'_>) -> Result<(), FieldError> {
    match &rule.after {
        DefaultAfter::Days { days } => {
            at_least_one(days, "a number of days").map_err(|error| error.within("after.days"))?;
        }
        DefaultAfter::Terms { terms } => {
            at_least_one(terms, "a number of terms")
                .map_err(|error| error.within("after.terms"))?;
        }
    }
    if rule.steps.is_empty() {
        return Err(FieldError::new("steps", "it gives no step"));
    }
    for (at, step) in rule.steps.iter().enumerate() {
        let field = format!("steps[{at}]");
        if rule.steps[..at]
            .iter()
            .any(|earlier| discriminant(earlier) == discriminant(step))
        {
            return Err(FieldError::new(
                field,
                format!("a `{}` step is given twice", step.kind()),
            ));
        }
        if *step == (DefaultStep::Nothing {}) && rule.steps.len() > 1 {
            return Err(FieldError::new(
                field,
                "a debtor who cannot be compelled is subject to no other step",
            ));
        }
        check_step(step, sections).map_err(|error| error.within(&field))?;
    }
    Ok(())
}

/// Checks a step of a rule of default.
fn check_step(step: &DefaultStep, sections: &Sections<'_>) -> Result<(), FieldError> {
    match step {
        DefaultStep::Penalty { share } => {
            at_least_one(share, "a share").map_err(|error| error.within("share"))?;
            at_most(share, 1000, "a share").map_err(|error| error.within("share"))?;
        }
        DefaultStep::Seizure {
            holdings,
            valuation,
        } => {
            if *holdings
                && !sections.holdings.tenures.iter().any(|tenure| {
                    may_be_granted(
                        tenure
                            .rights
                            .as_ref()
                            .and_then(|rights| rights.seizable.as_ref()),
                    )
                })
            {
                return Err(FieldError::new(
                    "holdings",
                    "no tenure's holdings may be seized, so no holding is seized",
                ));
            }
            if let Some(valuation) = valuation {
                at_least_one(valuation, "a share").map_err(|error| error.within("valuation"))?;
                at_most(valuation, 1000, "a share").map_err(|error| error.within("valuation"))?;
            }
        }
        DefaultStep::Service { bond } => {
            let found = sections.society.bond(bond, "bond")?;
            if !found
                .entry
                .iter()
                .any(|entry| matches!(entry, Entry::LoanDefault { .. }))
            {
                return Err(FieldError::new(
                    "bond",
                    format!("no one enters `{bond}` by default"),
                ));
            }
        }
        DefaultStep::Guarantors {}
        | DefaultStep::Keep { .. }
        | DefaultStep::Eviction {}
        | DefaultStep::Nothing {} => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests;
