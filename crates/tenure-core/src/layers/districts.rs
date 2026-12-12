//! Districts, the areas a city is divided into, such as wards, parishes and quarters. A district
//! may lie within another, as a ward within a quarter.

use serde::{Deserialize, Serialize};

use super::{Generations, check_points, columns, id_of, not_itself, resolve_within};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, build_table,
};
use crate::geom::Point;
use crate::table::Handle;

/// The districts layer, and the kind of its rows.
pub struct District;

/// A district as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DistrictRecord {
    /// The district this one lies within, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<Id>,
    /// The district's edge.
    pub ring: Vec<Point>,
}

impl Layer for District {
    const SPEC: LayerSpec = LayerSpec {
        name: "districts",
        placement: Placement::Plane,
    };
    type Record = DistrictRecord;
}

columns! {
    /// A district in the place.
    pub struct DistrictRow in DistrictColumns {
        /// The district this one lies within, if any.
        pub within: Option<Handle<District>>,
        /// The district's edge.
        pub ring: Vec<Point>,
    }
}

/// The table of districts.
pub type Districts = FeatureTable<District, DistrictColumns>;
/// Loads the districts, taking them from `document`.
///
/// # Errors
///
/// A record that does not match the schema, a district within one that does not exist or within
/// itself, a point beyond the coordinate limit, or a generated district its city block has not
/// reached.
pub(crate) fn load(
    document: &mut ParsedDocument,
    generations: &Generations,
) -> Result<Districts, LoadError> {
    build_table(
        generations.take::<District>(document)?,
        |id, record, handles| {
            check_points(&record.ring)?;
            let within = match record.within {
                Some(within) => {
                    not_itself(id, &within, "within")?;
                    Some(resolve_within(handles, &within, "district")?)
                }
                None => None,
            };
            Ok(DistrictRow {
                within,
                ring: record.ring,
            })
        },
    )
}

/// Adds every district to `writer`.
///
/// # Errors
///
/// As [`Generations::save`].
pub(crate) fn save(
    districts: &Districts,
    generations: &Generations,
    writer: &mut DocumentWriter,
) -> Result<(), SaveError> {
    generations.save(districts, writer, |_, _, row| {
        Ok(DistrictRecord {
            within: row
                .within
                .map(|handle| id_of(districts, handle, "district"))
                .transpose()?,
            ring: row.ring,
        })
    })
}
