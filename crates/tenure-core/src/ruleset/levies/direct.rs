//! Direct levies (M42): sums owed by each liable payer, with who the payer is, the base and rate,
//! how often a payer owes it, and what payment gives.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Levy, Sections, assessment_unit, share};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::is_false;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::Denomination;
use crate::ruleset::society::{AgeBounds, Sex, check_bounds};

/// What a direct levy gives besides the fields every levy has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DirectLevy {
    /// Who owes it.
    pub payer: LevyPayer,
    /// Its base and rate.
    pub rate: DirectRate,
    /// For a levy that falls on payers by chance, such as the fines of a court, the yearly chance
    /// for each payer, in thousandths from 1 to 999, the rate being the mean sum. Absent, every
    /// payer owes it each term.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chance: Option<Number<u32>>,
    /// What payment gives. Absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gives: Option<Gives>,
}

/// Who owes a direct levy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LevyPayer {
    /// Each person, within bounds of age and of a sex.
    Person {
        /// The bounds on the payer's age, in years. Absent, any age.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        age: Option<AgeBounds>,
        /// The payer's sex. Absent, either.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sex: Option<Sex>,
    },
    /// Each household.
    Household {},
    /// Each establishment (M30) of a kind.
    Establishment {
        /// The kind of establishment.
        establishment_kind: Id,
    },
    /// Each member household of a body.
    Member {
        /// The kind of actor of the body, which has members.
        actor_kind: Id,
    },
    /// The holder of an office (M36) or benefice.
    Office {
        /// The offices, each given once. Absent, any.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        offices: Vec<Id>,
    },
}

/// The base and rate of a direct levy, in the unit of its terms' denomination.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DirectRate {
    /// A sum for each payer, such as a sum a head.
    Sum {
        /// The sum, at least 1.
        amount: Number<i64>,
    },
    /// A sum by the household's band of assessment (M39).
    Band {
        /// The sums, at least one, each for a band given once. A household in a band not given
        /// owes nothing.
        sums: Vec<BandSum>,
    },
    /// A rate on the household's assessment (M39), in the assessment's unit.
    Assessment {
        /// The rate, in thousandths, from 1 to 1,000,000.
        rate: Number<u32>,
    },
    /// A rate on the value of the household's movables, in money.
    Movables {
        /// The rate, in thousandths, from 1 to 1000.
        rate: Number<u32>,
    },
    /// A rate on the payer's year's income, in money, flat or graduated.
    Income {
        /// The steps, at least one, by ascending income, the first from 0: each income above a
        /// step's threshold owes the step's rate on the part of it above.
        steps: Vec<IncomeStep>,
    },
    /// A rate on the assessed value of an office's income, in money.
    Office {
        /// The rate, in thousandths, from 1 to 1000.
        rate: Number<u32>,
    },
    /// A sum for an establishment.
    Establishment {
        /// The sum, at least 1.
        amount: Number<i64>,
        /// Whether the sum is for each unit of the quantity the establishment is licensed for,
        /// which the city document gives; false if absent.
        #[serde(default, skip_serializing_if = "is_false")]
        licensed: bool,
    },
}

/// A sum owed by the households of a band.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BandSum {
    /// The band.
    pub band: Id,
    /// The sum, at least 1.
    pub amount: Number<i64>,
}

/// A step of a rate on income.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IncomeStep {
    /// The income, in base units of money, above which the step's rate applies.
    pub above: Number<i64>,
    /// The rate, in thousandths, from 1 to 1000.
    pub rate: Number<u32>,
}

/// What payment of a direct levy gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Gives {
    /// Relief from dues.
    Relief {
        /// The dues, at least one, each given once.
        levies: Vec<Id>,
    },
    /// The licence without which an establishment may not work.
    Licence {},
}

impl Levy {
    /// The levy's fields as a direct levy, if it is one.
    #[must_use]
    pub fn direct(&self) -> Option<&DirectLevy> {
        match &self.base {
            super::LevyBase::Direct(direct) => Some(direct.as_ref()),
            _ => None,
        }
    }
}

/// Checks the fields of the direct levy `direct` of the levy `levy`, in their order, with their
/// paths from the base.
pub(super) fn check_direct(
    levy: &Levy,
    direct: &DirectLevy,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    check_payer(&direct.payer, sections).map_err(|error| error.within("payer"))?;
    check_rate(levy, direct, sections).map_err(|error| error.within("rate"))?;
    if let Some(chance) = &direct.chance {
        share(chance, 999, "a chance", "chance")?;
    }
    match &direct.gives {
        Some(Gives::Relief { levies }) => {
            if levies.is_empty() {
                return Err(FieldError::new("gives.levies", "it gives no levy"));
            }
            check_unique(levies, "gives.levies")?;
            for (at, other) in levies.iter().enumerate() {
                let field = format!("gives.levies[{at}]");
                let found = sections.levies.get(other.as_str()).ok_or_else(|| {
                    FieldError::new(&field, format!("there is no levy `{other}`"))
                })?;
                if found.due().is_none() {
                    return Err(FieldError::new(
                        field,
                        format!("`{other}` is not a due, a levy on a holding"),
                    ));
                }
            }
        }
        Some(Gives::Licence {}) if !matches!(direct.payer, LevyPayer::Establishment { .. }) => {
            return Err(FieldError::new(
                "gives",
                "only an establishment needs a licence to work",
            ));
        }
        _ => {}
    }
    Ok(())
}

/// Checks the payer of a direct levy.
fn check_payer(payer: &LevyPayer, sections: &Sections<'_>) -> Result<(), FieldError> {
    match payer {
        LevyPayer::Person { age, .. } => {
            if let Some(age) = age {
                let (at_least, below) = age.values();
                check_bounds(at_least.map(i64::from), below.map(i64::from))
                    .map_err(|error| error.within("age"))?;
            }
        }
        LevyPayer::Household {} => {}
        LevyPayer::Establishment { establishment_kind } => {
            sections
                .work
                .establishment_kind(establishment_kind, "establishment_kind")?;
        }
        LevyPayer::Member { actor_kind } => {
            if sections
                .actors
                .actor_kind(actor_kind, "actor_kind")?
                .members
                .is_none()
            {
                return Err(FieldError::new(
                    "actor_kind",
                    format!("`{actor_kind}` has no members"),
                ));
            }
        }
        LevyPayer::Office { offices } => {
            check_unique(offices, "offices")?;
            for (at, office) in offices.iter().enumerate() {
                sections.actors.office(office, &format!("offices[{at}]"))?;
            }
        }
    }
    Ok(())
}

/// Checks that a direct levy's terms are in money, as a rate on a value in money is.
fn in_money(levy: &Levy, what: &str) -> Result<(), FieldError> {
    if levy.terms.denomination == (Denomination::Money {}) {
        Ok(())
    } else {
        Err(FieldError::new(
            "",
            format!("{what} is in money, and the terms are not"),
        ))
    }
}

/// Checks that a positive amount is at least 1.
pub(super) fn positive(amount: &Number<i64>, field: &str) -> Result<(), FieldError> {
    if amount.get() < 1 {
        return Err(FieldError::new(field, "an amount is at least 1"));
    }
    Ok(())
}

/// Checks the base and rate of a direct levy against its payer and terms.
fn check_rate(levy: &Levy, direct: &DirectLevy, sections: &Sections<'_>) -> Result<(), FieldError> {
    let household = matches!(
        direct.payer,
        LevyPayer::Household {} | LevyPayer::Member { .. }
    );
    let needs = |ok: bool, payer: &str| {
        if ok {
            Ok(())
        } else {
            Err(FieldError::new(
                "kind",
                format!("only {payer} is charged at this rate"),
            ))
        }
    };
    match &direct.rate {
        DirectRate::Sum { amount } => positive(amount, "amount"),
        DirectRate::Band { sums } => {
            needs(household, "a household")?;
            if sums.is_empty() {
                return Err(FieldError::new("sums", "it gives no sum"));
            }
            for (at, sum) in sums.iter().enumerate() {
                let field = format!("sums[{at}]");
                sections.holdings.check_band(
                    &sum.band,
                    &format!("{field}.band"),
                    "no household has a band to be charged by",
                )?;
                if sums[..at].iter().any(|earlier| earlier.band == sum.band) {
                    return Err(FieldError::new(
                        format!("{field}.band"),
                        format!("`{}` is given twice", sum.band),
                    ));
                }
                positive(&sum.amount, &format!("{field}.amount"))?;
            }
            Ok(())
        }
        DirectRate::Assessment { rate } => {
            needs(household, "a household")?;
            sections
                .holdings
                .check_assessment("", "a household has no assessment to charge a rate on")?;
            share(rate, 1_000_000, "a rate", "rate")?;
            if assessment_unit(sections.holdings, &levy.terms) {
                Ok(())
            } else {
                Err(FieldError::new(
                    "",
                    "a rate on the assessment is in the assessment's unit, and the terms are not",
                ))
            }
        }
        DirectRate::Movables { rate } => {
            needs(household, "a household")?;
            share(rate, 1000, "a rate", "rate")?;
            in_money(levy, "a rate on movables")
        }
        DirectRate::Income { steps } => {
            if steps.is_empty() {
                return Err(FieldError::new("steps", "it gives no step"));
            }
            for (at, step) in steps.iter().enumerate() {
                let field = format!("steps[{at}]");
                let above = step.above.get();
                match at.checked_sub(1).map(|before| steps[before].above.get()) {
                    None if above != 0 => {
                        return Err(FieldError::new(
                            format!("{field}.above"),
                            "the first step is from 0, so that every income has a rate",
                        ));
                    }
                    Some(before) if above <= before => {
                        return Err(FieldError::new(
                            format!("{field}.above"),
                            "a step is above the step before it",
                        ));
                    }
                    _ => {}
                }
                share(&step.rate, 1000, "a rate", &format!("{field}.rate"))?;
            }
            in_money(levy, "a rate on income")
        }
        DirectRate::Office { rate } => {
            needs(
                matches!(direct.payer, LevyPayer::Office { .. }),
                "the holder of an office",
            )?;
            share(rate, 1000, "a rate", "rate")?;
            in_money(levy, "a rate on an office's income")
        }
        DirectRate::Establishment { amount, .. } => {
            needs(
                matches!(direct.payer, LevyPayer::Establishment { .. }),
                "an establishment",
            )?;
            positive(amount, "amount")
        }
    }
}

#[cfg(test)]
mod tests;
