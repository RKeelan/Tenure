//! The zones of a network: connected sets of nodes that lie near each other, each with a centre.

use tenure_core::geom::COORD_LIMIT;
use tenure_core::plane::Plane;

use super::network::{Network, Segment};

/// The most zones of the foot network.
pub(super) const MOST_FOOT_ZONES: usize = 500;

/// The most zones of the cart network, and of the water network.
pub(super) const MOST_CARRIAGE_ZONES: usize = 250;

/// The zone of a node that has none, in a network of more separate parts than it may have zones.
const NONE: u16 = u16::MAX;

/// The side of the first cells tried, in metres.
const FIRST_SIDE: u32 = 8;

/// The greatest side of the cells, in metres. It spans every place that a city may have, and all of
/// them are then in one cell.
pub(super) const GREATEST_SIDE: u32 = (2 * COORD_LIMIT.unsigned_abs()).div_ceil(10);

/// How the nodes of a network are grouped into zones. A run keeps it, so that a small change to the
/// streets does not move every zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grouping {
    /// Each node is a zone.
    Nodes,
    /// The nodes are grouped by square cells of a side in metres, and levy points divide zones.
    Cells(u32),
    /// The same, but levy points don't divide zones, since there would be too many.
    Undivided(u32),
}

/// The zones of a network, numbered from 0 in the order of the first node of each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Zones {
    pub grouping: Grouping,
    /// The zone of each node.
    of: Vec<u16>,
    /// The node at the centre of each zone.
    pub centres: Vec<u32>,
    /// For each zone, itself and the zones that touch it, in order.
    pub near: Vec<Vec<u16>>,
    /// The gates' nodes that are zones by themselves because they have a levy point, in order.
    gates: Vec<u32>,
}

impl Zones {
    /// Groups the nodes of `network`, which lies on `plane`, into at most `most` zones, or as `kept`
    /// says while that makes less than a tenth more.
    pub fn new(network: &Network, plane: &Plane, most: usize, kept: Option<Grouping>) -> Self {
        let limit = most + most / 10;
        let nodes = network.nodes().len();
        // Whether zones may still be fewer if levy points don't divide them.
        let fewer = |divided: bool| divided && network.tolls().divide();
        let grouped = |side: u32, divided: bool| {
            let (of, count) = group(network, plane, side, divided);
            if side >= GREATEST_SIDE && count > most && !fewer(divided) {
                // Each separate part is a zone now.
                largest(&of, count, most)
            } else {
                (of, count)
            }
        };
        // Levy points divide zones again once there is room for that.
        if let Some(Grouping::Undivided(side)) = kept {
            let (of, count) = grouped(side, true);
            if count <= most {
                return Self::describe(network, Grouping::Cells(side), &of, count);
            }
        }
        match kept {
            Some(Grouping::Nodes) if nodes < limit => return Self::of_nodes(network),
            Some(kept @ (Grouping::Cells(side) | Grouping::Undivided(side))) => {
                let (of, count) = grouped(side, kept == Grouping::Cells(side));
                if count < limit {
                    return Self::describe(network, kept, &of, count);
                }
            }
            _ => {}
        }
        if nodes <= most {
            return Self::of_nodes(network);
        }
        // No cells give fewer zones than the greatest, which has one for each separate part.
        let few = |divided: bool| group(network, plane, GREATEST_SIDE, divided).1 <= most;
        let divided = few(true) || !fewer(true);
        let mut side = if few(divided) {
            FIRST_SIDE
        } else {
            GREATEST_SIDE
        };
        loop {
            let (of, count) = grouped(side, divided);
            if count <= most {
                let grouping = if divided {
                    Grouping::Cells(side)
                } else {
                    Grouping::Undivided(side)
                };
                return Self::describe(network, grouping, &of, count);
            }
            side = (side + side.div_ceil(32)).min(GREATEST_SIDE);
        }
    }

    fn of_nodes(network: &Network) -> Self {
        let count = network.nodes().len();
        let of: Vec<Option<usize>> = (0..count).map(Some).collect();
        Self::describe(network, Grouping::Nodes, &of, count)
    }

    /// The zone of a node, if it has one.
    pub fn of(&self, node: u32) -> Option<u16> {
        let zone = self.of[node as usize];
        (zone != NONE).then_some(zone)
    }

    /// The number of zones.
    pub fn count(&self) -> usize {
        self.centres.len()
    }

    /// The position of `other` among the zones near `zone`, if it is near.
    pub fn near_position(&self, zone: u16, other: u16) -> Option<usize> {
        self.near[usize::from(zone)].binary_search(&other).ok()
    }

    /// Whether a node is a gate's that is a zone by itself because it has a levy point.
    pub fn is_gate(&self, node: u32) -> bool {
        self.gates.binary_search(&node).is_ok()
    }

    /// The zones, given the zone of each node.
    fn describe(network: &Network, grouping: Grouping, of: &[Option<usize>], count: usize) -> Self {
        let number = |zone: usize| u16::try_from(zone).expect("a network has few zones");
        let mut near: Vec<Vec<u16>> = (0..count).map(|zone| vec![number(zone)]).collect();
        for segment in network.segments() {
            let ends = [segment.from, segment.to].map(|node| of[node as usize]);
            if let [Some(a), Some(b)] = ends
                && a != b
            {
                near[a].push(number(b));
                near[b].push(number(a));
            }
        }
        let gates: Vec<u32> = match grouping {
            Grouping::Cells(_) => network.tolls().gates().collect(),
            Grouping::Nodes | Grouping::Undivided(_) => Vec::new(),
        };
        // The zones on either side of a gate touch.
        for &gate in &gates {
            let beside = network
                .arms(gate)
                .iter()
                .filter_map(|arm| of[arm.to as usize]);
            let beside: Vec<usize> = beside.collect();
            for &a in &beside {
                near[a].extend(beside.iter().map(|&b| number(b)));
            }
        }
        for zones in &mut near {
            zones.sort_unstable();
            zones.dedup();
        }
        Self {
            grouping,
            of: of.iter().map(|zone| zone.map_or(NONE, number)).collect(),
            centres: centres(network, of, count),
            near,
            gates,
        }
    }
}

/// The node of each zone nearest to the average position of its nodes.
fn centres(network: &Network, of: &[Option<usize>], count: usize) -> Vec<u32> {
    let mut sums = vec![(0_i64, 0_i64, 0_i64); count];
    let zoned = || {
        let nodes = network.nodes().iter().zip(of).zip(0_u32..);
        nodes.filter_map(|((node, zone), index)| Some((node.at, (*zone)?, index)))
    };
    for (at, zone, _) in zoned() {
        let (x, y, nodes) = &mut sums[zone];
        *x += i64::from(at.x);
        *y += i64::from(at.y);
        *nodes += 1;
    }
    let mut best = vec![(i128::MAX, 0); count];
    for (at, zone, index) in zoned() {
        // The distances are all multiplied by the number of nodes, so that they are whole.
        let (x, y, nodes) = sums[zone];
        let across = i128::from(i64::from(at.x) * nodes - x);
        let up = i128::from(i64::from(at.y) * nodes - y);
        let distance = across * across + up * up;
        if distance < best[zone].0 {
            best[zone] = (distance, index);
        }
    }
    best.into_iter().map(|(_, index)| index).collect()
}

/// Groups the nodes by cells of `side` metres: the zone of each node, and the number of zones.
///
/// The cells are counted from the south-west corner of the bounds of the city, below zero to the
/// west and the south of it, as far as the streets go.
///
/// The nodes of a cell that segments inside it join are a piece. A small piece, whose segments come
/// to less than a quarter of the side, joins the piece that is not small at the end of its shortest
/// segment to one, and otherwise is a zone by itself. If zones are `divided`, no segment does either
/// that has the levy point of a work or leads to a gate's node with a levy point.
fn group(
    network: &Network,
    plane: &Plane,
    side: u32,
    divided: bool,
) -> (Vec<Option<usize>>, usize) {
    let is_whole = side >= GREATEST_SIDE;
    let side = i64::from(side) * 10;
    let (min, max) = (plane.bounds().min(), plane.bounds().max());
    let cell = |at: i32, least: i32, greatest: i32| {
        if is_whole {
            return 0;
        }
        // The last cell inside the bounds takes the points on their north and east edges.
        let at = if at == greatest {
            (at - 1).max(least)
        } else {
            at
        };
        (i64::from(at) - i64::from(least)).div_euclid(side)
    };
    let cells: Vec<(i64, i64)> = network
        .nodes()
        .iter()
        .map(|node| {
            let (x, y) = (node.at.x, node.at.y);
            (cell(x, min.x, max.x), cell(y, min.y, max.y))
        })
        .collect();

    let divides = |segment: u32| divided && network.tolls().divides(segment);
    let (piece, pieces) =
        network.pieces(|node, arm| cells[node] == cells[arm.to as usize] && !divides(arm.segment));
    let ends = |segment: &Segment| [segment.from, segment.to].map(|node| piece[node as usize]);
    let mut inside = vec![0_u64; pieces];
    for segment in network.segments() {
        let [a, b] = ends(segment);
        if a == b {
            inside[a] += u64::from(segment.length);
        }
    }
    let small = |piece: usize| 4 * inside[piece] < side.unsigned_abs();
    let mut joined: Vec<Option<(u32, usize)>> = vec![None; pieces];
    for (segment, at) in network.segments().iter().zip(0..) {
        if divides(at) {
            continue;
        }
        let [a, b] = ends(segment);
        for (from, to) in [(a, b), (b, a)] {
            let shorter = joined[from].is_none_or(|(length, _)| segment.length < length);
            if small(from) && !small(to) && shorter {
                joined[from] = Some((segment.length, to));
            }
        }
    }
    let groups = piece.iter().map(|&piece| {
        let group = joined[piece].map_or(piece, |(_, to)| to);
        Some(group)
    });
    number(groups, pieces)
}

/// Keeps the `most` groups with the most nodes, the first among equals.
fn largest(of: &[Option<usize>], count: usize, most: usize) -> (Vec<Option<usize>>, usize) {
    let mut sizes = vec![0_usize; count];
    of.iter().flatten().for_each(|&group| sizes[group] += 1);
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&group| std::cmp::Reverse(sizes[group]));
    let mut kept = vec![false; count];
    order[..most].iter().for_each(|&group| kept[group] = true);
    number(of.iter().map(|&group| group.filter(|&g| kept[g])), count)
}

/// Numbers groups, whose numbers are below `most`, in the order of the first node of each.
fn number(groups: impl Iterator<Item = Option<usize>>, most: usize) -> (Vec<Option<usize>>, usize) {
    let mut numbers = vec![None; most];
    let mut count = 0;
    let of = groups
        .map(|group| {
            let number = numbers[group?].get_or_insert_with(|| {
                count += 1;
                count - 1
            });
            Some(*number)
        })
        .collect();
    (of, count)
}
