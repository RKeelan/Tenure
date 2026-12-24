//! The errors that an edit to the streets adds to a city, found by checking the city before and
//! after the edit where the edit can matter, and nowhere else.
//!
//! The checks are those of tiers 1 and 2, whose findings are all errors. Of the features, they are
//! made of the street nodes and segments edited, and of every feature with a check that reads one
//! of them: the segments that end at an edited node, and the parcels, structures, gateways, flood
//! tracts and entries of the gazetteer that name an edited node or one of these segments. The
//! street graph is checked as part of the city.

use std::collections::BTreeSet;

use super::features::{FeatureHandle, layer_of};
use super::topology::{
    FRONTAGE_OFF_PARCEL_EDGE, NODE_WITHOUT_STREET, SPAN_BEYOND_END, STREET_GRAPH_DISCONNECTED,
    UNKNOWN_RULESET_KEY, connection,
};
use super::{Check, Context, Neighbourhood, References, Subject, geometry, topology};
use crate::document::{FeatureTable, Id, Layer};
use crate::finding::Finding;
use crate::layers::Layers;
use crate::layers::gazetteer::Named;
use crate::layers::region::TractWork;
use crate::layers::streets::{StreetNode, StreetSegment};
use crate::ruleset::Ruleset;
use crate::table::{Columns, Handle};

/// The checks an edit to the streets must pass. None of them reads a subject's neighbours, and
/// those that read its referrers find nothing that depends on the streets, so they need neither
/// the spatial index nor the references of the whole city.
pub(crate) const STREET_CHECKS: &[Check] = &[geometry::check, topology::check];

/// The errors that an edit adds, where it made `after` of `before` by adding, changing or removing
/// the street nodes and segments `edited`. They are in the order findings are listed.
///
/// They are the errors of `after` that [`added_errors`] and [`disconnection`] tell from those
/// that `before` has, so a city with errors can be edited, and mended a street at a time.
pub(crate) fn street_edit_errors(
    before: &Layers,
    after: &Layers,
    ruleset: Option<&Ruleset>,
    edited: &BTreeSet<Id>,
) -> Vec<Finding> {
    let mut subjects = affected(before, edited);
    subjects.extend(affected(after, edited));
    subjects.insert(Subject::City);
    let mut errors = Vec::new();
    for subject in &subjects {
        let (graph, found): (Vec<Finding>, Vec<Finding>) = check(after, ruleset, subject)
            .into_iter()
            .partition(is_of_graph);
        if !found.is_empty() {
            errors.extend(added_errors(&check(before, ruleset, subject), found));
        }
        errors.extend(disconnection(before, after, graph));
    }
    errors
}

/// Calls `f` with a context for checking `subject`.
fn with_context<T>(
    layers: &Layers,
    ruleset: Option<&Ruleset>,
    subject: &Subject,
    f: impl FnOnce(&mut Context<'_>) -> T,
) -> T {
    let (neighbourhood, references) = (Neighbourhood::default(), References::default());
    let mut context = Context::new(subject, layers, ruleset, &neighbourhood, &references);
    f(&mut context)
}

/// What [`STREET_CHECKS`] find of `subject`: nothing, if it is not in the place.
fn check(layers: &Layers, ruleset: Option<&Ruleset>, subject: &Subject) -> Vec<Finding> {
    with_context(layers, ruleset, subject, |context| {
        STREET_CHECKS
            .iter()
            .flat_map(|check| check(context))
            .collect()
    })
}

/// Whether a finding is of the connection of the street graph.
pub(crate) fn is_of_graph(finding: &Finding) -> bool {
    [NODE_WITHOUT_STREET, STREET_GRAPH_DISCONNECTED].contains(&finding.code)
}

/// The errors of `findings`, those of the connection of the street graph of `after`, that an edit
/// of `before` added.
///
/// There are none unless the edit left the graph in more parts than it was, counting each node of
/// a gate or gateway that no street reaches as a part. A first street, or a stub from a gateway
/// that had none, therefore adds no error, although it changes what is found.
fn disconnection(before: &Layers, after: &Layers, mut findings: Vec<Finding>) -> Vec<Finding> {
    if findings.is_empty() {
        return findings;
    }
    let [was, now] =
        [before, after].map(|layers| with_context(layers, None, &Subject::City, connection));
    if now.parts <= was.parts {
        return Vec::new();
    }
    findings.retain(|finding| {
        finding.code != NODE_WITHOUT_STREET || !was.unreached.contains(&finding.features[0])
    });
    findings
}

/// The errors of `after` that `before` does not have, counting repeats, in the order of `after`.
/// Neither has a finding of the connection of the street graph.
///
/// Each error of `after` is paired with an error of `before` that is equal to it, then with one
/// that is the same fault, and then with one that hid it, and those left over are new.
pub(crate) fn added_errors(before: &[Finding], after: Vec<Finding>) -> Vec<Finding> {
    let mut unmatched: Vec<&Finding> = before.iter().collect();
    let mut after: Vec<Option<Finding>> = after.into_iter().map(Some).collect();
    let pairs: [fn(&Finding, &Finding) -> bool; 3] = [|old, new| old == new, same_fault, hid];
    for pair in pairs {
        for slot in &mut after {
            if let Some(new) = slot
                && let Some(i) = unmatched.iter().position(|old| pair(old, new))
            {
                unmatched.swap_remove(i);
                *slot = None;
            }
        }
    }
    after.into_iter().flatten().collect()
}

/// Whether `new` is the fault that `old` was: one with the same code of the same features. The
/// features of an unknown ruleset key do not say which key it is, so the message must be the same
/// too.
fn same_fault(old: &Finding, new: &Finding) -> bool {
    old.code == new.code
        && old.features == new.features
        && (new.code != UNKNOWN_RULESET_KEY || old.message == new.message)
}

/// Whether `new` was there before and `old` kept it from being found. A span of frontage beyond
/// the end of its street is not compared with its parcel's edge until the street is long enough.
fn hid(old: &Finding, new: &Finding) -> bool {
    old.code == SPAN_BEYOND_END
        && new.code == FRONTAGE_OFF_PARCEL_EDGE
        && old.features == new.features
        && old.numbers.get("index") == new.numbers.get("index")
}

/// The features of `layers` whose checks can read a street node or segment of `edited`.
fn affected(layers: &Layers, edited: &BTreeSet<Id>) -> BTreeSet<Subject> {
    let physical = &layers.physical;
    let region = &layers.region;
    let streets = &physical.streets;
    let mut found = BTreeSet::new();
    // A feature of another layer with an edited identifier has it twice.
    for id in edited {
        for layer in FeatureHandle::layers_of(layers, id) {
            let id = id.clone();
            found.insert(Subject::Feature { layer, id });
        }
    }
    let nodes: BTreeSet<Handle<StreetNode>> = edited
        .iter()
        .filter_map(|id| streets.nodes.handle(id))
        .collect();
    let mut segments: BTreeSet<Handle<StreetSegment>> = edited
        .iter()
        .filter_map(|id| streets.segments.handle(id))
        .collect();
    segments.extend(rows_that(&streets.segments, &mut found, |row, i| {
        nodes.contains(&row.from[i]) || nodes.contains(&row.to[i])
    }));

    rows_that(&region.gateways, &mut found, |row, i| {
        nodes.contains(&row.node[i])
    });
    rows_that(&physical.cadastre.parcels, &mut found, |row, i| {
        row.frontage[i].iter().any(|s| segments.contains(&s.along))
    });
    rows_that(&physical.structures, &mut found, |row, i| {
        row.entrances[i].iter().any(|e| segments.contains(&e.along))
    });
    rows_that(&region.tracts, &mut found, |row, i| {
        let mut works = row.protected_by[i].iter().chain(&row.flooded_by[i]);
        works.any(|work| matches!(work, TractWork::StreetSegment(h) if segments.contains(h)))
    });
    rows_that(&layers.gazetteer, &mut found, |row, i| {
        row.of[i].iter().any(|named| match named {
            Named::StreetNode(h) => nodes.contains(h),
            Named::StreetSegment(h) => segments.contains(h),
            _ => false,
        })
    });
    found
}

/// Adds to `found` the features of `table` for which `admit` returns true, given the columns of
/// a block and a slot within it, and returns their handles. It reads the columns in place, since
/// it goes through every feature of the layer.
fn rows_that<L: Layer, C: Columns + Clone>(
    table: &FeatureTable<L, C>,
    found: &mut BTreeSet<Subject>,
    admit: impl Fn(&C, usize) -> bool,
) -> Vec<Handle<L>> {
    let layer = layer_of::<L>();
    let mut handles = Vec::new();
    for (block, ids) in table.blocks() {
        let (_, columns) = block.columns();
        for (slot, id) in ids.iter().enumerate().take(block.slot_count()) {
            if let Some(handle) = block.handle(slot)
                && admit(columns, slot)
            {
                let id = id.clone();
                found.insert(Subject::Feature { layer, id });
                handles.push(handle);
            }
        }
    }
    handles
}
