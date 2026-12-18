//! Thresholds for findings and expected ranges for reference places (M64).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{FieldError, Mechanisms, declared};
use crate::document::Id;
use crate::finding::Severity;
use crate::ruleset::goods::at_least_one;
use crate::ruleset::number::{Number, Text};
use crate::ruleset::population::DeathCause;

#[cfg(test)]
mod tests;

/// A finding to report when a metric is outside the bounds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Threshold {
    pub metric: Metric,
    pub bounds: MetricBounds,
    pub severity: Severity,
    /// Number of years over which to measure the metric, at least one.
    pub years: Number<u32>,
}

/// An expected range in a named city or region.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReferenceRange {
    pub metric: Metric,
    pub bounds: MetricBounds,
    pub severity: Severity,
    /// Number of years over which to measure the metric, at least one.
    pub years: Number<u32>,
    /// The name of the reference city or region.
    pub place: Text,
    /// A citation for the range.
    pub source: Text,
}

/// Inclusive bounds in the units of the metric. Give at least one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MetricBounds {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub least: Option<Number<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most: Option<Number<i64>>,
}

/// A metric the simulation publishes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Metric {
    /// Annual consumption per person, in the good's quantity units.
    ConsumptionPerHead { good: Id },
    /// Cost of the staple ration as a share of a wage, in thousandths.
    StapleWageShare { good: Id },
    /// Price divided by the reference price, in thousandths.
    PriceAgainstReference { good: Id },
    /// Stock of the good, in days of supply.
    StockDays { good: Id },
    /// Share of the good's supply brought in by outside trade, in thousandths.
    OutsideTradeDependence { good: Id },
    /// Annual net money received from the outside world, in base units of money.
    FiscalBalance {},
    /// Number of obligations in arrears.
    Arrears {},
    /// Number of households of the class at a step of its recourse.
    HouseholdsAtRecourseStep { class: Id, step: Id },
    /// Share of land held by the class, in thousandths.
    LandShare {
        class: Id,
        /// Restrict the share to land of this kind if given.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        land_kind: Option<Id>,
    },
    /// Residents per hectare of the settlement or region.
    Density {},
    /// Annual deaths at the given age in completed years.
    DeathsByAge { age: Number<u32> },
    /// Annual deaths from the given cause.
    DeathsByCause { cause: DeathCause },
    /// Life expectancy at birth, in years.
    LifeExpectancy {},
    /// Town death rate less country death rate, per thousand residents per year.
    TownExcessDeathRate {},
    /// Births less deaths, per thousand residents per year.
    NaturalIncrease {},
    /// Arrivals less departures, per thousand residents per year.
    NetMigration {},
    /// Litres of water delivered per person per day.
    WaterDeliveredPerHead {},
    /// Mean exposure per resident, in the ground field's units.
    GroundFieldExposure { field: Id },
    /// Number of buildings burnt per year.
    BuildingsBurnt {},
    /// Number of impaired works of the given kind.
    WorksImpaired { work: Id },
    /// Number of failed works of the given kind.
    WorksFailed { work: Id },
    /// Number of unfinished works of the given kind.
    WorksUnfinished { work: Id },
}

impl Threshold {
    pub(super) fn check(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        check(&self.metric, &self.bounds, &self.years, sections)
    }
}

impl ReferenceRange {
    pub(super) fn check(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        check(&self.metric, &self.bounds, &self.years, sections)
    }
}

fn check(
    metric: &Metric,
    bounds: &MetricBounds,
    years: &Number<u32>,
    sections: &Mechanisms,
) -> Result<(), FieldError> {
    metric
        .check_references(sections)
        .map_err(|error| error.within("metric"))?;
    bounds
        .check(metric)
        .map_err(|error| error.within("bounds"))?;
    at_least_one(years, "a measurement window in years").map_err(|error| error.within("years"))
}

impl MetricBounds {
    fn check(&self, metric: &Metric) -> Result<(), FieldError> {
        let least = self.least.as_ref().map(Number::get);
        let most = self.most.as_ref().map(Number::get);
        if least.is_none() && most.is_none() {
            return Err(FieldError::new("", "give least, most or both"));
        }
        if least.zip(most).is_some_and(|(least, most)| least > most) {
            return Err(FieldError::new("", "least must be at most most"));
        }
        let (min, max) = match metric {
            Metric::FiscalBalance {}
            | Metric::TownExcessDeathRate {}
            | Metric::NaturalIncrease {}
            | Metric::NetMigration {} => (i64::MIN, i64::MAX),
            Metric::OutsideTradeDependence { .. } | Metric::LandShare { .. } => (0, 1000),
            _ => (0, i64::MAX),
        };
        for (field, bound) in [("least", least), ("most", most)] {
            if let Some(value) = bound
                && !(min..=max).contains(&value)
            {
                return Err(FieldError::new(
                    field,
                    if max == 1000 {
                        "must be from 0 to 1000"
                    } else {
                        "must be non-negative"
                    },
                ));
            }
        }
        Ok(())
    }
}

impl Metric {
    fn check_references(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        match self {
            Self::ConsumptionPerHead { good } => {
                sections.goods.good(good, "good")?;
            }
            Self::StockDays { good } => {
                if sections.goods.good(good, "good")?.is_flow() {
                    return Err(FieldError::new(
                        "good",
                        format!("`{good}` is a flow good, which is never stocked"),
                    ));
                }
            }
            Self::OutsideTradeDependence { good } => {
                if !sections.goods.good(good, "good")?.is_carried() {
                    return Err(FieldError::new(
                        "good",
                        format!("`{good}` cannot be carried by outside trade"),
                    ));
                }
            }
            Self::StapleWageShare { good } | Self::PriceAgainstReference { good } => {
                sections.goods.good(good, "good")?;
                if !sections
                    .markets
                    .prices
                    .iter()
                    .any(|price| &price.good == good)
                {
                    return Err(FieldError::new(
                        "good",
                        format!("good `{good}` has no reference price"),
                    ));
                }
                if matches!(self, Self::StapleWageShare { .. })
                    && !sections
                        .society
                        .classes
                        .iter()
                        .filter_map(|class| class.staple.as_ref())
                        .any(|staple| &staple.good == good)
                {
                    return Err(FieldError::new(
                        "good",
                        format!("good `{good}` is not a staple of any class"),
                    ));
                }
            }
            Self::HouseholdsAtRecourseStep { class, step } => {
                sections.society.class(class, "class")?;
                let list = sections.credit.recourse_of(class).ok_or_else(|| {
                    FieldError::new("class", format!("class `{class}` has no recourse list"))
                })?;
                if !list.steps.iter().any(|entry| entry.kind() == step.as_str()) {
                    return Err(FieldError::new(
                        "step",
                        format!("recourse list `{}` has no step `{step}`", list.id),
                    ));
                }
            }
            Self::LandShare { class, land_kind } => {
                sections.society.class(class, "class")?;
                if let Some(land_kind) = land_kind {
                    sections.production.land_kind(land_kind, "land_kind")?;
                }
            }
            Self::DeathsByCause {
                cause: DeathCause::Disease { disease },
            } => {
                declared(
                    &sections.population.diseases,
                    disease,
                    "cause.disease",
                    "disease",
                )?;
            }
            Self::GroundFieldExposure { field } => {
                sections.settlements.ground_field(field, "field")?;
            }
            Self::WorksImpaired { work }
            | Self::WorksFailed { work }
            | Self::WorksUnfinished { work } => {
                sections.settlements.work(work, "work")?;
            }
            Self::FiscalBalance {}
            | Self::Arrears {}
            | Self::Density {}
            | Self::DeathsByAge { .. }
            | Self::DeathsByCause { .. }
            | Self::LifeExpectancy {}
            | Self::TownExcessDeathRate {}
            | Self::NaturalIncrease {}
            | Self::NetMigration {}
            | Self::WaterDeliveredPerHead {}
            | Self::BuildingsBurnt {} => {}
        }
        Ok(())
    }
}
