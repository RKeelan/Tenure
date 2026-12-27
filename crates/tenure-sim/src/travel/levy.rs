//! The points of the city where goods owe a levy for passing, and the lists of those on the ways of
//! a network.
//!
//! A list is held as its first point and the number of the list of the rest, so ways that end alike
//! share what they have in common, and ways with the same points have the same number.

use std::collections::BTreeMap;

use tenure_core::document::Id;
use tenure_core::layers::PhysicalLayers;
use tenure_core::layers::fortifications::Fortification;
use tenure_core::layers::streets::{StreetNode, StreetSegment};
use tenure_core::ruleset::levies::{LevyBase, LevyEvent, TollPoint};
use tenure_core::ruleset::mechanisms::Mechanisms;
use tenure_core::table::Handle;

use super::level::SegmentState;
use super::network::Network;

/// A point where goods owe a levy for passing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LevyPoint {
    /// A gate, at every node where a street passes through it.
    Gate {
        /// The gate.
        gate: Handle<Fortification>,
        /// The gate's kind of work.
        work: Id,
    },
    /// A work on a segment, such as a bridge.
    Work {
        /// The segment.
        segment: Handle<StreetSegment>,
        /// The kind of work.
        work: Id,
    },
    /// All the segments of a kind of leg together.
    Leg {
        /// The kind of leg.
        kind: Id,
    },
}

/// The levy points of a city, which are numbered from 0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LevyPoints {
    points: Vec<LevyPoint>,
    /// The nodes with a point, and its number.
    nodes: Vec<(Handle<StreetNode>, u32)>,
    /// The segments with a point, and its number, once for each of their points.
    segments: Vec<(Handle<StreetSegment>, u32)>,
}

impl LevyPoints {
    /// The points of every levy on passage that the ruleset declares, whether or not a switch or a
    /// jurisdiction leaves goods owing it, given the state of each segment.
    #[must_use]
    pub fn new(
        mechanisms: &Mechanisms,
        city: &PhysicalLayers,
        state: impl Fn(Handle<StreetSegment>) -> SegmentState,
    ) -> Self {
        let (mut works, mut legs) = (Vec::new(), Vec::new());
        for levy in &mechanisms.levies.levies {
            if let LevyBase::Event(event) = &levy.base
                && let LevyEvent::Passage { point } = &event.event
            {
                match point {
                    TollPoint::Work { work } => works.push(work),
                    TollPoint::Leg { leg_kind } => legs.push(leg_kind),
                }
            }
        }
        let kinds = mechanisms.markets.legs.iter().flat_map(|legs| &legs.kinds);
        let kinds: Vec<Option<&Id>> = kinds
            .map(|kind| legs.contains(&&kind.id).then_some(&kind.id))
            .collect();

        let mut points = Self::default();
        let streets = &city.streets;
        for (_, node) in streets.nodes.index().iter() {
            let (_, (_, gate)) = streets.nodes.get(node).expect("the index is current");
            if let Some(gate) = gate
                && let Some((_, row)) = city.fortifications.get(gate)
                && works.contains(&&row.kind)
            {
                points.add_gate(node, gate, row.kind);
            }
        }
        for (_, segment) in streets.segments.index().iter() {
            let (_, mut row) = streets.segments.get(segment).expect("the index is current");
            row.works.sort_unstable();
            for work in row.works {
                if works.contains(&&work) {
                    points.add_work(segment, work);
                }
            }
            let kind = kinds.get(usize::from(state(segment).leg));
            if let Some(&Some(kind)) = kind {
                points.add_leg(segment, kind);
            }
        }
        points
    }

    /// Adds a node to the point of its gate.
    pub(super) fn add_gate(
        &mut self,
        node: Handle<StreetNode>,
        gate: Handle<Fortification>,
        work: Id,
    ) {
        let point = self.add(LevyPoint::Gate { gate, work });
        self.nodes.push((node, point));
    }

    /// Adds the point of a work on a segment.
    pub(super) fn add_work(&mut self, segment: Handle<StreetSegment>, work: Id) {
        let point = self.add(LevyPoint::Work { segment, work });
        self.segments.push((segment, point));
    }

    /// Adds a segment to the point of its kind of leg.
    pub(super) fn add_leg(&mut self, segment: Handle<StreetSegment>, kind: &Id) {
        let point = self.add(LevyPoint::Leg { kind: kind.clone() });
        self.segments.push((segment, point));
    }

    /// The number of a point, which is a new one unless the city has the point already.
    fn add(&mut self, point: LevyPoint) -> u32 {
        let known = self.points.iter().position(|other| *other == point);
        let number = known.unwrap_or(self.points.len());
        if known.is_none() {
            self.points.push(point);
        }
        u32::try_from(number).expect("a city has fewer than 2³² points")
    }

    /// The point of a number.
    pub(super) fn point(&self, number: u32) -> &LevyPoint {
        &self.points[number as usize]
    }
}

/// Adds to `passed` the points that goods pass next, but for those that they have passed already.
pub(super) fn join(passed: &mut Vec<u32>, next: impl IntoIterator<Item = u32>) {
    for point in next {
        if !passed.contains(&point) {
            passed.push(point);
        }
    }
}

/// The levy points that are on a network, by the positions of its nodes and segments.
#[derive(Clone, Debug, Default)]
pub(super) struct Tolls {
    /// The nodes with a point, and its number, in order.
    nodes: Vec<(u32, u32)>,
    /// The segments with points, and the number of each point, in order.
    segments: Vec<(u32, u32)>,
    /// Whether each segment divides zones, because it has the point of a work or leads to a gate's
    /// node with a point. It is empty if none does.
    divides: Vec<bool>,
}

impl Tolls {
    pub fn new(network: &Network, points: &LevyPoints) -> Self {
        let nodes = points.nodes.iter();
        let nodes = nodes.filter_map(|&(node, point)| Some((network.node(node)?, point)));
        let mut nodes: Vec<(u32, u32)> = nodes.collect();
        nodes.sort_unstable();
        let segments = points.segments.iter();
        let segments = segments.filter_map(|&(at, point)| Some((network.segment(at)?, point)));
        let mut segments: Vec<(u32, u32)> = segments.collect();
        segments.sort_unstable();
        let of_leg = |number: u32| matches!(points.point(number), LevyPoint::Leg { .. });

        let of_works = segments.iter().filter(|&&(_, point)| !of_leg(point));
        let of_works = of_works.map(|&(segment, _)| segment);
        let to_gates = nodes.iter().flat_map(|&(node, _)| network.arms(node));
        let dividing: Vec<u32> = of_works.chain(to_gates.map(|arm| arm.segment)).collect();
        let mut divides = Vec::new();
        if !dividing.is_empty() {
            divides = vec![false; network.segments().len()];
            dividing.iter().for_each(|&at| divides[at as usize] = true);
        }
        Self {
            nodes,
            segments,
            divides,
        }
    }

    /// Whether the network has no levy points.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty() && self.segments.is_empty()
    }

    /// Whether some segment divides zones.
    pub fn divide(&self) -> bool {
        !self.divides.is_empty()
    }

    /// Whether a segment divides zones.
    pub fn divides(&self, segment: u32) -> bool {
        self.divide() && self.divides[segment as usize]
    }

    /// The nodes that are gates' with a point, in order.
    pub fn gates(&self) -> impl Iterator<Item = u32> + '_ {
        self.nodes.iter().map(|&(node, _)| node)
    }

    /// The point at a node.
    pub fn at_node(&self, node: u32) -> Option<u32> {
        let at = self.nodes.binary_search_by_key(&node, |&(node, _)| node);
        at.ok().map(|at| self.nodes[at].1)
    }

    /// The points on a segment.
    pub fn on_segment(&self, segment: u32) -> impl DoubleEndedIterator<Item = u32> + '_ {
        let start = self.segments.partition_point(|&(at, _)| at < segment);
        let end = self.segments.partition_point(|&(at, _)| at <= segment);
        self.segments[start..end].iter().map(|&(_, point)| point)
    }
}

/// The number of the list without points.
pub(super) const NO_POINTS: u32 = 0;

/// Lists of levy points, numbered from 1.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Lists(Vec<(u32, u32)>);

impl Lists {
    /// The points of a list, in order.
    pub fn points(&self, list: u32) -> impl Iterator<Item = u32> + '_ {
        let mut list = list;
        std::iter::from_fn(move || {
            let &(point, rest) = self.0.get(list.checked_sub(1)? as usize)?;
            list = rest;
            Some(point)
        })
    }
}

/// Makes the lists of the ways of a network.
pub(super) struct ListMaker<'a> {
    network: &'a Network,
    lists: Lists,
    /// The number of each list, by its first point and the list of the rest.
    numbers: BTreeMap<(u32, u32), u32>,
    /// Whether each node has a point.
    nodes: Vec<bool>,
    /// Whether each segment has points.
    segments: Vec<bool>,
    /// The lists of the nodes on the ways to one centre, where they are known.
    known: Vec<Option<u32>>,
    /// The nodes and segments of a way whose lists are not known yet.
    way: Vec<(u32, u32)>,
}

impl<'a> ListMaker<'a> {
    pub fn new(network: &'a Network) -> Self {
        let tolls = network.tolls();
        let mut nodes = vec![false; network.nodes().len()];
        tolls.gates().for_each(|node| nodes[node as usize] = true);
        let mut segments = vec![false; network.segments().len()];
        let tolled = tolls.segments.iter();
        tolled.for_each(|&(segment, _)| segments[segment as usize] = true);
        Self {
            known: vec![None; nodes.len()],
            network,
            lists: Lists::default(),
            numbers: BTreeMap::new(),
            nodes,
            segments,
            way: Vec::new(),
        }
    }

    pub fn finish(self) -> Lists {
        self.lists
    }

    /// The list of a point and then those of `rest`, but for the same point.
    fn first(&mut self, point: u32, rest: u32) -> u32 {
        if !self.lists.points(rest).any(|other| other == point) {
            return self.put(point, rest);
        }
        let others = self.lists.points(rest).filter(|&other| other != point);
        let others: Vec<u32> = others.collect();
        let others = others.into_iter().rev();
        let rest = others.fold(NO_POINTS, |rest, other| self.put(other, rest));
        self.put(point, rest)
    }

    /// The list of a point and then those of `rest`, which doesn't have it.
    fn put(&mut self, point: u32, rest: u32) -> u32 {
        *self.numbers.entry((point, rest)).or_insert_with(|| {
            self.lists.0.push((point, rest));
            u32::try_from(self.lists.0.len()).expect("a network has fewer than 2³² lists")
        })
    }

    /// The list of a way that starts at a node and goes no farther, or on by `rest`.
    pub fn at_node(&mut self, node: u32, rest: u32) -> u32 {
        if !self.nodes[node as usize] {
            return rest;
        }
        let point = self.network.tolls().at_node(node);
        point.map_or(rest, |point| self.first(point, rest))
    }

    /// The list of a way that starts at a node and goes along a segment to a way of the list `rest`.
    pub fn along(&mut self, node: u32, segment: u32, rest: u32) -> u32 {
        let mut list = rest;
        if self.segments[segment as usize] {
            let network = self.network;
            for point in network.tolls().on_segment(segment).rev() {
                list = self.first(point, list);
            }
        }
        self.at_node(node, list)
    }

    /// Forgets the ways to the last centre.
    pub fn start(&mut self) {
        self.known.fill(None);
    }

    /// The list of the way that the next steps `next` give from a node to the centre.
    pub fn follow(&mut self, next: &[u8], from: u32) -> u32 {
        let mut node = from;
        let mut list = loop {
            if let Some(list) = self.known[node as usize] {
                break list;
            }
            let step = usize::from(next[node as usize]);
            let Some(arm) = self.network.arms(node).get(step) else {
                let list = self.at_node(node, NO_POINTS);
                self.known[node as usize] = Some(list);
                break list;
            };
            self.way.push((node, arm.segment));
            node = arm.to;
        };
        while let Some((node, segment)) = self.way.pop() {
            list = self.along(node, segment, list);
            self.known[node as usize] = Some(list);
        }
        list
    }
}
