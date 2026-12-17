//! Household recourse (M50): the ordered list of steps that the households of classes take when
//! they are short of food or money, each defined by another mechanism and each with the threshold
//! at which a household takes it. Every list ends with the design's own sequence, arrears and
//! then leaving.

use std::mem::discriminant;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::loan::{Borrower, Loan};
use super::{CreditSection, Sections};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, is_false};
use crate::ruleset::holdings::may_be_granted;
use crate::ruleset::markets::{Owner, StockRule};
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::society::Entry;
use crate::ruleset::work::AdvanceRecipient;

/// The kinds of step of a household's recourse, as they are written.
pub const STEPS: [&str; 11] = [
    "reserve", "stock", "rungs", "borrow", "pledge", "hire", "holding", "bind", "dwelling",
    "arrears", "leave",
];

/// A recourse list (M50): the steps the households of classes take, in order, when short of food
/// or money.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Recourse {
    /// The list's identifier.
    pub id: Id,
    /// The classes whose households follow it, at least one, each given once, none following
    /// another list.
    pub classes: Vec<Id>,
    /// The steps, each kind given once, in order, ending with `arrears` and then `leave`.
    pub steps: Vec<RecourseStep>,
}

impl Declared for Recourse {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// When a household takes a step of its recourse.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum RecourseThreshold {
    /// When it has fewer days of food in store than `days`, at least 1.
    Food {
        /// The days.
        days: Number<u32>,
    },
    /// When an obligation is past due for `terms` of its terms, at least 1.
    Arrears {
        /// The terms.
        terms: Number<u32>,
    },
}

/// The kind of obligation that a household lets fall into arrears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ObligationKind {
    /// Dues to the superior of a holding (M38).
    Dues,
    /// Levies other than dues (M42).
    Levies,
    /// The charges and principal of loans (M48).
    Loans,
    /// Days owed under labour obligations (M32).
    Labour,
}

/// A step of a household's recourse. Each has a `threshold`, optional: absent, the household
/// takes the step when those before it leave it short.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum RecourseStep {
    /// Draw on the reserve kept under the class's stockholding rules (M19).
    Reserve {
        /// When the household takes the step.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        threshold: Option<RecourseThreshold>,
    },
    /// Sell the stock that the class's stockholding rules sell at recourse, in their order (M19).
    Stock {
        /// When the household takes the step.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        threshold: Option<RecourseThreshold>,
    },
    /// Give up rungs of the ladder of wants (M28), from the top.
    Rungs {
        /// When the household takes the step.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        threshold: Option<RecourseThreshold>,
    },
    /// Borrow without security, under kinds of loan in order (M48).
    Borrow {
        /// The kinds of loan, at least one, each given once.
        loans: Vec<Id>,
        /// When the household takes the step.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        threshold: Option<RecourseThreshold>,
    },
    /// Borrow on security, under kinds of loan in order, offering each one's security in the
    /// order of its rule of security (M49).
    Pledge {
        /// The kinds of loan, at least one, each given once.
        loans: Vec<Id>,
        /// When the household takes the step.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        threshold: Option<RecourseThreshold>,
    },
    /// Send a member into service under a term of hire (M31) whose advance the household takes.
    Hire {
        /// The term of hire.
        term: Id,
        /// When the household takes the step.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        threshold: Option<RecourseThreshold>,
    },
    /// Sell a holding (M40).
    Holding {
        /// Whether it sells part of a holding rather than the whole; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        part: bool,
        /// When the household takes the step.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        threshold: Option<RecourseThreshold>,
    },
    /// Sell a member, or the household's head, into a bond (M26), the price going to the
    /// household.
    Bind {
        /// The bonds, at least one, each given once, in order.
        bonds: Vec<Id>,
        /// When the household takes the step.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        threshold: Option<RecourseThreshold>,
    },
    /// Move to a lesser dwelling.
    Dwelling {
        /// When the household takes the step.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        threshold: Option<RecourseThreshold>,
    },
    /// Let obligations fall into arrears.
    Arrears {
        /// The kinds of obligation left unpaid first, at least one, each given once, in order.
        /// Those of a kind not given are left unpaid last.
        order: Vec<ObligationKind>,
        /// When the household takes the step.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        threshold: Option<RecourseThreshold>,
    },
    /// Leave the settlement (M62).
    Leave {
        /// The years after which the debts the household left behind are struck out, at least 1,
        /// the creditor keeping any pledge. Absent, they are carried.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        struck_out: Option<Number<u32>>,
        /// When the household takes the step.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        threshold: Option<RecourseThreshold>,
    },
}

impl RecourseStep {
    /// The step's kind, as it is written.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Reserve { .. } => "reserve",
            Self::Stock { .. } => "stock",
            Self::Rungs { .. } => "rungs",
            Self::Borrow { .. } => "borrow",
            Self::Pledge { .. } => "pledge",
            Self::Hire { .. } => "hire",
            Self::Holding { .. } => "holding",
            Self::Bind { .. } => "bind",
            Self::Dwelling { .. } => "dwelling",
            Self::Arrears { .. } => "arrears",
            Self::Leave { .. } => "leave",
        }
    }

    /// When the household takes the step.
    #[must_use]
    pub fn threshold(&self) -> Option<&RecourseThreshold> {
        match self {
            Self::Reserve { threshold }
            | Self::Stock { threshold }
            | Self::Rungs { threshold }
            | Self::Borrow { threshold, .. }
            | Self::Pledge { threshold, .. }
            | Self::Hire { threshold, .. }
            | Self::Holding { threshold, .. }
            | Self::Bind { threshold, .. }
            | Self::Dwelling { threshold }
            | Self::Arrears { threshold, .. }
            | Self::Leave { threshold, .. } => threshold.as_ref(),
        }
    }
}

impl Recourse {
    /// Whether the list has a step of the kind `kind`.
    #[must_use]
    pub fn has_step(&self, kind: &str) -> bool {
        self.steps.iter().any(|step| step.kind() == kind)
    }

    /// Whether the list borrows under the kind of loan `loan`, with or without security.
    #[must_use]
    pub fn borrows_under(&self, loan: &Id) -> bool {
        self.steps.iter().any(|step| {
            matches!(
                step,
                RecourseStep::Borrow { loans, .. } | RecourseStep::Pledge { loans, .. }
                    if loans.contains(loan)
            )
        })
    }

    /// Whether the list sells a person into the bond `bond`.
    #[must_use]
    pub fn binds_under(&self, bond: &Id) -> bool {
        self.steps
            .iter()
            .any(|step| matches!(step, RecourseStep::Bind { bonds, .. } if bonds.contains(bond)))
    }
}

/// Checks a recourse list against the kinds of loan of its own section and the sections before
/// credit: declared classes, at least one, given once; steps of each kind given once, ending
/// with `arrears` and then `leave`; and each step's threshold and fields.
pub(super) fn check_recourse(
    list: &Recourse,
    credit: &CreditSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if list.classes.is_empty() {
        return Err(FieldError::new("classes", "no class follows it"));
    }
    check_unique(&list.classes, "classes")?;
    for (at, id) in list.classes.iter().enumerate() {
        sections.society.class(id, &format!("classes[{at}]"))?;
    }
    let ends = list
        .steps
        .iter()
        .rev()
        .take(2)
        .map(RecourseStep::kind)
        .collect::<Vec<_>>();
    if ends != ["leave", "arrears"] {
        return Err(FieldError::new(
            "steps",
            "the steps do not end with `arrears` and then `leave`, the design's own sequence",
        ));
    }
    for (at, step) in list.steps.iter().enumerate() {
        let field = format!("steps[{at}]");
        if list.steps[..at]
            .iter()
            .any(|earlier| discriminant(earlier) == discriminant(step))
        {
            return Err(FieldError::new(
                field,
                format!("a `{}` step is given twice", step.kind()),
            ));
        }
        check_step(step, list, credit, sections).map_err(|error| error.within(&field))?;
    }
    Ok(())
}

/// Checks a step of a recourse list.
fn check_step(
    step: &RecourseStep,
    list: &Recourse,
    credit: &CreditSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    match step.threshold() {
        Some(RecourseThreshold::Food { days }) => {
            at_least_one(days, "a number of days")
                .map_err(|error| error.within("threshold.days"))?;
        }
        Some(RecourseThreshold::Arrears { terms }) => {
            at_least_one(terms, "a number of terms")
                .map_err(|error| error.within("threshold.terms"))?;
        }
        None => {}
    }
    match step {
        RecourseStep::Reserve { .. } => check_stock(list, sections, "keeps no reserve", |rule| {
            rule.keep
                .as_ref()
                .is_some_and(|keep| keep.reserve.is_some())
        }),
        RecourseStep::Stock { .. } => {
            check_stock(list, sections, "sells no stock at recourse", |rule| {
                rule.recourse
            })
        }
        RecourseStep::Borrow { loans, .. } => check_loans(loans, false, list, credit),
        RecourseStep::Pledge { loans, .. } => check_loans(loans, true, list, credit),
        RecourseStep::Hire { term, .. } => {
            let found = sections
                .work
                .terms_of_hire
                .get(term.as_str())
                .ok_or_else(|| {
                    FieldError::new("term", format!("there is no term of hire `{term}`"))
                })?;
            let advanced = found.advance.as_ref().is_some_and(|advance| {
                matches!(
                    advance.to,
                    AdvanceRecipient::Worker | AdvanceRecipient::Parents
                )
            });
            if !advanced {
                return Err(FieldError::new(
                    "term",
                    format!("`{term}` pays no advance to the household that sends the worker"),
                ));
            }
            Ok(())
        }
        RecourseStep::Holding { part, .. } => {
            let sold = sections.holdings.tenures.iter().any(|tenure| {
                let rights = tenure.rights.as_ref();
                tenure.admits_households()
                    && may_be_granted(rights.and_then(|rights| rights.sell.as_ref()))
                    && (!part || rights.is_some_and(|rights| rights.divide.is_some()))
            });
            if !sold {
                let (field, message) = if *part {
                    (
                        "part",
                        "no tenure that households may hold lets its holders sell and divide a holding, so no \
                         part is sold",
                    )
                } else {
                    (
                        "kind",
                        "no tenure that households may hold lets its holders sell, so no holding is sold",
                    )
                };
                return Err(FieldError::new(field, message));
            }
            Ok(())
        }
        RecourseStep::Bind { bonds, .. } => {
            if bonds.is_empty() {
                return Err(FieldError::new("bonds", "it gives no bond"));
            }
            check_unique(bonds, "bonds")?;
            for (at, id) in bonds.iter().enumerate() {
                let field = format!("bonds[{at}]");
                let bond = sections.society.bond(id, &field)?;
                if !bond
                    .entry
                    .iter()
                    .any(|entry| matches!(entry, Entry::Sale { .. }))
                {
                    return Err(FieldError::new(
                        field,
                        format!("no one enters `{id}` by sale"),
                    ));
                }
            }
            Ok(())
        }
        RecourseStep::Arrears { order, .. } => {
            if order.is_empty() {
                return Err(FieldError::new("order", "it gives no kind of obligation"));
            }
            for (at, kind) in order.iter().enumerate() {
                if order[..at].contains(kind) {
                    return Err(FieldError::new(format!("order[{at}]"), "it is given twice"));
                }
            }
            Ok(())
        }
        RecourseStep::Leave { struck_out, .. } => {
            if let Some(years) = struck_out {
                at_least_one(years, "a number of years")
                    .map_err(|error| error.within("struck_out"))?;
            }
            Ok(())
        }
        RecourseStep::Rungs { .. } | RecourseStep::Dwelling { .. } => Ok(()),
    }
}

/// Checks that each class of the list owns a stockholding rule for which `owned` holds, and
/// otherwise says that the class `lacks` it.
fn check_stock(
    list: &Recourse,
    sections: &Sections<'_>,
    lacks: &str,
    owned: impl Fn(&StockRule) -> bool,
) -> Result<(), FieldError> {
    let rules = sections
        .markets
        .stockholding
        .as_ref()
        .map(|stockholding| &stockholding.rules);
    for class in &list.classes {
        let found = rules.into_iter().flatten().any(|rule| {
            matches!(&rule.owner, Owner::Class { class: owner } if owner == class) && owned(rule)
        });
        if !found {
            return Err(FieldError::new(
                "kind",
                format!("`{class}` {lacks} under a stockholding rule"),
            ));
        }
    }
    Ok(())
}

/// Checks the kinds of loan of a `borrow` step, or with `secured` of a `pledge` step: at least
/// one, each given once, declared, borrowed at their recourse by every class of the list, and
/// with a security at a `pledge` step and none at a `borrow` step.
fn check_loans(
    loans: &[Id],
    secured: bool,
    list: &Recourse,
    credit: &CreditSection,
) -> Result<(), FieldError> {
    if loans.is_empty() {
        return Err(FieldError::new("loans", "it gives no kind of loan"));
    }
    check_unique(loans, "loans")?;
    for (at, id) in loans.iter().enumerate() {
        let field = format!("loans[{at}]");
        let loan: &Loan = credit.loan(id, &field)?;
        let Borrower::Recourse { classes } = &loan.borrower else {
            return Err(FieldError::new(
                field,
                format!("`{id}` is not borrowed by households at their recourse"),
            ));
        };
        if let Some(class) = list.classes.iter().find(|class| !classes.contains(class)) {
            return Err(FieldError::new(
                field,
                format!("`{class}` does not borrow under `{id}` at its recourse"),
            ));
        }
        match (secured, loan.security.is_some()) {
            (false, true) => {
                return Err(FieldError::new(
                    field,
                    format!("`{id}` is secured, so it is borrowed at the `pledge` step"),
                ));
            }
            (true, false) => {
                return Err(FieldError::new(
                    field,
                    format!("`{id}` has no security, so it is borrowed at the `borrow` step"),
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
