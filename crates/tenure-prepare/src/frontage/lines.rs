//! The runs of a street and its bends, including those at junctions.

use std::collections::BTreeMap;

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, cross, dot, length, shift, sub, unit};
use tenure_buildings::numbers::round;

use crate::effort::Effort;
use crate::faulty;
use crate::layers::{Layers, Road, metres};

/// A straight run of a street, with its ends in metres and their offsets in decimetres
#[derive(Clone, Copy, Debug)]
pub(crate) struct Piece {
    pub(crate) a: Point,
    pub(crate) b: Point,
    pub(crate) axis: Point,
    pub(crate) size: f64,
    pub(super) from: f64,
    pub(super) to: f64,
}

/// A bend and the sine of its angle
struct Bend {
    offset: f64,
    turn: f64,
}

pub(super) struct Line<'a> {
    pub(super) road: &'a Road,
    pub(super) paved: bool,
    pub(super) pieces: Vec<Piece>,
    bends: Vec<Bend>,
}

impl<'a> Line<'a> {
    fn new(road: &'a Road, nodes: &BTreeMap<&str, Point>) -> Result<Self, Failure> {
        let node = |id: &str| nodes.get(id).copied().ok_or_else(|| unknown(id));
        let mut start = node(&road.from)?;
        let last = node(&road.to)?;
        let mut pieces = Vec::with_capacity(road.via.len() + 1);
        let mut offset = 0.0;
        for end in road.via.iter().copied().chain([last]) {
            let delta = sub(end, start);
            let size = length(delta);
            if size > 0.0 {
                let from = offset;
                offset += round(size);
                pieces.push(Piece {
                    a: metres(start),
                    b: metres(end),
                    axis: unit(delta),
                    size: size / 10.0,
                    from,
                    to: offset,
                });
            }
            start = end;
        }
        Ok(Self {
            road,
            paved: road.works.iter().any(|work| work == "paving"),
            pieces,
            bends: Vec::new(),
        })
    }

    /// The outward directions at the two ends, in street order
    fn ends(&self) -> Option<[(&'a str, f64, Point); 2]> {
        let first = self.pieces.first()?;
        let last = self.pieces.last()?;
        Some([
            (&self.road.from, 0.0, first.axis),
            (&self.road.to, last.to, shift([0.0; 2], last.axis, -1.0)),
        ])
    }

    fn find_bends(&mut self, leaving: &Leaving<'_>, effort: &mut Effort) -> Result<(), Failure> {
        let Some(ends) = self.ends() else {
            return Ok(());
        };
        let mut bend = |offset, a, b| {
            if dot(a, b) > std::f64::consts::FRAC_1_SQRT_2 {
                self.bends.push(Bend {
                    offset,
                    turn: cross(a, b).abs(),
                });
            }
        };
        for pair in self.pieces.windows(2) {
            bend(pair[1].from, pair[0].axis, pair[1].axis);
        }
        for (node, offset, out) in ends {
            let axis = shift([0.0; 2], out, -1.0);
            let roads = &leaving[node];
            effort.spend(30, roads.len() as u64)?;
            // Continue along the street that turns the least. The first one wins a tie.
            let mut best = f64::NEG_INFINITY;
            let mut next = None;
            for &(id, direction) in roads {
                if id == self.road.id {
                    continue;
                }
                let straight = dot(direction, axis);
                if straight > best {
                    best = straight;
                    next = Some(direction);
                }
            }
            if let Some(next) = next {
                bend(offset, axis, next);
            }
        }
        self.bends.shrink_to_fit();
        Ok(())
    }

    /// Near a bend, a lot can be square to the bend instead of the street. Its sides can then meet
    /// the edge of the street further along than they meet its centreline.
    pub(super) fn outside(&self, offset: f64, width: f64) -> f64 {
        let turns = self
            .bends
            .iter()
            .filter(|b| (b.offset - offset).abs() <= 20.0);
        width / 2.0 * turns.map(|b| b.turn).fold(0.0, f64::max)
    }
}

type Leaving<'a> = BTreeMap<&'a str, Vec<(&'a str, Point)>>;

/// Streets by name, with their runs and bends
pub(crate) struct Lines<'a> {
    by_id: BTreeMap<&'a str, Line<'a>>,
    room: u64,
}

fn unknown(id: &str) -> Failure {
    faulty(format!("Unknown feature {id}"))
}

impl<'a> Lines<'a> {
    pub(crate) fn new(layers: &'a Layers, effort: &mut Effort) -> Result<Self, Failure> {
        let count = layers.street_segments.len() as u64;
        let nodes = &layers.street_nodes;
        let node_room = 64 * nodes.len() as u64;
        let exits = 256 * count;
        effort.hold(node_room + exits, 1)?;
        effort.spend(150, nodes.len() as u64 + count)?;
        let nodes: BTreeMap<_, _> = nodes.iter().map(|n| (n.id.as_str(), n.at)).collect();
        let mut leaving = Leaving::new();
        let mut by_id = BTreeMap::new();
        let mut room = 0;
        for road in &layers.street_segments {
            // A line in the map, the two possible end bends and one bend per run.
            let runs = road.via.len() as u64 + 1;
            let bytes = 160 + 88 * runs;
            effort.hold(bytes, 1)?;
            room += bytes;
            effort.spend(150, runs + road.works.len() as u64)?;
            let line = Line::new(road, &nodes)?;
            if let Some(ends) = line.ends() {
                for (node, _, axis) in ends {
                    leaving.entry(node).or_default().push((&road.id, axis));
                }
            }
            // The last occurrence gives the geometry for a name, but every occurrence meets its
            // neighbours at its own ends.
            by_id.insert(road.id.as_str(), line);
        }
        drop(nodes);
        effort.release(node_room, 1);
        for line in by_id.values_mut() {
            line.find_bends(&leaving, effort)?;
        }
        effort.release(exits, 1);
        Ok(Self { by_id, room })
    }

    pub(crate) fn release(self, effort: &mut Effort) {
        effort.release(self.room, 1);
    }

    pub(super) fn line(&self, id: &str) -> Result<&Line<'a>, Failure> {
        self.by_id.get(id).ok_or_else(|| unknown(id))
    }

    pub(crate) fn pieces(&self, id: &str) -> Result<&[Piece], Failure> {
        Ok(&self.line(id)?.pieces)
    }
}
