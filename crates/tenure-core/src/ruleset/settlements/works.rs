//! Kinds of work (M55) and the materials of roofs and walls: what a building type may be built of,
//! how many storeys it has, the dwelling shares it is divided into, the kinds of establishment it
//! houses, its stores, the flow goods it provides and how it falls to ruin, and the forms of the
//! other kinds of work, which stand on street segments, legs, fortifications and water, or at a
//! point. Every kind
//! has a cost, optional upkeep, a condition and a keeper, in the modules `cost` and `keeping`, and may
//! have effects, in the module `effect`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Sections, SettlementsSection};
use crate::document::Id;
use crate::fixed::Quantity;
use crate::ruleset::FieldError;
use crate::ruleset::calendar::check_unique;
use crate::ruleset::goods::{at_least_one, positive_quantity};
use crate::ruleset::markets::Attachment;
use crate::ruleset::mechanisms::Declared;
use crate::ruleset::number::Number;

mod cost;
mod effect;
mod keeping;

pub use cost::{
    BuildCost, GoodsInput, LabourInput, Outlay, Ruin, RuinYears, WorkCondition, WorkUnit,
};
pub use effect::Effect;
pub use keeping::{GoodsSupply, Keeper, KeeperFund, LabourSupply, Starter};

/// A material of which a roof or a wall may be built, such as thatch, tile, timber or stone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Material {
    /// The material's identifier.
    pub id: Id,
    /// The parts of a building it may be used for, at least one, each given once.
    pub parts: Vec<Part>,
}

impl Declared for Material {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// A part of a building whose material the mechanisms read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Part {
    /// The roof.
    Roof,
    /// The walls.
    Wall,
}

impl Part {
    /// The part's name, as the ruleset writes it.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Roof => "roof",
            Self::Wall => "wall",
        }
    }
}

/// A kind of work (M55): a built thing with a cost, optional upkeep, a condition and an effect, which
/// is a building type or stands on a street segment, a leg, a fortification or water, or at a
/// point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkKind {
    /// The kind's identifier.
    pub id: Id,
    /// Where works of the kind stand, and for a building type what it is.
    pub form: WorkForm,
    /// The cost of building a unit.
    pub cost: BuildCost,
    /// The upkeep of a unit in a year. Absent, no yearly upkeep.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upkeep: Option<Outlay>,
    /// How the condition of a work falls and is restored, and the levels at which its effect is
    /// scaled down and at which it fails.
    pub condition: WorkCondition,
    /// Who keeps the works, paying any upkeep.
    pub keeper: Keeper,
    /// The sources of the labour that builds and keeps them, in order, each given once. Absent,
    /// for works that need no labour.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labour_sources: Vec<LabourSupply>,
    /// The sources of the goods that build and keep them, in order, each given once. Absent, for
    /// works that take no goods.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goods_sources: Vec<GoodsSupply>,
    /// Who starts a work, besides a fund's surplus rule and a benefaction that name the kind,
    /// each given once. Absent, no one else.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub started_by: Vec<Starter>,
    /// What the works do, besides housing what a building type or open ground houses, each given
    /// once. Absent, nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<Effect>,
}

impl Declared for WorkKind {
    fn id(&self) -> &Id {
        &self.id
    }
}

impl WorkKind {
    /// The building type the kind is, if it is one.
    #[must_use]
    pub fn building(&self) -> Option<&BuildingType> {
        match &self.form {
            WorkForm::Building(building) => Some(building),
            _ => None,
        }
    }

    /// Whether works of the kind stand on a parcel, as a building or as open ground, so that the
    /// city document gives them as structures.
    #[must_use]
    pub fn stands_on_parcel(&self) -> bool {
        matches!(self.form, WorkForm::Building(_) | WorkForm::Ground { .. })
    }

    /// The kinds of establishment that works of the kind may house: a building type's, or open
    /// ground's. Works of other forms house none.
    #[must_use]
    pub fn establishments(&self) -> &[Id] {
        match &self.form {
            WorkForm::Building(building) => &building.establishments,
            WorkForm::Ground { establishments } => establishments,
            _ => &[],
        }
    }
}

/// Where the works of a kind stand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum WorkForm {
    /// A building type: a building that stands on a parcel, from a cottage to a temple.
    Building(Box<BuildingType>),
    /// Open ground on a parcel, with no building, such as a market place or a cemetery.
    Ground {
        /// The kinds of establishment (M30) it may house, each given once. Absent, none.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        establishments: Vec<Id>,
    },
    /// A property of a street segment, such as a bridge, paving or a sewer.
    Segment {},
    /// A property of a route leg (M22), such as a causeway or a towpath.
    Leg {},
    /// A fortification, such as a town wall, a tower or a gate.
    Fortification {},
    /// A water feature, such as a well, a fountain, an aqueduct or a harbour.
    Water {},
    /// A work at a point, such as a cesspit.
    Point {},
}

/// What a building type is: its storeys, materials, dwelling shares, kinds of establishment,
/// stores and the flow goods it provides.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BuildingType {
    /// Its storeys, as a least and a most.
    pub storeys: Storeys,
    /// The materials its roof may be of, with the default.
    pub roof: Materials,
    /// The materials its walls may be of, with the default.
    pub wall: Materials,
    /// The dwelling shares (M27) it may be divided into, each given once. Absent, it holds no
    /// dwellings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shares: Vec<Id>,
    /// The kinds of establishment (M30) it may house, each given once. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub establishments: Vec<Id>,
    /// The dwelling shares that may house only some of those kinds, each given once. Any other
    /// share may house them all. A household that runs an establishment in its home lives only in
    /// a share that may house it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub share_establishments: Vec<ShareEstablishments>,
    /// Its stores (M20), each kind of store given once. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stores: Vec<Stores>,
    /// The flow goods (M10) it provides, each given once, with their capacity. Absent, none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flows: Vec<FlowCapacity>,
    /// How a failed building falls to ruin, and the cost of rebuilding a ruin.
    pub ruin: Ruin,
}

impl BuildingType {
    /// Whether the type may be divided into dwellings of the share `share`.
    #[must_use]
    pub fn has_share(&self, share: &Id) -> bool {
        self.shares.contains(share)
    }

    /// Whether a dwelling of the share `share` in a building of the type may house an
    /// establishment of the kind `kind`.
    #[must_use]
    pub fn share_houses(&self, share: &Id, kind: &Id) -> bool {
        self.has_share(share)
            && self.establishments.contains(kind)
            && self
                .share_establishments
                .iter()
                .find(|row| row.share == *share)
                .is_none_or(|row| row.establishments.contains(kind))
    }

    /// Whether the type lists the kind of store `store` among its stores.
    #[must_use]
    pub fn has_store(&self, store: &Id) -> bool {
        self.stores.iter().any(|stores| stores.store == *store)
    }
}

/// The kinds of establishment that dwellings of one share of a building type may house.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShareEstablishments {
    /// The dwelling share, one of the type's.
    pub share: Id,
    /// The kinds of establishment it may house, each given once and one of the type's. Empty,
    /// none.
    pub establishments: Vec<Id>,
}

/// The least and the most storeys of a building type.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Storeys {
    /// The least, at least 1.
    pub least: Number<u32>,
    /// The most, at least the least.
    pub most: Number<u32>,
}

/// The materials a part of a building type may be of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Materials {
    /// The materials allowed, at least one, each given once.
    pub allowed: Vec<Id>,
    /// The material of a building whose own the city document does not give, one of those
    /// allowed.
    pub default: Id,
}

/// The stores of a kind in each building of a type.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stores {
    /// The kind of store, which lies in buildings.
    pub store: Id,
    /// How many stores of the kind a building has, at least 1. Absent, 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<Number<u32>>,
}

/// The capacity of a flow good that a building provides.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FlowCapacity {
    /// The flow good.
    pub good: Id,
    /// The quantity it provides each day, in thousandths of the good's SI unit or in items, at
    /// least 1.
    pub capacity: Number<Quantity>,
}

/// Checks a material: it is for at least one part, and no part is given twice.
pub(super) fn check_material(material: &Material) -> Result<(), FieldError> {
    if material.parts.is_empty() {
        return Err(FieldError::new("parts", "it gives no part"));
    }
    for (at, part) in material.parts.iter().enumerate() {
        if material.parts[..at].contains(part) {
            return Err(FieldError::new(
                format!("parts[{at}]"),
                format!("`{}` is given twice", part.name()),
            ));
        }
    }
    Ok(())
}

/// Checks a kind of work: its form, of which only a building type and open ground have fields to
/// check; its cost, upkeep and condition; who keeps, supplies and starts it; and its effects.
pub(super) fn check_work(
    work: &WorkKind,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let within = |error: FieldError| error.within("form");
    match &work.form {
        WorkForm::Building(building) => check_building(building, section, sections).map_err(within),
        WorkForm::Ground { establishments } => {
            check_establishments(establishments, sections).map_err(within)
        }
        _ => Ok(()),
    }?;
    cost::check_costs(work, sections)?;
    keeping::check_keeping(work, sections)?;
    effect::check_effects(work, section, sections)
}

/// Checks the kinds of establishment that a kind of work may house: each given once and
/// declared.
fn check_establishments(establishments: &[Id], sections: &Sections<'_>) -> Result<(), FieldError> {
    check_unique(establishments, "establishments")?;
    for (at, kind) in establishments.iter().enumerate() {
        sections
            .work
            .establishment_kind(kind, &format!("establishments[{at}]"))?;
    }
    Ok(())
}

/// Checks the dwelling shares of a building type that may house only some of its kinds of
/// establishment: each is a share of the type, given once, with kinds of the type, each given
/// once.
fn check_share_establishments(building: &BuildingType) -> Result<(), FieldError> {
    let rows = &building.share_establishments;
    for (at, row) in rows.iter().enumerate() {
        let field = format!("share_establishments[{at}]");
        if !building.has_share(&row.share) {
            return Err(FieldError::new(
                format!("{field}.share"),
                format!(
                    "the type is not divided into dwellings of the share `{}`",
                    row.share
                ),
            ));
        }
        if rows[..at].iter().any(|earlier| earlier.share == row.share) {
            return Err(FieldError::new(
                format!("{field}.share"),
                format!("`{}` is given twice", row.share),
            ));
        }
        check_unique(&row.establishments, &format!("{field}.establishments"))?;
        for (index, kind) in row.establishments.iter().enumerate() {
            if !building.establishments.contains(kind) {
                return Err(FieldError::new(
                    format!("{field}.establishments[{index}]"),
                    format!("the type does not house `{kind}`"),
                ));
            }
        }
    }
    Ok(())
}

/// Checks a building type against the materials of the section and the dwelling shares, kinds
/// of establishment, kinds of store and goods of earlier sections.
fn check_building(
    building: &BuildingType,
    section: &SettlementsSection,
    sections: &Sections<'_>,
) -> Result<(), FieldError> {
    let storeys = &building.storeys;
    at_least_one(&storeys.least, "the least number of storeys")
        .map_err(|error| error.within("storeys.least"))?;
    if storeys.most.get() < storeys.least.get() {
        return Err(FieldError::new(
            "storeys.most",
            format!(
                "{} is fewer than the least, {}",
                storeys.most.get(),
                storeys.least.get()
            ),
        ));
    }
    check_materials(&building.roof, Part::Roof, section).map_err(|error| error.within("roof"))?;
    check_materials(&building.wall, Part::Wall, section).map_err(|error| error.within("wall"))?;
    check_unique(&building.shares, "shares")?;
    for (at, share) in building.shares.iter().enumerate() {
        if sections
            .society
            .dwelling_shares
            .get(share.as_str())
            .is_none()
        {
            return Err(FieldError::new(
                format!("shares[{at}]"),
                format!("there is no dwelling share `{share}`"),
            ));
        }
    }
    check_establishments(&building.establishments, sections)?;
    check_share_establishments(building)?;
    for (at, stores) in building.stores.iter().enumerate() {
        let field = format!("stores[{at}]");
        if building.stores[..at]
            .iter()
            .any(|earlier| earlier.store == stores.store)
        {
            return Err(FieldError::new(
                format!("{field}.store"),
                format!("`{}` is given twice", stores.store),
            ));
        }
        let kind = sections
            .markets
            .store_kind(&stores.store, &format!("{field}.store"))?;
        if !kind.attached.contains(&Attachment::Building {}) {
            return Err(FieldError::new(
                format!("{field}.store"),
                format!("`{}` does not lie in buildings", stores.store),
            ));
        }
        if let Some(count) = &stores.count {
            at_least_one(count, "a count of stores")
                .map_err(|error| error.within(&format!("{field}.count")))?;
        }
    }
    for (at, flow) in building.flows.iter().enumerate() {
        let field = format!("flows[{at}]");
        if building.flows[..at]
            .iter()
            .any(|earlier| earlier.good == flow.good)
        {
            return Err(FieldError::new(
                format!("{field}.good"),
                format!("`{}` is given twice", flow.good),
            ));
        }
        let good = sections
            .terms
            .goods
            .good(&flow.good, &format!("{field}.good"))?;
        if !good.is_flow() {
            return Err(FieldError::new(
                format!("{field}.good"),
                format!("`{}` is not a flow good", flow.good),
            ));
        }
        positive_quantity(&flow.capacity, "a capacity")
            .map_err(|error| error.within(&format!("{field}.capacity")))?;
    }
    cost::check_ruin(building)
}

/// Checks the materials a part of a building type may be of: at least one, each given once and
/// each a declared material for the part, and the default one of them.
fn check_materials(
    materials: &Materials,
    part: Part,
    section: &SettlementsSection,
) -> Result<(), FieldError> {
    if materials.allowed.is_empty() {
        return Err(FieldError::new("allowed", "it allows no material"));
    }
    check_unique(&materials.allowed, "allowed")?;
    for (at, id) in materials.allowed.iter().enumerate() {
        let material = section.material(id, &format!("allowed[{at}]"))?;
        if !material.parts.contains(&part) {
            return Err(FieldError::new(
                format!("allowed[{at}]"),
                format!("`{id}` is not a material for a {}", part.name()),
            ));
        }
    }
    if !materials.allowed.contains(&materials.default) {
        return Err(FieldError::new(
            "default",
            format!(
                "`{}` is not one of the materials allowed",
                materials.default
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
