//! Water: rivers, canals, harbours, ponds, wells, springs and other bodies and sources of water.
//! A feature of water is a point, such as a well; a line with a width, such as a channel; or an
//! area, such as a pond or a harbour. A feature may be fed by others, so that the layer holds the
//! channels of a water network in order from their sources.

use serde::{Deserialize, Serialize};

use super::{
    Generations, RulesetKey, Shape, ShapeFields, check_works, columns, id_of, is_default,
    not_itself, resolve_within,
};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, build_table,
};
use crate::geom::Point;
use crate::table::Handle;

/// The water layer, and the kind of its rows.
pub struct Water;

/// A feature of water as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaterRecord {
    /// What kind of water it is, as the ruleset declares it.
    pub kind: RulesetKey,
    /// The kinds of work that stand on this water feature.
    #[serde(default, skip_serializing_if = "is_default")]
    pub works: Vec<RulesetKey>,
    /// The features of water that feed this one, in no particular order.
    #[serde(default, skip_serializing_if = "is_default")]
    pub fed_by: Vec<Id>,
    /// Where it is, if it is a point.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Point>,
    /// Its centreline, if it is a line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<Vec<Point>>,
    /// Its width in decimetres, if it is a line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Its edge, if it is an area.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ring: Option<Vec<Point>>,
}

impl Layer for Water {
    const SPEC: LayerSpec = LayerSpec {
        name: "water",
        placement: Placement::Plane,
    };
    type Record = WaterRecord;
}

columns! {
    /// A feature of water in the place.
    pub struct WaterRow in WaterColumns {
        /// What kind of water it is.
        pub kind: RulesetKey,
        /// The kinds of work that stand on this water feature.
        pub works: Vec<RulesetKey>,
        /// The features of water that feed this one, in the order of the record.
        pub fed_by: Vec<Handle<Water>>,
        /// Its shape.
        pub shape: Shape,
    }
}

/// The table of water.
pub type Waters = FeatureTable<Water, WaterColumns>;

/// Loads the water, taking it from `document`.
///
/// # Errors
///
/// A record that does not match the schema, a shape not given by exactly one of its forms, a
/// point beyond the coordinate limit, a feature fed by one that does not exist or by itself, or a
/// kind given twice in `works`, or a generated feature from a generation its city block has
/// not reached.
pub(crate) fn load(
    document: &mut ParsedDocument,
    generations: &Generations,
) -> Result<Waters, LoadError> {
    build_table(
        generations.take::<Water>(document)?,
        |id, record, handles| {
            check_works(&record.works)?;
            let fed_by = record
                .fed_by
                .iter()
                .map(|feeder| {
                    not_itself(id, feeder, "fed_by")?;
                    resolve_within(handles, feeder, "water")
                })
                .collect::<Result<_, _>>()?;
            let shape = ShapeFields {
                at: record.at,
                line: record.line,
                width: record.width,
                ring: record.ring,
            }
            .shape()?;
            Ok(WaterRow {
                kind: record.kind,
                works: record.works,
                fed_by,
                shape,
            })
        },
    )
}

/// Adds every feature of water to `writer`.
///
/// # Errors
///
/// As [`Generations::save`].
pub(crate) fn save(
    water: &Waters,
    generations: &Generations,
    writer: &mut DocumentWriter,
) -> Result<(), SaveError> {
    generations.save(water, writer, |_, _, row| {
        let ShapeFields {
            at,
            line,
            width,
            ring,
        } = ShapeFields::of(row.shape);
        Ok(WaterRecord {
            kind: row.kind,
            works: row.works,
            fed_by: row
                .fed_by
                .into_iter()
                .map(|handle| id_of(water, handle, "feature of water"))
                .collect::<Result<_, _>>()?,
            at,
            line,
            width,
            ring,
        })
    })
}
