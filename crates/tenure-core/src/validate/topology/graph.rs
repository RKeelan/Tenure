//! The street graph as a whole: the nodes that must be reached, at gateways, gates, entrances and
//! frontages, lie in one connected part of it. It is a check of the city.

use std::collections::{BTreeMap, BTreeSet};

use super::{Context, STREET_GRAPH_DISCONNECTED, count};
use crate::document::Id;
use crate::finding::{Finding, Severity};
use crate::layers::streets::StreetSegment;
use crate::table::Handle;

/// The parts of a graph, by union and find.
struct Parts(Vec<usize>);

impl Parts {
    /// The part of node `i`, as the least node it has been joined to so far.
    fn find(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    /// Joins the parts of nodes `a` and `b`.
    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        self.0[a.max(b)] = a.min(b);
    }
}

/// Reports a street graph whose gateway nodes, gate nodes, and nodes of segments with entrances
/// or frontage, lie in more than one connected part. Every segment joins its nodes, whatever its
/// kind, and a node with no segments is not reported.
pub(super) fn check(context: &mut Context<'_>) -> Vec<Finding> {
    let layers = context.layers();
    let physical = &layers.physical;
    let nodes = &physical.streets.nodes;
    let segments = &physical.streets.segments;

    let ids: Vec<Id> = nodes.index().iter().map(|(id, _)| id.clone()).collect();
    let index: BTreeMap<&Id, usize> = ids.iter().enumerate().map(|(i, id)| (id, i)).collect();
    let mut parts = Parts((0..ids.len()).collect());
    let mut joined = vec![false; ids.len()];
    let mut needed = vec![false; ids.len()];
    let node_of = |handle| nodes.id(handle).map(|id| index[id]);

    for (_, handle) in nodes.index().iter() {
        if let Some((_, (_, gate))) = context.get(nodes, handle)
            && gate.is_some()
            && let Some(i) = node_of(handle)
        {
            needed[i] = true;
        }
    }
    for (_, handle) in layers.region.gateways.index().iter() {
        if let Some((_, gateway)) = context.get(&layers.region.gateways, handle)
            && let Some(i) = node_of(gateway.node)
        {
            needed[i] = true;
        }
    }
    // The segments that entrances and frontages lie along.
    let mut served: BTreeSet<Handle<StreetSegment>> = BTreeSet::new();
    for (_, handle) in physical.structures.index().iter() {
        if let Some((_, row)) = context.get(&physical.structures, handle) {
            served.extend(row.entrances.iter().map(|entrance| entrance.along));
        }
    }
    for (_, handle) in physical.cadastre.parcels.index().iter() {
        if let Some((_, row)) = context.get(&physical.cadastre.parcels, handle) {
            served.extend(row.frontage.iter().map(|span| span.along));
        }
    }
    for (_, handle) in segments.index().iter() {
        let Some((_, row)) = context.get(segments, handle) else {
            continue;
        };
        let (Some(from), Some(to)) = (node_of(row.from), node_of(row.to)) else {
            continue;
        };
        parts.join(from, to);
        joined[from] = true;
        joined[to] = true;
        if served.contains(&handle) {
            needed[from] = true;
            needed[to] = true;
        }
    }

    // The needed nodes of each part, in identifier order, by the part's least node.
    let mut by_part: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in (0..ids.len()).filter(|&i| needed[i] && joined[i]) {
        by_part.entry(parts.find(i)).or_default().push(i);
    }
    if by_part.len() < 2 {
        return Vec::new();
    }
    let mut groups: Vec<Vec<usize>> = by_part.into_values().collect();
    groups.sort_by_key(|group| group[0]);
    // The part with the most needed nodes is kept, the first of those with the most by its least
    // identifier.
    let most = groups.iter().map(Vec::len).max().expect("there are parts");
    let main = groups
        .iter()
        .position(|group| group.len() == most)
        .expect("a part has the most");
    let kept = groups.remove(main);
    let cut_off: Vec<String> = groups
        .iter()
        .map(|group| {
            let list: Vec<String> = group.iter().map(|&i| format!("`{}`", ids[i])).collect();
            list.join(", ")
        })
        .collect();
    let others = match kept.len() - 1 {
        0 => String::new(),
        1 => " and 1 other".to_owned(),
        n => format!(" and {n} others"),
    };
    let message = format!(
        "The street graph is in {} parts, and every gateway, gate, entrance and frontage must be \
         reached from every other. The nodes {} are not joined by streets to `{}`{others}. Join \
         the parts with street segments.",
        groups.len() + 1,
        cut_off.join("; "),
        ids[kept[0]]
    );
    let features = groups.iter().flatten().map(|&i| ids[i].clone()).collect();
    vec![
        Finding::new(
            Severity::Error,
            STREET_GRAPH_DISCONNECTED,
            features,
            message,
        )
        .with("parts", count(groups.len() + 1)),
    ]
}
