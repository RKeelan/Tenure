//! The division of a city block into pieces.
//!
//! The pieces of a block tile it exactly, and two changes keep it so: a piece is divided along a
//! path between two points of its edge, or two pieces that share an edge are joined. After each:
//!
//! - every ring is simple and runs counter-clockwise;
//! - every edge of a piece is an edge of the block, or is an edge of one other piece the other way
//!   about, and every edge of the block is an edge of one piece;
//! - the block's ring lies within a decimetre of where it was given, and what rounding adds to it
//!   reaches no further into a street than validation allows.
//!
//! The second makes the pieces tile the block. The number of times that the rings of the pieces go
//! round a point, added up, is the number of times that the block's ring does, since the edges
//! between pieces cancel out: once inside the block, and never outside it. A change that would break
//! any of these is not made.
//!
//! Each edge of the block either lies along a street or does not. One that does so in part is divided
//! where the street stops.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::geom::{
    Location, Orientation, Point, Rect, SegmentIntersection, check_ring, locate, on_segment,
    orient, segment_intersection, squared_distance, squared_distance_to_segment,
};
use tenure_core::query::nearest_offset;
use tenure_core::validate::plausibility::reaches_carriageway;

use super::Street;
use super::shape::{UNIT, cross, dot, edges, is_gentle, length, moved, unit};
use crate::line::{Vector, between, round_div};
use crate::strip::LEAST_SIZE;

/// The length below which the direction of an edge says nothing of where a side ends, in decimetres.
const SHORT_EDGE: u64 = 10;

/// An edge of a block.
#[derive(Clone, Copy, Debug)]
struct Outer {
    /// The side of the block that it is part of.
    side: usize,
    /// Whether it lies along a street.
    fronts: bool,
}

/// A city block, and the pieces that tile it.
#[derive(Clone, Debug)]
pub struct Partition<'a> {
    pub(super) streets: &'a [Street],
    /// The block's ring as it was given.
    pub(super) given: Vec<Point>,
    pub(super) ring: Vec<Point>,
    /// The edges of `ring`, in order.
    outer: Vec<Outer>,
    pub(super) pieces: Vec<Vec<Point>>,
}

/// The side that each edge of `ring` is part of. A side ends where the ring turns by more than 30°, or
/// has turned by more than 60° since the side began.
fn sides(ring: &[Point]) -> Vec<usize> {
    let ways: Vec<Vector> = edges(ring).map(|(a, b)| between(a, b)).collect();
    let is_long = |i: usize| dot(ways[i], ways[i]) >= i128::from(SHORT_EDGE * SHORT_EDGE);
    let n = ways.len();
    // The last edge before the edge `i` that is long enough to have a direction.
    let before = |i: usize| (1..n).map(|k| (i + n - k) % n).find(|&k| is_long(k));
    let turns = |i: usize| is_long(i) && before(i).is_some_and(|k| !is_gentle(ways[k], ways[i]));
    let start = (0..n).find(|&i| turns(i)).unwrap_or(0);
    let mut sides = vec![0; n];
    let (mut side, mut first) = (0, None);
    for i in (0..n).map(|k| (start + k) % n) {
        if is_long(i) {
            let far = first.is_some_and(|first| {
                let (dot, cross) = (dot(first, ways[i]), cross(first, ways[i]));
                dot <= 0 || cross * cross > 3 * dot * dot
            });
            if far || (first.is_some() && turns(i)) {
                side += 1;
                first = None;
            }
            first = first.or(Some(ways[i]));
        }
        sides[i] = side;
    }
    sides
}

/// The ring of the land of `a` and `b` together, or `None` if they do not share one unbroken stretch
/// of edge.
fn merged(a: &[Point], b: &[Point]) -> Option<Vec<Point>> {
    let of_a: BTreeSet<(Point, Point)> = edges(a).collect();
    let of_b: BTreeSet<(Point, Point)> = edges(b).collect();
    let mut next: BTreeMap<Point, Point> = BTreeMap::new();
    for (ring, other) in [(a, &of_b), (b, &of_a)] {
        for (p, q) in edges(ring).filter(|&(p, q)| !other.contains(&(q, p))) {
            if next.insert(p, q).is_some() {
                return None;
            }
        }
    }
    if next.len() == a.len() + b.len() {
        return None;
    }
    let (&start, _) = next.first_key_value()?;
    let mut ring = vec![start];
    let mut at = *next.get(&start)?;
    while at != start && ring.len() < next.len() {
        ring.push(at);
        at = *next.get(&at)?;
    }
    (at == start && ring.len() == next.len() && check_ring(&ring).is_ok()).then_some(ring)
}

/// The point `at` decimetres along the edge from `a` to `b`, which is `long` decimetres long.
pub(super) fn on_edge(a: Point, b: Point, at: u32, long: u32) -> Point {
    let part = |from: i32, to: i32| {
        let way = i128::from(to) - i128::from(from);
        let by = round_div(way * i128::from(at), i128::from(long.max(1)));
        (i128::from(from) + by) as i32
    };
    Point::new(part(a.x, b.x), part(a.y, b.y))
}

/// The distance in decimetres from `a` along the edge to `b`, not the same point, of the place on it
/// that is nearest to `p`.
pub(super) fn foot(a: Point, b: Point, p: Point) -> u32 {
    let (way, long) = (between(a, b), i128::from(length(between(a, b))));
    let at = round_div(dot(between(a, p), way) * long, dot(way, way));
    at.clamp(0, long) as u32
}

/// The first and the last of the whole numbers from 0 to `last` that `is_in` accepts. It accepts every
/// one between them, and one of `likely` if it accepts any.
pub(super) fn stretch(
    last: u32,
    likely: &[u32],
    is_in: impl Fn(u32) -> bool,
) -> Option<(u32, u32)> {
    let within = likely.iter().copied().find(|&at| is_in(at))?;
    let furthest = |end: u32| {
        if is_in(end) {
            return end;
        }
        let (mut outside, mut inside) = (end, within);
        while outside.abs_diff(inside) > 1 {
            let middle = (outside + inside) / 2;
            if is_in(middle) {
                inside = middle;
            } else {
                outside = middle;
            }
        }
        inside
    };
    Some((furthest(0), furthest(last)))
}

/// `stretches` in order, with those joined that overlap or are no more than `gap` apart.
pub(super) fn joined(mut stretches: Vec<(u32, u32)>, gap: u32) -> Vec<(u32, u32)> {
    stretches.sort_unstable();
    let mut out: Vec<(u32, u32)> = Vec::with_capacity(stretches.len());
    for (from, to) in stretches {
        match out.last_mut() {
            Some(last) if from <= last.1.saturating_add(gap) => last.1 = last.1.max(to),
            _ => out.push((from, to)),
        }
    }
    out
}

/// The stretches of the edge from `a` to `b` of a block that lie along one of `streets`, in decimetres
/// from `a`. A stretch too short for a lot to stand on, unless it is half of the edge, is taken to be
/// as the rest of the edge is: the edge along one street always comes near another at a corner.
fn along_streets(streets: &[Street], a: Point, b: Point) -> Vec<(u32, u32)> {
    let long = length(between(a, b));
    let beside = streets
        .iter()
        .flat_map(|street| street.beside(a, b, street.width.div_ceil(2)));
    let mut along = joined(beside.collect(), 1);
    along.retain(|&(from, to)| to - from >= LEAST_SIZE || 2 * (to - from) >= long);
    let mut along = joined(along, LEAST_SIZE);
    if let Some(first) = along.first_mut().filter(|first| first.0 < LEAST_SIZE) {
        first.0 = 0;
    }
    if let Some(last) = along.last_mut().filter(|last| long - last.1 < LEAST_SIZE) {
        last.1 = long;
    }
    along
}

/// Adds to `ring` each of `points` that lies on one of its edges, between the ends of the edge.
fn with_points_on(ring: &[Point], points: &BTreeSet<Point>) -> Vec<Point> {
    let mut out = Vec::with_capacity(ring.len());
    for (a, b) in edges(ring) {
        out.push(a);
        let bounds = Rect::new(a, b);
        let within = points.range(bounds.min()..=bounds.max());
        let mut on: Vec<Point> = within
            .copied()
            .filter(|&p| p != a && p != b && on_segment(p, a, b))
            .collect();
        on.sort_by_key(|&p| squared_distance(a, p));
        out.extend(on);
    }
    out
}

impl<'a> Partition<'a> {
    /// The block with the ring `ring`, in one piece, among the streets `streets`. It is `None` if the
    /// ring is not simple and counter-clockwise, or leaves the coordinate limit.
    #[must_use]
    pub fn whole(ring: &[Point], streets: &'a [Street]) -> Option<Self> {
        Self::of(ring, &[ring.to_vec()], streets)
    }

    /// The block with the ring `ring` that is divided into `pieces`, among the streets `streets`. It
    /// is `None` if a ring is not simple and counter-clockwise or leaves the coordinate limit, or if
    /// the pieces do not tile the block.
    #[must_use]
    pub fn of(ring: &[Point], pieces: &[Vec<Point>], streets: &'a [Street]) -> Option<Self> {
        let is_valid =
            |ring: &[Point]| ring.iter().all(|p| p.is_within_limit()) && check_ring(ring).is_ok();
        if !is_valid(ring) || !pieces.iter().all(|piece| is_valid(piece)) {
            return None;
        }
        // Neighbours need not have the same points on the edge between them.
        let points: BTreeSet<Point> = pieces.iter().flatten().chain(ring).copied().collect();
        let ring = with_points_on(ring, &points);
        let pieces: Vec<Vec<Point>> = pieces
            .iter()
            .map(|piece| with_points_on(piece, &points))
            .collect();
        let outer: BTreeSet<(Point, Point)> = edges(&ring).collect();
        let mut inner = BTreeSet::new();
        for edge in pieces.iter().flat_map(|piece| edges(piece)) {
            if !inner.insert(edge) {
                return None;
            }
        }
        let is_matched =
            |&(p, q): &(Point, Point)| outer.contains(&(p, q)) != inner.contains(&(q, p));
        if !inner.iter().all(is_matched) || !outer.is_subset(&inner) {
            return None;
        }
        let outer = sides(&ring).into_iter().map(|side| Outer {
            side,
            fronts: false,
        });
        let mut partition = Self {
            streets,
            outer: outer.collect(),
            given: ring.clone(),
            ring,
            pieces,
        };
        partition.find_fronts();
        Some(partition)
    }

    /// Divides the edges of the block where the streets beside them stop, and finds which of them lie
    /// along a street. An edge that rounding does not let it divide is what most of it is.
    fn find_fronts(&mut self) {
        #[cfg(test)]
        let before = self.clone();
        for (mut a, b) in edges(&self.ring).collect::<Vec<_>>() {
            let long = length(between(a, b));
            let ends = along_streets(self.streets, a, b);
            let ends = ends.into_iter().flat_map(|(from, to)| [from, to]);
            let stops: Vec<Point> = ends
                .filter(|&at| 0 < at && at < long)
                .map(|at| on_edge(a, b, at, long))
                .collect();
            for stop in stops {
                // The stop before it can have moved the edge.
                let stop = self.within((a, b), stop);
                let mut next = self.clone();
                if next.insert((a, b), stop).is_some() {
                    *self = next;
                    a = stop;
                }
            }
        }
        #[cfg(test)]
        super::tests::assert_sound(&before, self);
        for ((a, b), outer) in edges(&self.ring).zip(&mut self.outer) {
            let along = along_streets(self.streets, a, b);
            let sum: u32 = along.iter().map(|&(from, to)| to - from).sum();
            outer.fronts = sum > 0 && 2 * sum >= length(between(a, b));
        }
    }

    /// The edge of the block from `a` to `b`, if there is one.
    fn outer(&self, a: Point, b: Point) -> Option<Outer> {
        let edge = edges(&self.ring).position(|edge| edge == (a, b))?;
        Some(self.outer[edge])
    }

    /// The side of the block that the edge from `a` to `b` is part of, if it lies along a street.
    pub(super) fn front_side(&self, a: Point, b: Point) -> Option<usize> {
        self.outer(a, b)
            .filter(|edge| edge.fronts)
            .map(|edge| edge.side)
    }

    /// The sides of the block, each with its edges that lie along a street, if it has any.
    pub(super) fn front_sides(&self) -> BTreeMap<usize, Vec<(Point, Point)>> {
        let mut sides: BTreeMap<usize, Vec<(Point, Point)>> = BTreeMap::new();
        for (edge, outer) in edges(&self.ring).zip(&self.outer) {
            if outer.fronts {
                sides.entry(outer.side).or_default().push(edge);
            }
        }
        sides
    }

    /// The width of the street that the edges `front` of the block lie beside for the longest, or 0 if
    /// they are only beside the ends of streets.
    pub(super) fn width_beside(&self, front: &[(Point, Point)]) -> u32 {
        let streets = self.streets.iter().map(|street| {
            let beside = front.iter().flat_map(|&(a, b)| street.beside(a, b, 0));
            let long: u64 = beside.map(|(from, to)| u64::from(to - from)).sum();
            (long, street.width)
        });
        let longest = streets.filter(|&(long, _)| long > 0).max();
        longest.map_or(0, |(_, width)| width)
    }

    /// The stretches of the edge of the piece `n` that lie along a street, each on one side of the
    /// block, with that side. The piece is on the left of each.
    pub(super) fn fronts(&self, n: usize) -> Vec<(usize, Vec<Point>)> {
        let piece = &self.pieces[n];
        let labels: Vec<Option<usize>> = edges(piece).map(|(a, b)| self.front_side(a, b)).collect();
        let count = labels.len();
        let start = (0..count).find(|&i| labels[i] != labels[(i + count - 1) % count]);
        let start = start.unwrap_or(0);
        let mut fronts: Vec<(usize, Vec<Point>)> = Vec::new();
        let mut last = None;
        for i in (0..count).map(|k| (start + k) % count) {
            if let Some(side) = labels[i] {
                if last != Some(side) {
                    fronts.push((side, vec![piece[i]]));
                }
                if let Some((_, front)) = fronts.last_mut() {
                    front.push(piece[(i + 1) % count]);
                }
            }
            last = labels[i];
        }
        fronts
    }

    /// The length of the edge that the pieces `a` and `b` share, in decimetres.
    pub(super) fn shared(&self, a: usize, b: usize) -> u64 {
        let of_b: BTreeSet<(Point, Point)> = edges(&self.pieces[b]).collect();
        edges(&self.pieces[a])
            .filter(|&(p, q)| of_b.contains(&(q, p)))
            .map(|(p, q)| squared_distance(p, q).isqrt().max(1))
            .sum()
    }

    /// Makes `p` a corner of the piece `n`, and of whatever else is on the edge that it lies on, if it
    /// is not one. It gives the corner, which is another point beside `p` where the block would grow
    /// over an edge that has no street.
    fn reach(&mut self, n: usize, p: Point) -> Option<Point> {
        if self.pieces[n].contains(&p) {
            return Some(p);
        }
        let nearest = edges(&self.pieces[n])
            .map(|(a, b)| (squared_distance_to_segment(p, a, b), (a, b)))
            .filter(|(distance, _)| distance.is_within(1))
            .min_by_key(|&(distance, _)| distance);
        let (_, edge) = nearest?;
        let corner = if self.outer(edge.0, edge.1).is_some() {
            self.within(edge, p)
        } else {
            p
        };
        if !self.pieces[n].contains(&corner) {
            self.insert(edge, corner)?;
        }
        Some(corner)
    }

    /// Whether `p`, which is within a decimetre of the edge of the block from `a` to `b`, is outside it
    /// where there is no street all along the edge. Another block can lie against it there.
    fn is_beyond(&self, (a, b): (Point, Point), p: Point) -> bool {
        let beside = self
            .streets
            .iter()
            .flat_map(|street| street.beside(a, b, street.width.div_ceil(2)));
        orient(a, p, b) == Orientation::CounterClockwise
            && joined(beside.collect(), 1) != [(0, length(between(a, b)))]
    }

    /// `p`, which is within a decimetre of the edge of the block from `a` to `b`, or the nearest point to
    /// it that is not outside the edge, if another block can lie against it there.
    fn within(&self, (a, b): (Point, Point), p: Point) -> Point {
        if !self.is_beyond((a, b), p) {
            return p;
        }
        (-1..=1)
            .flat_map(|dx| (-1..=1).map(move |dy| Point::new(p.x + dx, p.y + dy)))
            .filter(|&q| orient(a, q, b) != Orientation::CounterClockwise)
            .filter(|&q| squared_distance_to_segment(q, a, b).is_within(1))
            .min_by_key(|&q| (squared_distance(p, q), q))
            .unwrap_or(p)
    }

    /// Makes `p`, which is within a decimetre of the edge from `a` to `b`, a corner of the pieces and
    /// of the block that have the edge. It is `None`, and some of them can have changed, if rounding
    /// spoils one of them.
    fn insert(&mut self, (a, b): (Point, Point), p: Point) -> Option<()> {
        let is_exact = on_segment(p, a, b);
        for piece in &mut self.pieces {
            let edge = edges(piece).position(|edge| edge == (a, b) || edge == (b, a));
            if let Some(edge) = edge {
                piece.insert(edge + 1, p);
                if !is_exact {
                    check_ring(piece).ok()?;
                }
            }
        }
        let edge = edges(&self.ring).position(|edge| edge == (a, b));
        if let Some(edge) = edge {
            self.ring.insert(edge + 1, p);
            self.outer.insert(edge + 1, self.outer[edge]);
            if !is_exact {
                check_ring(&self.ring).ok()?;
                let mut given = edges(&self.given);
                if !given.any(|(c, d)| squared_distance_to_segment(p, c, d).is_within(1)) {
                    return None;
                }
                let added = [a, p, b];
                let is_outside = orient(a, p, b) == Orientation::CounterClockwise;
                if self.is_beyond((a, b), p)
                    || (is_outside && self.streets.iter().any(|street| street.is_reached(&added)))
                {
                    return None;
                }
            }
        }
        Some(())
    }

    /// Divides the piece `n` along `path`, each end of which is a corner of it or within a decimetre
    /// of one of its edges. The part to the left of the path, going from its start to its end, is a
    /// new piece, whose place is given. It is `None`, and nothing changes, if the path does
    /// not divide the piece into two.
    pub(super) fn split(&mut self, n: usize, path: &[Point]) -> Option<usize> {
        let mut next = self.clone();
        let first = next.reach(n, *path.first()?)?;
        let last = next.reach(n, *path.last()?)?;
        let piece = &next.pieces[n];
        let place = |p: Point| piece.iter().position(|&q| q == p);
        let (i, j) = (place(first)?, place(last)?);
        if i == j {
            return None;
        }
        let count = piece.len();
        let arc = |from: usize, to: usize| {
            (0..=(to + count - from) % count)
                .map(|k| piece[(from + k) % count])
                .collect::<Vec<_>>()
        };
        let between = &path[1..path.len() - 1];
        let (mut right, mut left) = (arc(i, j), arc(j, i));
        right.extend(between.iter().rev());
        left.extend(between);
        check_ring(&right).ok()?;
        check_ring(&left).ok()?;
        next.pieces[n] = right;
        next.pieces.push(left);
        #[cfg(test)]
        super::tests::assert_sound(self, &next);
        *self = next;
        Some(self.pieces.len() - 1)
    }

    /// Joins the piece `b` to the piece `a`. The pieces after `b` move down by one place. It gives
    /// whether they were joined: they are not unless they share one unbroken stretch of edge.
    pub(super) fn merge(&mut self, a: usize, b: usize) -> bool {
        let Some(ring) = (a != b)
            .then(|| merged(&self.pieces[a], &self.pieces[b]))
            .flatten()
        else {
            return false;
        };
        #[cfg(test)]
        let before = self.clone();
        self.pieces[a] = ring;
        self.pieces.remove(b);
        #[cfg(test)]
        super::tests::assert_sound(&before, self);
        true
    }

    /// The place of the piece that has the edge from `a` to `b`, or a part of it that starts at `a`.
    pub(super) fn piece_on(&self, a: Point, b: Point) -> Option<usize> {
        self.pieces.iter().position(|piece| {
            edges(piece).any(|(p, q)| {
                p == a && (q == b || squared_distance_to_segment(q, a, b).is_within(1))
            })
        })
    }

    /// The place of the piece that holds the land at `p`, if there is one.
    #[must_use]
    pub fn at(&self, p: Point) -> Option<usize> {
        let mut pieces = self.pieces.iter();
        pieces.position(|piece| locate(p, piece) != Location::Outside)
    }

    /// The block's ring. Rounding can have moved it by a decimetre from where it was given.
    #[must_use]
    pub fn ring(&self) -> Vec<Point> {
        straightened(&self.ring, &[])
    }
}

impl Street {
    /// The stretches of the edge from `a` to `b` that lie beside the street, in decimetres from `a`: the
    /// points of it that are no further from the street's edge than the 1 m that validation lets a
    /// frontage be. The street goes `past` decimetres past each of its points, in the direction it came,
    /// which makes it square at its ends and on the outside of its corners. A block goes round it there
    /// at half its width.
    ///
    /// The edge can lie beside several streets, or stop being beside one part-way. The street does not
    /// cross it.
    pub(super) fn beside(&self, a: Point, b: Point, past: u32) -> Vec<(u32, u32)> {
        if a == b || !self.is_near(&[a, b]) {
            return Vec::new();
        }
        let long = length(between(a, b));
        let at = |k: u32| on_edge(a, b, k, long);
        let reach = self.width.div_ceil(2) + 9;
        let furthest = i128::from(reach) * UNIT;
        let by = i128::from(past);
        let bounds = Rect::new(a, b).expanded(reach);
        let pieces = self.line.windows(2).filter(|w| w[0] != w[1]);
        let stretches = pieces.filter_map(|w| {
            let along = unit(between(w[0], w[1]));
            let c = moved(w[0], along, -by).unwrap_or(w[0]);
            let d = moved(w[1], along, by).unwrap_or(w[1]);
            if !bounds.intersects(&Rect::new(c, d)) {
                return None;
            }
            // Two lines that do not cross are nearest at an end of one of them.
            let near = stretch(long, &[0, long, foot(a, b, c), foot(a, b, d)], |k| {
                squared_distance_to_segment(at(k), c, d).is_within(reach)
            })?;
            // It is no further past the end of the piece than beside it.
            let before = stretch(long, &[0, long], |k| {
                dot(between(at(k), w[0]), along) <= furthest
            })?;
            let after = stretch(long, &[0, long], |k| {
                dot(between(w[1], at(k)), along) <= furthest
            })?;
            let from = near.0.max(before.0).max(after.0);
            let to = near.1.min(before.1).min(after.1);
            (from <= to).then_some((from, to))
        });
        joined(stretches.collect(), 1)
    }

    /// The stretches of the street, as distances along its line, that each stretch of the edges of
    /// `ring` beside it is opposite.
    pub(super) fn opposite(&self, ring: &[Point]) -> Vec<(u32, u32)> {
        let offset = |p: Point| u32::try_from(nearest_offset(&self.line, p)?.0).ok();
        let mut out = Vec::new();
        for (a, b) in edges(ring) {
            let long = length(between(a, b));
            for (from, to) in self.beside(a, b, 0) {
                let ends = [from, to].map(|at| offset(on_edge(a, b, at, long)));
                if let [Some(from), Some(to)] = ends {
                    out.push((from.min(to), from.max(to)));
                }
            }
        }
        out
    }

    /// Whether the land within `ring` reaches further into the street than validation allows.
    pub(super) fn is_reached(&self, ring: &[Point]) -> bool {
        self.is_near(ring) && reaches_carriageway(ring, &self.line, self.width)
    }

    /// Whether any of the ring `ring` is on the street's line or within `reach` of it.
    pub(super) fn is_nearer(&self, ring: &[Point], reach: u32) -> bool {
        let near =
            |p: Point, a: Point, b: Point| squared_distance_to_segment(p, a, b).is_within(reach);
        self.is_near(ring)
            && self.line.windows(2).any(|w| {
                edges(ring).any(|(a, b)| {
                    segment_intersection(w[0], w[1], a, b) != SegmentIntersection::Disjoint
                        || near(a, w[0], w[1])
                        || near(w[0], a, b)
                        || near(w[1], a, b)
                })
            })
    }

    /// Whether `points` can lie within a street's width of the street, as they do if their box and
    /// that of the street are that near.
    pub(super) fn is_near(&self, points: &[Point]) -> bool {
        Rect::of_points(points)
            .zip(Rect::of_points(&self.line))
            .is_some_and(|(a, b)| a.expanded(self.width + 20).intersects(&b))
    }
}

/// `ring` without those of its points, other than `kept`, that lie on a straight line between the
/// points on either side.
pub(super) fn straightened(ring: &[Point], kept: &[Point]) -> Vec<Point> {
    let n = ring.len();
    (0..n)
        .filter(|&i| {
            let (before, at, after) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            orient(before, at, after) != Orientation::Collinear || kept.contains(&at)
        })
        .map(|i| ring[i])
        .collect()
}

#[cfg(test)]
mod tests {
    use tenure_core::geom::twice_area;

    use super::*;

    fn points(points: &[(i32, i32)]) -> Vec<Point> {
        points.iter().map(|&(x, y)| Point::new(x, y)).collect()
    }

    /// A block 300 dm by 200, with a corner cut off.
    fn block() -> Vec<Point> {
        points(&[(0, 0), (300, 0), (300, 150), (237, 200), (0, 200)])
    }

    fn area(partition: &Partition<'_>) -> i128 {
        partition.pieces.iter().map(|piece| twice_area(piece)).sum()
    }

    #[test]
    fn a_piece_is_divided_along_a_path_and_joined_again() {
        let mut partition = Partition::whole(&block(), &[]).unwrap();
        let path = points(&[(100, 0), (100, 90), (103, 200)]);
        let new = partition.split(0, &path).unwrap();
        assert_eq!(
            partition.pieces[new],
            points(&[(103, 200), (0, 200), (0, 0), (100, 0), (100, 90)])
        );
        assert_eq!(area(&partition), twice_area(&partition.ring));
        // The end of a second path becomes a corner of the piece beside it too.
        let new = partition
            .split(0, &points(&[(100, 45), (300, 60)]))
            .unwrap();
        assert!(partition.pieces[1].contains(&Point::new(100, 45)));
        assert_eq!(partition.at(Point::new(200, 190)), Some(new));
        assert!(Partition::of(&partition.ring, &partition.pieces, &[]).is_some());
        assert!(partition.shared(0, 1) == 45 && partition.shared(0, 2) == 200);
        assert!(partition.merge(1, 0) && partition.merge(0, 1));
        assert_eq!(partition.pieces.len(), 1);
        assert_eq!(partition.ring(), block());
    }

    #[test]
    fn a_change_that_does_not_keep_the_pieces_simple_is_not_made() {
        let mut partition = Partition::whole(&block(), &[]).unwrap();
        let paths: [&[(i32, i32)]; 5] = [
            &[(100, 0), (100, 0)],
            &[(100, 0), (100, 250), (200, 200)],
            &[(100, 0), (200, 0)],
            &[(100, 50), (100, 200)],
            &[(100, 0), (150, 150), (100, 100), (150, 100), (0, 150)],
        ];
        for path in paths {
            assert_eq!(partition.split(0, &points(path)), None, "{path:?}");
            assert_eq!(partition.ring, block());
        }
        // The middle one of three pieces is joined to neither of the others by the other two.
        partition
            .split(0, &points(&[(100, 0), (100, 200)]))
            .unwrap();
        partition
            .split(0, &points(&[(200, 0), (200, 200)]))
            .unwrap();
        let end = partition.at(Point::new(290, 10)).unwrap();
        let start = partition.at(Point::new(10, 10)).unwrap();
        assert!(!partition.merge(start, end) && !partition.merge(end, end));
        assert_eq!(partition.pieces.len(), 3);
    }

    #[test]
    fn a_ring_is_moved_by_no_more_than_rounding() {
        // The middle of the slanted edge is half a decimetre from a whole point, which is outside it.
        let path = points(&[(150, 0), (269, 175)]);
        let street = Street {
            line: points(&[(331, 163), (268, 213)]),
            width: 60,
        };
        let streets = [street];
        let mut partition = Partition::whole(&block(), &streets).unwrap();
        assert!(partition.split(0, &path).is_some());
        assert!(partition.ring.contains(&Point::new(269, 175)));
        assert_eq!(area(&partition), twice_area(&partition.ring));
        assert_eq!(partition.split(0, &points(&[(200, 0), (285, 165)])), None);

        // Another block can lie against the edge where there is no street.
        let mut partition = Partition::whole(&block(), &[]).unwrap();
        assert!(partition.split(0, &path).is_some());
        assert!(!partition.ring.contains(&Point::new(269, 175)));
        assert!(twice_area(&partition.ring) <= twice_area(&block()));
        assert_eq!(area(&partition), twice_area(&partition.ring));
    }

    #[test]
    fn pieces_that_do_not_tile_a_block_are_refused() {
        let ring = points(&[(0, 0), (200, 0), (200, 100), (0, 100)]);
        let (west, east) = (
            points(&[(0, 0), (100, 0), (100, 100), (0, 100)]),
            points(&[(100, 0), (200, 0), (200, 100), (100, 100)]),
        );
        let of = |pieces: &[Vec<Point>]| Partition::of(&ring, pieces, &[]).is_some();
        assert!(of(&[west.clone(), east.clone()]));
        assert!(!of(std::slice::from_ref(&west)));
        assert!(!of(&[west.clone(), east.clone(), east.clone()]));
        assert!(!of(&[west.clone(), ring.clone()]));
        let mut turned = east;
        turned.reverse();
        assert!(!of(&[west, turned]));
        assert!(Partition::whole(&[], &[]).is_none());
    }

    #[test]
    fn an_edge_is_divided_where_the_street_beside_it_stops() {
        let ring = points(&[(0, 0), (1000, 0), (1000, 400), (0, 400)]);
        let street = |line: &[(i32, i32)], width| Street {
            line: points(line),
            width,
        };
        let front = |streets: &[Street]| {
            let partition = Partition::whole(&ring, streets).unwrap();
            let sides = partition.front_sides().into_values();
            sides.flatten().collect::<Vec<_>>()
        };
        let edge = |a: (i32, i32), b: (i32, i32)| (Point::new(a.0, a.1), Point::new(b.0, b.1));
        // It goes on past the last point of the street's line, by half its width and the 9 dm that a
        // frontage can be from it. The other sides only come near the street at a corner.
        let first = street(&[(0, -30), (500, -30)], 60);
        assert_eq!(
            front(std::slice::from_ref(&first)),
            [edge((0, 0), (539, 0))]
        );
        // Another street takes over where the first stops, whatever their widths.
        let second = street(&[(500, -30), (1000, -30)], 44);
        assert_eq!(front(&[first.clone(), second]), [edge((0, 0), (1000, 0))]);
        // Streets a long way apart leave the edge between them without one.
        let apart = street(&[(800, -30), (1000, -30)], 60);
        assert_eq!(
            front(&[first, apart]),
            [edge((0, 0), (539, 0)), edge((761, 0), (1000, 0))]
        );
        assert!(front(&[street(&[(0, -90), (1000, -90)], 60)]).is_empty());
    }

    #[test]
    fn a_slanted_edge_is_divided_at_both_ends_of_the_street_beside_it() {
        let ring = points(&[(0, 0), (900, 100), (900, 500), (0, 500)]);
        for by in 0..20 {
            // The edge is beside the street for 3.9 m past each of its ends.
            let street = Street {
                line: points(&[(330 + by, 7 + by / 9), (580 + by, 35 + by / 9)]),
                width: 60,
            };
            let streets = [street];
            let partition = Partition::whole(&ring, &streets).unwrap();
            let fronts: Vec<_> = partition.front_sides().into_values().flatten().collect();
            let [(from, to)] = fronts[..] else {
                panic!("{by}: {fronts:?}");
            };
            assert!((from.x - 290 - by).abs() < 15, "{by}: {from:?}");
            assert!((to.x - 620 - by).abs() < 15, "{by}: {to:?}");
            assert!(twice_area(&partition.ring) <= twice_area(&ring), "{by}");
        }
    }

    #[test]
    fn a_block_does_not_grow_where_the_street_stops_just_before_the_end_of_an_edge() {
        let ring = points(&[(0, 0), (900, 100), (900, 500), (0, 500)]);
        // Another block can lie against the last 2.5 m of the edge.
        let street = Street {
            line: points(&[(-50, -36), (839, 63)]),
            width: 60,
        };
        let streets = [street];
        for x in 300..600 {
            for y in [x / 9 - 1, x / 9] {
                let mut partition = Partition::whole(&ring, &streets).unwrap();
                partition.split(0, &points(&[(450, 500), (x, y)]));
                let grown = twice_area(&partition.ring) - twice_area(&ring);
                assert!(grown <= 0, "{x}, {y}: {grown}");
            }
        }
    }

    #[test]
    fn a_side_ends_at_a_corner_or_where_a_curve_has_turned() {
        assert_eq!(sides(&block()), [0, 1, 2, 3, 4]);
        // A short edge between two that run the same way does not end a side.
        let ring = points(&[(0, 0), (100, 0), (102, 5), (200, 5), (200, 100), (0, 100)]);
        let found = sides(&ring);
        assert_eq!(found[0], found[2]);
        // A ring of 24 equal sides turns by 15° at each.
        let ring: Vec<Point> = [
            (500, 0),
            (483, 129),
            (433, 250),
            (354, 354),
            (250, 433),
            (129, 483),
        ]
        .iter()
        .map(|&(x, y)| Point::new(x, y))
        .collect();
        let quarter =
            |ring: &[Point]| -> Vec<Point> { ring.iter().map(|p| Point::new(-p.y, p.x)).collect() };
        let (second, third) = (quarter(&ring), quarter(&quarter(&ring)));
        let fourth = quarter(&third);
        let ring = [ring, second, third, fourth].concat();
        let last = sides(&ring).into_iter().max().unwrap();
        assert!((4..=6).contains(&last), "{last}");
    }
}
