//! Holdings: who owns each parcel, dwelling and rural unit and under what tenure, and who occupies
//! it where an author has said so.
//!
//! A holding is one object held by one holder on the terms of a tenure, which the ruleset
//! declares. Its object is a parcel, a dwelling, or a rural unit, whole or as an area of one kind
//! of land that stands for several holdings of one tenure and class. Its holder is an actor or an
//! authored household, or is left open with a kind of owner, and populating a run assigns
//! ordinary households to the open ones. A holding may be held of another holding, which gives
//! chains of owner, head tenant and occupier. Holdings lie on the plane, since a holding of a
//! rural unit lies inside no city block.

use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use super::actors::{Actor, ActorRemaps, Actors, Household};
use super::cadastre::{Parcel, Parcels};
use super::dwellings::{Dwelling, Dwellings};
use super::region::{Region, RegionRemaps, RuralUnit};
use super::{
    Generations, PhysicalRemaps, RulesetKey, columns, id_of, not_itself, resolve, resolve_within,
};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, build_table,
};
use crate::table::{Handle, Remap, StaleReference};

/// The holdings layer, and the kind of its rows.
pub struct Holding;

/// A holding as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HoldingRecord {
    /// The parcel held, for a holding of a parcel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parcel: Option<Id>,
    /// The dwelling held, for a holding of a dwelling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dwelling: Option<Id>,
    /// The rural unit held, or in which the land is held, for a holding in a rural unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rural_unit: Option<Id>,
    /// For a holding of land in a rural unit, the kind of land, as the ruleset declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub land: Option<RulesetKey>,
    /// For a holding of land in a rural unit, the area of all the holdings it stands for, in
    /// square metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<u32>,
    /// For a holding of land in a rural unit, the number of holdings it stands for, at least 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    /// The tenure it is held on, as the ruleset declares it.
    pub tenure: RulesetKey,
    /// The holding it is held of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_of: Option<Id>,
    /// The actor or authored household that holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder: Option<Id>,
    /// For an open holding, the kind of owner, as the ruleset declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_kind: Option<RulesetKey>,
    /// For an open holding, the class of the households it is assigned to, as the ruleset
    /// declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<RulesetKey>,
}

impl Layer for Holding {
    const SPEC: LayerSpec = LayerSpec {
        name: "holdings",
        placement: Placement::Plane,
    };
    type Record = HoldingRecord;
}

/// An area of one kind of land in a rural unit, standing for a number of holdings of one tenure
/// and class.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldLand {
    /// The kind of land.
    pub kind: RulesetKey,
    /// The area of all the holdings, in square metres.
    pub area: u32,
    /// The number of holdings.
    pub number: NonZeroU32,
}

/// What a holding holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HoldingObject {
    /// A parcel.
    Parcel(Handle<Parcel>),
    /// A dwelling.
    Dwelling(Handle<Dwelling>),
    /// A rural unit, whole, or an area of one kind of land in it.
    RuralUnit(Handle<RuralUnit>, Option<HeldLand>),
}

/// An actor or an authored household, as the holder of a holding or the operator of an
/// establishment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Party {
    /// A corporate actor.
    Actor(Handle<Actor>),
    /// An authored household.
    Household(Handle<Household>),
}

/// An open holder, which populating a run fills with ordinary households.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenHolder {
    /// The kind of owner, such as owner-occupied or let by a private landlord.
    pub owner_kind: RulesetKey,
    /// The class of the households it is assigned to, if the document gives it.
    pub class: Option<RulesetKey>,
}

/// Who holds a holding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Holder {
    /// An actor or an authored household.
    Party(Party),
    /// Left open.
    Open(OpenHolder),
}

impl Party {
    /// The actor or authored household `id`.
    pub(crate) fn resolve(actors: &Actors, id: &Id) -> Result<Self, String> {
        if let Some(handle) = actors.actors.handle(id.as_str()) {
            Ok(Self::Actor(handle))
        } else if let Some(handle) = actors.households.handle(id.as_str()) {
            Ok(Self::Household(handle))
        } else {
            Err(format!("there is no corporate actor or household `{id}`"))
        }
    }

    /// The identifier of the actor or household, or an error if it is no longer in the place.
    pub(crate) fn id(self, actors: &Actors) -> Result<Id, String> {
        match self {
            Self::Actor(handle) => id_of(&actors.actors, handle, "corporate actor"),
            Self::Household(handle) => id_of(&actors.households, handle, "household"),
        }
    }
}

columns! {
    /// A holding in the place.
    pub struct HoldingRow in HoldingColumns {
        /// What it holds.
        pub object: HoldingObject,
        /// The tenure it is held on.
        pub tenure: RulesetKey,
        /// The holding it is held of.
        pub held_of: Option<Handle<Holding>>,
        /// Who holds it.
        pub holder: Holder,
    }
}

/// The table of holdings.
pub type Holdings = FeatureTable<Holding, HoldingColumns>;

/// The layers a holding's object and holder are in.
#[derive(Clone, Copy)]
pub(crate) struct Objects<'a> {
    pub parcels: &'a Parcels,
    pub dwellings: &'a Dwellings,
    pub region: &'a Region,
    pub actors: &'a Actors,
}

/// Checks that a holding gives one object, the fields of land only for land in a rural unit, and
/// a holder or a kind of owner, and that it is not held of itself.
fn check(id: &Id, record: &HoldingRecord) -> Result<(), String> {
    let objects = [&record.parcel, &record.dwelling, &record.rural_unit];
    if objects.iter().filter(|object| object.is_some()).count() != 1 {
        return Err(
            "a holding holds exactly one of a `parcel`, a `dwelling` and a `rural_unit`".to_owned(),
        );
    }
    let gives_land = record.land.is_some() || record.area.is_some() || record.number.is_some();
    if gives_land && record.rural_unit.is_none() {
        return Err(
            "only a holding in a rural unit gives a `land`, an `area` or a `number`".to_owned(),
        );
    }
    if record.land.is_some() != record.area.is_some() {
        return Err("a holding of land gives both its `land` and its `area`".to_owned());
    }
    if record.number.is_some() && record.land.is_none() {
        return Err("only a holding of land gives a `number`".to_owned());
    }
    if record.number == Some(0) {
        return Err("a holding of land stands for at least one holding".to_owned());
    }
    if record.holder.is_some() == record.owner_kind.is_some() {
        return Err("a holding gives exactly one of a `holder` and an `owner_kind`".to_owned());
    }
    if record.holder.is_some() && record.class.is_some() {
        return Err("only an open holding gives a `class`".to_owned());
    }
    if let Some(held_of) = &record.held_of {
        not_itself(id, held_of, "held_of")?;
    }
    Ok(())
}

impl Objects<'_> {
    /// The object a checked record gives.
    fn object(self, record: &HoldingRecord) -> Result<HoldingObject, String> {
        if let Some(parcel) = &record.parcel {
            return Ok(HoldingObject::Parcel(resolve(
                self.parcels,
                parcel,
                "parcel",
            )?));
        }
        if let Some(dwelling) = &record.dwelling {
            return Ok(HoldingObject::Dwelling(resolve(
                self.dwellings,
                dwelling,
                "dwelling",
            )?));
        }
        let unit = record
            .rural_unit
            .as_ref()
            .expect("a checked holding gives one object");
        let unit = resolve(&self.region.rural_units, unit, "rural unit")?;
        let land = match (&record.land, record.area) {
            (Some(kind), Some(area)) => Some(HeldLand {
                kind: kind.clone(),
                area,
                number: NonZeroU32::new(record.number.unwrap_or(1))
                    .expect("a checked holding stands for at least one holding"),
            }),
            _ => None,
        };
        Ok(HoldingObject::RuralUnit(unit, land))
    }

    /// The holder a checked record gives.
    fn holder(self, record: &HoldingRecord) -> Result<Holder, String> {
        match (&record.holder, &record.owner_kind) {
            (Some(holder), _) => Ok(Holder::Party(Party::resolve(self.actors, holder)?)),
            (None, Some(owner_kind)) => Ok(Holder::Open(OpenHolder {
                owner_kind: owner_kind.clone(),
                class: record.class.clone(),
            })),
            (None, None) => unreachable!("a checked holding gives a holder or a kind of owner"),
        }
    }

    /// The record of a holding's row, for saving.
    fn record(self, holdings: &Holdings, row: HoldingRow) -> Result<HoldingRecord, String> {
        let mut record = HoldingRecord {
            parcel: None,
            dwelling: None,
            rural_unit: None,
            land: None,
            area: None,
            number: None,
            tenure: row.tenure,
            held_of: row
                .held_of
                .map(|held_of| id_of(holdings, held_of, "holding"))
                .transpose()?,
            holder: None,
            owner_kind: None,
            class: None,
        };
        match row.object {
            HoldingObject::Parcel(parcel) => {
                record.parcel = Some(id_of(self.parcels, parcel, "parcel")?);
            }
            HoldingObject::Dwelling(dwelling) => {
                record.dwelling = Some(id_of(self.dwellings, dwelling, "dwelling")?);
            }
            HoldingObject::RuralUnit(unit, land) => {
                record.rural_unit = Some(id_of(&self.region.rural_units, unit, "rural unit")?);
                if let Some(land) = land {
                    record.land = Some(land.kind);
                    record.area = Some(land.area);
                    record.number = (land.number.get() != 1).then_some(land.number.get());
                }
            }
        }
        match row.holder {
            Holder::Party(party) => record.holder = Some(party.id(self.actors)?),
            Holder::Open(open) => {
                record.owner_kind = Some(open.owner_kind);
                record.class = open.class;
            }
        }
        Ok(record)
    }
}

/// Loads the holdings, taking them from `document`.
///
/// # Errors
///
/// A record that does not match the schema or gives its object, its land or its holder wrongly, a
/// reference that does not resolve or that a holding makes to itself, or a generated holding from
/// a generation its city block has not reached.
pub(crate) fn load(
    document: &mut ParsedDocument,
    generations: &Generations,
    objects: Objects<'_>,
) -> Result<Holdings, LoadError> {
    build_table(
        generations.take::<Holding>(document)?,
        |id, record, handles| {
            check(id, &record)?;
            Ok(HoldingRow {
                object: objects.object(&record)?,
                held_of: record
                    .held_of
                    .as_ref()
                    .map(|held_of| resolve_within(handles, held_of, "holding"))
                    .transpose()?,
                holder: objects.holder(&record)?,
                tenure: record.tenure,
            })
        },
    )
}

/// Adds every holding to `writer`.
///
/// # Errors
///
/// As [`Generations::save`], a reference to a feature no longer in the place, and a holding held
/// of itself.
pub(crate) fn save(
    holdings: &Holdings,
    generations: &Generations,
    writer: &mut DocumentWriter,
    objects: Objects<'_>,
) -> Result<(), SaveError> {
    generations.save(holdings, writer, |id, _, row| {
        let record = objects.record(holdings, row)?;
        check(id, &record)?;
        Ok(record)
    })
}

/// Puts the holdings in identifier order and rewrites their references, to their own table and
/// through the reorders of the layers beneath.
///
/// # Errors
///
/// As [`PhysicalLayers::reorder`](super::PhysicalLayers::reorder).
pub(crate) fn reorder(
    holdings: &mut Holdings,
    physical: &PhysicalRemaps,
    dwellings: &Remap<Dwelling>,
    region: &RegionRemaps,
    actors: &ActorRemaps,
) -> Result<Remap<Holding>, StaleReference> {
    let remap = holdings.reorder_by_id();
    holdings.rewrite_optional(&remap, |columns| &mut columns.1.held_of)?;
    holdings.rewrite_nested(
        &physical.parcels,
        |columns| &mut columns.1.object,
        |object, rewrite| {
            if let HoldingObject::Parcel(handle) = object {
                rewrite(handle);
            }
        },
    )?;
    holdings.rewrite_nested(
        dwellings,
        |columns| &mut columns.1.object,
        |object, rewrite| {
            if let HoldingObject::Dwelling(handle) = object {
                rewrite(handle);
            }
        },
    )?;
    holdings.rewrite_nested(
        &region.rural_units,
        |columns| &mut columns.1.object,
        |object, rewrite| {
            if let HoldingObject::RuralUnit(handle, _) = object {
                rewrite(handle);
            }
        },
    )?;
    holdings.rewrite_nested(
        &actors.actors,
        |columns| &mut columns.1.holder,
        |holder, rewrite| {
            if let Holder::Party(Party::Actor(handle)) = holder {
                rewrite(handle);
            }
        },
    )?;
    holdings.rewrite_nested(
        &actors.households,
        |columns| &mut columns.1.holder,
        |holder, rewrite| {
            if let Holder::Party(Party::Household(handle)) = holder {
                rewrite(handle);
            }
        },
    )?;
    Ok(remap)
}
