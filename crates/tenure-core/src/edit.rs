//! Edits to the city while it is in use. An edit adds, changes or removes a feature, and a list of
//! edits is applied whole or not at all: it is refused if the city it leaves has an error that the
//! city did not have. `docs/specs/edits.md` specifies it.
//!
//! The edits are those of the street graph.

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::document::{Feature, FeatureTable, Frame, Id, Layer};
use crate::finding::Finding;
use crate::geom::Point;
use crate::layers::fortifications::Fortification;
use crate::layers::streets::{StreetNodeRecord, StreetSegmentRecord, StreetSegmentRow};
use crate::layers::{Layers, PhysicalLayers};
use crate::ruleset::Ruleset;
use crate::table::{Columns, DuplicateId, Handle};
use crate::validate::street_edit_errors;

/// An edit to one node or segment of the street graph.
///
/// In JSON it is an object whose key `edit` says which edit it is, as `add-street-node`, beside
/// the keys of the feature, or of `id` alone for a removal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "edit", rename_all = "kebab-case", deny_unknown_fields)]
pub enum StreetEdit {
    /// Adds a street node.
    AddStreetNode(Feature<StreetNodeRecord>),
    /// Replaces the status, the external reference and the record of a street node.
    ChangeStreetNode(Feature<StreetNodeRecord>),
    /// Removes a street node.
    RemoveStreetNode {
        /// The node.
        id: Id,
    },
    /// Adds a street segment.
    AddStreetSegment(Feature<StreetSegmentRecord>),
    /// Replaces the status, the external reference and the record of a street segment.
    ChangeStreetSegment(Feature<StreetSegmentRecord>),
    /// Removes a street segment.
    RemoveStreetSegment {
        /// The segment.
        id: Id,
    },
}

/// Why a list of edits was refused.
///
/// In JSON it is an object whose key `reason` says which reason it is, as `not-found`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "kebab-case")]
pub enum Refusal {
    /// An edit adds a feature with the identifier of a feature its layer has.
    AlreadyExists {
        /// The edit, as an index into the list.
        edit: usize,
        /// The name of the layer.
        layer: &'static str,
        /// The identifier.
        id: Id,
    },
    /// An edit changes, removes or refers to a feature that its layer does not have.
    NotFound {
        /// The edit, as an index into the list.
        edit: usize,
        /// The name of the layer.
        layer: &'static str,
        /// The identifier.
        id: Id,
    },
    /// The edits together leave the city with errors that it did not have.
    Invalid {
        /// The errors, in the order findings are listed.
        findings: Vec<Finding>,
    },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyExists { edit, layer, id } => write!(
                f,
                "the edit at index {edit} adds `{id}`, which the layer `{layer}` already has"
            ),
            Self::NotFound { edit, layer, id } => write!(
                f,
                "the edit at index {edit} names `{id}`, which the layer `{layer}` does not have"
            ),
            Self::Invalid { findings } => {
                f.write_str("the edits add errors to the city:")?;
                findings
                    .iter()
                    .try_for_each(|finding| write!(f, "\n{finding}"))
            }
        }
    }
}

impl std::error::Error for Refusal {}

/// Applies `edits` to `layers`, in order, each to the city that those before it left.
///
/// The result is checked once, after the last edit, so the city may have errors between one edit
/// and the next. The checks that need a ruleset are made against `ruleset`, and not without one.
///
/// # Errors
///
/// A [`Refusal`], if an edit cannot be made or the edits add an error to the city. `layers` is
/// then unchanged.
pub fn edit_streets(
    layers: &mut Layers,
    ruleset: Option<&Ruleset>,
    edits: &[StreetEdit],
) -> Result<(), Refusal> {
    let after = edited(layers, edits)?;
    let ids: BTreeSet<Id> = edits.iter().map(|edit| edit.id().clone()).collect();
    let findings = street_edit_errors(layers, &after, ruleset, &ids);
    if !findings.is_empty() {
        return Err(Refusal::Invalid { findings });
    }
    *layers = after;
    Ok(())
}

/// The city that `edits` make of `layers`, unchecked. It shares with `layers` every block of the
/// tables that no edit touches.
fn edited(layers: &Layers, edits: &[StreetEdit]) -> Result<Layers, Refusal> {
    let mut after = layers.clone();
    for (index, edit) in edits.iter().enumerate() {
        edit.make(&mut after.physical)
            .map_err(|fault| fault.at(index))?;
    }
    Ok(after)
}

/// Why one edit cannot be made: the layer and the identifier it is about.
enum Fault {
    AlreadyExists(&'static str, Id),
    NotFound(&'static str, Id),
}

impl Fault {
    /// The refusal of a list in which the edit at `edit` has this fault.
    fn at(self, edit: usize) -> Refusal {
        match self {
            Self::AlreadyExists(layer, id) => Refusal::AlreadyExists { edit, layer, id },
            Self::NotFound(layer, id) => Refusal::NotFound { edit, layer, id },
        }
    }
}

impl StreetEdit {
    /// The identifier of the feature it adds, changes or removes.
    #[must_use]
    pub fn id(&self) -> &Id {
        match self {
            Self::AddStreetNode(node) | Self::ChangeStreetNode(node) => &node.id,
            Self::AddStreetSegment(segment) | Self::ChangeStreetSegment(segment) => &segment.id,
            Self::RemoveStreetNode { id } | Self::RemoveStreetSegment { id } => id,
        }
    }

    /// Makes the edit, checking only that the features it names are there.
    fn make(&self, physical: &mut PhysicalLayers) -> Result<(), Fault> {
        match self {
            Self::AddStreetNode(node) => {
                let row = node_row(physical, &node.record)?;
                add(&mut physical.streets.nodes, node, row)
            }
            Self::ChangeStreetNode(node) => {
                let row = node_row(physical, &node.record)?;
                change(&mut physical.streets.nodes, node, row)
            }
            Self::RemoveStreetNode { id } => remove(&mut physical.streets.nodes, id),
            Self::AddStreetSegment(segment) => {
                let row = segment_row(physical, &segment.record)?;
                add(&mut physical.streets.segments, segment, row)
            }
            Self::ChangeStreetSegment(segment) => {
                let row = segment_row(physical, &segment.record)?;
                change(&mut physical.streets.segments, segment, row)
            }
            Self::RemoveStreetSegment { id } => remove(&mut physical.streets.segments, id),
        }
    }
}

/// A street node's row: its point, and its gate as a handle.
fn node_row(
    physical: &PhysicalLayers,
    record: &StreetNodeRecord,
) -> Result<(Point, Option<Handle<Fortification>>), Fault> {
    let gate = match &record.gate {
        Some(id) => Some(find(&physical.fortifications, id)?),
        None => None,
    };
    Ok((record.at, gate))
}

/// A street segment's row, with its nodes as handles.
fn segment_row(
    physical: &PhysicalLayers,
    record: &StreetSegmentRecord,
) -> Result<StreetSegmentRow, Fault> {
    let nodes = &physical.streets.nodes;
    Ok(StreetSegmentRow {
        from: find(nodes, &record.from)?,
        to: find(nodes, &record.to)?,
        kind: record.kind.clone(),
        works: record.works.clone(),
        rank: record.rank.clone(),
        width: record.width,
        via: record.via.clone(),
    })
}

/// The feature `id` of `table`.
fn find<L: Layer, C: Columns + Clone>(
    table: &FeatureTable<L, C>,
    id: &Id,
) -> Result<Handle<L>, Fault> {
    let handle = table.handle(id);
    handle.ok_or_else(|| Fault::NotFound(L::SPEC.name, id.clone()))
}

/// The envelope of `feature` as its table holds it.
fn frame<R>(feature: &Feature<R>) -> Frame {
    Frame {
        status: feature.status,
        external: feature.external.clone(),
    }
}

/// Adds `feature` to `table` with the values `row`.
fn add<L: Layer, C: Columns + Clone>(
    table: &mut FeatureTable<L, C>,
    feature: &Feature<L::Record>,
    row: C::Row,
) -> Result<(), Fault> {
    match table.insert(feature.id.clone(), (frame(feature), row)) {
        Ok(_) => Ok(()),
        Err(DuplicateId(id)) => Err(Fault::AlreadyExists(L::SPEC.name, id)),
    }
}

/// Replaces the envelope and the values of `feature` in `table`, so that what refers to it still
/// does.
fn change<L: Layer, C: Columns + Clone>(
    table: &mut FeatureTable<L, C>,
    feature: &Feature<L::Record>,
    row: C::Row,
) -> Result<(), Fault> {
    let handle = find(table, &feature.id)?;
    table.set(handle, (frame(feature), row));
    Ok(())
}

/// Removes the feature `id` from `table`.
fn remove<L: Layer, C: Columns + Clone>(
    table: &mut FeatureTable<L, C>,
    id: &Id,
) -> Result<(), Fault> {
    let handle = find(table, id)?;
    table.remove(handle);
    Ok(())
}

#[cfg(test)]
mod tests;
