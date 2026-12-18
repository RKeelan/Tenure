//! Diseases and outbreak measures (M61).

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{FactorBand, FieldLocation, check_bands, distinct, increasing, share};
use crate::document::Id;
use crate::fixed::Money;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::{Date, check_unique};
use crate::ruleset::goods::at_least_one;
use crate::ruleset::mechanisms::{Declared, Mechanisms};
use crate::ruleset::number::Number;
use crate::ruleset::production::{Crop, ProductionSection};
use crate::ruleset::switch::{SwitchCondition, TriggerCondition, TriggerEnd, at_most};

#[cfg(test)]
mod tests;

/// A named cause of sickness and death.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Disease {
    /// The disease identifier.
    pub id: Id,
    /// How the disease occurs.
    pub occurrence: Occurrence,
}

impl Declared for Disease {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The circumstances that give rise to disease.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Occurrence {
    /// A hazard read from the local environment.
    Endemic {
        /// Seasonal hazards, at least one, with each season given once.
        seasons: Vec<EndemicSeason>,
        /// Share of the sick who die, in thousandths.
        case_fatality: Number<u32>,
    },
    /// A hazard that rises with the share of a good in consumption.
    DietLinked {
        /// The consumed good.
        good: Id,
        /// Yearly chance of falling sick in millionths at full consumption share.
        hazard: Number<u32>,
        /// Share of the sick who die, in thousandths.
        case_fatality: Number<u32>,
        /// An optional modifier based on the crop's harvest.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        harvest: Option<HarvestRisk>,
    },
    /// A disease with separate outbreaks.
    Epidemic {
        /// How an outbreak starts.
        entry: Entry,
        /// How an outbreak runs.
        course: Box<Course>,
        /// When care becomes effective. Absent, care is effective immediately.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        care_after: Option<DelayedCare>,
        /// A share of the sick sent to an institutional household.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        removal: Option<Removal>,
        /// Measures that operate during the outbreak.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        measures: Vec<Measure>,
    },
}

/// The hazard during one season.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EndemicSeason {
    /// The calendar mark whose days make up the season.
    pub season: Id,
    /// How to read the hazard.
    pub exposure: Exposure,
}

/// A yearly chance of falling sick in millionths, read at the affected household.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Exposure {
    /// A hazard read in ascending bands of a ground field.
    Field {
        /// The ground field.
        field: Id,
        /// Where to sample it.
        at: FieldLocation,
        /// Thresholds in field units and hazards in millionths, zero below the first band.
        bands: Vec<FactorBand>,
    },
    /// A hazard for households drawing water of a particular source kind.
    Water {
        /// The kind of water source.
        source: Id,
        /// The hazard in millionths.
        hazard: Number<u32>,
    },
}

/// A diet-linked hazard's dependence on a crop's harvest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HarvestRisk {
    /// The crop that supplies the consumed good.
    pub crop: Id,
    /// How the harvest changes the hazard.
    pub by: HarvestRiskKind,
}

/// The harvest signal used to scale a hazard.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum HarvestRiskKind {
    /// Multiply the hazard by the crop's harvest factor.
    Factor {},
    /// Multiply the hazard when a weather event marks the harvest.
    Weather {
        /// The weather event.
        event: Id,
        /// Hazard multiplier in thousandths.
        factor: Number<u32>,
    },
}

/// Ways an epidemic can start in the settlement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The chance of an outbreak in a year, in thousandths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yearly_chance: Option<Number<u32>>,
    /// Entry from outside through gateways.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gateways: Vec<GatewayEntry>,
    /// Multipliers on the yearly chance while refugees gather at particular distributions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refugees: Vec<RefugeeRisk>,
}

/// Exposure to one outside outbreak through one kind of gateway.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GatewayEntry {
    /// The kind of gateway where arrivals can start an outbreak.
    pub gateway: Id,
    /// The outside market from which the arrivals come.
    pub outside_market: Id,
    /// Chance in thousandths per arriving person during an outside outbreak.
    pub person_chance: Number<u32>,
    /// Chance in thousandths per arriving tonne of goods during an outside outbreak.
    pub goods_chance: Number<u32>,
    /// When outbreaks start at the outside market.
    pub outbreaks: OutsideOutbreaks,
}

/// Timing of outbreaks outside the settlement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum OutsideOutbreaks {
    /// Outbreaks dated by the scenario.
    Scenario {
        /// Scenario dates for this origin. Absent, the scenario supplies the dates.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        dates: Vec<Date>,
    },
    /// Outbreaks recurring at a mean interval.
    Interval {
        /// Mean years between outbreaks, at least one.
        years: Number<u32>,
    },
}

/// A local gathering that raises the chance of an outbreak.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RefugeeRisk {
    /// The distribution where refugees gather.
    pub distribution: Id,
    /// Multiplier in thousandths, at least 1000.
    pub factor: Number<u32>,
}

/// The course of an epidemic through the settlement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Course {
    /// Length in months, at least one.
    pub months: Number<u32>,
    /// The mark whose days are the season of peak sickness.
    pub peak: Id,
    /// The shares who fall sick and die, by ascending age band starting at birth.
    pub ages: Vec<AttackBand>,
    /// Multipliers on the shares, read by ascending threshold in the crowding field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crowding: Option<Crowding>,
    /// Multipliers on the shares by kind of settlement.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlement_kinds: Vec<super::SettlementFactor>,
    /// Whether people alive here at the last outbreak are spared.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub immunity: bool,
}

/// Shares of people affected in one age band, in thousandths.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AttackBand {
    /// First age in completed years, up to the next band's first age.
    pub age: Number<u32>,
    /// Share of people who fall sick.
    pub sick: Number<u32>,
    /// Share of people who die.
    pub deaths: Number<u32>,
}

/// Multipliers based on crowding at the dwelling.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Crowding {
    /// The ground field that measures crowding.
    pub field: Id,
    /// The multipliers, in thousandths, from each threshold up to the next.
    pub bands: Vec<FactorBand>,
}

/// Care becomes effective once an overlord's officers have been present long enough.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DelayedCare {
    /// The overlord's kind of actor.
    pub overlord: Id,
    /// The officers' kind of institutional household.
    pub household: Id,
    /// Days the officers must be present, at least one.
    pub days: Number<u32>,
}

/// Removal of sick people to an institution.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Removal {
    /// The receiving kind of institutional household.
    pub household: Id,
    /// Share of sick people removed, in thousandths.
    pub share: Number<u32>,
}

/// A switched response to an outbreak.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    /// The switch and its values under which the measure operates.
    pub when: SwitchCondition,
    /// The response taken.
    pub action: MeasureAction,
    /// Optional multipliers on entry, sickness or length, in thousandths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<MeasureEffect>,
    /// The fund that bears the cost and any rent.
    pub payer: MeasurePayer,
}

/// A measure's effect relative to the unmodified outbreak.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MeasureEffect {
    /// Multiplier on chance of entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<Number<u32>>,
    /// Multiplier on the shares falling sick and dying.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sickness: Option<Number<u32>>,
    /// Multiplier on length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<Number<u32>>,
}

/// The source of payment for an outbreak measure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MeasurePayer {
    /// The kind of actor bearing the cost.
    pub actor_kind: Id,
    /// Its fund that pays for the measure.
    pub fund: Id,
    /// A fixed charge in the money of account, absent if none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<Number<Money>>,
}

/// The response enacted by a measure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum MeasureAction {
    /// Close a gateway to arrivals of persons and goods from an outside market.
    CloseGateway {
        /// The kind of gateway.
        gateway: Id,
        /// The affected origin.
        outside_market: Id,
    },
    /// Delay arrivals of persons and goods from an outside market.
    DelayGateway {
        /// The kind of gateway.
        gateway: Id,
        /// The affected origin.
        outside_market: Id,
        /// Delay in days, at least one.
        days: Number<u32>,
    },
    /// Seal the settlement and suspend its markets.
    SealSettlement {},
    /// Take a building to house the sick.
    TakeBuilding {
        /// The kind of building to take.
        building_type: Id,
        /// The term in days, at least one.
        days: Number<u32>,
        /// Rent paid to its holder for the term, absent if none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rent: Option<Number<Money>>,
    },
    /// Stop movement between districts.
    StopDistrictMovement {},
    /// A share of households of named classes flee.
    Flight {
        /// The classes that flee, each given once.
        classes: Vec<Id>,
        /// Share of those households that flee, in thousandths.
        share: Number<u32>,
        /// Term of flight in days, at least one.
        days: Number<u32>,
    },
    /// An overlord sends officers or troops to shorten the outbreak.
    SendHousehold {
        /// The overlord's kind of actor.
        overlord: Id,
        /// The kind of institutional household that arrives.
        household: Id,
        /// Travel time in days.
        travel_days: Number<u32>,
        /// Share of the remaining outbreak length removed on arrival, in thousandths.
        shortening: Number<u32>,
    },
}

impl Disease {
    pub(super) fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        self.occurrence
            .validate(&self.id, sections)
            .map_err(|error| error.within("occurrence"))
    }
}

impl Occurrence {
    fn validate(&self, id: &Id, sections: &Mechanisms) -> Result<(), FieldError> {
        match self {
            Self::Endemic {
                seasons,
                case_fatality,
            } => {
                if seasons.is_empty() {
                    return Err(FieldError::new(
                        "seasons",
                        "at least one season is required",
                    ));
                }
                distinct(seasons, "seasons", |row| &row.season)?;
                for (index, row) in seasons.iter().enumerate() {
                    row.validate(sections)
                        .map_err(|error| error.within(&format!("seasons[{index}]")))?;
                }
                share(case_fatality, "case_fatality")?;
            }
            Self::DietLinked {
                good,
                hazard,
                case_fatality,
                harvest,
            } => {
                sections.goods.good(good, "good")?;
                yearly_hazard(hazard, "hazard")?;
                share(case_fatality, "case_fatality")?;
                if let Some(harvest) = harvest {
                    harvest
                        .validate(good, sections)
                        .map_err(|error| error.within("harvest"))?;
                }
            }
            Self::Epidemic {
                entry,
                course,
                care_after,
                removal,
                measures,
            } => {
                entry
                    .validate(sections)
                    .map_err(|error| error.within("entry"))?;
                course
                    .validate(sections)
                    .map_err(|error| error.within("course"))?;
                if let Some(care) = care_after {
                    if !sections.population.vital_rates.care.iter().any(|row| {
                        matches!(&row.cause, super::DeathCause::Disease { disease } if disease == id)
                    }) {
                        return Err(FieldError::new("care_after", "no vital-rates care names this disease"));
                    }
                    sections
                        .actors
                        .actor_kind(&care.overlord, "care_after.overlord")?;
                    institution(sections, &care.household, "care_after.household")?;
                    positive(&care.days, "care_after.days")?;
                }
                if let Some(removal) = removal {
                    institution(sections, &removal.household, "removal.household")?;
                    share(&removal.share, "removal.share")?;
                }
                for (index, measure) in measures.iter().enumerate() {
                    measure
                        .validate(id, sections)
                        .map_err(|error| error.within(&format!("measures[{index}]")))?;
                }
            }
        }
        Ok(())
    }
}

impl EndemicSeason {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        season(sections, &self.season, "season")?;
        match &self.exposure {
            Exposure::Field { field, bands, .. } => {
                ground_field(sections, field, "exposure.field")?;
                check_bands(bands, "exposure.bands")?;
                for (index, band) in bands.iter().enumerate() {
                    yearly_hazard(&band.factor, &format!("exposure.bands[{index}].factor"))?;
                }
            }
            Exposure::Water { source, hazard } => {
                sections
                    .settlements
                    .water_kind(source, "source", "exposure.source")?;
                yearly_hazard(hazard, "exposure.hazard")?;
            }
        }
        Ok(())
    }
}

fn yearly_hazard(value: &Number<u32>, field: &str) -> Result<(), FieldError> {
    at_most(value, 1_000_000, "a yearly hazard").map_err(|error| error.within(field))
}

impl HarvestRisk {
    fn validate(&self, good: &Id, sections: &Mechanisms) -> Result<(), FieldError> {
        let crop = sections.production.crop(&self.crop, "crop")?;
        if !crop_supplies_good(crop, good, &sections.production) {
            return Err(FieldError::new(
                "crop",
                format!(
                    "the crop neither yields `{good}` nor supplies it through a chain of recipes"
                ),
            ));
        }
        let variation = sections
            .production
            .harvest_variation
            .as_ref()
            .ok_or_else(|| FieldError::new("crop", "the disease requires harvest variation"))?;
        if variation.groups.get(crop.group.as_str()).is_none() {
            return Err(FieldError::new("crop", "the crop has no harvest factor"));
        }
        if let HarvestRiskKind::Weather { event, .. } = &self.by {
            let weather = variation.events.get(event.as_str()).ok_or_else(|| {
                FieldError::new("by.event", format!("there is no weather event `{event}`"))
            })?;
            if (!weather.groups.is_empty() && !weather.groups.contains(&crop.group))
                || (!weather.land_kinds.is_empty() && !weather.land_kinds.contains(&crop.land_kind))
            {
                return Err(FieldError::new(
                    "by.event",
                    "the event cannot mark this crop",
                ));
            }
        }
        Ok(())
    }
}

fn crop_supplies_good(crop: &Crop, good: &Id, production: &ProductionSection) -> bool {
    let mut pending: Vec<_> = crop.outputs.iter().map(|output| &output.good).collect();
    let mut seen = BTreeSet::new();
    while let Some(input) = pending.pop() {
        if input == good {
            return true;
        }
        if seen.insert(input) {
            for recipe in &production.recipes {
                if recipe.inputs.iter().any(|amount| &amount.good == input) {
                    pending.extend(recipe.outputs.iter().map(|output| &output.good));
                }
            }
        }
    }
    false
}

impl Entry {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        if let Some(chance) = &self.yearly_chance {
            share(chance, "yearly_chance")?;
        } else {
            if self.gateways.is_empty() {
                return Err(FieldError::new("gateways", "an epidemic needs a way in"));
            }
            if !self.refugees.is_empty() {
                return Err(FieldError::new(
                    "refugees",
                    "there is no yearly chance to multiply",
                ));
            }
        }
        distinct(&self.gateways, "gateways", |row| {
            (&row.gateway, &row.outside_market)
        })?;
        for (index, row) in self.gateways.iter().enumerate() {
            row.validate(sections)
                .map_err(|error| error.within(&format!("gateways[{index}]")))?;
        }
        distinct(&self.refugees, "refugees", |row| &row.distribution)?;
        for (index, row) in self.refugees.iter().enumerate() {
            let id = &row.distribution;
            if sections.levies.distributions.get(id.as_str()).is_none() {
                return Err(FieldError::new(
                    format!("refugees[{index}].distribution"),
                    format!("there is no distribution `{id}`"),
                ));
            }
            if row.factor.get() < 1000 {
                return Err(FieldError::new(
                    format!("refugees[{index}].factor"),
                    "a refugee gathering cannot reduce the chance",
                ));
            }
        }
        Ok(())
    }
}

impl GatewayEntry {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        gateway(sections, &self.gateway, &self.outside_market)?;
        share(&self.person_chance, "person_chance")?;
        share(&self.goods_chance, "goods_chance")?;
        match &self.outbreaks {
            OutsideOutbreaks::Interval { years } => positive(years, "outbreaks.years")?,
            OutsideOutbreaks::Scenario { dates } => {
                for (index, date) in dates.iter().enumerate() {
                    sections
                        .time
                        .calendar
                        .check_dated_day(date)
                        .map_err(|error| error.within(&format!("outbreaks.dates[{index}]")))?;
                }
            }
        }
        Ok(())
    }
}

impl Course {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        positive(&self.months, "months")?;
        season(sections, &self.peak, "peak")?;
        increasing(&self.ages, "ages", "age", |row| row.age.get())?;
        if self.ages[0].age.get() != 0 {
            return Err(FieldError::new("ages[0].age", "age bands start at age 0"));
        }
        for (index, row) in self.ages.iter().enumerate() {
            share(&row.sick, &format!("ages[{index}].sick"))?;
            if row.deaths.get() > row.sick.get() {
                return Err(FieldError::new(
                    format!("ages[{index}].deaths"),
                    "the share who die cannot exceed the share who fall sick",
                ));
            }
        }
        if let Some(crowding) = &self.crowding {
            ground_field(sections, &crowding.field, "crowding.field")?;
            check_bands(&crowding.bands, "crowding.bands")?;
        }
        distinct(&self.settlement_kinds, "settlement_kinds", |row| {
            &row.settlement_kind
        })?;
        for (index, row) in self.settlement_kinds.iter().enumerate() {
            let id = &row.settlement_kind;
            if sections
                .settlements
                .settlement_kinds
                .get(id.as_str())
                .is_none()
            {
                return Err(FieldError::new(
                    format!("settlement_kinds[{index}].settlement_kind"),
                    format!("there is no kind of settlement `{id}`"),
                ));
            }
        }
        Ok(())
    }
}

impl Measure {
    fn validate(&self, disease: &Id, sections: &Mechanisms) -> Result<(), FieldError> {
        let switches = &sections.time.switches;
        self.when
            .check(switches)
            .map_err(|error| error.within("when"))?;
        let switch = switches
            .get(self.when.switch.as_str())
            .expect("checked switch");
        for (index, value) in self.when.values.iter().enumerate() {
            if !switch.triggers.iter().any(|trigger| {
                trigger.value == *value
                    && matches!(&trigger.condition, TriggerCondition::Outbreak { disease: id, .. } if id == disease)
                    && matches!(&trigger.ends, TriggerEnd::Outbreak {})
            }) {
                return Err(FieldError::new(format!("when.values[{index}]"),
                    format!("no outbreak trigger for `{disease}` sets this value until the outbreak ends")));
            }
        }
        self.action
            .validate(sections)
            .map_err(|error| error.within("action"))?;
        sections.actors.fund(
            &self.payer.actor_kind,
            &self.payer.fund,
            "payer.actor_kind",
            "payer.fund",
        )?;
        if self
            .payer
            .amount
            .as_ref()
            .is_some_and(|amount| amount.get().0 <= 0)
        {
            return Err(FieldError::new("payer.amount", "a charge must be positive"));
        }
        if let Some(effect) = &self.effect {
            for (field, value) in [
                ("entry", &effect.entry),
                ("sickness", &effect.sickness),
                ("length", &effect.length),
            ] {
                if let Some(value) = value {
                    share(value, &format!("effect.{field}"))?;
                }
            }
        }
        Ok(())
    }
}

impl MeasureAction {
    fn validate(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        match self {
            Self::CloseGateway {
                gateway: kind,
                outside_market,
            } => gateway(sections, kind, outside_market)?,
            Self::DelayGateway {
                gateway: kind,
                outside_market,
                days,
            } => {
                gateway(sections, kind, outside_market)?;
                positive(days, "days")?;
            }
            Self::TakeBuilding {
                building_type,
                days,
                rent,
            } => {
                sections
                    .settlements
                    .building_type(building_type, "building_type")?;
                positive(days, "days")?;
                if rent.as_ref().is_some_and(|rent| rent.get().0 <= 0) {
                    return Err(FieldError::new("rent", "rent must be positive"));
                }
            }
            Self::Flight {
                classes,
                share: fleeing,
                days,
            } => {
                if classes.is_empty() {
                    return Err(FieldError::new("classes", "at least one class is required"));
                }
                check_unique(classes, "classes")?;
                for (index, class) in classes.iter().enumerate() {
                    sections
                        .society
                        .class(class, &format!("classes[{index}]"))?;
                }
                share(fleeing, "share")?;
                positive(days, "days")?;
            }
            Self::SendHousehold {
                overlord,
                household,
                shortening,
                ..
            } => {
                sections.actors.actor_kind(overlord, "overlord")?;
                institution(sections, household, "household")?;
                share(shortening, "shortening")?;
            }
            Self::SealSettlement {} | Self::StopDistrictMovement {} => {}
        }
        Ok(())
    }
}

fn gateway(sections: &Mechanisms, kind: &Id, outside_market: &Id) -> Result<(), FieldError> {
    if sections.markets.gateways.get(kind.as_str()).is_none() {
        return Err(FieldError::new(
            "gateway",
            format!("there is no kind of gateway `{kind}`"),
        ));
    }
    sections
        .markets
        .outside_market(outside_market, "outside_market")?;
    Ok(())
}

fn season(sections: &Mechanisms, id: &Id, field: &str) -> Result<(), FieldError> {
    if sections.time.calendar.marks.get(id.as_str()).is_none() {
        return Err(FieldError::new(
            field,
            format!("there is no calendar mark `{id}`"),
        ));
    }
    Ok(())
}

fn ground_field(sections: &Mechanisms, id: &Id, field: &str) -> Result<(), FieldError> {
    if sections.settlements.fields.get(id.as_str()).is_none() {
        return Err(FieldError::new(
            field,
            format!("there is no ground field `{id}`"),
        ));
    }
    Ok(())
}

fn institution(sections: &Mechanisms, id: &Id, field: &str) -> Result<(), FieldError> {
    if sections
        .work
        .institutional_households
        .get(id.as_str())
        .is_none()
    {
        return Err(FieldError::new(
            field,
            format!("there is no kind of institutional household `{id}`"),
        ));
    }
    Ok(())
}

fn positive(value: &Number<u32>, field: &str) -> Result<(), FieldError> {
    at_least_one(value, "a duration").map_err(|error| error.within(field))
}
