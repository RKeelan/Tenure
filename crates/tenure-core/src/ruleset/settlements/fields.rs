//! Ground fields (M57): their sources, reach, mitigation and recomputation schedule.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Part, Sections, SettlementsSection};
use crate::document::Id;
use crate::fixed::Quantity;
use crate::ruleset::FieldError;
use crate::ruleset::goods::at_least_one;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;
use crate::ruleset::switch::at_most;

/// A quantity that varies over the ground.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GroundField {
    /// The field's identifier.
    pub id: Id,
    /// What contributes to the field, at least one source.
    pub sources: Vec<FieldSource>,
    /// What lessens the field besides works' mitigation effects. Absent, nothing else does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mitigation: Vec<FieldMitigation>,
    /// Days over which changed tiles are scheduled for recomputation, at least 1.
    /// Absent, the simulation's schedule applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recompute_days: Option<Number<u32>>,
}

impl Declared for GroundField {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A contribution to a ground field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FieldSource {
    /// What gives rise to the contribution.
    pub source: FieldSourceKind,
    /// The contribution per source, or per unit of excess waste or dwelling density, at least 1.
    pub strength: Number<u32>,
    /// How far the contribution reaches, in metres. Zero confines it to its source.
    pub reach: Number<u32>,
    /// The calendar mark whose days the contribution applies. Absent, it applies all year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<Id>,
}

/// What gives rise to a contribution to a ground field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum FieldSourceKind {
    /// A work of a kind, including a building, open ground or a point work.
    Work {
        /// The kind of work.
        work: Id,
    },
    /// An establishment of a kind.
    Establishment {
        /// The kind of establishment.
        establishment_kind: Id,
    },
    /// Household waste held beyond a threshold.
    HouseholdWaste {
        /// The waste good, an output of a per-head recipe.
        good: Id,
        /// The non-negative amount held before it contributes, in thousandths of the good's SI
        /// unit or in items.
        threshold: Number<Quantity>,
    },
    /// A street without paving.
    UnpavedStreet {},
    /// A street without drainage.
    UndrainedStreet {},
    /// A channel with a slow current.
    SlowCanal {
        /// The kind of water, a channel.
        channel: Id,
        /// The greatest current speed at which it contributes, in millimetres per second.
        max_speed: Number<u32>,
    },
    /// Standing water of a kind.
    StandingWater {
        /// The kind of water, a body.
        body: Id,
    },
    /// Land of a kind.
    Land {
        /// The kind of land.
        land_kind: Id,
    },
    /// Persons per square metre of dwelling floor area.
    Crowding {},
    /// A building's own material for one of its parts.
    Material {
        /// The material.
        material: Id,
        /// Whether the source is a roof or a wall made of the material.
        part: Part,
    },
}

/// A way of lessening a field, other than a work's mitigation effect.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FieldMitigation {
    /// What lessens the field.
    pub by: FieldMitigationKind,
    /// The share of the field's strength it takes away at full effect, from 1 to 1000.
    pub share: Number<u32>,
}

/// What lessens a field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum FieldMitigationKind {
    /// Filled posts, such as for cleaning streets or emptying pits.
    Posts {
        /// The occupation of the posts.
        occupation: Id,
        /// The number filled for full effect, at least 1.
        posts: Number<u32>,
    },
    /// Waste sold or carried away, with full effect when all of it is removed.
    WasteRemoval {
        /// The waste good, an output of a per-head recipe.
        good: Id,
    },
    /// Compliance with a building rule's distances.
    DistanceRule {
        /// The building rule, which sets at least one distance.
        rule: Id,
    },
}

impl SettlementsSection {
    /// The declared ground field `id`, or an error in the field `field`.
    ///
    /// # Errors
    ///
    /// No ground field is declared with the identifier `id`.
    pub fn ground_field(&self, id: &Id, field: &str) -> Result<&GroundField, FieldError> {
        self.fields
            .get(id.as_str())
            .ok_or_else(|| FieldError::new(field, format!("there is no ground field `{id}`")))
    }
}

pub(super) fn check_field(
    field: &GroundField,
    settlements: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    if field.sources.is_empty() {
        return Err(FieldError::new("sources", "it gives no source"));
    }
    for (at, source) in field.sources.iter().enumerate() {
        check_source(source, settlements, sections)
            .map_err(|error| error.within(&format!("sources[{at}]")))?;
    }
    for (at, mitigation) in field.mitigation.iter().enumerate() {
        check_mitigation(mitigation, settlements, sections)
            .map_err(|error| error.within(&format!("mitigation[{at}]")))?;
    }
    if let Some(days) = &field.recompute_days {
        at_least_one(days, "a recomputation period")
            .map_err(|error| error.within("recompute_days"))?;
    }
    Ok(())
}

fn check_source(
    source: &FieldSource,
    settlements: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    match &source.source {
        FieldSourceKind::Work { work } => {
            settlements.work(work, "source.work")?;
        }
        FieldSourceKind::Establishment { establishment_kind } => {
            sections
                .work
                .establishment_kind(establishment_kind, "source.establishment_kind")?;
        }
        FieldSourceKind::HouseholdWaste { good, threshold } => {
            check_waste(good, "source.good", sections)?;
            if threshold.get().0 < 0 {
                return Err(FieldError::new(
                    "source.threshold",
                    "a threshold is at least 0",
                ));
            }
        }
        FieldSourceKind::SlowCanal { channel, .. } => {
            settlements.water_kind(channel, "channel", "source.channel")?;
        }
        FieldSourceKind::StandingWater { body } => {
            settlements.water_kind(body, "body", "source.body")?;
        }
        FieldSourceKind::Land { land_kind } => {
            sections
                .production
                .land_kind(land_kind, "source.land_kind")?;
        }
        FieldSourceKind::Material { material, part } => {
            if !settlements
                .material(material, "source.material")?
                .parts
                .contains(part)
            {
                return Err(FieldError::new(
                    "source.part",
                    format!("`{material}` is not a material for a {}", part.name()),
                ));
            }
        }
        FieldSourceKind::UnpavedStreet {}
        | FieldSourceKind::UndrainedStreet {}
        | FieldSourceKind::Crowding {} => {}
    }
    at_least_one(&source.strength, "a strength").map_err(|error| error.within("strength"))?;
    if let Some(mark) = &source.season
        && sections.terms.calendar.marks.get(mark.as_str()).is_none()
    {
        return Err(FieldError::new(
            "season",
            format!("there is no mark `{mark}`"),
        ));
    }
    Ok(())
}

fn check_mitigation(
    mitigation: &FieldMitigation,
    settlements: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    match &mitigation.by {
        FieldMitigationKind::Posts { occupation, posts } => {
            sections.work.occupation(occupation, "by.occupation")?;
            at_least_one(posts, "a number of posts").map_err(|error| error.within("by.posts"))?;
        }
        FieldMitigationKind::WasteRemoval { good } => check_waste(good, "by.good", sections)?,
        FieldMitigationKind::DistanceRule { rule } => {
            let declaration = settlements
                .building_rules
                .get(rule.as_str())
                .ok_or_else(|| {
                    FieldError::new("by.rule", format!("there is no building rule `{rule}`"))
                })?;
            if !declaration
                .limits
                .as_ref()
                .is_some_and(|limits| !limits.distances.is_empty())
            {
                return Err(FieldError::new(
                    "by.rule",
                    format!("building rule `{rule}` sets no distances"),
                ));
            }
        }
    }
    at_least_one(&mitigation.share, "a share").map_err(|error| error.within("share"))?;
    at_most(&mitigation.share, 1000, "a share").map_err(|error| error.within("share"))
}

fn check_waste(good: &Id, field: &str, sections: &Sections<'_>) -> Result<(), FieldError> {
    sections.terms.goods.good(good, field)?;
    if sections
        .production
        .recipes
        .iter()
        .any(|recipe| recipe.per_head && recipe.outputs.iter().any(|output| output.good == *good))
    {
        Ok(())
    } else {
        Err(FieldError::new(
            field,
            format!("`{good}` is not an output of a per-head recipe"),
        ))
    }
}

#[cfg(test)]
mod tests;
