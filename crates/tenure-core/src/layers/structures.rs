//! Structures: the buildings and other works that stand on parcels. A structure has a kind, such
//! as a building type, the materials of its roof and walls, a footprint and a height, from which
//! the client generates its mesh, and entrances on the street graph, where trips to it begin and
//! end. A courtyard is a structure of its own rather than a hole in the building around it.

use serde::{Deserialize, Serialize};

use super::cadastre::in_own_city_block;
use super::cadastre::{Cadastre, Parcel};
use super::position::Position;
use super::streets::{StreetSegment, Streets};
use super::{
    Generations, RulesetKey, check_own_city_blocks, check_points, columns, id_of, is_default,
    resolve,
};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, Status, build_table,
};
use crate::geom::Point;
use crate::table::Handle;

/// The structures layer, and the kind of its rows.
pub struct Structure;

/// A structure as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StructureRecord {
    /// The parcel it stands on.
    pub parcel: Id,
    /// What kind of structure it is, such as a building type, as the ruleset declares it.
    pub kind: RulesetKey,
    /// The material of its roof, as the ruleset declares it. Absent, its building type's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roof: Option<RulesetKey>,
    /// The material of its walls, as the ruleset declares it. Absent, its building type's
    /// default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wall: Option<RulesetKey>,
    /// Its height above the ground, in centimetres.
    pub height: u32,
    /// Its entrances, each a position along a street segment.
    #[serde(default, skip_serializing_if = "is_default")]
    pub entrances: Vec<Position<Id>>,
    /// Its footprint.
    pub footprint: Vec<Point>,
}

impl Layer for Structure {
    const SPEC: LayerSpec = LayerSpec {
        name: "structures",
        placement: Placement::CityBlocks,
    };
    type Record = StructureRecord;
}

columns! {
    /// A structure in the place.
    pub struct StructureRow in StructureColumns {
        /// The parcel it stands on.
        pub parcel: Handle<Parcel>,
        /// What kind of structure it is.
        pub kind: RulesetKey,
        /// The material of its roof, if the document gives one.
        pub roof: Option<RulesetKey>,
        /// The material of its walls, if the document gives one.
        pub wall: Option<RulesetKey>,
        /// Its height above the ground, in centimetres.
        pub height: u32,
        /// Its entrances.
        pub entrances: Vec<Position<Handle<StreetSegment>>>,
        /// Its footprint.
        pub footprint: Vec<Point>,
    }
}

/// The table of structures.
pub type Structures = FeatureTable<Structure, StructureColumns>;

/// Loads the structures, taking them from `document`.
///
/// # Errors
///
/// A record that does not match the schema, a point beyond the coordinate limit, a reference
/// that does not resolve, or a generated structure from a generation its city block has not
/// reached.
pub(crate) fn load(
    document: &mut ParsedDocument,
    generations: &Generations,
    streets: &Streets,
    cadastre: &Cadastre,
) -> Result<Structures, LoadError> {
    let features = generations.take::<Structure>(document)?;
    check_own_city_blocks(&features, |record| {
        let parcel = cadastre.parcels.handle(record.parcel.as_str())?;
        cadastre.city_block_of(parcel).ok()
    })?;
    build_table(features, |_, record, _| {
        check_points(&record.footprint)?;
        let entrances = record
            .entrances
            .into_iter()
            .map(|entrance| {
                entrance.try_map(|id| resolve(&streets.segments, &id, "street segment"))
            })
            .collect::<Result<_, _>>()?;
        Ok(StructureRow {
            parcel: resolve(&cadastre.parcels, &record.parcel, "parcel")?,
            kind: record.kind,
            roof: record.roof,
            wall: record.wall,
            height: record.height,
            entrances,
            footprint: record.footprint,
        })
    })
}

/// Adds every structure to `writer`.
///
/// # Errors
///
/// As [`Generations::save`], a structure on a parcel no longer in the place, and a generated
/// structure on a parcel in a city block other than its scope.
pub(crate) fn save(
    structures: &Structures,
    generations: &Generations,
    writer: &mut DocumentWriter,
    streets: &Streets,
    cadastre: &Cadastre,
) -> Result<(), SaveError> {
    generations.save(structures, writer, |id, frame, row| {
        let parcel = id_of(&cadastre.parcels, row.parcel, "parcel")?;
        if frame.status == Status::Generated {
            in_own_city_block(id, frame.status, &cadastre.city_block_of(row.parcel)?)?;
        }
        Ok(StructureRecord {
            parcel,
            kind: row.kind,
            roof: row.roof,
            wall: row.wall,
            height: row.height,
            entrances: row
                .entrances
                .into_iter()
                .map(|entrance| {
                    entrance.try_map(|along| id_of(&streets.segments, along, "street segment"))
                })
                .collect::<Result<_, _>>()?,
            footprint: row.footprint,
        })
    })
}
