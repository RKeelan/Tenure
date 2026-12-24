//! Generation priors (M63), thresholds and reference ranges (M64).

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::mechanisms::{Declarations, Declared, Mechanisms};
use super::number::Number;
use crate::document::Id;

mod occupations;
pub use occupations::*;
mod parameters;
pub use parameters::*;
mod thresholds;
pub use thresholds::*;

#[cfg(test)]
mod tests;

/// Generation and findings.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GenerationSection {
    /// Named kinds of quarter.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub quarters: Declarations<Quarter>,
    /// The rows of the prior table, each with a distinct selector.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub priors: Vec<Prior>,
    /// Bounds outside which a metric produces a finding.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub thresholds: Vec<Threshold>,
    /// Expected metric values for named reference cities or regions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reference_ranges: Vec<ReferenceRange>,
}

/// Priors for a kind of settlement at locations matching the selector.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Prior {
    pub settlement_kind: Id,
    /// Absent, the row applies throughout the settlement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<Plan>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_thousand_residents: Option<PerThousandResidents>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people: Option<People>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<Country>,
}

/// Each supplied field narrows the row to locations with that property.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Location {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street_rank: Option<Id>,
    /// Whether the location fronts the street.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frontage: Option<bool>,
    /// Distance in metres to the nearest market.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub market_distance: Option<Range>,
    /// Distance in metres to the settlement centre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub centre_distance: Option<Range>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enclosure: Option<Enclosure>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quarter: Option<Id>,
}

/// A side of a named kind of enclosing work.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Enclosure {
    pub work: Id,
    pub inside: bool,
}

/// A named kind of quarter, optionally tied to a foundation template's lot quarter for a status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Quarter {
    pub id: Id,
    /// Give both foundation and status, or omit both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foundation: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Id>,
}

impl Declared for Quarter {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// An inclusive range of whole numbers in the units of its field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Range {
    pub least: Number<u32>,
    pub most: Number<u32>,
}

impl Range {
    fn bounds(&self) -> (u32, u32) {
        (self.least.get(), self.most.get())
    }

    fn check(&self, field: &str, min: u32, max: u32) -> Result<(), FieldError> {
        let (least, most) = self.bounds();
        if least < min || most > max || least > most {
            return Err(FieldError::new(
                field,
                format!("bounds must satisfy {min} <= least <= most <= {max}"),
            ));
        }
        Ok(())
    }
}

impl GenerationSection {
    pub(super) fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        let mut quarters = BTreeSet::new();
        for quarter in &self.quarters {
            let field = format!("quarters[{}]", quarter.id);
            if let Some(pair) = quarter.foundation.as_ref().zip(quarter.status.as_ref())
                && !quarters.insert(pair)
            {
                return Err(FieldError::new(
                    field,
                    "this foundation and status are already given",
                ));
            }
            quarter
                .check(sections)
                .map_err(|error| error.within(&field))?;
        }
        let mut seen = BTreeSet::new();
        for (index, prior) in self.priors.iter().enumerate() {
            let location = prior.location.as_ref();
            let key = (
                &prior.settlement_kind,
                location.and_then(|site| site.street_rank.as_ref()),
                location.and_then(|site| site.frontage),
                location.and_then(|site| site.market_distance.as_ref().map(Range::bounds)),
                location.and_then(|site| site.centre_distance.as_ref().map(Range::bounds)),
                location.and_then(|site| {
                    site.enclosure
                        .as_ref()
                        .map(|wall| (&wall.work, wall.inside))
                }),
                location.and_then(|site| site.quarter.as_ref()),
            );
            let field = format!("priors[{index}]");
            if !seen.insert(key) {
                return Err(FieldError::new(field, "this selector is already given"));
            }
            prior
                .check(sections)
                .map_err(|error| error.within(&field))?;
        }
        for (index, threshold) in self.thresholds.iter().enumerate() {
            threshold
                .check(sections)
                .map_err(|error| error.within(&format!("thresholds[{index}]")))?;
        }
        for (index, range) in self.reference_ranges.iter().enumerate() {
            range
                .check(sections)
                .map_err(|error| error.within(&format!("reference_ranges[{index}]")))?;
        }
        Ok(())
    }

    pub(super) fn resolve_society(
        &self,
        society: &super::society::SocietySection,
    ) -> Result<(), FieldError> {
        for status in &society.statuses {
            for (index, quarter) in status.quarters.iter().enumerate() {
                declared(
                    &self.quarters,
                    quarter,
                    &format!("statuses[{}].quarters[{index}]", status.id),
                    "kind of quarter",
                )?;
            }
        }
        Ok(())
    }
}

impl Prior {
    fn check(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        declared(
            &sections.settlements.settlement_kinds,
            &self.settlement_kind,
            "settlement_kind",
            "kind of settlement",
        )?;
        if let Some(location) = &self.location {
            location
                .check(sections)
                .map_err(|error| error.within("location"))?;
        }
        if let Some(plan) = &self.plan {
            plan.check(sections).map_err(|error| error.within("plan"))?;
        }
        if let Some(counts) = &self.per_thousand_residents {
            counts
                .check(sections)
                .map_err(|error| error.within("per_thousand_residents"))?;
        }
        if let Some(people) = &self.people {
            people
                .check(sections)
                .map_err(|error| error.within("people"))?;
        }
        if let Some(country) = &self.country {
            country
                .check(sections)
                .map_err(|error| error.within("country"))?;
        }
        Ok(())
    }
}

impl Location {
    fn check(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        let settlements = &sections.settlements;
        if let Some(rank) = &self.street_rank {
            declared(
                &settlements.street_ranks,
                rank,
                "street_rank",
                "street rank",
            )?;
        }
        for (field, range) in [
            ("market_distance", &self.market_distance),
            ("centre_distance", &self.centre_distance),
        ] {
            if let Some(range) = range {
                range.check(field, 0, u32::MAX)?;
            }
        }
        if let Some(wall) = &self.enclosure {
            let work = settlements.work(&wall.work, "enclosure.work")?;
            if !work
                .effects
                .iter()
                .any(|effect| matches!(effect, super::settlements::Effect::Enclosure {}))
            {
                return Err(FieldError::new(
                    "enclosure.work",
                    format!("work `{}` does not enclose", wall.work),
                ));
            }
        }
        if let Some(quarter) = &self.quarter {
            declared(
                &sections.generation.quarters,
                quarter,
                "quarter",
                "kind of quarter",
            )?;
        }
        Ok(())
    }
}

impl Quarter {
    fn check(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        let (foundation_id, status) = match (&self.foundation, &self.status) {
            (Some(foundation), Some(status)) => (foundation, status),
            (None, None) => return Ok(()),
            (Some(_), None) => {
                return Err(FieldError::new(
                    "status",
                    "required when foundation is given",
                ));
            }
            (None, Some(_)) => {
                return Err(FieldError::new(
                    "foundation",
                    "required when status is given",
                ));
            }
        };
        let foundation = declared(
            &sections.settlements.foundations,
            foundation_id,
            "foundation",
            "foundation",
        )?;
        sections.society.status(status, "status")?;
        if !foundation
            .layout
            .as_ref()
            .and_then(|layout| layout.lots.as_ref())
            .is_some_and(|lots| lots.quarters.iter().any(|lot| &lot.status == status))
        {
            return Err(FieldError::new(
                "status",
                format!("foundation `{foundation_id}` has no quarter for `{status}`"),
            ));
        }
        Ok(())
    }
}

fn declared<'a, T: Declared>(
    list: &'a Declarations<T>,
    id: &Id,
    field: &str,
    kind: &str,
) -> Result<&'a T, FieldError> {
    list.get(id.as_str())
        .ok_or_else(|| FieldError::new(field, format!("there is no {kind} `{id}`")))
}
