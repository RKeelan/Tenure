//! What a kind of work costs (M55): the goods and days of labour that build a unit of it, with
//! the most built in a season; its yearly upkeep; its condition, which falls with upkeep unmet
//! and is restored by goods and labour; and, for a building type, the years in which a failed
//! building falls to ruin and the cost of rebuilding a ruin.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::super::Sections;
use super::{BuildingType, WorkKind};
use crate::document::Id;
use crate::fixed::Quantity;
use crate::ruleset::FieldError;
use crate::ruleset::goods::{at_least_one, positive_quantity};
use crate::ruleset::number::Number;
use crate::ruleset::switch::at_most;

/// The cost of building a unit of a kind of work. No sum of money is a cost of its own: money is
/// spent as the price of the goods bought, the pay of the labour hired, or the price of a job let
/// to a contractor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BuildCost {
    /// The unit that is built.
    pub unit: WorkUnit,
    /// The goods a unit takes. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goods: Vec<GoodsInput>,
    /// The days of labour a unit takes, by occupation. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labour: Vec<LabourInput>,
    /// The most units built in a season, at least 1.
    pub per_season: Number<u32>,
    /// The mark (M1) whose days are the season in which building goes on. Absent, the year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<Id>,
}

/// The unit in which a kind of work is built and kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum WorkUnit {
    /// One work, such as a building, a gate or a well.
    Each,
    /// A metre of its length, as of a wall or a road.
    Metre,
    /// A square metre of its area, as of paving.
    SquareMetre,
    /// A cubic metre of earth moved, as for a dyke or a canal.
    CubicMetre,
}

/// A good that a unit of a kind of work takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GoodsInput {
    /// The good, which is neither a flow good nor the money good.
    pub good: Id,
    /// The quantity, in thousandths of its SI unit or in items, at least 1.
    pub quantity: Number<Quantity>,
    /// For a building type, the material of its roof or walls for which alone the good is
    /// taken. Absent, it is taken for every building.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<Id>,
}

/// Days of labour of an occupation that a unit of a kind of work takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LabourInput {
    /// The occupation (M30).
    pub occupation: Id,
    /// The days, in thousandths of a day, at least 1.
    pub days: Number<u32>,
    /// For a building type, the material of its roof or walls for which alone the labour is
    /// needed. Absent, it is needed for every building.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<Id>,
}

/// Goods and labour given outright, or as a share of the build cost: the upkeep of a unit in a
/// year, or what restores a unit's condition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Outlay {
    /// The goods and the days of labour, at least one of either.
    Fixed {
        /// The goods. Absent, none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        goods: Vec<GoodsInput>,
        /// The days of labour, by occupation. Absent, none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        labour: Vec<LabourInput>,
    },
    /// A share of the build cost, each of its goods and days of labour, in thousandths from 1
    /// to 1000.
    Share {
        /// The share.
        share: Number<u32>,
    },
}

/// The condition of the works of a kind, in thousandths: how it falls with upkeep unmet, what
/// restores it, and the levels at which the work's effect is scaled down and at which it fails.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkCondition {
    /// The fall in a year in which none of the upkeep is met, from 1 to 1000. The fall is in
    /// proportion to the share of the upkeep unmet. Present only for a kind with yearly upkeep.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fall: Option<Number<u32>>,
    /// The goods and labour that restore a unit from nothing to 1000, in proportion for less.
    pub restore: Outlay,
    /// The level below which the work's effect is scaled down, from 1 to 1000.
    pub scaled: Number<u32>,
    /// The level at or below which the work has failed, below the level of scaling.
    pub failed: Number<u32>,
}

/// How a failed building falls to ruin, and the cost of rebuilding a ruin. A ruin is a state of
/// the building's plot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ruin {
    /// The years after it has failed in which a building becomes a ruin, by the material of its
    /// walls: one for each material that the type allows for its walls.
    pub years: Vec<RuinYears>,
    /// The share of the build cost that rebuilding a ruin takes, in thousandths from 1 to 999.
    pub rebuild: Number<u32>,
}

/// The years in which a failed building with walls of a material becomes a ruin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuinYears {
    /// The material of the walls.
    pub material: Id,
    /// The years, at least 1.
    pub years: Number<u32>,
}

impl WorkKind {
    /// The goods of the kind's build cost, upkeep and restoration.
    pub fn goods(&self) -> impl Iterator<Item = &GoodsInput> {
        let outlays = self.upkeep.iter().chain([&self.condition.restore]);
        self.cost
            .goods
            .iter()
            .chain(outlays.flat_map(|outlay| match outlay {
                Outlay::Fixed { goods, .. } => goods.as_slice(),
                Outlay::Share { .. } => &[],
            }))
    }

    /// The days of labour of the kind's build cost, upkeep and restoration.
    pub fn labour(&self) -> impl Iterator<Item = &LabourInput> {
        let outlays = self.upkeep.iter().chain([&self.condition.restore]);
        self.cost
            .labour
            .iter()
            .chain(outlays.flat_map(|outlay| match outlay {
                Outlay::Fixed { labour, .. } => labour.as_slice(),
                Outlay::Share { .. } => &[],
            }))
    }
}

/// Checks a share in thousandths from 1 to `max`, named `what`, in the field `field`.
pub(super) fn share(
    number: &Number<u32>,
    max: u32,
    what: &str,
    field: &str,
) -> Result<(), FieldError> {
    let within = |error: FieldError| error.within(field);
    at_least_one(number, what).map_err(within)?;
    at_most(number, max, what).map_err(within)
}

/// Checks the cost, upkeep and condition of a kind of work.
pub(super) fn check_costs(work: &WorkKind, sections: &Sections<'_>) -> Result<(), FieldError> {
    let building = work.building();
    let cost = &work.cost;
    let within = |error: FieldError| error.within("cost");
    if cost.goods.is_empty() && cost.labour.is_empty() {
        return Err(FieldError::new("cost", "it gives neither goods nor labour"));
    }
    check_inputs(&cost.goods, &cost.labour, building, sections).map_err(within)?;
    at_least_one(&cost.per_season, "the most built in a season")
        .map_err(|error| error.within("cost.per_season"))?;
    if let Some(season) = &cost.season
        && sections.terms.calendar.marks.get(season.as_str()).is_none()
    {
        return Err(FieldError::new(
            "cost.season",
            format!("there is no mark `{season}`"),
        ));
    }
    let condition = &work.condition;
    if let Some(upkeep) = &work.upkeep {
        check_outlay(upkeep, 1000, building, sections).map_err(|error| error.within("upkeep"))?;
    }
    let within = |error: FieldError| error.within("condition");
    match (&work.upkeep, &condition.fall) {
        (Some(_), Some(fall)) => share(fall, 1000, "a fall in a year", "fall").map_err(within)?,
        (Some(_), None) => {
            return Err(within(FieldError::new(
                "fall",
                "required with yearly upkeep",
            )));
        }
        (None, Some(_)) => {
            return Err(within(FieldError::new("fall", "requires yearly upkeep")));
        }
        (None, None) => {}
    }
    check_outlay(&condition.restore, 1000, building, sections)
        .map_err(|error| error.within("restore"))
        .map_err(within)?;
    share(&condition.scaled, 1000, "a level of scaling", "scaled").map_err(within)?;
    if condition.failed.get() >= condition.scaled.get() {
        return Err(within(FieldError::new(
            "failed",
            format!(
                "{} is not below the level of scaling, {}",
                condition.failed.get(),
                condition.scaled.get()
            ),
        )));
    }
    Ok(())
}

/// Checks an outlay: goods and labour, at least one of either, or a share of the build cost from
/// 1 to `max`.
fn check_outlay(
    outlay: &Outlay,
    max: u32,
    building: Option<&BuildingType>,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    match outlay {
        Outlay::Fixed { goods, labour } => {
            if goods.is_empty() && labour.is_empty() {
                return Err(FieldError::new("", "it gives neither goods nor labour"));
            }
            check_inputs(goods, labour, building, sections)
        }
        Outlay::Share { share: value } => share(value, max, "a share of the build cost", "share"),
    }
}

/// Checks goods and labour: each good declared and neither a flow good nor the money good, each
/// occupation declared, each quantity and number of days at least 1, each material one that the
/// building type allows, and no good or occupation given twice for the same material.
fn check_inputs(
    goods: &[GoodsInput],
    labour: &[LabourInput],
    building: Option<&BuildingType>,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    for (at, input) in goods.iter().enumerate() {
        let field = format!("goods[{at}]");
        if goods[..at]
            .iter()
            .any(|earlier| earlier.good == input.good && earlier.material == input.material)
        {
            return Err(FieldError::new(
                format!("{field}.good"),
                format!("`{}` is given twice", input.good),
            ));
        }
        check_good(&input.good, sections, &format!("{field}.good"))?;
        positive_quantity(&input.quantity, "a quantity")
            .map_err(|error| error.within(&format!("{field}.quantity")))?;
        check_material(
            input.material.as_ref(),
            building,
            &format!("{field}.material"),
        )?;
    }
    for (at, input) in labour.iter().enumerate() {
        let field = format!("labour[{at}]");
        if labour[..at].iter().any(|earlier| {
            earlier.occupation == input.occupation && earlier.material == input.material
        }) {
            return Err(FieldError::new(
                format!("{field}.occupation"),
                format!("`{}` is given twice", input.occupation),
            ));
        }
        sections
            .work
            .occupation(&input.occupation, &format!("{field}.occupation"))?;
        at_least_one(&input.days, "a number of days")
            .map_err(|error| error.within(&format!("{field}.days")))?;
        check_material(
            input.material.as_ref(),
            building,
            &format!("{field}.material"),
        )?;
    }
    Ok(())
}

/// Checks that `good` is a declared good that is neither a flow good nor the money good.
fn check_good(good: &Id, sections: &Sections<'_>, field: &str) -> Result<(), FieldError> {
    if sections.terms.goods.good(good, field)?.is_flow() {
        return Err(FieldError::new(
            field,
            format!("`{good}` is a flow good, which is not built with"),
        ));
    }
    if sections
        .terms
        .money
        .money_good
        .as_ref()
        .is_some_and(|money| money.good == *good)
    {
        return Err(FieldError::new(
            field,
            format!("`{good}` is the money good, and no sum of money is a cost of its own"),
        ));
    }
    Ok(())
}

/// Checks the material for which alone an input is taken: one that the building type allows for
/// its roof or walls, and none for a kind of work that is not a building type.
fn check_material(
    material: Option<&Id>,
    building: Option<&BuildingType>,
    field: &str,
) -> Result<(), FieldError> {
    let Some(material) = material else {
        return Ok(());
    };
    let Some(building) = building else {
        return Err(FieldError::new(
            field,
            "only a building type's inputs depend on a material",
        ));
    };
    if !building.roof.allowed.contains(material) && !building.wall.allowed.contains(material) {
        return Err(FieldError::new(
            field,
            format!("the building type allows `{material}` for neither its roof nor its walls"),
        ));
    }
    Ok(())
}

/// Checks a building type's ruin: one number of years, at least 1, for each material it allows
/// for its walls, and a share of the build cost to rebuild from 1 to 999.
pub(super) fn check_ruin(building: &BuildingType) -> Result<(), FieldError> {
    let ruin = &building.ruin;
    for (at, years) in ruin.years.iter().enumerate() {
        let field = format!("ruin.years[{at}]");
        if ruin.years[..at]
            .iter()
            .any(|earlier| earlier.material == years.material)
        {
            return Err(FieldError::new(
                format!("{field}.material"),
                format!("`{}` is given twice", years.material),
            ));
        }
        if !building.wall.allowed.contains(&years.material) {
            return Err(FieldError::new(
                format!("{field}.material"),
                format!(
                    "the building type does not allow `{}` for its walls",
                    years.material
                ),
            ));
        }
        at_least_one(&years.years, "a number of years")
            .map_err(|error| error.within(&format!("{field}.years")))?;
    }
    if let Some(material) = building
        .wall
        .allowed
        .iter()
        .find(|material| !ruin.years.iter().any(|years| years.material == **material))
    {
        return Err(FieldError::new(
            "ruin.years",
            format!("it gives no years for walls of `{material}`"),
        ));
    }
    share(
        &ruin.rebuild,
        999,
        "a share of the build cost",
        "ruin.rebuild",
    )
}

#[cfg(test)]
mod tests;
