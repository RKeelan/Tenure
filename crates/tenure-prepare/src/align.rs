//! Puts the walls of buildings back on the sides of their lots.
//!
//! Corners are recorded at whole decimetres, so a wall on a slanted side can be up to 14 cm from it
//! in the record. Only buildings move, and only by what rounding explains, so that walls can be
//! compared with lots and with each other exactly.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    self, Point, at, before, cross, dot, greatest, least, length, shift, simple, sub, unit,
};

use crate::access::{Bounds, bounds};
use crate::faulty;
use crate::layers::Layers;
use crate::tree::Tree;

/// The most that a corner moves, in decimetres: twice what rounding can part two lines
const MOST_SHIFT: f64 = 2.9;
/// The most times that the walls of a town's buildings can be compared with the sides of lots, with
/// each other and with surveyed points
const MOST_COMPARISONS: u64 = 500_000_000;

/// How far rounding to decimetres can move a point from a line in a direction, in decimetres. Points
/// and lines along the axes are exact.
pub fn rounding_of([x, y]: Point) -> f64 {
    if least(x.abs(), y.abs()) < 1e-9 {
        0.0
    } else {
        x.abs() + y.abs()
    }
}

/// Whether a corner is at whole decimetres. Any other is exact.
fn rounded(p: Point) -> bool {
    p.iter().all(|n| n.fract() == 0.0)
}

/// A side of a lot, or a wall
#[derive(Clone, Copy, Debug)]
struct Side {
    a: Point,
    b: Point,
    axis: Point,
    size: f64,
}

fn sides_of(ring: &[Point]) -> Vec<Side> {
    let corners = ring.iter().enumerate();
    let sides = corners.map(|(i, &a)| {
        let b = *at(ring, i + 1);
        let d = sub(b, a);
        Side {
            a,
            b,
            axis: unit(d),
            size: length(d),
        }
    });
    sides.filter(|side| side.a != side.b).collect()
}

impl Side {
    /// How far a point is to the left of the side's line
    fn across(&self, p: Point) -> f64 {
        cross(self.axis, sub(p, self.a))
    }

    fn near(&self, p: Point) -> bool {
        self.across(p).abs() <= rounding_of(self.axis) + 1e-6
    }

    fn along(&self, distance: f64) -> Point {
        shift(self.a, self.axis, distance)
    }

    /// The distances along the side to the ends of the part that another runs beside
    fn overlap(&self, other: &Side) -> [f64; 2] {
        let [p, q] = [other.a, other.b].map(|p| dot(sub(p, self.a), self.axis));
        [greatest(0.0, least(p, q)), least(self.size, greatest(p, q))]
    }

    /// The length of that part, which is negative if there is none
    fn run(&self, other: &Side) -> f64 {
        let [from, to] = self.overlap(other);
        to - from
    }

    fn beside(&self, other: &Side) -> bool {
        self.run(other) > 1.5
    }

    /// Whether two sides are on one line where they are beside each other
    fn coincides(&self, other: &Side) -> bool {
        let on = |s: &Side, t: &Side| s.overlap(t).iter().all(|&d| t.near(s.along(d)));
        self.beside(other) && on(self, other) && on(other, self)
    }

    /// Compares two sides by length, then by position, whichever way they run.
    fn longer(&self, other: &Side) -> bool {
        if (self.size - other.size).abs() > 1e-9 {
            return self.size > other.size;
        }
        let ends = |side: &Side| {
            let [[ax, ay], [bx, by]] = [side.a, side.b];
            if bx < ax || bx == ax && by < ay {
                [bx, by, ax, ay]
            } else {
                [ax, ay, bx, by]
            }
        };
        let (p, q) = (ends(self), ends(other));
        let first = (0..4).find(|&i| p[i] != q[i]);
        first.is_some_and(|i| p[i] > q[i])
    }

    /// Whether this wall is on a side
    fn fits(&self, side: &Side) -> bool {
        dot(self.axis, side.axis) > 0.0
            && side.beside(self)
            && side.near(self.a)
            && side.near(self.b)
    }

    /// How far this wall is from a side, on both ends together
    fn apart(&self, side: &Side) -> f64 {
        (side.across(self.a) + side.across(self.b)).abs()
    }
}

/// A corner that a building shares with its lot is recorded at the same point. If the points differ,
/// only the nearer of the two walls there is on its side. This is whether the wall isn't.
fn loose(walls: &[Side], i: usize, sides: &[Side], j: usize) -> bool {
    let (wall, side) = (&walls[i], &sides[j]);
    let corners = [
        (before(walls, i), before(sides, j), wall.a, side.a),
        (at(walls, i + 1), at(sides, j + 1), wall.b, side.b),
    ];
    corners.into_iter().any(|(next, other, p, q)| {
        p != q
            && length(sub(p, q)) < 3.0
            && next.fits(other)
            && wall.apart(side) >= next.apart(other)
    })
}

/// The line for a wall on a side of its lot. Where the corner of one lot is partway along the side of
/// another, their sides are recorded a little apart. The houses on both take the longer of the two
/// sides between them.
fn line_for(wall: &Side, side: &Side, around: &[&Side]) -> Side {
    let facing = around.iter().filter(|other| {
        dot(other.axis, side.axis) < 0.0 && wall.beside(other) && side.coincides(other)
    });
    let opposite = facing.copied().reduce(|best, other| {
        let better = match wall.run(other).total_cmp(&wall.run(best)) {
            Ordering::Equal => other.longer(best),
            order => order == Ordering::Greater,
        };
        if better { other } else { best }
    });
    *opposite.filter(|other| other.longer(side)).unwrap_or(side)
}

/// The corner between two walls, which are to be on these lines if they are on any
fn corner(p: Point, lines: [Option<Side>; 2]) -> Point {
    let onto = |line: Side| line.along(dot(sub(p, line.a), line.axis));
    let [before, after] = match lines {
        [None, None] => return p,
        [Some(line), None] | [None, Some(line)] => return onto(line),
        [Some(before), Some(after)] => [before, after],
    };
    if [before, after]
        .iter()
        .all(|line| line.across(p).abs() < 1e-9)
    {
        return p;
    }
    let den = cross(before.axis, after.axis);
    if den.abs() < 1e-9 {
        return onto(after);
    }
    let corner = before.along(cross(sub(after.a, before.a), after.axis) / den);
    // Lines that meet at a sharp angle can meet far from the corner.
    if length(sub(corner, p)) < MOST_SHIFT {
        corner
    } else {
        onto(after)
    }
}

/// Puts the walls of buildings back on the sides of their lots. Gives which walls of each building that
/// was looked at and kept are on a side of its lot, by the building's id.
pub fn align(layers: &mut Layers) -> Result<BTreeMap<String, Vec<bool>>, Failure> {
    layers.check()?;
    let lots: Vec<_> = layers
        .parcels
        .iter()
        .map(|parcel| Lot {
            bounds: bounds(&parcel.ring, 2.0),
            sides: sides_of(&parcel.ring),
            surveyed: parcel.surveyed().collect(),
        })
        .collect();
    let tree = Tree::new(lots.iter().map(|lot| lot.bounds));
    let ids = layers.parcels.iter().zip(&lots);
    let ids: BTreeMap<_, _> = ids.map(|(parcel, lot)| (parcel.id.as_str(), lot)).collect();
    let mut held = BTreeMap::new();
    let mut comparisons = Comparisons::default();
    for structure in &mut layers.structures {
        let Some(lot) = ids.get(structure.parcel.as_str()) else {
            continue;
        };
        if let Some(aligned) = lot.align(&structure.footprint, &lots, &tree, &mut comparisons)? {
            structure.footprint = aligned.corners;
            held.insert(structure.id.clone(), aligned.on);
        }
    }
    Ok(held)
}

/// How many times walls have been compared with something in a town
#[derive(Default)]
pub(crate) struct Comparisons(u64);

impl Comparisons {
    /// Counts the comparison of each of some walls with each of some others.
    pub(crate) fn count(&mut self, walls: u64, others: u64) -> Result<(), Failure> {
        self.0 = self.0.saturating_add(walls.saturating_mul(others));
        if self.0 > MOST_COMPARISONS {
            return Err(faulty("Too many walls to align"));
        }
        Ok(())
    }
}

/// A building with its walls on the sides of its lot
struct Aligned {
    corners: Vec<Point>,
    /// Which walls are on a side
    on: Vec<bool>,
}

struct Lot {
    bounds: Bounds,
    sides: Vec<Side>,
    surveyed: Vec<Point>,
}

impl Lot {
    /// Aligns a building on this lot. It is `None` if the building stays as it is.
    fn align(
        &self,
        footprint: &[Point],
        lots: &[Lot],
        tree: &Tree,
        comparisons: &mut Comparisons,
    ) -> Result<Option<Aligned>, Failure> {
        let sides = &self.sides;
        let slanted = sides.iter().any(|side| rounding_of(side.axis) != 0.0);
        let mut corners = footprint.iter().chain(sides.iter().map(|side| &side.a));
        if !slanted || !corners.all(|&p| rounded(p)) {
            return Ok(None);
        }
        let walls = sides_of(footprint);
        if walls.len() != footprint.len() {
            return Ok(None);
        }
        comparisons.count(walls.len() as u64, sides.len() as u64)?;
        let on: Vec<_> = walls
            .iter()
            .enumerate()
            .map(|(i, wall)| {
                let mut sides_here = sides.iter().enumerate();
                sides_here
                    .find(|&(j, side)| wall.fits(side) && !loose(&walls, i, sides, j))
                    .map(|(_, side)| side)
            })
            .collect();
        if on.iter().all(Option::is_none) {
            return Ok(None);
        }
        // The first of two sides that are as good is the one whose lot comes first in the record.
        let around = tree.near(&self.bounds);
        comparisons.count(1, around.tested)?;
        let neighbours = around.places.iter().map(|&i| &lots[i].sides);
        let nearby: u64 = neighbours.clone().map(|sides| sides.len() as u64).sum();
        let others = nearby + walls.len() as u64 + self.surveyed.len() as u64;
        comparisons.count(walls.len() as u64, others)?;
        let around: Vec<_> = neighbours.flatten().collect();
        let lines: Vec<_> = walls
            .iter()
            .zip(&on)
            .map(|(wall, side)| side.map(|side| line_for(wall, side, &around)))
            .collect();
        let corners = footprint.iter().enumerate();
        let moved: Vec<_> = corners
            .map(|(i, &p)| corner(p, [*before(&lines, i), lines[i]]))
            .collect();
        let shifts: Vec<_> = moved
            .iter()
            .zip(footprint)
            .map(|(&p, &q)| length(sub(p, q)))
            .collect();
        let ahead =
            |(i, wall): (usize, &Side)| dot(wall.axis, sub(*at(&moved, i + 1), moved[i])) > 0.0;
        let kept = simple(&moved)
            && shifts.iter().all(|&shift| shift < MOST_SHIFT)
            && walls.iter().enumerate().all(ahead);
        // A surveyed path, gate or fence that touches a wall keeps it in place.
        let pinned = walls.iter().enumerate().any(|(i, wall)| {
            (shifts[i] > 1e-6 || *at(&shifts, i + 1) > 1e-6)
                && self
                    .surveyed
                    .iter()
                    .any(|&p| geometry::on(wall.a, wall.b, p))
        });
        let on = on.iter().map(Option::is_some).collect();
        Ok((kept && !pinned).then_some(Aligned { corners: moved, on }))
    }
}
