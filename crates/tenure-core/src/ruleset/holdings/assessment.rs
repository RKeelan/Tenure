//! The assessment (M39) of holdings or households, and the price rule that gives a holding's
//! value (M40).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::ObjectKind;
use crate::document::Id;
use crate::fixed::Money;
use crate::ruleset::FieldError;
use crate::ruleset::actors::ActorsSection;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::at_least_one;
use crate::ruleset::money::positive_money;
use crate::ruleset::number::Number;
use crate::ruleset::obligation::TermsContext;
use crate::ruleset::production::ProductionSection;
use crate::ruleset::switch::SwitchCondition;

/// The assessment (M39): a number attached to a holding or a household, set by a survey and
/// unchanged until the next.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Assessment {
    /// What it is stated in, the assessment's unit.
    pub denomination: AssessmentDenomination,
    /// How a survey sets the numbers.
    pub survey: Survey,
    /// When a survey is made during a run. Absent, none is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surveys: Option<Surveys>,
    /// The officers' days a survey takes for each hundred holdings or households it assesses,
    /// at least 1, for an assessment with surveys. Absent, none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<Number<u32>>,
    /// The years, at least 1, for which new land is spared before it is assessed, under a survey
    /// of yield or of value. Absent, it is assessed at the next survey.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_land: Option<Number<u32>>,
    /// The kinds of actor, each given once, each of whose actors has an official figure fixed by
    /// its overlord that sets what it owes upward.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub official: Vec<Id>,
    /// The scales of bands into which a holder's total falls, tried in order. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bands: Vec<Scale>,
}

/// What an assessment is stated in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum AssessmentDenomination {
    /// The money of account, in base units.
    Money {},
    /// A good (M9) that is not a flow good, in thousandths of its unit or in items.
    Good {
        /// The good.
        good: Id,
    },
}

/// How a survey sets an assessment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Survey {
    /// A holding's area of each kind and grade of land times the rated yield of a hectare.
    Yield {
        /// The rated yields, at least one.
        rates: Vec<YieldRate>,
    },
    /// A holding's value by the price rule (M40).
    Value {},
    /// A household's wealth, movables included.
    Wealth {},
}

impl Survey {
    /// Whether it assesses holdings, rather than households.
    #[must_use]
    pub fn assesses_holdings(&self) -> bool {
        matches!(self, Self::Yield { .. } | Self::Value {})
    }
}

/// The rated yield of a hectare of a kind and grade of land.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct YieldRate {
    /// The kind of land (M14).
    pub land: Id,
    /// The grade of land. Absent, land of the kind whose grade has no rate of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grade: Option<Id>,
    /// The assessment of a hectare, at least 1, in the assessment's unit.
    pub rate: Number<u32>,
}

/// When a survey is made during a run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Surveys {
    /// At intervals of years.
    Every {
        /// The intervals, at least one, tried in order; only the last has no kinds of
        /// settlement.
        intervals: Vec<Interval>,
    },
    /// When an actor or the player commands one.
    Command {},
    /// When a switch takes one of some values.
    Switch {
        /// The switch and its values.
        on: SwitchCondition,
    },
}

/// The interval between surveys in some kinds of settlement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Interval {
    /// The kinds of settlement (M52) it applies to, each given once. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlement_kinds: Vec<Id>,
    /// The years between surveys, at least 1.
    pub years: Number<u32>,
}

/// A scale of bands of a holder's total, for some kinds of settlement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scale {
    /// The kinds of settlement (M52) it applies to, each given once. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlement_kinds: Vec<Id>,
    /// The bands, at least one, lowest first, the first at 0.
    pub bands: Vec<Band>,
}

/// A band of a holder's total.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Band {
    /// The band's identifier, given once in its scale.
    pub id: Id,
    /// The least total in the band, in the assessment's unit.
    pub at_least: Number<u32>,
}

/// The price rule (M40), which gives a holding's value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum PriceRule {
    /// A sum for each hectare of the area of a holding of an object with an area.
    Area {
        /// The rates, at least one, tried in order; only the last has no condition.
        rates: Vec<AreaRate>,
    },
    /// So many years' purchase of the holding's net return in the last completed year.
    Purchase {
        /// The years, at least 1.
        years: Number<u32>,
    },
}

/// A sum for each hectare of a holding's area, under some conditions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AreaRate {
    /// The kinds of object, each with an area and given once. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub objects: Vec<ObjectKind>,
    /// The state of the object. Absent, any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<State>,
    /// The kinds of settlement (M52), each given once. Absent, any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlement_kinds: Vec<Id>,
    /// The sum for a hectare, at least 1, in base units of the money of account.
    pub money: Number<Money>,
}

impl AreaRate {
    /// Whether the rate gives no condition, so that it holds for every holding.
    fn is_unconditional(&self) -> bool {
        self.objects.is_empty() && self.state.is_none() && self.settlement_kinds.is_empty()
    }
}

/// The state of a holding's object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    /// Built.
    Built,
    /// Ruined.
    Ruined,
    /// Bare.
    Bare,
}

/// What a reader of the assessment needs of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Need {
    /// An assessment.
    Any,
    /// An assessment of holdings.
    Holdings,
    /// Bands.
    Bands,
    /// Surveys during a run.
    Surveys,
}

/// Checks that `assessment` gives what a reader needs, in the field `field`, where without it
/// `consequence` follows.
pub(super) fn check_reader(
    assessment: Option<&Assessment>,
    need: Need,
    field: &str,
    consequence: &str,
) -> Result<(), FieldError> {
    let Some(assessment) = assessment else {
        return Err(FieldError::new(
            field,
            format!("the ruleset declares no assessment, so {consequence}"),
        ));
    };
    let reason = match need {
        Need::Any => None,
        Need::Holdings => (!assessment.survey.assesses_holdings())
            .then_some("the assessment is of households' wealth"),
        Need::Bands => assessment
            .bands
            .is_empty()
            .then_some("the assessment has no bands"),
        Need::Surveys => assessment
            .surveys
            .is_none()
            .then_some("no survey is made during a run"),
    };
    match reason {
        Some(reason) => Err(FieldError::new(
            field,
            format!("{reason}, so {consequence}"),
        )),
        None => Ok(()),
    }
}

/// Whether a condition that holds for any of `earlier`, or for anything where it is empty, holds
/// wherever one that holds for any of `later` does, whatever the order of either list.
pub(super) fn covers<T: PartialEq>(earlier: &[T], later: &[T]) -> bool {
    earlier.is_empty() || (!later.is_empty() && later.iter().all(|item| earlier.contains(item)))
}

/// Checks the place of the entry at `at` among `len` entries tried in order: only the last is
/// unconditional, and no earlier one applies wherever it does.
fn check_in_order(
    at: usize,
    len: usize,
    unconditional: bool,
    shadowed: bool,
    article: &str,
    what: &str,
) -> Result<(), FieldError> {
    if unconditional != (at + 1 == len) {
        return Err(FieldError::new(
            "",
            if unconditional {
                format!(
                    "{article} {what} without a condition always applies, so it can only be the last"
                )
            } else {
                format!("the last {what} has no condition, so that one always applies")
            },
        ));
    }
    if shadowed {
        return Err(FieldError::new(
            "",
            format!("an earlier {what} applies wherever this one does, so this one never applies"),
        ));
    }
    Ok(())
}

/// The sections that the assessment is checked against.
pub(super) struct Sections<'a> {
    pub terms: &'a TermsContext<'a>,
    pub production: &'a ProductionSection,
    pub actors: &'a ActorsSection,
    pub price: Option<&'a PriceRule>,
}

impl Assessment {
    /// Checks the assessment against the sections it names.
    pub(super) fn check(&self, sections: &Sections<'_>) -> Result<(), FieldError> {
        if let AssessmentDenomination::Good { good } = &self.denomination
            && sections
                .terms
                .goods
                .good(good, "denomination.good")?
                .is_flow()
        {
            return Err(FieldError::new(
                "denomination.good",
                format!("`{good}` is a flow good, which is never stocked, so nothing is worth it"),
            ));
        }
        self.check_survey(sections)
            .map_err(|error| error.within("survey"))?;
        if let Some(surveys) = &self.surveys {
            check_surveys(surveys, sections).map_err(|error| error.within("surveys"))?;
        }
        if let Some(cost) = &self.cost {
            if self.surveys.is_none() {
                return Err(FieldError::new(
                    "cost",
                    "no survey is made during a run, so none has a cost",
                ));
            }
            at_least_one(cost, "a cost").map_err(|error| error.within("cost"))?;
        }
        if let Some(new_land) = &self.new_land {
            if !self.survey.assesses_holdings() {
                return Err(FieldError::new(
                    "new_land",
                    "the assessment is of households' wealth, so no land is assessed",
                ));
            }
            at_least_one(new_land, "a number of years")
                .map_err(|error| error.within("new_land"))?;
        }
        check_unique(&self.official, "official")?;
        for (at, kind) in self.official.iter().enumerate() {
            sections
                .actors
                .actor_kind(kind, &format!("official[{at}]"))?;
        }
        for (at, scale) in self.bands.iter().enumerate() {
            check_scale(scale, at, &self.bands)
                .map_err(|error| error.within(&format!("bands[{at}]")))?;
        }
        Ok(())
    }

    fn check_survey(&self, sections: &Sections<'_>) -> Result<(), FieldError> {
        let in_money = matches!(self.denomination, AssessmentDenomination::Money {});
        match &self.survey {
            Survey::Yield { rates } => {
                if rates.is_empty() {
                    return Err(FieldError::new("rates", "it gives no rate"));
                }
                for (at, rate) in rates.iter().enumerate() {
                    let field = format!("rates[{at}]");
                    if rates[..at]
                        .iter()
                        .any(|earlier| earlier.land == rate.land && earlier.grade == rate.grade)
                    {
                        return Err(FieldError::new(
                            field,
                            "an earlier rate is for the same kind and grade of land",
                        ));
                    }
                    sections
                        .production
                        .land_kind(&rate.land, &format!("{field}.land"))?;
                    if let Some(grade) = &rate.grade {
                        sections
                            .production
                            .check_grade(grade, &format!("{field}.grade"))?;
                    }
                    at_least_one(&rate.rate, "a rate")
                        .map_err(|error| error.within(&format!("{field}.rate")))?;
                }
                Ok(())
            }
            Survey::Value {} => {
                if !in_money {
                    return Err(FieldError::new(
                        "",
                        "a holding's value is a sum of money, so an assessment of it is in money",
                    ));
                }
                if sections.price.is_none() {
                    return Err(FieldError::new(
                        "",
                        "the section has no price rule, so a holding has no value to assess",
                    ));
                }
                Ok(())
            }
            Survey::Wealth {} => {
                if in_money {
                    Ok(())
                } else {
                    Err(FieldError::new(
                        "",
                        "a household's wealth is a sum of money, so an assessment of it is in \
                         money",
                    ))
                }
            }
        }
    }
}

fn check_surveys(surveys: &Surveys, sections: &Sections<'_>) -> Result<(), FieldError> {
    match surveys {
        Surveys::Every { intervals } => {
            if intervals.is_empty() {
                return Err(FieldError::new("intervals", "it gives no interval"));
            }
            for (at, interval) in intervals.iter().enumerate() {
                let within = |error: FieldError| error.within(&format!("intervals[{at}]"));
                check_in_order(
                    at,
                    intervals.len(),
                    interval.settlement_kinds.is_empty(),
                    intervals[..at].iter().any(|earlier| {
                        covers(&earlier.settlement_kinds, &interval.settlement_kinds)
                    }),
                    "an",
                    "interval",
                )
                .map_err(within)?;
                check_unique(&interval.settlement_kinds, "settlement_kinds").map_err(within)?;
                at_least_one(&interval.years, "a number of years")
                    .map_err(|error| within(error.within("years")))?;
            }
        }
        Surveys::Command {} => {}
        Surveys::Switch { on } => on
            .check(sections.terms.switches)
            .map_err(|error| error.within("on"))?,
    }
    let assesses = sections
        .actors
        .actors
        .iter()
        .flat_map(|kind| &kind.offices)
        .any(|office| office.assesses);
    if !assesses {
        return Err(FieldError::new(
            "",
            "no office assesses, so no one makes the surveys",
        ));
    }
    Ok(())
}

fn check_scale(scale: &Scale, at: usize, scales: &[Scale]) -> Result<(), FieldError> {
    check_in_order(
        at,
        scales.len(),
        scale.settlement_kinds.is_empty(),
        scales[..at]
            .iter()
            .any(|earlier| covers(&earlier.settlement_kinds, &scale.settlement_kinds)),
        "a",
        "scale",
    )?;
    check_unique(&scale.settlement_kinds, "settlement_kinds")?;
    if scale.bands.is_empty() {
        return Err(FieldError::new("bands", "it gives no band"));
    }
    for (at, band) in scale.bands.iter().enumerate() {
        let field = format!("bands[{at}]");
        if scale.bands[..at]
            .iter()
            .any(|earlier| earlier.id == band.id)
        {
            return Err(FieldError::new(
                format!("{field}.id"),
                format!("`{}` is given twice", band.id),
            ));
        }
        let least = band.at_least.get();
        match at
            .checked_sub(1)
            .map(|before| scale.bands[before].at_least.get())
        {
            None if least != 0 => {
                return Err(FieldError::new(
                    format!("{field}.at_least"),
                    "the first band is at 0, so that it holds those with no assessed property",
                ));
            }
            Some(before) if least <= before => {
                return Err(FieldError::new(
                    format!("{field}.at_least"),
                    format!("a band is higher than the one before, at {before}"),
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

impl PriceRule {
    /// Checks the price rule.
    pub(super) fn check(&self) -> Result<(), FieldError> {
        match self {
            Self::Area { rates } => {
                if rates.is_empty() {
                    return Err(FieldError::new("rates", "it gives no rate"));
                }
                for (at, rate) in rates.iter().enumerate() {
                    check_area_rate(rate, at, rates)
                        .map_err(|error| error.within(&format!("rates[{at}]")))?;
                }
                Ok(())
            }
            Self::Purchase { years } => {
                at_least_one(years, "a number of years").map_err(|error| error.within("years"))
            }
        }
    }
}

fn check_area_rate(rate: &AreaRate, at: usize, rates: &[AreaRate]) -> Result<(), FieldError> {
    check_in_order(
        at,
        rates.len(),
        rate.is_unconditional(),
        rates[..at].iter().any(|earlier| {
            covers(&earlier.objects, &rate.objects)
                && (earlier.state.is_none() || earlier.state == rate.state)
                && covers(&earlier.settlement_kinds, &rate.settlement_kinds)
        }),
        "a",
        "rate",
    )?;
    for (index, object) in rate.objects.iter().enumerate() {
        let field = format!("objects[{index}]");
        if rate.objects[..index].contains(object) {
            return Err(FieldError::new(field, "the kind of object is given twice"));
        }
        if !object.has_area() {
            return Err(FieldError::new(
                field,
                format!(
                    "objects of the kind `{}` have no area to price",
                    object.name()
                ),
            ));
        }
    }
    check_unique(&rate.settlement_kinds, "settlement_kinds")?;
    positive_money(&rate.money, "a sum").map_err(|error| error.within("money"))
}

#[cfg(test)]
mod tests;
