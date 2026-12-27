//! The part of the street graph that a kind of traveller can use.

use std::cmp::Reverse;
use std::sync::OnceLock;

use tenure_core::geom::{Point, SpatialIndex};
use tenure_core::height_grid::HeightGrid;
use tenure_core::layers::streets::{StreetNode, StreetSegment, Streets};
use tenure_core::query::line_length;
use tenure_core::table::Handle;

use super::level::{Band, SegmentState, WHOLE, Way, level_distance, slope_factor};
use super::levy::{LevyPoints, Tolls};

/// The most segments of a network that meet at a node, so that a segment's place among them fits in
/// a byte with a value to spare.
pub(super) const MOST_ARMS: usize = 255;

/// The entry of an index by slot for a row that is not in the network.
const ABSENT: u32 = u32::MAX;

/// A node of a network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node {
    /// The street node.
    pub handle: Handle<StreetNode>,
    /// Where it is.
    pub at: Point,
}

/// A segment of a network. Its nodes are given by their positions in [`Network::nodes`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    /// The street segment.
    pub handle: Handle<StreetSegment>,
    /// The node it starts at.
    pub from: u32,
    /// The node it ends at.
    pub to: u32,
    /// Its measured length.
    pub length: u32,
    /// Its level distance, at least 1.
    pub level: u32,
}

/// A segment as it is met at one of its nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arm {
    /// The segment, by its position in [`Network::segments`].
    pub segment: u32,
    /// The node at its other end, by its position in [`Network::nodes`].
    pub to: u32,
    /// The level distance of the segment.
    pub level: u32,
    /// The measured length of the segment.
    pub length: u32,
    /// The position of the same segment among the arms of `to`.
    pub back: u8,
}

/// The part of the street graph that a kind of traveller can use, with the level distance of each
/// segment.
///
/// Its nodes and segments are in identifier order, and are referred to by their positions, which
/// change when the network is made again.
#[derive(Clone, Debug)]
pub struct Network {
    nodes: Vec<Node>,
    segments: Vec<Segment>,
    /// The position of each street segment in the network, by its slot in the city's table.
    segment_at: Vec<u32>,
    /// The position of each street node in the network, by its slot in the city's table.
    node_at: Vec<u32>,
    /// Where the arms of each node start among `arms`, and where the last node's end.
    starts: Vec<u32>,
    arms: Vec<Arm>,
    /// The least factor for works of its segments, or 1000 if none is less.
    least_works: u32,
    tolls: Tolls,
    /// The box of each segment, by its position, once a place has been looked for among them.
    pub(super) boxes: OnceLock<SpatialIndex<usize>>,
}

impl Network {
    /// The foot network: every open segment on land, over the ground of `heights`, with the state
    /// that `state` gives each segment.
    ///
    /// As in every network, a segment whose first or second node already has 255 segments, in
    /// identifier order, is left out.
    pub fn foot(
        streets: &Streets,
        heights: &HeightGrid,
        state: impl Fn(Handle<StreetSegment>) -> SegmentState,
    ) -> Self {
        Self::of(streets, heights, state, |state| state.way == Way::Land)
    }

    /// The cart network, given the nodes of the city's gateways: the open segments on land that
    /// every cart can use, in the parts that carriage goes to. It is `None` if every cart can use
    /// all the open segments on land, so that carts use the foot network, and has no segments if
    /// there are none that every cart can use.
    pub fn cart(
        streets: &Streets,
        heights: &HeightGrid,
        gateways: &[Handle<StreetNode>],
        state: impl Fn(Handle<StreetSegment>) -> SegmentState,
    ) -> Option<Self> {
        let mut segments = streets.segments.index().iter().map(|(_, segment)| segment);
        let kept_out = segments.any(|segment| {
            let state = state(segment);
            state.way == Way::Land && !state.carts
        });
        kept_out.then(|| {
            Self::served(streets, heights, gateways, &state, |state| {
                state.way == Way::Land && state.carts
            })
        })
    }

    /// The water network, given the nodes of the city's gateways: the open segments on water, in
    /// the parts that carriage goes to, or `None` if there are none. Slope and crowding don't
    /// change its level distances.
    pub fn water(
        streets: &Streets,
        heights: &HeightGrid,
        gateways: &[Handle<StreetNode>],
        state: impl Fn(Handle<StreetSegment>) -> SegmentState,
    ) -> Option<Self> {
        let network = Self::served(streets, heights, gateways, state, |state| {
            state.way == Way::Water
        });
        (!network.segments.is_empty()).then_some(network)
    }

    /// The segments whose state `wanted` takes, in the parts that carriage goes to: those that have
    /// the node of a gateway or, if none has, the one with the most nodes, the first among equals.
    fn served(
        streets: &Streets,
        heights: &HeightGrid,
        gateways: &[Handle<StreetNode>],
        state: impl Fn(Handle<StreetSegment>) -> SegmentState,
        wanted: impl Fn(&SegmentState) -> bool,
    ) -> Self {
        let whole = Self::of(streets, heights, &state, wanted);
        let (part, parts) = whole.pieces(|_, _| true);
        let mut served = vec![false; parts];
        for node in gateways.iter().filter_map(|&gateway| whole.node(gateway)) {
            served[part[node as usize]] = true;
        }
        if !served.contains(&true) {
            let mut sizes = vec![0_usize; parts];
            part.iter().for_each(|&part| sizes[part] += 1);
            if let Some(largest) = (0..parts).min_by_key(|&part| Reverse(sizes[part])) {
                served[largest] = true;
            }
        }
        if !served.contains(&false) {
            return whole;
        }
        // The same again, with every other segment closed.
        let state = |handle| {
            let segment = whole.segment(handle).map(|at| whole.segments[at as usize]);
            let served = segment.is_some_and(|segment| served[part[segment.from as usize]]);
            let state = state(handle);
            let way = if served { state.way } else { Way::Closed };
            SegmentState { way, ..state }
        };
        Self::of(streets, heights, state, |state| state.way != Way::Closed)
    }

    /// The segments whose state `wanted` takes, and their nodes.
    fn of(
        streets: &Streets,
        heights: &HeightGrid,
        state: impl Fn(Handle<StreetSegment>) -> SegmentState,
        wanted: impl Fn(&SegmentState) -> bool,
    ) -> Self {
        let point = |node| {
            let (_, (at, _)) = streets.nodes.get(node).expect("a segment's nodes exist");
            at
        };
        // The segments, whose nodes are filled in once the nodes are known.
        let mut arms_at = vec![0; streets.nodes.slot_count()];
        let mut found = Vec::new();
        let mut least_works = 1000;
        for (_, handle) in streets.segments.index().iter() {
            let mut state = state(handle);
            if !wanted(&state) {
                continue;
            }
            let (_, row) = streets.segments.get(handle).expect("the index is current");
            if row.from != row.to {
                let slots = [row.from.slot(), row.to.slot()];
                if slots.iter().any(|&slot| arms_at[slot] == MOST_ARMS) {
                    continue;
                }
                slots.iter().for_each(|&slot| arms_at[slot] += 1);
            }
            least_works = state.works.min(least_works);
            let line = line(point(row.from), &row.via, point(row.to));
            let length = line_length(&line);
            let slope = if state.way == Way::Water {
                state.band = Band::Free;
                WHOLE
            } else {
                slope_factor(&line, length, heights, state.carried)
            };
            let length = u32::try_from(length).unwrap_or(u32::MAX);
            let segment = Segment {
                handle,
                from: ABSENT,
                to: ABSENT,
                length,
                level: level_distance(length, slope, state),
            };
            found.push((segment, row.from, row.to));
        }

        let mut node_at = vec![ABSENT; streets.nodes.slot_count()];
        for (_, from, to) in &found {
            node_at[from.slot()] = 0;
            node_at[to.slot()] = 0;
        }
        let mut nodes = Vec::new();
        for (_, handle) in streets.nodes.index().iter() {
            if node_at[handle.slot()] != ABSENT {
                node_at[handle.slot()] = position(nodes.len());
                let at = point(handle);
                nodes.push(Node { handle, at });
            }
        }
        let mut segment_at = vec![ABSENT; streets.segments.slot_count()];
        let mut segments = Vec::with_capacity(found.len());
        for (segment, from, to) in found {
            segment_at[segment.handle.slot()] = position(segments.len());
            segments.push(Segment {
                from: node_at[from.slot()],
                to: node_at[to.slot()],
                ..segment
            });
        }
        let (starts, arms) = arms(nodes.len(), &segments);
        Self {
            nodes,
            segments,
            segment_at,
            node_at,
            starts,
            arms,
            least_works,
            tolls: Tolls::default(),
            boxes: OnceLock::new(),
        }
    }

    /// The network with those of the city's levy points that are on it.
    #[must_use]
    pub fn with_levies(mut self, points: &LevyPoints) -> Self {
        self.tolls = Tolls::new(&self, points);
        self
    }

    /// Its levy points.
    pub(super) fn tolls(&self) -> &Tolls {
        &self.tolls
    }

    /// The nodes that its segments join, in identifier order.
    #[must_use]
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// Its segments, in identifier order.
    #[must_use]
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    /// The segments that lead from the node at `node` to another, in identifier order.
    #[must_use]
    pub fn arms(&self, node: u32) -> &[Arm] {
        let node = node as usize;
        &self.arms[self.starts[node] as usize..self.starts[node + 1] as usize]
    }

    /// The least factor for works of its segments, in thousandths, or 1000 if none is less. No way
    /// is shorter than the straight line multiplied by it.
    pub(super) fn least_works(&self) -> u32 {
        self.least_works
    }

    /// The position of a street segment, if it is in the network.
    #[must_use]
    pub fn segment(&self, handle: Handle<StreetSegment>) -> Option<u32> {
        let at = *self.segment_at.get(handle.slot())?;
        (at != ABSENT && self.segments[at as usize].handle == handle).then_some(at)
    }

    /// The position of a street node, if it is in the network.
    #[must_use]
    pub fn node(&self, handle: Handle<StreetNode>) -> Option<u32> {
        let at = *self.node_at.get(handle.slot())?;
        (at != ABSENT && self.nodes[at as usize].handle == handle).then_some(at)
    }

    /// The pieces that the nodes are in, numbered in the order of the first node of each, and how
    /// many there are. An arm joins a node to the one it leads to if `joins` says so of the two.
    pub(super) fn pieces(&self, joins: impl Fn(usize, &Arm) -> bool) -> (Vec<usize>, usize) {
        let mut piece = vec![usize::MAX; self.nodes.len()];
        let mut pieces = 0;
        let mut waiting = Vec::new();
        for start in 0..piece.len() {
            if piece[start] != usize::MAX {
                continue;
            }
            piece[start] = pieces;
            waiting.push(start);
            while let Some(node) = waiting.pop() {
                for arm in self.arms(position(node)) {
                    let to = arm.to as usize;
                    if piece[to] == usize::MAX && joins(node, arm) {
                        piece[to] = pieces;
                        waiting.push(to);
                    }
                }
            }
            pieces += 1;
        }
        (piece, pieces)
    }
}

/// The centreline of a segment.
pub(super) fn line(from: Point, via: &[Point], to: Point) -> Vec<Point> {
    let mut line = Vec::with_capacity(via.len() + 2);
    line.push(from);
    line.extend_from_slice(via);
    line.push(to);
    line
}

/// A position in a list, which is below 2³² because the list has no more rows than a table.
fn position(at: usize) -> u32 {
    u32::try_from(at).expect("a table has fewer than 2³² rows")
}

/// The arms of each of `nodes` nodes one after another, with where each node's start and the end.
/// A segment from a node back to itself leads nowhere, and is not an arm.
fn arms(nodes: usize, segments: &[Segment]) -> (Vec<u32>, Vec<Arm>) {
    let leading = || segments.iter().zip(0..).filter(|(s, _)| s.from != s.to);
    let mut starts = vec![0; nodes + 1];
    for (segment, _) in leading() {
        starts[segment.from as usize + 1] += 1;
        starts[segment.to as usize + 1] += 1;
    }
    for node in 0..nodes {
        starts[node + 1] += starts[node];
    }
    let mut next = starts.clone();
    let none = Arm {
        segment: 0,
        to: 0,
        level: 0,
        length: 0,
        back: 0,
    };
    let mut arms = vec![none; starts[nodes] as usize];
    for (ends, segment) in leading() {
        let nodes = [ends.from as usize, ends.to as usize];
        let at = nodes.map(|node| next[node]);
        // A node has 255 arms at most.
        let back = [0, 1].map(|end| (at[end] - starts[nodes[end]]) as u8);
        for (end, to) in [(0, ends.to), (1, ends.from)] {
            arms[at[end] as usize] = Arm {
                segment,
                to,
                level: ends.level,
                length: ends.length,
                back: back[1 - end],
            };
            next[nodes[end]] += 1;
        }
    }
    (starts, arms)
}
