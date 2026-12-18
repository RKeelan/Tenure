//! The street graph: nodes shared between streets, and the segments that join them.
//!
//! A node is a point where segments meet or end. A segment runs from one node to another, through
//! any vertices between, and has a kind, such as a road, a footpath or a canal, a rank, and a
//! width. Its direction, from its first node to its second, is the direction in which positions
//! along it are measured and its sides are named. A node through which a street passes a gate in
//! a wall names the gate.

use serde::{Deserialize, Serialize};

use super::fortifications::{Fortification, Fortifications};
use super::{
    Generations, RulesetKey, check_points, check_works, columns, id_of, is_default, resolve,
};
use crate::document::{
    DocumentWriter, FeatureTable, Id, Layer, LayerSpec, LoadError, ParsedDocument, Placement,
    SaveError, build_table,
};
use crate::geom::Point;
use crate::table::Handle;

/// The street nodes layer, and the kind of its rows.
pub struct StreetNode;

/// The street segments layer, and the kind of its rows.
pub struct StreetSegment;

/// A street node as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StreetNodeRecord {
    /// The gate the street passes through here, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<Id>,
    /// Where the node is.
    pub at: Point,
}

/// A street segment as it is written in a layer file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StreetSegmentRecord {
    /// The node it starts at.
    pub from: Id,
    /// The node it ends at.
    pub to: Id,
    /// What kind of segment it is, such as a road or a canal, as the ruleset declares it.
    pub kind: RulesetKey,
    /// The kinds of work that stand on this segment.
    #[serde(default, skip_serializing_if = "is_default")]
    pub works: Vec<RulesetKey>,
    /// Its rank, as the ruleset declares it, if it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<RulesetKey>,
    /// Its width, in decimetres.
    pub width: u32,
    /// The vertices of its centreline between its nodes, in order from `from`.
    #[serde(default, skip_serializing_if = "is_default")]
    pub via: Vec<Point>,
}

impl Layer for StreetNode {
    const SPEC: LayerSpec = LayerSpec {
        name: "street-nodes",
        placement: Placement::Plane,
    };
    type Record = StreetNodeRecord;
}

impl Layer for StreetSegment {
    const SPEC: LayerSpec = LayerSpec {
        name: "street-segments",
        placement: Placement::Plane,
    };
    type Record = StreetSegmentRecord;
}

columns! {
    /// A street segment in the place.
    pub struct StreetSegmentRow in StreetSegmentColumns {
        /// The node it starts at.
        pub from: Handle<StreetNode>,
        /// The node it ends at.
        pub to: Handle<StreetNode>,
        /// What kind of segment it is.
        pub kind: RulesetKey,
        /// The kinds of work that stand on this segment.
        pub works: Vec<RulesetKey>,
        /// Its rank, if it has one.
        pub rank: Option<RulesetKey>,
        /// Its width, in decimetres.
        pub width: u32,
        /// The vertices of its centreline between its nodes.
        pub via: Vec<Point>,
    }
}

/// The table of street nodes, with the point and the gate of each.
pub type StreetNodes = FeatureTable<StreetNode, (Vec<Point>, Vec<Option<Handle<Fortification>>>)>;

/// The table of street segments.
pub type StreetSegments = FeatureTable<StreetSegment, StreetSegmentColumns>;

/// The tables of the street graph.
#[derive(Clone)]
pub struct Streets {
    /// The nodes.
    pub nodes: StreetNodes,
    /// The segments.
    pub segments: StreetSegments,
}

impl Streets {
    /// Loads the street nodes and segments, taking them from `document`.
    ///
    /// # Errors
    ///
    /// A record that does not match its layer's schema, a point beyond the coordinate limit, a
    /// gate that is not a fortification, a segment's node that does not exist, a kind given twice
    /// in `works`, or a generated feature from a generation its city block has not reached.
    pub(crate) fn load(
        document: &mut ParsedDocument,
        generations: &Generations,
        fortifications: &Fortifications,
    ) -> Result<Self, LoadError> {
        let nodes: StreetNodes =
            build_table(generations.take::<StreetNode>(document)?, |_, record, _| {
                check_points(&[record.at])?;
                let gate = record
                    .gate
                    .map(|id| resolve(fortifications, &id, "fortification"))
                    .transpose()?;
                Ok((record.at, gate))
            })?;
        let segments = build_table(
            generations.take::<StreetSegment>(document)?,
            |_, record, _| {
                check_points(&record.via)?;
                check_works(&record.works)?;
                Ok(StreetSegmentRow {
                    from: resolve(&nodes, &record.from, "street node")?,
                    to: resolve(&nodes, &record.to, "street node")?,
                    kind: record.kind,
                    works: record.works,
                    rank: record.rank,
                    width: record.width,
                    via: record.via,
                })
            },
        )?;
        Ok(Self { nodes, segments })
    }

    /// Adds every street node and segment to `writer`.
    ///
    /// # Errors
    ///
    /// As [`Generations::save`].
    pub(crate) fn save(
        &self,
        generations: &Generations,
        writer: &mut DocumentWriter,
        fortifications: &Fortifications,
    ) -> Result<(), SaveError> {
        generations.save(&self.nodes, writer, |_, _, (at, gate)| {
            Ok(StreetNodeRecord {
                gate: gate
                    .map(|handle| id_of(fortifications, handle, "fortification"))
                    .transpose()?,
                at,
            })
        })?;
        generations.save(&self.segments, writer, |_, _, row| {
            Ok(StreetSegmentRecord {
                from: id_of(&self.nodes, row.from, "street node")?,
                to: id_of(&self.nodes, row.to, "street node")?,
                kind: row.kind,
                works: row.works,
                rank: row.rank,
                width: row.width,
                via: row.via,
            })
        })
    }
}
