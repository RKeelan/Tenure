//! The labour budget (mechanism M32): the rule that divides the hours of a household's able
//! members, by labour group, among the claims on them. `docs/specs/ruleset.md` specifies the
//! encoding.
//!
//! The labour groups are the rule's instances and are declared beside it. The rule gives the
//! order of claims on a household's hours and on a rural unit's, the classes and statuses
//! compelled to take hire by the year, the town's labourers who take harvest work in the fields,
//! and the young who leave home for service. The rung at which a household stops offering day
//! labour is its ladder of wants' `withhold` (M28).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Keep, Period, WorkSection};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::{Calendar, check_unique};
use crate::ruleset::goods::at_least_one;
use crate::ruleset::number::Number;
use crate::ruleset::society::{Access, Sex, SocietySection};
use crate::ruleset::switch::at_most;

/// The rule of the labour budget (M32), but for the labour groups.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LabourBudget {
    /// The order of the claims on a household's hours, each claim once. Absent, the order in
    /// which [`Claim`] lists them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub claims: Vec<Claim>,
    /// The classes and statuses that must take hire by the year when it is offered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compelled: Option<Compelled>,
    /// The share of a town's day labourers who take field work in the harvest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub harvest: Option<HarvestWork>,
    /// The young who leave home to live as servants or apprentices in another household until
    /// they marry, by class and sex.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub leaving_home: Vec<LeavingHome>,
    /// The order of the claims on a rural unit's hours each month, each claim once. Absent, the
    /// order in which [`RuralClaim`] lists them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rural: Vec<RuralClaim>,
}

/// A claim on a household's hours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Claim {
    /// Regular trips, as to a well or a market.
    Trips,
    /// The household's recipes for its own consumption (M13).
    Recipes,
    /// Labour obligations due in the period (M33).
    Obligations,
    /// The household's own holding or establishment, with crop tasks on their dates.
    Holding,
    /// Work contracted by the term or the piece (M31).
    Contract,
    /// Hire by the day (M31).
    DayHire,
}

impl Claim {
    /// Every claim, in the order the mechanism gives them.
    pub const ALL: [Self; 6] = [
        Self::Trips,
        Self::Recipes,
        Self::Obligations,
        Self::Holding,
        Self::Contract,
        Self::DayHire,
    ];
}

/// A claim on a rural unit's hours in a month.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum RuralClaim {
    /// Dues, which are labour obligations (M33).
    Dues,
    /// Crop tasks (M13).
    Crops,
    /// Carriage of its own goods, up to the share of its labour that its route allows (M22).
    Carriage,
    /// Craft and piece work.
    Craft,
    /// Hire outside the unit.
    Hire,
}

impl RuralClaim {
    /// Every claim, in the order the mechanism gives them.
    pub const ALL: [Self; 5] = [
        Self::Dues,
        Self::Crops,
        Self::Carriage,
        Self::Craft,
        Self::Hire,
    ];
}

/// Compelled service: who must take hire by the year when it is offered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Compelled {
    /// The classes (M27) of households whose members are compelled, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<Id>,
    /// The statuses (M25) whose holders are compelled, each given once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<Id>,
    /// The terms of hire (M31) they must take, at least one, each given once, each for a term
    /// worked.
    pub hire: Vec<Id>,
}

/// Harvest work: field work that a town's day labourers take in the harvest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HarvestWork {
    /// The share of the town's day labourers who take it, in thousandths, from 1 to 1000.
    pub share: Number<u32>,
    /// The most distance from the town to the fields, in metres, at least 1.
    pub distance: Number<u32>,
    /// The mark (M1) whose days are the harvest.
    pub season: Id,
}

/// The young of a class, and of a sex, who leave home to live as servants or apprentices in
/// another household until they marry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeavingHome {
    /// The class (M27) of the household they leave.
    pub class: Id,
    /// Their sex. Absent, either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex: Option<Sex>,
    /// The share who leave, in thousandths, from 1 to 1000.
    pub share: Number<u32>,
    /// The age in years at which they leave, at least 1.
    pub age: Number<u32>,
    /// The term of hire (M31) they take, for a term worked with the worker resident.
    pub hire: Id,
}

impl WorkSection {
    /// Checks the labour budget `budget`, after the terms of hire.
    pub(super) fn check_labour_budget(
        &self,
        budget: &LabourBudget,
        calendar: &Calendar,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        check_order(&budget.claims, &Claim::ALL, "claims")?;
        if let Some(compelled) = &budget.compelled {
            self.check_compelled(compelled, society)
                .map_err(|error| error.within("compelled"))?;
        }
        if let Some(harvest) = &budget.harvest {
            check_harvest(harvest, calendar).map_err(|error| error.within("harvest"))?;
        }
        for (at, leaving) in budget.leaving_home.iter().enumerate() {
            self.check_leaving_home(leaving, &budget.leaving_home[..at], society)
                .map_err(|error| error.within(&format!("leaving_home[{at}]")))?;
        }
        check_order(&budget.rural, &RuralClaim::ALL, "rural")
    }

    fn check_compelled(
        &self,
        compelled: &Compelled,
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        if compelled.classes.is_empty() && compelled.statuses.is_empty() {
            return Err(FieldError::new(
                "",
                "it compels no class or status, so no one",
            ));
        }
        check_unique(&compelled.classes, "classes")?;
        for (at, class) in compelled.classes.iter().enumerate() {
            society.class(class, &format!("classes[{at}]"))?;
        }
        check_unique(&compelled.statuses, "statuses")?;
        for (at, status) in compelled.statuses.iter().enumerate() {
            society.status(status, &format!("statuses[{at}]"))?;
        }
        if compelled.hire.is_empty() {
            return Err(FieldError::new("hire", "it names no term of hire to take"));
        }
        check_unique(&compelled.hire, "hire")?;
        for (at, hire) in compelled.hire.iter().enumerate() {
            let field = format!("hire[{at}]");
            let term = self.term_of_hire(hire, &field)?;
            if !matches!(term.period, Period::Term { .. }) {
                return Err(FieldError::new(
                    field,
                    format!("service is hire for a term worked, and `{hire}` is not one"),
                ));
            }
            for status in &compelled.statuses {
                let closed = match &society.status(status, "statuses")?.occupations {
                    Some(Access::Open(open)) => !open.contains(&term.occupation),
                    Some(Access::Closed(closed)) => closed.contains(&term.occupation),
                    None => false,
                };
                if closed {
                    return Err(FieldError::new(
                        field,
                        format!(
                            "the status `{status}` is compelled to take `{hire}`, and the \
                             occupation `{}` is closed to it",
                            term.occupation
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    fn check_leaving_home(
        &self,
        leaving: &LeavingHome,
        earlier: &[LeavingHome],
        society: &SocietySection,
    ) -> Result<(), FieldError> {
        society.class(&leaving.class, "class")?;
        if let Some(other) = earlier.iter().find(|other| {
            other.class == leaving.class
                && match (other.sex, leaving.sex) {
                    (Some(one), Some(two)) => one == two,
                    _ => true,
                }
        }) {
            return Err(FieldError::new(
                "",
                format!(
                    "an earlier entry is for the young of `{}` of the same sex, so they would \
                     leave twice",
                    other.class
                ),
            ));
        }
        let within = |error: FieldError| error.within("share");
        at_least_one(&leaving.share, "a share of the young").map_err(within)?;
        at_most(&leaving.share, 1000, "a share in thousandths").map_err(within)?;
        at_least_one(&leaving.age, "an age of leaving").map_err(|error| error.within("age"))?;
        let term = self.term_of_hire(&leaving.hire, "hire")?;
        if !matches!(term.period, Period::Term { .. }) || term.keep != Some(Keep::Resident) {
            return Err(FieldError::new(
                "hire",
                format!(
                    "the young live in another household for a term, and `{}` is not a term \
                     worked with the worker resident",
                    leaving.hire
                ),
            ));
        }
        Ok(())
    }
}

/// Checks an order of claims: absent, or each of `all` exactly once.
fn check_order<T: Copy + PartialEq + Serialize>(
    order: &[T],
    all: &[T],
    field: &str,
) -> Result<(), FieldError> {
    if order.is_empty() {
        return Ok(());
    }
    for (at, claim) in order.iter().enumerate() {
        if order[..at].contains(claim) {
            return Err(FieldError::new(
                format!("{field}[{at}]"),
                "the claim is given twice",
            ));
        }
    }
    if let Some(missing) = all.iter().find(|claim| !order.contains(claim)) {
        let name = serde_json::to_value(missing)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default();
        return Err(FieldError::new(
            field,
            format!("the order leaves out `{name}`, and an order gives every claim"),
        ));
    }
    Ok(())
}

/// Checks harvest work.
fn check_harvest(harvest: &HarvestWork, calendar: &Calendar) -> Result<(), FieldError> {
    let within = |error: FieldError| error.within("share");
    at_least_one(&harvest.share, "a share of the day labourers").map_err(within)?;
    at_most(&harvest.share, 1000, "a share in thousandths").map_err(within)?;
    at_least_one(&harvest.distance, "a distance").map_err(|error| error.within("distance"))?;
    if calendar.marks.get(harvest.season.as_str()).is_none() {
        return Err(FieldError::new(
            "season",
            format!("there is no mark `{}`", harvest.season),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
