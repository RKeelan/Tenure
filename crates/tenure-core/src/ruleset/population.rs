//! Vital rates (M60), diseases (M61) and movement (M62).

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::FieldError;
use super::goods::at_least_one;
use super::mechanisms::{Declarations, Mechanisms};
use super::number::Number;
use super::society::Sex;
use super::switch::{OutbreakPlace, Switches, TriggerCondition, at_most};
use crate::document::Id;

pub mod disease;
pub mod movement;
use disease::{Disease, MeasureAction, Occurrence};
use movement::Movement;

#[cfg(test)]
mod tests;

/// Population schedules.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PopulationSection {
    /// Births, marriages, deaths and household formation (M60).
    pub vital_rates: VitalRates,
    /// The named causes of sickness and death (M61).
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub diseases: Declarations<Disease>,
    /// Rules for persons and households moving between places (M62).
    #[serde(default, skip_serializing_if = "Movement::is_empty")]
    pub movement: Movement,
}

/// Vital rates for people in town and in rural units.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VitalRates {
    /// The ruleset's own life table, in ascending age bands starting at birth.
    pub mortality: Vec<MortalityBand>,
    /// Factors applied to baseline mortality.
    #[serde(default, skip_serializing_if = "MortalityFactors::is_empty")]
    pub mortality_factors: MortalityFactors,
    /// Maternal deaths per thousand births.
    pub childbirth: Number<u32>,
    /// Care that reduces deaths from particular causes. Absent, no reduction.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub care: Vec<Care>,
    /// Birth rates for married women and their modifiers.
    pub fertility: Fertility,
    /// The first marriage schedule.
    pub marriage: Marriage,
    /// Where a couple lives on marrying.
    pub household_formation: HouseholdFormation,
}

/// Values for both sexes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BySex {
    /// The value for females.
    pub female: Number<u32>,
    /// The value for males.
    pub male: Number<u32>,
}

/// Annual probabilities of death, in thousandths.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MortalityBand {
    /// First age in this band, in completed years. The band ends at the next band's first age.
    pub age: Number<u32>,
    /// Annual probabilities by sex.
    pub deaths: BySex,
}

/// Mortality multipliers, in thousandths. Where a factor has no matching entry, it is 1000.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MortalityFactors {
    /// Factors by month and weather region.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub months: Vec<MonthFactor>,
    /// Factors based on recorded hunger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hunger: Option<ShortfallFactors>,
    /// Factors based on recorded cold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cold: Option<ShortfallFactors>,
    /// Factors based on ground fields sampled at a household's dwelling or water.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<FieldFactors>,
    /// Factors for statuses a person holds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<StatusFactor>,
    /// Residual factors by kind of settlement.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlement_kinds: Vec<SettlementFactor>,
}

impl MortalityFactors {
    fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

/// A cell of the monthly mortality schedule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MonthFactor {
    /// Weather region of harvest variation (M15). Absent, the factor applies in every region.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<Id>,
    /// Solar month, from 1 to 12.
    pub month: Number<u32>,
    /// Mortality multiplier in thousandths.
    pub factor: Number<u32>,
}

/// Factors on the sum of one of the shortfalls of household consumption (M29).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShortfallFactors {
    /// Trailing window in days, at least one.
    pub days: Number<u32>,
    /// Bands in thousandths of an adult-equivalent day.
    pub bands: Vec<FactorBand>,
}

/// A value that applies from its threshold up to the next threshold, if any.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FactorBand {
    /// Lower threshold, inclusive.
    pub at_least: Number<u32>,
    /// The value in the enclosing table's units.
    pub factor: Number<u32>,
}

/// A table read at one location from a ground field (M57).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FieldFactors {
    /// The ground field.
    pub field: Id,
    /// Where to sample the field.
    pub at: FieldLocation,
    /// Bands in the ground field's units.
    pub bands: Vec<FactorBand>,
}

/// A household location at which mortality reads a ground field.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum FieldLocation {
    /// The dwelling.
    Dwelling,
    /// The facility from which the household draws water.
    Water,
}

/// A multiplier for a status (M25).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StatusFactor {
    /// The status.
    pub status: Id,
    /// Multiplier in thousandths.
    pub factor: Number<u32>,
}

/// A residual mortality multiplier for one kind of settlement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettlementFactor {
    /// The kind of settlement.
    pub settlement_kind: Id,
    /// Mortality multiplier in thousandths.
    pub factor: Number<u32>,
}

/// A reduction in deaths when a household obtains a flow good (M10).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Care {
    /// The flow good providing care.
    pub good: Id,
    /// Which deaths the care reduces.
    pub cause: DeathCause,
    /// The share of those deaths averted, in thousandths.
    pub reduction: Number<u32>,
}

/// A cause of death targeted by care.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DeathCause {
    /// Deaths under the life table and its multipliers.
    Baseline {},
    /// Maternal deaths in childbirth.
    Childbirth {},
    /// Deaths from a disease (M61).
    Disease {
        /// The declared disease.
        disease: Id,
    },
}

/// Birth rates, status multipliers and limits on children.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fertility {
    /// Annual birth probabilities for married women, by ascending age.
    pub bands: Vec<FertilityBand>,
    /// Multipliers for statuses a woman holds. Absent, all factors are 1000.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<StatusFactor>,
    /// Limits below particular rungs, at most one per class.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub limits: Vec<FertilityLimit>,
}

/// The annual probability of a birth from this age up to the next band's age.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FertilityBand {
    /// First age in this band, in completed years.
    pub age: Number<u32>,
    /// Birth probability in thousandths.
    pub births: Number<u32>,
}

/// A limit on the children a household raises below a rung of its ladder (M28).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FertilityLimit {
    /// The household's class.
    pub class: Id,
    /// The threshold rung, in every ladder used by the class.
    pub rung: Id,
    /// Maximum weighted number of children below the rung.
    pub children: Number<u32>,
    /// Contribution of a child of each sex to the limit, in thousandths of a child.
    pub weights: BySex,
}

/// Ages of first marriage and conditions for marrying.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Marriage {
    /// Default mean age at first marriage in years.
    pub age: BySex,
    /// Mean ages for particular classes, weather regions or both.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ages: Vec<MarriageAge>,
    /// Shares who never marry, by class and heirship. Absent, zero for that class.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub never: Vec<NeverMarry>,
    /// Service required before first marriage for those who leave home for it under M32.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub service: Vec<MarriageService>,
}

/// A first marriage age override for a class, weather region or both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarriageAge {
    /// Household class. Absent, the age applies to every class.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<Id>,
    /// Weather region of harvest variation (M15). Absent, the age applies in every region.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<Id>,
    /// Mean ages in years.
    pub age: BySex,
}

/// The shares of heirs and other people of a class who never marry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NeverMarry {
    /// Household class.
    pub class: Id,
    /// Share among heirs, in thousandths.
    pub heir: Number<u32>,
    /// Share among people who are not heirs, in thousandths.
    pub other: Number<u32>,
}

/// A prerequisite for marriage for a person in service.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarriageService {
    /// Class of the household the person left.
    pub class: Id,
    /// Sex of the person.
    pub sex: Sex,
    /// Years of service required, at least one.
    pub years: Number<u32>,
}

/// Where a couple lives on marrying, with heirship and property division governed by M41.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum HouseholdFormation {
    /// The couple founds a household of its own.
    NewHousehold,
    /// The couple joins the husband's parents until the property is divided.
    UntilDivision,
    /// The couple joins the husband's parents only if he is an heir.
    HeirOnly,
}

impl PopulationSection {
    pub(super) fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        self.vital_rates
            .validate(sections, self)
            .map_err(|error| error.within("vital_rates"))?;
        for disease in &self.diseases {
            disease
                .validate(sections)
                .map_err(|error| error.within(&format!("diseases[{}]", disease.id)))?;
            if let Occurrence::Epidemic {
                entry, measures, ..
            } = &disease.occurrence
            {
                for (index, measure) in measures.iter().enumerate() {
                    let field = format!(
                        "diseases[{}].occurrence.measures[{index}].action",
                        disease.id
                    );
                    match measure.action {
                        MeasureAction::Flight { .. } => {
                            movement::require(&self.movement.flight, &field, "flight")?
                        }
                        MeasureAction::SendHousehold { .. } => {
                            movement::require(&self.movement.attached, &field, "attached")?
                        }
                        _ => {}
                    }
                }
                for (index, risk) in entry.refugees.iter().enumerate() {
                    if !self
                        .movement
                        .refugees
                        .as_ref()
                        .is_some_and(|rule| rule.distributions.contains(&risk.distribution))
                    {
                        return Err(FieldError::new(
                            format!(
                                "diseases[{}].occurrence.entry.refugees[{index}].distribution",
                                disease.id
                            ),
                            format!(
                                "movement.refugees does not name distribution `{}`",
                                risk.distribution
                            ),
                        ));
                    }
                }
            }
        }
        self.movement
            .validate(sections)
            .map_err(|error| error.within("movement"))
    }

    pub(super) fn resolve_time(&self, switches: &Switches) -> Result<(), FieldError> {
        for switch in switches {
            for trigger in &switch.triggers {
                if let TriggerCondition::Outbreak { disease, at } = &trigger.condition {
                    let field =
                        format!("switches[{}].triggers[{}].condition", switch.id, trigger.id);
                    let declared = self.check_disease(disease, &format!("{field}.disease"))?;
                    let Occurrence::Epidemic { entry, .. } = &declared.occurrence else {
                        return Err(FieldError::new(
                            format!("{field}.disease"),
                            format!("`{disease}` is not an epidemic disease"),
                        ));
                    };
                    if matches!(at, OutbreakPlace::BehindGateway) && entry.gateways.is_empty() {
                        return Err(FieldError::new(
                            format!("{field}.at"),
                            format!("`{disease}` has no gateway entries"),
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    fn check_disease(&self, id: &Id, field: &str) -> Result<&Disease, FieldError> {
        self.diseases
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no disease `{id}`")))
    }
}

impl VitalRates {
    fn validate(
        &self,
        sections: &Mechanisms,
        population: &PopulationSection,
    ) -> Result<(), FieldError> {
        increasing(&self.mortality, "mortality", "age", |band| band.age.get())?;
        if self.mortality[0].age.get() != 0 {
            return Err(FieldError::new(
                "mortality[0].age",
                "the life table starts at age 0",
            ));
        }
        for (at, band) in self.mortality.iter().enumerate() {
            band.deaths
                .check_shares(&format!("mortality[{at}].deaths"))?;
        }
        self.mortality_factors
            .validate(sections)
            .map_err(|error| error.within("mortality_factors"))?;
        share(&self.childbirth, "childbirth")?;
        distinct(&self.care, "care", |care| (&care.good, &care.cause))?;
        for (at, care) in self.care.iter().enumerate() {
            let field = format!("care[{at}]");
            let good = format!("{field}.good");
            if !sections.goods.good(&care.good, &good)?.is_flow() {
                return Err(FieldError::new(good, "care requires a flow good"));
            }
            share(&care.reduction, &format!("{field}.reduction"))?;
            if let DeathCause::Disease { disease } = &care.cause {
                population.check_disease(disease, &format!("{field}.cause.disease"))?;
            }
        }
        self.fertility
            .validate(sections)
            .map_err(|error| error.within("fertility"))?;
        self.marriage
            .validate(sections)
            .map_err(|error| error.within("marriage"))?;
        if sections.holdings.succession.is_empty() {
            if self.household_formation != HouseholdFormation::NewHousehold {
                return Err(FieldError::new(
                    "household_formation",
                    "this arrangement requires rules of succession",
                ));
            }
            if self
                .marriage
                .never
                .iter()
                .any(|row| row.heir.get() != row.other.get())
            {
                return Err(FieldError::new(
                    "marriage.never",
                    "distinguishing heirs requires rules of succession",
                ));
            }
        }
        Ok(())
    }
}

impl MortalityFactors {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        distinct(&self.months, "months", |row| (&row.region, row.month.get()))?;
        for (at, row) in self.months.iter().enumerate() {
            if let Some(id) = &row.region {
                region(sections, id, &format!("months[{at}].region"))?;
            }
            if !(1..=12).contains(&row.month.get()) {
                return Err(FieldError::new(
                    format!("months[{at}].month"),
                    "a solar month is from 1 to 12",
                ));
            }
        }
        for (name, factors) in [("hunger", &self.hunger), ("cold", &self.cold)] {
            if let Some(factors) = factors {
                at_least_one(&factors.days, "a trailing window")
                    .map_err(|error| error.within(&format!("{name}.days")))?;
                check_bands(&factors.bands, &format!("{name}.bands"))?;
            }
        }
        distinct(&self.fields, "fields", |row| (&row.field, row.at))?;
        for (at, row) in self.fields.iter().enumerate() {
            if sections
                .settlements
                .fields
                .get(row.field.as_str())
                .is_none()
            {
                return Err(FieldError::new(
                    format!("fields[{at}].field"),
                    format!("there is no ground field `{}`", row.field),
                ));
            }
            check_bands(&row.bands, &format!("fields[{at}].bands"))?;
        }
        check_statuses(&self.statuses, sections)?;
        distinct(&self.settlement_kinds, "settlement_kinds", |row| {
            &row.settlement_kind
        })?;
        for (at, row) in self.settlement_kinds.iter().enumerate() {
            if sections
                .settlements
                .settlement_kinds
                .get(row.settlement_kind.as_str())
                .is_none()
            {
                return Err(FieldError::new(
                    format!("settlement_kinds[{at}].settlement_kind"),
                    format!("there is no kind of settlement `{}`", row.settlement_kind),
                ));
            }
        }
        Ok(())
    }
}

impl Fertility {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        increasing(&self.bands, "bands", "age", |band| band.age.get())?;
        for (at, band) in self.bands.iter().enumerate() {
            share(&band.births, &format!("bands[{at}].births"))?;
        }
        if self.bands.last().is_some_and(|band| band.births.get() != 0) {
            return Err(FieldError::new(
                "bands",
                "the last band must have zero births",
            ));
        }
        check_statuses(&self.statuses, sections)?;
        distinct(&self.limits, "limits", |row| &row.class)?;
        for (at, row) in self.limits.iter().enumerate() {
            let class = sections
                .society
                .class(&row.class, &format!("limits[{at}].class"))?;
            let class_ladder = class.ladder.as_ref().filter(|_| class.needs_class_ladder());
            let mut ladders = class
                .grades
                .iter()
                .filter_map(|grade| grade.ladder.as_ref())
                .chain(class_ladder);
            if ladders.any(|ladder| ladder.rungs.get(row.rung.as_str()).is_none()) {
                return Err(FieldError::new(
                    format!("limits[{at}].rung"),
                    format!(
                        "not every ladder of class `{}` has rung `{}`",
                        row.class, row.rung
                    ),
                ));
            }
        }
        Ok(())
    }
}

impl Marriage {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        self.age.check_ages("age")?;
        distinct(&self.ages, "ages", |row| (&row.class, &row.region))?;
        for (at, row) in self.ages.iter().enumerate() {
            if row.class.is_none() && row.region.is_none() {
                return Err(FieldError::new(
                    format!("ages[{at}]"),
                    "a class or weather region is required",
                ));
            }
            if let Some(class) = &row.class {
                sections
                    .society
                    .class(class, &format!("ages[{at}].class"))?;
            }
            if let Some(id) = &row.region {
                region(sections, id, &format!("ages[{at}].region"))?;
            }
            row.age.check_ages(&format!("ages[{at}].age"))?;
        }
        distinct(&self.never, "never", |row| &row.class)?;
        for (at, row) in self.never.iter().enumerate() {
            sections
                .society
                .class(&row.class, &format!("never[{at}].class"))?;
            share(&row.heir, &format!("never[{at}].heir"))?;
            share(&row.other, &format!("never[{at}].other"))?;
        }
        distinct(&self.service, "service", |row| {
            (&row.class, row.sex == Sex::Female)
        })?;
        for (at, row) in self.service.iter().enumerate() {
            let field = format!("service[{at}]");
            sections
                .society
                .class(&row.class, &format!("{field}.class"))?;
            at_least_one(&row.years, "years in service")
                .map_err(|error| error.within(&format!("{field}.years")))?;
            if !sections.work.labour_budget.as_ref().is_some_and(|budget| {
                budget.leaving_home.iter().any(|entry| {
                    entry.class == row.class && entry.sex.is_none_or(|sex| sex == row.sex)
                })
            }) {
                return Err(FieldError::new(
                    field,
                    "there is no matching leaving-home rule in the labour budget",
                ));
            }
        }
        Ok(())
    }
}

impl BySex {
    fn check_shares(&self, field: &str) -> Result<(), FieldError> {
        share(&self.female, &format!("{field}.female"))?;
        share(&self.male, &format!("{field}.male"))
    }

    fn check_ages(&self, field: &str) -> Result<(), FieldError> {
        for (sex, age) in [("female", &self.female), ("male", &self.male)] {
            at_least_one(age, "an age").map_err(|error| error.within(&format!("{field}.{sex}")))?;
        }
        Ok(())
    }
}

fn share(value: &Number<u32>, field: &str) -> Result<(), FieldError> {
    at_most(value, 1000, "a share").map_err(|error| error.within(field))
}

fn region(sections: &Mechanisms, id: &Id, field: &str) -> Result<(), FieldError> {
    if sections
        .production
        .harvest_variation
        .as_ref()
        .and_then(|rule| rule.regions.get(id.as_str()))
        .is_none()
    {
        return Err(FieldError::new(
            field,
            format!("there is no weather region `{id}`"),
        ));
    }
    Ok(())
}

fn check_statuses(rows: &[StatusFactor], sections: &Mechanisms) -> Result<(), FieldError> {
    distinct(rows, "statuses", |row| &row.status)?;
    for (at, row) in rows.iter().enumerate() {
        sections
            .society
            .status(&row.status, &format!("statuses[{at}].status"))?;
    }
    Ok(())
}

fn check_bands(bands: &[FactorBand], field: &str) -> Result<(), FieldError> {
    increasing(bands, field, "at_least", |band| band.at_least.get())
}

fn increasing<T>(
    rows: &[T],
    field: &str,
    column: &str,
    value: impl Fn(&T) -> u32,
) -> Result<(), FieldError> {
    if rows.is_empty() {
        return Err(FieldError::new(field, "at least one band is required"));
    }
    for (at, pair) in rows.windows(2).enumerate() {
        if value(&pair[0]) >= value(&pair[1]) {
            return Err(FieldError::new(
                format!("{field}[{}].{column}", at + 1),
                "band thresholds must increase",
            ));
        }
    }
    Ok(())
}

fn distinct<'a, T: 'a, K: Ord>(
    rows: &'a [T],
    field: &str,
    key: impl Fn(&'a T) -> K,
) -> Result<(), FieldError> {
    let mut seen = BTreeSet::new();
    for (at, row) in rows.iter().enumerate() {
        if !seen.insert(key(row)) {
            return Err(FieldError::new(
                format!("{field}[{at}]"),
                "this selector is already given",
            ));
        }
    }
    Ok(())
}
