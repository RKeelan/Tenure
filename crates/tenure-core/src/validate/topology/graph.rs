//! The street graph as a whole: a street reaches every gate and gateway, and the nodes that must
//! be reached, at gateways, gates, entrances and frontages, lie in one connected part of it. It is
//! a check of the city.

use std::collections::{BTreeMap, BTreeSet};

use super::{Context, NODE_WITHOUT_STREET, STREET_GRAPH_DISCONNECTED, count};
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

/// The street graph of a city, with what each of its nodes must do.
struct Graph {
    /// The nodes, in identifier order. The lists below are indexed as this one is.
    ids: Vec<Id>,
    /// The connected parts. Every segment joins its nodes, whatever its kind.
    parts: Parts,
    /// Whether the node must be reached: it has a gate or a gateway, or is an end of a segment
    /// with entrances or frontage.
    needed: Vec<bool>,
    /// Whether a segment joins the node to a node.
    joined: Vec<bool>,
    /// Whether a segment starts or ends at the node, even one whose other node is gone.
    reached: Vec<bool>,
    /// The gate and the gateways of each node with any.
    ways: BTreeMap<usize, Vec<Id>>,
}

/// How far a street graph is from joining the nodes that must be reached.
pub(in crate::validate) struct Connection {
    /// The number of parts with a node that must be reached. A node that no segment joins to
    /// another is a part of its own, in a city with no streets too.
    pub parts: usize,
    /// The nodes of gates and gateways at which no segment starts or ends.
    pub unreached: BTreeSet<Id>,
}

/// The connection of the street graph of the city of `context`.
pub(in crate::validate) fn connection(context: &mut Context<'_>) -> Connection {
    let mut graph = graph(context);
    let needed = (0..graph.ids.len()).filter(|&i| graph.needed[i]);
    let parts: BTreeSet<usize> = needed.map(|i| graph.parts.find(i)).collect();
    let unreached = graph.ways.keys().filter(|&&i| !graph.reached[i]);
    Connection {
        parts: parts.len(),
        unreached: unreached.map(|&i| graph.ids[i].clone()).collect(),
    }
}

/// Reads the street graph of the city of `context`.
fn graph(context: &mut Context<'_>) -> Graph {
    let layers = context.layers();
    let physical = &layers.physical;
    let nodes = &physical.streets.nodes;
    let segments = &physical.streets.segments;

    let ids: Vec<Id> = nodes.index().iter().map(|(id, _)| id.clone()).collect();
    let index: BTreeMap<&Id, usize> = ids.iter().enumerate().map(|(i, id)| (id, i)).collect();
    let mut parts = Parts((0..ids.len()).collect());
    let mut joined = vec![false; ids.len()];
    let mut needed = vec![false; ids.len()];
    let mut reached = vec![false; ids.len()];
    let mut ways: BTreeMap<usize, Vec<Id>> = BTreeMap::new();
    let node_of = |handle| nodes.id(handle).map(|id| index[id]);

    for (_, handle) in nodes.index().iter() {
        if let Some((_, (_, gate))) = context.get(nodes, handle)
            && let Some(gate) = gate
            && let Some(i) = node_of(handle)
        {
            needed[i] = true;
            // A gate that is gone is a dangling reference.
            if let Some(id) = physical.fortifications.id(gate) {
                ways.entry(i).or_default().push(id.clone());
            }
        }
    }
    for (id, handle) in layers.region.gateways.index().iter() {
        if let Some((_, gateway)) = context.get(&layers.region.gateways, handle)
            && let Some(i) = node_of(gateway.node)
        {
            needed[i] = true;
            ways.entry(i).or_default().push(id.clone());
        }
    }
    // Whether an entrance or a frontage lies along each segment, by slot. The city is checked again
    // after every edit, so the structures and parcels read here are not recorded, and their
    // columns are read in place, since a large city has many.
    let mut served = vec![false; segments.slot_count()];
    let mut serve = |segment: Handle<StreetSegment>| {
        if segments.contains(segment) {
            served[segment.slot()] = true;
        }
    };
    for (block, _) in physical.structures.blocks() {
        let (_, columns) = block.columns();
        for slot in (0..block.slot_count()).filter(|&slot| block.is_live(slot)) {
            let entrances = &columns.entrances[slot];
            entrances.iter().for_each(|entrance| serve(entrance.along));
        }
    }
    for (block, _) in physical.cadastre.parcels.blocks() {
        let (_, columns) = block.columns();
        for slot in (0..block.slot_count()).filter(|&slot| block.is_live(slot)) {
            let frontage = &columns.frontage[slot];
            frontage.iter().for_each(|span| serve(span.along));
        }
    }
    for (_, handle) in segments.index().iter() {
        let Some((_, row)) = context.get(segments, handle) else {
            continue;
        };
        let (from, to) = (node_of(row.from), node_of(row.to));
        for i in [from, to].into_iter().flatten() {
            reached[i] = true;
        }
        let (Some(from), Some(to)) = (from, to) else {
            continue;
        };
        parts.join(from, to);
        joined[from] = true;
        joined[to] = true;
        if served[handle.slot()] {
            needed[from] = true;
            needed[to] = true;
        }
    }

    drop(index);
    Graph {
        ids,
        parts,
        needed,
        joined,
        reached,
        ways,
    }
}

/// Reports each node of a gate or gateway at which no segment starts or ends, in a city with
/// segments, and a street graph whose gateway nodes, gate nodes, and nodes of segments with
/// entrances or frontage, lie in more than one connected part. A node with no segments is not a
/// part.
pub(super) fn check(context: &mut Context<'_>) -> Vec<Finding> {
    let Graph {
        ids,
        mut parts,
        needed,
        joined,
        reached,
        ways,
    } = graph(context);
    let mut findings = Vec::new();
    // A city with no streets is drawn without them, as a hamlet may be.
    if reached.contains(&true) {
        let unreached = ways.into_iter().filter(|&(i, _)| !reached[i]);
        findings.extend(unreached.map(|(i, ways)| without_street(&ids[i], ways)));
    }

    // The needed nodes of each part, in identifier order, by the part's least node.
    let mut by_part: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in (0..ids.len()).filter(|&i| needed[i] && joined[i]) {
        by_part.entry(parts.find(i)).or_default().push(i);
    }
    if by_part.len() < 2 {
        return findings;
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
    let finding = Finding::new(
        Severity::Error,
        STREET_GRAPH_DISCONNECTED,
        features,
        message,
    );
    findings.push(finding.with("parts", count(groups.len() + 1)));
    findings
}

/// The finding that no street segment reaches `node`, the street node of `ways`, a gate and
/// gateways.
fn without_street(node: &Id, ways: Vec<Id>) -> Finding {
    let list: Vec<String> = ways.iter().map(|id| format!("`{id}`")).collect();
    let message = format!(
        "No street segment starts or ends at the street node `{node}` of {}, so no street leads \
         there. Join the node to the streets with a street segment.",
        list.join(", ")
    );
    let features = [node.clone()].into_iter().chain(ways).collect();
    Finding::new(Severity::Error, NODE_WITHOUT_STREET, features, message)
}
