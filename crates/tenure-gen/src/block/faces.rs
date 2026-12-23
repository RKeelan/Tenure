//! The blocks that a network of streets encloses.
//!
//! Each face of the network, the ground that streets go all the way round, gives a block, or more
//! than one where the streets pinch it. Its edge is moved in by half the width of the street beside
//! it. Where that makes the edge cross itself, it is divided at the crossings, and where a wider
//! street reaches over it, by the edges of that street. Of the faces of what results, those that are
//! clear of every street are blocks.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::geom::{
    Location, Point, Rect, SegmentIntersection, centroid, check_ring, locate, on_segment,
    rings_overlap, segment_intersection, squared_distance, squared_distance_to_segment, twice_area,
};

use super::shape::{UNIT, cross, dot, edges, is_gentle, left, length, moved, unit};
use super::{Block, Street};
use crate::line::{Vector, between, checked, round_div};
use crate::strip::follow;

/// The least area of a block, in square decimetres, which is that of the least lot.
const LEAST_AREA: i128 = 900;

/// The width below which a street's blocks stand a decimetre back from its edge, in decimetres, since
/// validation allows them less than rounding could take.
const NARROW: u32 = 8;

/// The furthest that the straight edges of a block may stray from the edges of its streets, in
/// decimetres.
const STRAIGHTENED: u32 = 5;

/// The most times that the crossings of a block's edge with itself are looked for, since rounding one
/// can make another.
const ROUNDS: usize = 12;

/// One way along a line: the place of the line, and whether it is taken from its end.
type Along = (usize, bool);

/// The points of `lines[along.0]`, in the direction that `along` gives.
fn points(lines: &[Vec<Point>], (line, back): Along) -> Vec<Point> {
    let line = lines[line].iter().copied();
    if back {
        line.rev().collect()
    } else {
        line.collect()
    }
}

/// The faces of the network of `lines`, which meet only at their ends: for each, the lines round it in
/// order, with the face on the left. The outside of the network is among them, and goes round it
/// clockwise. A line has at least two points, and no two in a row are the same.
fn faces(lines: &[Vec<Point>]) -> Vec<Vec<Along>> {
    // The lines that leave each node, in counter-clockwise order.
    let mut leaving: BTreeMap<Point, Vec<(Vector, Along)>> = BTreeMap::new();
    for i in 0..lines.len() {
        for along in [(i, false), (i, true)] {
            let points = points(lines, along);
            let way = between(points[0], points[1]);
            leaving.entry(points[0]).or_default().push((way, along));
        }
    }
    let half = |v: Vector| u8::from(v.1 < 0 || (v.1 == 0 && v.0 < 0));
    for ways in leaving.values_mut() {
        ways.sort_by(|&(u, a), &(v, b)| {
            half(u)
                .cmp(&half(v))
                .then_with(|| 0.cmp(&cross(u, v)))
                .then_with(|| a.cmp(&b))
        });
    }
    // Round a face on the left, a line is followed by the next clockwise from it at its end.
    let next = |(line, back): Along| -> Option<Along> {
        let end = *points(lines, (line, back)).last()?;
        let ways = leaving.get(&end)?;
        let i = ways.iter().position(|&(_, along)| along == (line, !back))?;
        Some(ways[(i + ways.len() - 1) % ways.len()].1)
    };
    let mut seen: BTreeSet<Along> = BTreeSet::new();
    let mut faces = Vec::new();
    for start in (0..lines.len()).flat_map(|i| [(i, false), (i, true)]) {
        let mut face = Vec::new();
        let mut at = start;
        while seen.insert(at) {
            face.push(at);
            let Some(after) = next(at) else { break };
            at = after;
        }
        if !face.is_empty() {
            faces.push(face);
        }
    }
    faces
}

/// The points round the face `face` of `lines`, without its last point, which is its first.
fn round(lines: &[Vec<Point>], face: &[Along]) -> Vec<Point> {
    let mut ring = Vec::new();
    for &along in face {
        let points = points(lines, along);
        ring.extend_from_slice(&points[..points.len() - 1]);
    }
    ring
}

/// The corner of a block at the point `at` where a street's edge that runs along `u` and lies
/// `before` to the left of its line meets one that runs along `v` and lies `after` to the left. The
/// lines are as long as `u` and `v`. It is one point, where the two edges meet, if they meet beside
/// both of the lines, or not far past the ends of them. Otherwise it is two, one on each edge.
///
/// Where a curve meets a wider street, the wider one's edge can meet that of the curve further back
/// than its last piece. The two points then lie past where the edges cross, for [`divided`] to find.
fn corner(at: Point, (u, before): (Vector, u32), (v, after): (Vector, u32)) -> Option<Vec<Point>> {
    let (long_u, long_v) = (length(u), length(v));
    let (u, v) = (unit(u), unit(v));
    let (h, k) = (i128::from(before), i128::from(after));
    let (turn, same) = (cross(u, v) / UNIT, dot(u, v) / UNIT);
    let furthest = i128::from(before.max(after)) + 1;
    // How far to run the first edge on, and the second back, so that they cross.
    let mut over = (0, 0);
    if turn == 0 && same > 0 && before == after {
        return Some(vec![moved(at, left(u), h)?]);
    }
    if turn != 0 {
        // How far the meeting point is past the end of the first line, and past the start of the
        // second.
        let past = round_div((h * same - k * UNIT) * turn.signum(), turn.abs());
        let along = round_div((h * UNIT - k * same) * turn.signum(), turn.abs());
        let fits = |past: i128, long: u32| past <= furthest && -past <= i128::from(long);
        if fits(past, long_u) && fits(-along, long_v) && (turn > 0 || same >= 0) {
            let part = |from: i32, u: i128, v: i128| {
                let sum = (h * v - k * u) * turn.signum();
                i128::from(from) + round_div(sum, turn.abs())
            };
            return Some(vec![checked(part(at.x, u.0, v.0), part(at.y, u.1, v.1))?]);
        }
        if turn > 0 {
            let run = |by: i128| {
                if (1..=furthest).contains(&by) {
                    by + furthest
                } else {
                    0
                }
            };
            over = (run(past), run(-along));
        }
    }
    let (first, last) = (moved(at, left(u), h)?, moved(at, left(v), k)?);
    if turn <= 0 && same < 0 {
        // The street turns sharply round the end of the block, or stops: go square round its end.
        over = (h, k);
    }
    let first = moved(first, u, over.0)?;
    let last = moved(last, v, -over.1)?;
    Some(vec![first, last])
}

/// The edge of the face of `lines` with the points `ring`, moved in from each of its edges by the
/// distance that `inset` has in the same place.
fn moved_in(ring: &[Point], inset: &[u32]) -> Option<Vec<Point>> {
    let n = ring.len();
    let way = |i: usize| (between(ring[i], ring[(i + 1) % n]), inset[i]);
    let mut out: Vec<Point> = Vec::with_capacity(n);
    for (i, &at) in ring.iter().enumerate() {
        out.extend(corner(at, way((i + n - 1) % n), way(i))?);
    }
    out.dedup();
    while out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    Some(out)
}

/// The ring round the ground within `half` decimetres to either side of `line`, which is square
/// across at its ends.
fn outline(line: &[Point], half: u32) -> Option<Vec<Point>> {
    let by = i128::from(half);
    let mut out = Vec::new();
    for line in [line.to_vec(), line.iter().rev().copied().collect()] {
        let ways: Vec<Vector> = line.windows(2).map(|w| between(w[0], w[1])).collect();
        let (first, last) = (*ways.first()?, *ways.last()?);
        out.push(moved(line[0], left(unit(first)), by)?);
        for (at, w) in line[1..].iter().zip(ways.windows(2)) {
            out.extend(corner(*at, (w[0], half), (w[1], half))?);
        }
        out.push(moved(line[line.len() - 1], left(unit(last)), by)?);
    }
    out.dedup();
    Some(out)
}

/// The nearest whole point to where the lines from `a` to `b` and from `c` to `d` cross.
fn crossing(a: Point, b: Point, c: Point, d: Point) -> Option<Point> {
    let (u, v) = (between(a, b), between(c, d));
    let (over, times) = (cross(u, v), cross(between(a, c), v));
    if over == 0 {
        return None;
    }
    let part =
        |from: i32, u: i128| i128::from(from) + round_div(u * times * over.signum(), over.abs());
    checked(part(a.x, u.0), part(a.y, u.1))
}

/// The edges of `rings` divided wherever two of them meet, each once, so that they meet only at their
/// ends. It is `None` if rounding the crossings goes on making others.
fn divided(rings: &[Vec<Point>]) -> Option<Vec<Vec<Point>>> {
    let ordered = |(a, b): (Point, Point)| if a < b { (a, b) } else { (b, a) };
    let mut lines: BTreeSet<(Point, Point)> = rings
        .iter()
        .flat_map(|ring| edges(ring))
        .filter(|(a, b)| a != b)
        .map(ordered)
        .collect();
    for _ in 0..ROUNDS {
        let all: Vec<(Point, Point)> = lines.iter().copied().collect();
        let boxes: Vec<Rect> = all.iter().map(|&(a, b)| Rect::new(a, b)).collect();
        let mut on: Vec<Vec<Point>> = vec![Vec::new(); all.len()];
        for (i, &(a, b)) in all.iter().enumerate() {
            // The lines are in order from west to east.
            for (j, &(c, d)) in all.iter().enumerate().skip(i + 1) {
                if c.x > b.x {
                    break;
                }
                if !boxes[i].intersects(&boxes[j]) {
                    continue;
                }
                match segment_intersection(a, b, c, d) {
                    SegmentIntersection::Disjoint => {}
                    SegmentIntersection::Crossing => {
                        let at = crossing(a, b, c, d)?;
                        on[i].push(at);
                        on[j].push(at);
                    }
                    SegmentIntersection::Touching | SegmentIntersection::Overlapping => {
                        on[i].extend([c, d].into_iter().filter(|&p| on_segment(p, a, b)));
                        on[j].extend([a, b].into_iter().filter(|&p| on_segment(p, c, d)));
                    }
                }
            }
        }
        let mut next: BTreeSet<(Point, Point)> = BTreeSet::new();
        for (&(a, b), on) in all.iter().zip(&mut on) {
            on.extend([a, b]);
            on.sort_by_key(|&p| (squared_distance(a, p), p));
            on.dedup();
            next.extend(on.windows(2).map(|w| ordered((w[0], w[1]))));
        }
        if next == lines {
            return Some(lines.into_iter().map(|(a, b)| vec![a, b]).collect());
        }
        lines = next;
    }
    None
}

/// `ring` with fewer points, each of whose edges is within `reach` of the points it leaves out. The
/// corners at which it turns by more than 30° stay.
fn simplified(ring: &[Point], reach: u32) -> Vec<Point> {
    let n = ring.len();
    let way = |i: usize| between(ring[i % n], ring[(i + 1) % n]);
    let mut corners: Vec<usize> = (0..n)
        .filter(|&i| !is_gentle(way(i + n - 1), way(i)))
        .collect();
    if corners.len() < 2 {
        let first = corners.first().copied().unwrap_or(0);
        let furthest = (0..n).max_by_key(|&i| squared_distance(ring[first], ring[i]));
        corners = vec![first, furthest.unwrap_or(0)];
        corners.sort_unstable();
    }
    let mut out = Vec::new();
    for (k, &from) in corners.iter().enumerate() {
        let to = corners[(k + 1) % corners.len()];
        let count = (to + n - from) % n;
        let edge: Vec<Point> = (0..=count).map(|i| ring[(from + i) % n]).collect();
        out.push(edge[0]);
        follow(&edge, reach, &mut out);
    }
    out
}

/// A street round a face, or near it.
struct Beside<'a> {
    street: &'a Street,
    /// Half its width, or that of the narrowest street that it meets at an end, if less.
    least: u32,
}

/// Whether `ring` is a block of the face `face`: it is simple, no smaller than the least lot, inside
/// the face and clear of the streets `near`, but for `slack` decimetres. A street is measured to its
/// ends by its least width, beside what validation measures.
fn is_block(ring: &[Point], face: &[Point], near: &[Beside<'_>], slack: u32) -> bool {
    let is_clear = |beside: &Beside<'_>| {
        let street = beside.street;
        !street.is_nearer(ring, beside.least.saturating_sub(slack + 2))
            && !street.is_reached(ring)
            && locate(street.line[0], ring) == Location::Outside
    };
    has_room(ring, face) && near.iter().all(is_clear)
}

/// Whether `ring` is simple, no smaller than the least lot, and inside the face `face`.
fn has_room(ring: &[Point], face: &[Point]) -> bool {
    twice_area(ring) >= 2 * LEAST_AREA
        && check_ring(ring).is_ok()
        && locate(ring[0], face) == Location::Inside
}

/// The rings into which the edge `edge` of the ground of the face `face` divides it, moved in from
/// its streets as it is. Where one of them reaches into a street of `near`, as at a slanted end of a
/// street wider than those beside the ground, that street's edges, `further` decimetres out, divide
/// it as well.
fn parts(
    edge: Vec<Point>,
    face: &[Point],
    near: &[Beside<'_>],
    further: u32,
) -> Option<Vec<Vec<Point>>> {
    let mut rings = vec![edge];
    let within = |rings: &[Vec<Point>]| -> Option<Vec<Vec<Point>>> {
        let lines = divided(rings)?;
        let parts = faces(&lines).into_iter().map(|part| round(&lines, &part));
        Some(parts.filter(|ring| has_room(ring, face)).collect())
    };
    let parts = within(&rings)?;
    let reached = near
        .iter()
        .map(|beside| beside.street)
        .filter(|street| parts.iter().any(|ring| street.is_reached(ring)));
    rings.extend(
        reached.filter_map(|street| outline(&street.line, street.width.div_ceil(2) + further)),
    );
    if rings.len() == 1 {
        return Some(parts);
    }
    within(&rings).or(Some(parts))
}

/// Whether a side of either of the rings `a` and `b`, at least 3 m long, runs along the other, no more
/// than `reach` decimetres from it, so that there is no street between them. Rings that only meet at a
/// corner do not.
fn run_together(a: &[Point], b: &[Point], reach: u32) -> bool {
    let along = |a: &[Point], b: &[Point]| {
        edges(a)
            .filter(|&(p, q)| squared_distance(p, q) >= 30 * 30)
            .any(|(p, q)| {
                let middle = Point::new(p.x + (q.x - p.x) / 2, p.y + (q.y - p.y) / 2);
                edges(b).any(|(c, d)| squared_distance_to_segment(middle, c, d).is_within(reach))
            })
    };
    along(a, b) || along(b, a)
}

/// The blocks of the face with the points `face`, whose edges are beside streets of the widths
/// `widths`, among the streets `near`, and the parts of it that are clear of the streets in their
/// middle but are in no block.
fn blocks_of(face: &[Point], widths: &[u32], near: &[Beside<'_>]) -> [Vec<Vec<Point>>; 2] {
    let narrowest = widths.iter().copied().min().unwrap_or_default();
    let reach = STRAIGHTENED.min((narrowest / 4).saturating_sub(1));
    // The blocks, all that was found to be clear, and the parts of the face that were not.
    let [mut apart, mut clear, mut spoiled]: [Vec<Vec<Point>>; 3] = Default::default();
    // Rounding can spoil a block at one distance from its streets and not at another.
    for further in 0..4 {
        let inset: Vec<u32> = widths
            .iter()
            .map(|&width| width.div_ceil(2) + u32::from(width < NARROW) + further)
            .collect();
        let Some(parts) = moved_in(face, &inset).and_then(|edge| parts(edge, face, near, further))
        else {
            continue;
        };
        let (mut blocks, other): (Vec<_>, Vec<_>) = parts
            .into_iter()
            .partition(|ring| is_block(ring, face, near, 0));
        spoiled.extend(other);
        // Ground that was clear nearer to its streets is a block already, or was left to a larger one.
        blocks.retain(|ring| !clear.iter().any(|other| rings_overlap(other, ring)));
        clear.extend(blocks.iter().cloned());
        // Blocks have streets between them, so of two that share an edge only the larger is kept.
        blocks.sort_by_key(|ring| (-twice_area(ring), ring.clone()));
        let mut kept: Vec<Vec<Point>> = Vec::new();
        for ring in blocks {
            let own: BTreeSet<(Point, Point)> = edges(&ring).collect();
            let shares = |other: &Vec<Point>| edges(other).any(|(a, b)| own.contains(&(b, a)));
            if !kept.iter().any(shares) {
                kept.push(ring);
            }
        }
        for ring in &mut kept {
            let simple = simplified(ring, reach);
            if is_block(&simple, face, near, reach) {
                *ring = simple;
            }
        }
        // No two of them overlap, or lie side by side, once their edges are straightened. One found
        // nearer to the streets is up to `further` from the edge that it would share with one here.
        for ring in kept {
            let meets = |other: &Vec<Point>| {
                rings_overlap(other, &ring) || run_together(other, &ring, 2 + further)
            };
            if !apart.iter().any(meets) {
                apart.push(ring);
            }
        }
    }
    let in_street = |p: Point| {
        near.iter().map(|beside| beside.street).any(|street| {
            let half = street.width.div_ceil(2);
            let mut pieces = street.line.windows(2);
            pieces.any(|w| squared_distance_to_segment(p, w[0], w[1]).is_within(half))
        })
    };
    let mut lost: Vec<Vec<Point>> = Vec::new();
    for ring in clear.into_iter().chain(spoiled) {
        let middle = centroid(&ring).map(|c| c.round());
        let is_clear =
            middle.is_some_and(|p| locate(p, &ring) == Location::Inside && !in_street(p));
        let is_in_face = ring.iter().all(|&p| locate(p, face) != Location::Outside);
        let is_new =
            |others: &[Vec<Point>]| !others.iter().any(|other| rings_overlap(other, &ring));
        if is_clear && is_in_face && is_new(&apart) && is_new(&lost) {
            lost.push(ring);
        }
    }
    [apart, lost]
}

/// What a network of streets encloses.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Enclosed {
    /// The blocks, those of one face after those of another.
    pub blocks: Vec<Block>,
    /// The faces with no room for a block clear of every street, and the parts of the others that are
    /// in no block though their middles are clear, each as the points round it.
    pub cramped: Vec<Vec<Point>>,
}

/// Finds the blocks that `streets` enclose. The streets meet only at their ends, and are all joined to
/// one another, as validation requires. A street of fewer than two points, or that leaves the
/// coordinate limit, is left out.
///
/// Every block lies half a street's width or more from the lines of the streets round it, but for
/// rounding and for 5 dm by which its edges are straightened. A street that ends inside a face has the
/// block go round its end, and a block stops at the edge of any other street that reaches over it.
#[must_use]
pub fn enclosed(streets: &[Street]) -> Enclosed {
    // The place of each street that has a length, and its line.
    let (mut places, mut lines) = (Vec::new(), Vec::new());
    for (i, street) in streets.iter().enumerate() {
        let mut line = street.line.clone();
        line.dedup();
        if line.len() > 1 && line.iter().all(|p| p.is_within_limit()) {
            places.push(i);
            lines.push(line);
        }
    }
    let width = |line: usize| streets[places[line]].width;
    // The narrowest street at each node.
    let mut narrowest: BTreeMap<Point, u32> = BTreeMap::new();
    let ends = |line: &[Point]| [line[0], line[line.len() - 1]];
    for (i, line) in lines.iter().enumerate() {
        for end in ends(line) {
            let least = narrowest.entry(end).or_insert(width(i));
            *least = width(i).min(*least);
        }
    }
    let mut found = Enclosed::default();
    for around in faces(&lines) {
        let face = round(&lines, &around);
        if twice_area(&face) <= 0 {
            continue;
        }
        let widths: Vec<u32> = around
            .iter()
            .flat_map(|&(line, _)| vec![width(line); lines[line].len() - 1])
            .collect();
        let bounds = Rect::of_points(&face);
        let is_near = |&line: &usize| {
            Rect::of_points(&lines[line])
                .zip(bounds)
                .is_some_and(|(a, b)| a.expanded(width(line)).intersects(&b))
        };
        let near: Vec<usize> = (0..lines.len()).filter(is_near).collect();
        let beside: Vec<Beside<'_>> = near
            .iter()
            .map(|&i| Beside {
                street: &streets[places[i]],
                least: ends(&lines[i])
                    .iter()
                    .map(|end| narrowest[end])
                    .fold(width(i), u32::min)
                    / 2,
            })
            .collect();
        let [blocks, lost] = blocks_of(&face, &widths, &beside);
        if blocks.is_empty() {
            found.cramped.push(face);
            continue;
        }
        found.cramped.extend(lost);
        let mut around: Vec<usize> = around.iter().map(|&(line, _)| places[line]).collect();
        around.sort_unstable();
        around.dedup();
        found.blocks.extend(blocks.into_iter().map(|ring| Block {
            ring,
            streets: around.clone(),
        }));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::super::tests::random_streets;
    use super::*;

    /// The faces of `streets`, each as the points round it.
    fn faces_of(streets: &[Street]) -> Vec<Vec<Point>> {
        let lines: Vec<Vec<Point>> = streets.iter().map(|street| street.line.clone()).collect();
        let around = faces(&lines);
        let rings = around.iter().map(|around| round(&lines, around));
        rings.filter(|ring| twice_area(ring) > 0).collect()
    }

    /// Whether `p` is `clear` decimetres or more from the edge of every one of `streets`.
    fn is_clear(p: Point, streets: &[Street], clear: u32) -> bool {
        streets.iter().all(|street| {
            let reach = street.width.div_ceil(2) + clear;
            let mut pieces = street.line.windows(2);
            !pieces.any(|w| squared_distance_to_segment(p, w[0], w[1]).is_within(reach))
        })
    }

    /// The first point, of those 5 m apart, that is enclosed by `streets` and 4 m clear of them all, but
    /// is in no block.
    fn lost_ground(streets: &[Street]) -> Option<Point> {
        let blocks = enclosed(streets).blocks;
        let holds = |ring: &[Point], p: Point| locate(p, ring) != Location::Outside;
        faces_of(streets).iter().find_map(|face| {
            let bounds = Rect::of_points(face)?;
            let (min, max) = (bounds.min(), bounds.max());
            (min.x..=max.x)
                .step_by(50)
                .flat_map(|x| (min.y..=max.y).step_by(50).map(move |y| Point::new(x, y)))
                .find(|&p| {
                    holds(face, p)
                        && is_clear(p, streets, 40)
                        && !blocks.iter().any(|block| holds(&block.ring, p))
                })
        })
    }

    #[test]
    fn a_curve_that_meets_a_wider_street_at_a_slant_leaves_a_block() {
        let street = |points: &[(i32, i32)], width| Street {
            line: points.iter().map(|&(x, y)| Point::new(x, y)).collect(),
            width,
        };
        // The last piece of the lane is shorter than half the width of the street that it meets.
        let streets = [
            street(&[(2000, 0), (1000, 0)], 100),
            street(&[(1000, 0), (1000, -900), (2300, -900)], 40),
            street(&[(2300, -900), (2300, -450), (2024, -33), (2000, 0)], 40),
        ];
        let found = enclosed(&streets);
        assert_eq!((found.blocks.len(), found.cramped.len()), (1, 0));
        assert_eq!(lost_ground(&streets), None);
    }

    #[test]
    fn a_wide_street_cuts_the_corner_that_it_reaches_over() {
        let street = |points: &[(i32, i32)], width| Street {
            line: points.iter().map(|&(x, y)| Point::new(x, y)).collect(),
            width,
        };
        // The wide street ends at the north corner of the eastern block, which is beside lanes only.
        let streets = [
            street(&[(0, 700), (-360, -350)], 84),
            street(&[(0, 700), (0, 0)], 18),
            street(&[(0, 0), (-360, -350)], 18),
            street(&[(0, 700), (700, 0)], 18),
            street(&[(700, 0), (0, 0)], 18),
        ];
        let found = enclosed(&streets);
        assert_eq!((found.blocks.len(), found.cramped.len()), (2, 0));
        assert_eq!(lost_ground(&streets), None);
        assert!(!found.blocks.iter().any(|b| streets[0].is_reached(&b.ring)));
    }

    #[test]
    fn a_part_of_a_face_that_is_clear_only_further_from_its_streets_is_a_block() {
        // Rounding spoils the small eastern part of one face at the first distance.
        let streets = random_streets(112).unwrap();
        let found = enclosed(&streets);
        let holds = |p: Point| {
            let mut rings = found.blocks.iter().map(|block| &block.ring);
            rings.any(|ring| locate(p, ring) == Location::Inside)
        };
        assert!(holds(Point::new(-200, -40)) && holds(Point::new(70, -35)));
    }

    #[test]
    fn blocks_found_at_different_distances_from_their_streets_are_not_side_by_side() {
        let ring = |from: i32, to: i32| {
            [(from, 0), (to, 0), (to, 200), (from, 200)].map(|(x, y)| Point::new(x, y))
        };
        let (west, east) = (ring(0, 100), ring(103, 300));
        assert!(!run_together(&west, &east, 2) && run_together(&west, &east, 2 + 3));
        assert!(!run_together(&west, &ring(118, 300), 2 + 3));
    }

    /// Checks that no ground of the first `count` random networks is lost.
    fn check_ground(count: u64) {
        for n in 0..count {
            let lost = random_streets(n).and_then(|streets| lost_ground(&streets));
            assert_eq!(lost, None, "{n}");
        }
    }

    #[test]
    fn ground_clear_of_random_streets_is_in_a_block() {
        check_ground(200);
    }

    #[test]
    #[ignore = "five thousand networks, for the nightly run"]
    fn ground_clear_of_many_random_streets_is_in_a_block() {
        check_ground(5000);
    }
}
