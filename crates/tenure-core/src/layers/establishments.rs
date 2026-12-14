//! Establishments: what is produced or done where, and who runs it.
//!
//! An establishment is a unit of production or service of a kind the ruleset declares, such as a
//! bakery or a smithy, in a structure or on a parcel. Its operator is an actor or an authored
//! household, or is left open with a tenure and a kind of owner, and populating a run assigns
//! ordinary households to the open ones. Establishments lie inside city blocks, as the structures
//! and parcels they are in do.

use serde::{Deserialize, Serialize};

use super::actors::{ActorRemaps, Actors};
use super::cadastre::{Cadastre, Parcel, in_own_city_block};
use super::holdings::Party;
use super::structures::{Structure, Structures};
use super::{
    Generations, PhysicalRemaps, RulesetKey, check_own_city_blocks, columns, id_of, resolve,
};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, Status, build_table,
};
use crate::table::{Handle, Remap, StaleReference};

/// The establishments layer, and the kind of its rows.
pub struct Establishment;

/// An establishment as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EstablishmentRecord {
    /// What kind of establishment it is, as the ruleset declares it.
    pub kind: RulesetKey,
    /// The structure it is in, for an establishment in a building.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structure: Option<Id>,
    /// The parcel it is on, for an establishment on open ground.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parcel: Option<Id>,
    /// The actor or authored household that runs it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operator: Option<Id>,
    /// For an open operator, the tenure on which it has the premises, as the ruleset declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenure: Option<RulesetKey>,
    /// For an open operator, the kind of owner, as the ruleset declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_kind: Option<RulesetKey>,
}

impl Layer for Establishment {
    const SPEC: LayerSpec = LayerSpec {
        name: "establishments",
        placement: Placement::CityBlocks,
    };
    type Record = EstablishmentRecord;
}

/// Where an establishment is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Premises {
    /// In a structure.
    Structure(Handle<Structure>),
    /// On a parcel.
    Parcel(Handle<Parcel>),
}

/// An open operator, which populating a run fills with an ordinary household.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenOperator {
    /// The tenure on which it has the premises.
    pub tenure: RulesetKey,
    /// The kind of owner, such as owner-occupied or let by a private landlord.
    pub owner_kind: RulesetKey,
}

/// Who runs an establishment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operator {
    /// An actor or an authored household.
    Party(Party),
    /// Left open.
    Open(OpenOperator),
}

columns! {
    /// An establishment in the place.
    pub struct EstablishmentRow in EstablishmentColumns {
        /// What kind of establishment it is.
        pub kind: RulesetKey,
        /// Where it is.
        pub premises: Premises,
        /// Who runs it.
        pub operator: Operator,
    }
}

/// The table of establishments.
pub type Establishments = FeatureTable<Establishment, EstablishmentColumns>;

/// The layers an establishment's premises and operator are in.
#[derive(Clone, Copy)]
pub(crate) struct Sites<'a> {
    pub structures: &'a Structures,
    pub cadastre: &'a Cadastre,
    pub actors: &'a Actors,
}

/// Checks that an establishment gives one place, and an operator or the tenure and kind of owner
/// of an open one.
fn check(record: &EstablishmentRecord) -> Result<(), String> {
    if record.structure.is_some() == record.parcel.is_some() {
        return Err(
            "an establishment is in exactly one of a `structure` and a `parcel`".to_owned(),
        );
    }
    let open = (record.tenure.is_some(), record.owner_kind.is_some());
    match (&record.operator, open) {
        (Some(_), (false, false)) | (None, (true, true)) => Ok(()),
        _ => Err(
            "an establishment gives an `operator`, or the `tenure` and `owner_kind` of an open \
             operator, and not both"
                .to_owned(),
        ),
    }
}

impl Sites<'_> {
    /// The parcel the premises lie on, or `None` if the structure is not in the place.
    fn parcel_of(self, premises: Premises) -> Option<Handle<Parcel>> {
        match premises {
            Premises::Structure(structure) => Some(self.structures.get(structure)?.1.parcel),
            Premises::Parcel(parcel) => Some(parcel),
        }
    }

    /// The premises a checked record gives.
    fn premises(self, record: &EstablishmentRecord) -> Result<Premises, String> {
        match (&record.structure, &record.parcel) {
            (Some(structure), _) => Ok(Premises::Structure(resolve(
                self.structures,
                structure,
                "structure",
            )?)),
            (None, Some(parcel)) => Ok(Premises::Parcel(resolve(
                &self.cadastre.parcels,
                parcel,
                "parcel",
            )?)),
            (None, None) => unreachable!("a checked establishment gives its place"),
        }
    }

    /// The record of an establishment's row, for saving.
    fn record(self, row: EstablishmentRow) -> Result<EstablishmentRecord, String> {
        let mut record = EstablishmentRecord {
            kind: row.kind,
            structure: None,
            parcel: None,
            operator: None,
            tenure: None,
            owner_kind: None,
        };
        match row.premises {
            Premises::Structure(structure) => {
                record.structure = Some(id_of(self.structures, structure, "structure")?);
            }
            Premises::Parcel(parcel) => {
                record.parcel = Some(id_of(&self.cadastre.parcels, parcel, "parcel")?);
            }
        }
        match row.operator {
            Operator::Party(party) => record.operator = Some(party.id(self.actors)?),
            Operator::Open(open) => {
                record.tenure = Some(open.tenure);
                record.owner_kind = Some(open.owner_kind);
            }
        }
        Ok(record)
    }
}

/// Loads the establishments, taking them from `document`.
///
/// # Errors
///
/// A record that does not match the schema or gives its place or its operator wrongly, a
/// reference that does not resolve, or a generated establishment from a generation its city block
/// has not reached, or that lies in a city block other than its scope.
pub(crate) fn load(
    document: &mut ParsedDocument,
    generations: &Generations,
    sites: Sites<'_>,
) -> Result<Establishments, LoadError> {
    let features = generations.take::<Establishment>(document)?;
    check_own_city_blocks(&features, |record| {
        check(record).ok()?;
        let parcel = sites.parcel_of(sites.premises(record).ok()?)?;
        sites.cadastre.city_block_of(parcel).ok()
    })?;
    build_table(features, |_, record, _| {
        check(&record)?;
        Ok(EstablishmentRow {
            premises: sites.premises(&record)?,
            operator: match record.operator {
                Some(operator) => Operator::Party(Party::resolve(sites.actors, &operator)?),
                None => Operator::Open(OpenOperator {
                    tenure: record.tenure.expect("a checked open operator has a tenure"),
                    owner_kind: record
                        .owner_kind
                        .expect("a checked open operator has a kind of owner"),
                }),
            },
            kind: record.kind,
        })
    })
}

/// Adds every establishment to `writer`.
///
/// # Errors
///
/// As [`Generations::save`], a reference to a feature no longer in the place, and a generated
/// establishment that lies in a city block other than its scope.
pub(crate) fn save(
    establishments: &Establishments,
    generations: &Generations,
    writer: &mut DocumentWriter,
    sites: Sites<'_>,
) -> Result<(), SaveError> {
    generations.save(establishments, writer, |id, frame, row| {
        let premises = row.premises;
        let record = sites.record(row)?;
        if frame.status == Status::Generated {
            let parcel = sites
                .parcel_of(premises)
                .expect("the premises' identifier was found");
            in_own_city_block(id, frame.status, &sites.cadastre.city_block_of(parcel)?)?;
        }
        Ok(record)
    })
}

/// Puts the establishments in identifier order and rewrites their references through the
/// reorders of the layers beneath.
///
/// # Errors
///
/// As [`PhysicalLayers::reorder`](super::PhysicalLayers::reorder).
pub(crate) fn reorder(
    establishments: &mut Establishments,
    physical: &PhysicalRemaps,
    actors: &ActorRemaps,
) -> Result<Remap<Establishment>, StaleReference> {
    let remap = establishments.reorder_by_id();
    establishments.rewrite_nested(
        &physical.structures,
        |columns| &mut columns.1.premises,
        |premises, rewrite| {
            if let Premises::Structure(handle) = premises {
                rewrite(handle);
            }
        },
    )?;
    establishments.rewrite_nested(
        &physical.parcels,
        |columns| &mut columns.1.premises,
        |premises, rewrite| {
            if let Premises::Parcel(handle) = premises {
                rewrite(handle);
            }
        },
    )?;
    establishments.rewrite_nested(
        &actors.actors,
        |columns| &mut columns.1.operator,
        |operator, rewrite| {
            if let Operator::Party(Party::Actor(handle)) = operator {
                rewrite(handle);
            }
        },
    )?;
    establishments.rewrite_nested(
        &actors.households,
        |columns| &mut columns.1.operator,
        |operator, rewrite| {
            if let Operator::Party(Party::Household(handle)) = operator {
                rewrite(handle);
            }
        },
    )?;
    Ok(remap)
}
