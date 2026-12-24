//! The ranges that a row of priors supplies.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    ClassOccupations, Declarations, Declared, FieldError, Id, Mechanisms, Range, declared,
};
use crate::ruleset::holdings::ObjectKind;

/// The built plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people_per_hectare: Option<Range>,
    /// Shares of area by land kind, in thousandths.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub land_use: Declarations<KindRange>,
    /// Shares of area by status of holder, in thousandths.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub land_by_status: Declarations<KindRange>,
    /// Block area in square metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_area: Option<Range>,
    /// Plot frontage in decimetres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_frontage: Option<Range>,
    /// Plot depth in decimetres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_depth: Option<Range>,
    /// Street width by rank, in decimetres.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub street_widths: Declarations<KindRange>,
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub buildings: Declarations<Building>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub households_per_building: Option<Range>,
}

/// A range for a named kind, whose declaration is in the section appropriate to the field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KindRange {
    pub id: Id,
    pub range: Range,
}

impl Declared for KindRange {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The prevalence and typical form of a building type.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Building {
    /// The building type.
    pub id: Id,
    /// Share of buildings, in thousandths.
    pub share: Range,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storeys: Option<Range>,
    /// Shares of this type by roof material, in thousandths.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub roofs: Declarations<KindRange>,
    /// Shares of this type by wall material, in thousandths.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub walls: Declarations<KindRange>,
    /// Shares of dwellings in this type by dwelling share, in thousandths.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub dwellings: Declarations<KindRange>,
}

impl Declared for Building {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Counts relative to the resident population.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PerThousandResidents {
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub establishments: Declarations<SizedCount>,
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub facilities: Declarations<Facility>,
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub institutional_households: Declarations<SizedCount>,
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub actors: Declarations<KindRange>,
}

/// The count of a kind per thousand residents and the number of people in each instance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SizedCount {
    pub id: Id,
    pub count: Range,
    /// Workers in an establishment or members of an institutional household.
    pub size: Range,
}

impl Declared for SizedCount {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// The prevalence of a facility given by count, spacing, or both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Facility {
    /// The kind of work.
    pub id: Id,
    /// Facilities per thousand residents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<Range>,
    /// Distance between facilities in metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spacing: Option<Range>,
}

impl Declared for Facility {
    fn id(&self) -> &Id {
        &self.id
    }
}

/// Typical households and their holdings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct People {
    /// Shares of residents by status, within each status dimension, in thousandths.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub statuses: Declarations<KindRange>,
    /// Shares of households by class, in thousandths.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub classes: Declarations<KindRange>,
    /// How the heads of each class's households divide among occupations.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub occupations: Declarations<ClassOccupations>,
    /// People per household.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub household_size: Option<Range>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tenures: Vec<TenureShare>,
    /// Shares of dwellings by how they are held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dwelling_holdings: Option<DwellingHoldings>,
    /// Share of a superior's land held in hand, in thousandths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub land_in_hand: Option<Range>,
}

/// Share of an object kind held under a tenure, in thousandths.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TenureShare {
    pub tenure: Id,
    pub object: ObjectKind,
    pub share: Range,
}

/// Shares of dwellings, in thousandths.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DwellingHoldings {
    pub owner_occupied: Range,
    pub privately_let: Range,
    pub institutionally_held: Range,
}

/// The settlement's countryside.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Country {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people_per_square_kilometre: Option<Range>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub households_per_village: Option<Range>,
    /// Square metres per household by kind of land.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub land_per_household: Declarations<KindRange>,
    /// Field length as a percentage of width, at least 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_aspect: Option<Range>,
    /// Head of animal per thousand households by kind of herd.
    #[serde(default, skip_serializing_if = "Declarations::is_empty")]
    pub animals_per_thousand_households: Declarations<KindRange>,
}

impl Plan {
    pub(super) fn check(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        check_ranges([
            ("people_per_hectare", &self.people_per_hectare, 0, u32::MAX),
            ("block_area", &self.block_area, 1, u32::MAX),
            ("plot_frontage", &self.plot_frontage, 1, u32::MAX),
            ("plot_depth", &self.plot_depth, 1, u32::MAX),
            (
                "households_per_building",
                &self.households_per_building,
                0,
                u32::MAX,
            ),
        ])?;
        check_kinds(&self.land_use, "land_use", 0, 1000, |id, field| {
            sections.production.land_kind(id, field).map(|_| ())
        })?;
        check_kinds(
            &self.land_by_status,
            "land_by_status",
            0,
            1000,
            |id, field| sections.society.status(id, field).map(|_| ()),
        )?;
        check_kinds(
            &self.street_widths,
            "street_widths",
            1,
            u32::MAX,
            |id, field| {
                declared(&sections.settlements.street_ranks, id, field, "street rank").map(|_| ())
            },
        )?;
        for building in &self.buildings {
            building
                .check(sections)
                .map_err(|error| error.within(&format!("buildings[{}]", building.id)))?;
        }
        Ok(())
    }
}

impl Building {
    fn check(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        let building = sections.settlements.building_type(&self.id, "id")?;
        self.share.check("share", 0, 1000)?;
        if let Some(storeys) = &self.storeys {
            storeys.check(
                "storeys",
                building.storeys.least.get(),
                building.storeys.most.get(),
            )?;
        }
        for (field, ranges, allowed) in [
            ("roofs", &self.roofs, &building.roof.allowed),
            ("walls", &self.walls, &building.wall.allowed),
            ("dwellings", &self.dwellings, &building.shares),
        ] {
            check_kinds(ranges, field, 0, 1000, |id, field| {
                if allowed.contains(id) {
                    Ok(())
                } else {
                    Err(FieldError::new(
                        field,
                        format!("building type `{}` does not allow `{id}` here", self.id),
                    ))
                }
            })?;
        }
        Ok(())
    }
}

impl PerThousandResidents {
    pub(super) fn check(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        for (name, rows, establishment) in [
            ("establishments", &self.establishments, true),
            (
                "institutional_households",
                &self.institutional_households,
                false,
            ),
        ] {
            for row in rows {
                let field = |column| format!("{name}[{}].{column}", row.id);
                if establishment {
                    sections.work.establishment_kind(&row.id, &field("id"))?;
                } else {
                    sections.work.institution_kind(&row.id, &field("id"))?;
                }
                row.count.check(&field("count"), 0, u32::MAX)?;
                row.size.check(&field("size"), 1, u32::MAX)?;
            }
        }
        for facility in &self.facilities {
            let field = format!("facilities[{}]", facility.id);
            sections
                .settlements
                .work(&facility.id, &format!("{field}.id"))?;
            if facility.count.is_none() && facility.spacing.is_none() {
                return Err(FieldError::new(field, "a count or spacing is required"));
            }
            check_ranges([
                ("count", &facility.count, 0, u32::MAX),
                ("spacing", &facility.spacing, 1, u32::MAX),
            ])
            .map_err(|error| error.within(&field))?;
        }
        check_kinds(&self.actors, "actors", 0, u32::MAX, |id, field| {
            sections.actors.actor_kind(id, field).map(|_| ())
        })
    }
}

impl People {
    pub(super) fn check(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        check_ranges([
            ("household_size", &self.household_size, 1, u32::MAX),
            ("land_in_hand", &self.land_in_hand, 0, 1000),
        ])?;
        check_kinds(&self.statuses, "statuses", 0, 1000, |id, field| {
            sections.society.status(id, field).map(|_| ())
        })?;
        check_kinds(&self.classes, "classes", 0, 1000, |id, field| {
            sections.society.class(id, field).map(|_| ())
        })?;
        for row in &self.occupations {
            row.check(sections)
                .map_err(|error| error.within(&format!("occupations[{}]", row.id)))?;
        }
        for (index, row) in self.tenures.iter().enumerate() {
            let field = format!("tenures[{index}]");
            let tenure = sections
                .holdings
                .tenure(&row.tenure, &format!("{field}.tenure"))?;
            if !tenure.holds(row.object) {
                return Err(FieldError::new(
                    format!("{field}.object"),
                    format!("tenure `{}` does not hold this kind of object", row.tenure),
                ));
            }
            if self.tenures[..index]
                .iter()
                .any(|earlier| earlier.tenure == row.tenure && earlier.object == row.object)
            {
                return Err(FieldError::new(
                    field,
                    "this tenure and object are already given",
                ));
            }
            row.share.check(&format!("{field}.share"), 0, 1000)?;
        }
        if let Some(holdings) = &self.dwelling_holdings {
            for (field, share) in [
                ("owner_occupied", &holdings.owner_occupied),
                ("privately_let", &holdings.privately_let),
                ("institutionally_held", &holdings.institutionally_held),
            ] {
                share.check(&format!("dwelling_holdings.{field}"), 0, 1000)?;
            }
        }
        Ok(())
    }
}

impl Country {
    pub(super) fn check(&self, sections: &Mechanisms) -> Result<(), FieldError> {
        check_ranges([
            (
                "people_per_square_kilometre",
                &self.people_per_square_kilometre,
                0,
                u32::MAX,
            ),
            (
                "households_per_village",
                &self.households_per_village,
                1,
                u32::MAX,
            ),
            ("field_aspect", &self.field_aspect, 100, u32::MAX),
        ])?;
        check_kinds(
            &self.land_per_household,
            "land_per_household",
            0,
            u32::MAX,
            |id, field| sections.production.land_kind(id, field).map(|_| ()),
        )?;
        check_kinds(
            &self.animals_per_thousand_households,
            "animals_per_thousand_households",
            0,
            u32::MAX,
            |id, field| declared(&sections.production.herds, id, field, "herd").map(|_| ()),
        )
    }
}

fn check_ranges<'a>(
    fields: impl IntoIterator<Item = (&'a str, &'a Option<Range>, u32, u32)>,
) -> Result<(), FieldError> {
    for (field, range, min, max) in fields {
        if let Some(range) = range {
            range.check(field, min, max)?;
        }
    }
    Ok(())
}

fn check_kinds(
    rows: &Declarations<KindRange>,
    field: &str,
    min: u32,
    max: u32,
    resolve: impl Fn(&Id, &str) -> Result<(), FieldError>,
) -> Result<(), FieldError> {
    for row in rows {
        let field = format!("{field}[{}]", row.id);
        resolve(&row.id, &format!("{field}.id"))?;
        row.range.check(&format!("{field}.range"), min, max)?;
    }
    Ok(())
}
