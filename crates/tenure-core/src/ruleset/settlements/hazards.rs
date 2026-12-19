//! Kinds of hazard (M58). Fire spreads between buildings in hourly steps. Flood and failure
//! of a work strike a tract at once.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Effect, Keeper, Part, Sections, SettlementsSection};
use crate::document::Id;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::Date;
use crate::ruleset::goods::at_least_one;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::switch::at_most;
use crate::ruleset::work::LabourUse;

/// A kind of hazard, with its start, spread, response and damage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hazard {
    /// The hazard's identifier.
    pub id: Id,
    /// Dates fixed by the scenario. Absent, none are fixed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dates: Vec<Date>,
    /// How the hazard starts and what it does.
    pub event: HazardEvent,
}

impl Declared for Hazard {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The rules for one of the three kinds of event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum HazardEvent {
    /// A building ignites and the fire can spread to adjoining buildings.
    Fire(Box<Fire>),
    /// A tract floods. The effects of works can alter its yearly chance.
    Flood {
        /// The baseline yearly chance per tract, in thousandths.
        chance: Number<u32>,
        /// What happens to the tract.
        damage: TractDamage,
    },
    /// A work reaches the failure level of its kind and the rupture strikes a tract.
    WorkFailure {
        /// The kind of work whose condition is read.
        work: Id,
        /// What happens to the tract.
        damage: TractDamage,
        /// The rule of default on the keeper's debt for crops and goods destroyed. Absent, the
        /// keeper incurs no liability.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        remedies: Option<Id>,
    },
}

/// Ignition, spread, suppression and losses in a fire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fire {
    /// The ground field measuring fire risk.
    pub field: Id,
    /// The rise in the yearly ignition chance per unit of the field, in millionths.
    pub per_field_unit: Number<u32>,
    /// The yearly ignition chance per building before adding the field, in millionths.
    pub ignition: Number<u32>,
    /// Overrides of the baseline ignition chance, first match wins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ignition_by: Vec<Ignition>,
    /// The baseline hourly chance of spread to an adjoining building, in thousandths.
    pub spread: Number<u32>,
    /// Overrides of the baseline spread chance, first match wins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spread_by: Vec<Spread>,
    /// Who turns out and how they suppress the fire. Absent, no one turns out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub response: Vec<FireResponse>,
    /// The share of occupants who die in affected buildings, in thousandths. The buildings
    /// become ruins, surviving households are displaced and stocks outside fireproof stores
    /// are lost.
    pub deaths: Number<u32>,
}

/// An ignition chance for a building type, a season or both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ignition {
    /// The building type, if the chance is limited to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub building: Option<Id>,
    /// The calendar mark, if the chance is limited to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<Id>,
    /// The yearly ignition chance per building before adding the field, in millionths.
    pub chance: Number<u32>,
}

/// An hourly spread chance that applies when all the selectors given match.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spread {
    /// The receiving building's roof material.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roof: Option<Id>,
    /// The receiving building's wall material.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wall: Option<Id>,
    /// The greatest width of the gap or street between the buildings, in decimetres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_gap: Option<Number<u32>>,
    /// The calendar mark for a season with these wind conditions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wind: Option<Id>,
    /// The hourly chance of spread, in thousandths.
    pub chance: Number<u32>,
}

/// One group turning out to fight a fire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FireResponse {
    /// Who turns out.
    pub from: Responders,
    /// The delay in hours after ignition, zero for an immediate response.
    pub delay: Number<u32>,
    /// How they suppress the fire.
    pub method: Suppression,
    /// The reduction of the hourly spread chance per responder-hour, in thousandths.
    pub reduction: Number<u32>,
}

/// Where the hours used to fight a fire come from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Responders {
    /// The posts of a fire service.
    Institution {
        /// The kind of institutional household.
        institution: Id,
    },
    /// A brigade or watch owed as a duty.
    Duty {
        /// The labour obligation that owes the hours.
        obligation: Id,
    },
    /// Householders with the equipment that a building rule requires.
    Householders {
        /// The rule that lists the equipment.
        rule: Id,
    },
}

/// The method a group uses to suppress fire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Suppression {
    /// Draw water from the remaining capacity of outlets within reach.
    Water {
        /// The reach in metres, at least 1.
        reach: Number<u32>,
    },
    /// Pull down buildings in the fire's path.
    PullDown {},
}

/// Damage to a tract. The standing crop is lost and legs through it close.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TractDamage {
    /// What happens to the land.
    pub land: LandDamage,
    /// The share of the tract's households displaced, in thousandths.
    pub displaced: Number<u32>,
}

/// What becomes of the land struck.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LandDamage {
    /// The land goes out of use temporarily.
    OutOfUse {
        /// The number of years out of use, at least 1.
        years: Number<u32>,
    },
    /// The land goes out of use permanently.
    Lost {},
    /// The land's condition recovers by its kind's flood recovery.
    Restore {},
}

pub(super) fn check_hazard(
    hazard: &Hazard,
    settlements: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    for (at, date) in hazard.dates.iter().enumerate() {
        sections
            .terms
            .calendar
            .check_dated_day(date)
            .map_err(|error| error.within(&format!("dates[{at}]")))?;
    }
    let result = match &hazard.event {
        HazardEvent::Fire(fire) => check_fire(fire, settlements, sections),
        HazardEvent::Flood { chance, damage } => at_most(chance, 1000, "a chance")
            .map_err(|error| error.within("chance"))
            .and_then(|()| check_damage(damage)),
        HazardEvent::WorkFailure {
            work,
            damage,
            remedies,
        } => check_failure(work, damage, remedies.as_ref(), settlements, sections),
    };
    result.map_err(|error| error.within("event"))
}

fn check_failure(
    work: &Id,
    damage: &TractDamage,
    remedies: Option<&Id>,
    settlements: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let work = settlements.work_with_upkeep(work, "work")?;
    if !work
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::Protection { .. } | Effect::Flooding { .. }))
    {
        return Err(FieldError::new(
            "work",
            format!("`{}` has no protection or flooding effect", work.id),
        ));
    }
    check_damage(damage)?;
    if let Some(remedies) = remedies {
        if matches!(work.keeper, Keeper::None {}) {
            return Err(FieldError::new("remedies", "the work has no keeper"));
        }
        sections
            .credit
            .resolve_damages_remedies(remedies)
            .map_err(|error| error.within("remedies"))?;
    }
    Ok(())
}

fn check_damage(damage: &TractDamage) -> Result<(), FieldError> {
    if let LandDamage::OutOfUse { years } = &damage.land {
        at_least_one(years, "years out of use")
            .map_err(|error| error.within("damage.land.years"))?;
    }
    at_most(&damage.displaced, 1000, "a share").map_err(|error| error.within("damage.displaced"))
}

fn check_fire(
    fire: &Fire,
    settlements: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    settlements.ground_field(&fire.field, "field")?;
    at_most(&fire.per_field_unit, 1_000_000, "a rise")
        .map_err(|error| error.within("per_field_unit"))?;
    at_most(&fire.ignition, 1_000_000, "a chance").map_err(|error| error.within("ignition"))?;
    for (at, entry) in fire.ignition_by.iter().enumerate() {
        check_ignition(entry, settlements, sections)
            .map_err(|error| error.within(&format!("ignition_by[{at}]")))?;
    }
    at_most(&fire.spread, 1000, "a chance").map_err(|error| error.within("spread"))?;
    for (at, entry) in fire.spread_by.iter().enumerate() {
        check_spread(entry, settlements, sections)
            .map_err(|error| error.within(&format!("spread_by[{at}]")))?;
    }
    for (at, response) in fire.response.iter().enumerate() {
        check_response(response, settlements, sections)
            .map_err(|error| error.within(&format!("response[{at}]")))?;
    }
    at_most(&fire.deaths, 1000, "a share").map_err(|error| error.within("deaths"))
}

fn check_ignition(
    entry: &Ignition,
    settlements: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if entry.building.is_none() && entry.season.is_none() {
        return Err(FieldError::new("", "it gives no building type or season"));
    }
    if let Some(building) = &entry.building {
        settlements.building_type(building, "building")?;
    }
    check_mark(entry.season.as_ref(), "season", sections)?;
    at_most(&entry.chance, 1_000_000, "a chance").map_err(|error| error.within("chance"))
}

fn check_spread(
    entry: &Spread,
    settlements: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if entry.roof.is_none()
        && entry.wall.is_none()
        && entry.max_gap.is_none()
        && entry.wind.is_none()
    {
        return Err(FieldError::new("", "it gives no roof, wall, gap or wind"));
    }
    for (id, part) in [(&entry.roof, Part::Roof), (&entry.wall, Part::Wall)] {
        if let Some(id) = id
            && !settlements.material(id, part.name())?.parts.contains(&part)
        {
            return Err(FieldError::new(
                part.name(),
                format!("`{id}` is not a material for a {}", part.name()),
            ));
        }
    }
    check_mark(entry.wind.as_ref(), "wind", sections)?;
    at_most(&entry.chance, 1000, "a chance").map_err(|error| error.within("chance"))
}

fn check_mark(mark: Option<&Id>, field: &str, sections: &Sections<'_>) -> Result<(), FieldError> {
    if let Some(mark) = mark
        && sections.terms.calendar.marks.get(mark.as_str()).is_none()
    {
        return Err(FieldError::new(field, format!("there is no mark `{mark}`")));
    }
    Ok(())
}

fn check_response(
    response: &FireResponse,
    settlements: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    match &response.from {
        Responders::Institution { institution } => {
            let kind = sections
                .work
                .institution_kind(institution, "from.institution")?;
            if kind.work.is_none() {
                return Err(FieldError::new(
                    "from.institution",
                    format!("`{institution}` has no work"),
                ));
            }
        }
        Responders::Duty { obligation } => {
            let duty = sections
                .work
                .labour_obligation(obligation, "from.obligation")?;
            if !matches!(duty.use_, LabourUse::Office { .. }) || duty.keep.is_some() {
                return Err(FieldError::new(
                    "from.obligation",
                    format!("`{obligation}` does not owe hours for a duty post"),
                ));
            }
        }
        Responders::Householders { rule } => {
            let building_rule = settlements
                .building_rules
                .get(rule.as_str())
                .ok_or_else(|| {
                    FieldError::new("from.rule", format!("there is no building rule `{rule}`"))
                })?;
            if !building_rule
                .limits
                .as_ref()
                .is_some_and(|limits| !limits.equipment.is_empty())
            {
                return Err(FieldError::new(
                    "from.rule",
                    format!("building rule `{rule}` requires no equipment"),
                ));
            }
        }
    }
    if let Suppression::Water { reach } = &response.method {
        at_least_one(reach, "a reach").map_err(|error| error.within("method.reach"))?;
    }
    at_least_one(&response.reduction, "a reduction")
        .and_then(|()| at_most(&response.reduction, 1000, "a reduction"))
        .map_err(|error| error.within("reduction"))
}

#[cfg(test)]
mod tests;
