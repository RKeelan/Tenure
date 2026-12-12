//! Fortifications: walls, ditches, towers, bastions and gates. A wall or ditch is a line with a
//! width, a tower or bastion an area or a point, and a gate a position along a wall. A street
//! passes through a gate where one of its nodes names the gate.

use serde::{Deserialize, Serialize};

use super::position::Position;
use super::{
    Generations, RulesetKey, Shape, ShapeFields, columns, id_of, not_itself, resolve_within,
};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, build_table,
};
use crate::geom::Point;
use crate::table::Handle;

/// The fortifications layer, and the kind of its rows.
pub struct Fortification;

/// A fortification as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FortificationRecord {
    /// What kind of fortification it is, as the ruleset declares it.
    pub kind: RulesetKey,
    /// Where it stands along another fortification, such as a wall, if it is placed so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Position<Id>>,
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

impl Layer for Fortification {
    const SPEC: LayerSpec = LayerSpec {
        name: "fortifications",
        placement: Placement::Plane,
    };
    type Record = FortificationRecord;
}

/// Where a fortification is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FortificationShape {
    /// A shape of its own.
    Shape(Shape),
    /// A position along another fortification, as a gate stands in a wall.
    On(Position<Handle<Fortification>>),
}

columns! {
    /// A fortification in the place.
    pub struct FortificationRow in FortificationColumns {
        /// What kind of fortification it is.
        pub kind: RulesetKey,
        /// Where it is.
        pub shape: FortificationShape,
    }
}

/// The table of fortifications.
pub type Fortifications = FeatureTable<Fortification, FortificationColumns>;

/// Loads the fortifications, taking them from `document`.
///
/// # Errors
///
/// A record that does not match the schema, a fortification not given by exactly one of `on`,
/// `at`, `line` with `width`, and `ring`, a point beyond the coordinate limit, a position along a
/// fortification that does not exist or along itself, or a generated fortification from a
/// generation its city block has not reached.
pub(crate) fn load(
    document: &mut ParsedDocument,
    generations: &Generations,
) -> Result<Fortifications, LoadError> {
    build_table(
        generations.take::<Fortification>(document)?,
        |id, record, handles| {
            let fields = ShapeFields {
                at: record.at,
                line: record.line,
                width: record.width,
                ring: record.ring,
            };
            let shape = match record.on {
                Some(on) if fields.is_empty() => {
                    not_itself(id, &on.along, "on")?;
                    FortificationShape::On(
                        on.try_map(|along| resolve_within(handles, &along, "fortification"))?,
                    )
                }
                Some(_) => {
                    return Err(
                        "a fortification placed `on` another has no shape of its own".to_owned(),
                    );
                }
                None => FortificationShape::Shape(fields.shape()?),
            };
            Ok(FortificationRow {
                kind: record.kind,
                shape,
            })
        },
    )
}

/// Adds every fortification to `writer`.
///
/// # Errors
///
/// As [`Generations::save`].
pub(crate) fn save(
    fortifications: &Fortifications,
    generations: &Generations,
    writer: &mut DocumentWriter,
) -> Result<(), SaveError> {
    generations.save(fortifications, writer, |_, _, row| {
        let (on, fields) = match row.shape {
            FortificationShape::Shape(shape) => (None, ShapeFields::of(shape)),
            FortificationShape::On(on) => (
                Some(on.try_map(|along| id_of(fortifications, along, "fortification"))?),
                ShapeFields::default(),
            ),
        };
        Ok(FortificationRecord {
            kind: row.kind,
            on,
            at: fields.at,
            line: fields.line,
            width: fields.width,
            ring: fields.ring,
        })
    })
}
