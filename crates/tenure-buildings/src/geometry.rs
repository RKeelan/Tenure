//! Points and rings on the plan, in metres.
//!
//! A ring is a list of corners with an edge from each to the next, and from the last to the first.
//! Tests of where a point lies round distances to a micrometre, so that they give the same answer
//! at any angle.
//!
//! These functions check nothing. Except where they say otherwise they need a ring with at least one
//! corner, and give NaN or an infinity where the numbers have no answer. [`simple`] takes any ring,
//! so a ring from a city or a tileset has to pass it first.

use std::cmp::Ordering;

use crate::earcut;

/// A place or a direction: east, then north
pub type Point = [f64; 2];

/// The item at a place, starting again from the first after the last. There has to be an item.
pub fn at<T>(items: &[T], i: usize) -> &T {
    assert!(!items.is_empty(), "empty sequence");
    &items[i % items.len()]
}

/// The item before a place, which for the first is the last. The place has to be in the list.
pub fn before<T>(items: &[T], i: usize) -> &T {
    at(items, i + items.len() - 1)
}

/// The length of a vector, as `Math.hypot` works it out in V8. It scales by the largest part, so
/// that no square overflows, and carries the rounding error of each sum over to the next. The
/// square root of the sum of the squares can differ from it in the last bit.
pub fn hypot<const N: usize>(parts: [f64; N]) -> f64 {
    let parts = parts.map(f64::abs);
    let largest = parts.into_iter().fold(0.0, f64::max);
    if largest == f64::INFINITY {
        return largest;
    }
    if largest == 0.0 {
        return parts.into_iter().sum(); // NaN if any part is
    }
    let (mut sum, mut error) = (0.0, 0.0);
    for part in parts {
        let share = part / largest;
        let square = share * share - error;
        let next = sum + square;
        error = (next - sum) - square;
        sum = next;
    }
    sum.sqrt() * largest
}

/// The order of two numbers. -0 and 0 are equal, and so are two infinities.
pub fn order(a: f64, b: f64) -> Ordering {
    (a + 0.0).total_cmp(&(b + 0.0)) // -0 becomes 0
}

/// The lesser of two numbers, as `Math.min` has it: NaN if either is, and -0 before 0
pub fn least(a: f64, b: f64) -> f64 {
    if a.is_nan() || a < b || a == b && a.is_sign_negative() {
        a
    } else {
        b
    }
}

/// The greater of two numbers, as `Math.max` has it: NaN if either is, and 0 before -0
pub fn greatest(a: f64, b: f64) -> f64 {
    -least(-a, -b)
}

/// The number within `low` and `high` that is nearest to `n`, or `low` if they are the wrong way
/// round
pub fn clamp(n: f64, low: f64, high: f64) -> f64 {
    greatest(low, least(n, high))
}

/// The number that is part of the way between two, where 0 is the first and 1 is the second
pub fn between([a, b]: [f64; 2], t: f64) -> f64 {
    a + (b - a) * t
}

/// A length in whole micrometres
pub fn micro(n: f64) -> f64 {
    (n * 1e6 + 0.5).floor()
}

/// A length rounded to a micrometre, so that a limit gives the same answer at any angle
#[cfg_attr(not(test), expect(dead_code, reason = "for the layout of a town"))]
pub fn snap(n: f64) -> f64 {
    micro(n) / 1e6
}

/// A length in whole centimetres
pub fn cm(n: f64) -> f64 {
    (n * 100.0 + 0.5).floor()
}

pub fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

/// The point `t` times `b` away from `a`
pub fn shift(a: Point, b: Point, t: f64) -> Point {
    [a[0] + b[0] * t, a[1] + b[1] * t]
}

pub fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// The direction a quarter turn anticlockwise
pub fn left(a: Point) -> Point {
    [-a[1], a[0]]
}

/// The direction a quarter turn clockwise
pub fn right(a: Point) -> Point {
    [a[1], -a[0]]
}

pub fn length(v: Point) -> f64 {
    hypot(v)
}

/// The direction of a vector, which is NaN if it has no length
pub fn unit(v: Point) -> Point {
    let n = length(v);
    [v[0] / n, v[1] / n]
}

/// The vector from a corner of a ring to the next
pub fn edge(ring: &[Point], i: usize) -> Point {
    sub(*at(ring, i + 1), *at(ring, i))
}

/// The sine of the turn at a corner, which is positive where the ring turns left. It is NaN if
/// either edge has no length.
pub fn turn(ring: &[Point], i: usize) -> f64 {
    // The first corner comes after the last, and an empty ring has neither.
    let before = i.checked_sub(1).unwrap_or(ring.len().saturating_sub(1));
    cross(unit(edge(ring, before)), unit(edge(ring, i)))
}

/// Whether a ring turns left or goes straight on at every corner. An empty ring does.
pub fn convex(ring: &[Point]) -> bool {
    (0..ring.len()).all(|i| turn(ring, i) >= -1e-10)
}

pub fn rectangle(ring: &[Point]) -> bool {
    let square = |i| dot(unit(edge(ring, i)), edge(ring, i + 1)).abs() < 5e-7;
    ring.len() == 4 && (0..4).all(square)
}

/// The area of a ring, which is negative if it is clockwise
pub fn area(ring: &[Point]) -> f64 {
    let o = *at(ring, 0);
    let sum = (0..ring.len()).fold(0.0, |sum, i| {
        sum + cross(sub(ring[i], o), sub(*at(ring, i + 1), o))
    });
    sum / 2.0
}

/// The centre of mass of a ring, which isn't finite if the ring has no area
pub fn centre(ring: &[Point]) -> Point {
    let o = *at(ring, 0);
    let mut sum = [0.0, 0.0];
    for (i, &p) in ring.iter().enumerate() {
        let (a, b) = (sub(p, o), sub(*at(ring, i + 1), o));
        sum = shift(sum, shift(a, b, 1.0), cross(a, b));
    }
    shift(o, sum, 1.0 / (6.0 * area(ring)))
}

/// Whether `p` is on the segment from `a` to `b`, to a micrometre
pub fn on(a: Point, b: Point, p: Point) -> bool {
    let (delta, v) = (sub(b, a), sub(p, a));
    if micro(length(delta)) == 0.0 {
        return micro(length(v)) == 0.0;
    }
    let along = unit(delta);
    micro(cross(along, v)) == 0.0
        && micro(dot(along, v)) >= 0.0
        && micro(dot(along, sub(p, b))) <= 0.0
}

/// 1 if `p` is to the left of the line from `a` to `b`, -1 if it is to the right, and 0 if it is
/// on the line or there is no line
fn side(a: Point, b: Point, p: Point) -> i32 {
    let away = micro(cross(unit(sub(b, a)), sub(p, a)));
    i32::from(away > 0.0) - i32::from(away < 0.0)
}

/// Whether the segment from `a` to `b` crosses the one from `c` to `d`, and more than touches it
pub fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool {
    side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0
}

/// Whether a ring has an area and doesn't touch or cross itself, for any list of points
pub fn simple(ring: &[Point]) -> bool {
    let n = ring.len();
    let sound =
        |i: usize| ring[i].iter().all(|n| n.is_finite()) && micro(length(edge(ring, i))) != 0.0;
    if n < 3 || !(0..n).all(sound) || area(ring).abs() < 1e-10 {
        return false;
    }
    (0..n).all(|i| {
        let (a, b) = (ring[i], *at(ring, i + 1));
        (0..n).all(|j| {
            let c = ring[j];
            j == i || j == (i + 1) % n || !on(a, b, c) && !crosses(a, b, c, *at(ring, j + 1))
        })
    })
}

/// Whether a point is inside a ring. `boundary` is the answer for a point on one of its edges.
pub fn inside(ring: &[Point], p: Point, boundary: bool) -> bool {
    let mut hit = false;
    for (i, &a) in ring.iter().enumerate() {
        let b = *at(ring, i + 1);
        if on(a, b, p) {
            return boundary;
        }
        if (a[1] > p[1]) != (b[1] > p[1])
            && a[0] + ((b[0] - a[0]) * (p[1] - a[1])) / (b[1] - a[1]) > p[0]
        {
            hit = !hit;
        }
    }
    hit
}

/// Cuts a ring into triangles, each as the places of its corners in the ring.
pub fn triangles(ring: &[Point]) -> Vec<[usize; 3]> {
    let closed = ring.len() > 2 && ring.first() == ring.last();
    earcut::triangles(&ring[..ring.len() - usize::from(closed)])
}

/// Whether two rings share more than a boundary. An empty ring shares nothing.
pub fn overlap(a: &[Point], b: &[Point]) -> bool {
    let crossing = a.iter().enumerate().any(|(i, &p)| {
        let q = *at(a, i + 1);
        let mut edges = b.iter().enumerate();
        edges.any(|(j, &r)| crosses(p, q, r, *at(b, j + 1)))
    });
    let within = |ring: &[Point], other: &[Point]| {
        let mut corners = ring.iter().enumerate();
        corners.any(|(i, &p)| {
            inside(other, p, false) || inside(other, shift(p, edge(ring, i), 0.5), false)
        }) || triangles(ring)
            .iter()
            .any(|corners| inside(other, centre(&corners.map(|i| ring[i])), false))
    };
    crossing || within(a, b) || within(b, a)
}

/// The part of a convex ring where `f` isn't negative. `f` has to be linear.
pub fn clip(ring: &[Point], f: impl Fn(Point) -> f64) -> Vec<Point> {
    let mut out = Vec::new();
    for (i, &a) in ring.iter().enumerate() {
        let b = *at(ring, i + 1);
        let (u, v) = (f(a), f(b));
        if u >= -1e-9 {
            out.push(a);
        }
        if (u > 1e-9 && v < -1e-9) || (u < -1e-9 && v > 1e-9) {
            out.push(shift(a, sub(b, a), u / (u - v)));
        }
    }
    out
}

/// The ring, turned round if it is clockwise
pub fn anticlockwise(ring: &[Point]) -> Vec<Point> {
    let mut ring = ring.to_vec();
    if area(&ring) < 0.0 {
        ring.reverse();
    }
    ring
}

/// Removes a hole from pieces of a surface. The hole and the pieces are convex and anticlockwise,
/// and so are the pieces that are left.
#[cfg_attr(not(test), expect(dead_code, reason = "for the layout of a town"))]
pub fn cut(pieces: &[Vec<Point>], hole: &[Point]) -> Vec<Vec<Point>> {
    pieces
        .iter()
        .flat_map(|piece| around(piece, hole))
        .collect()
}

fn around(piece: &[Point], hole: &[Point]) -> Vec<Vec<Point>> {
    let mut out = Vec::new();
    let mut rest = piece.to_vec();
    for (i, &p) in hole.iter().enumerate() {
        let axis = unit(edge(hole, i));
        let depth = |q: Point| cross(axis, sub(q, p));
        let beyond = clip(&rest, |q| -depth(q));
        if beyond.len() > 2 && area(&beyond) > 1e-9 {
            out.push(beyond);
        }
        rest = clip(&rest, depth);
        if rest.len() < 3 || area(&rest) < 1e-9 {
            return vec![piece.to_vec()];
        }
    }
    out
}

/// The box round a ring that is square to a direction
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// The direction
    pub x: Point,
    /// The direction to its left
    pub y: Point,
    /// The corner of the box with the least `u` and `v`
    pub origin: Point,
    /// The size of the box along `x`
    pub along: f64,
    /// The size of the box along `y`
    pub across: f64,
}

/// The box round a ring that is square to a direction, which has to be one long
pub fn frame(ring: &[Point], x: Point) -> Frame {
    let (y, o) = (left(x), *at(ring, 0));
    let bounds = |axis: Point| {
        let start = (f64::INFINITY, f64::NEG_INFINITY);
        ring.iter().fold(start, |(low, high), &p| {
            let along = dot(sub(p, o), axis);
            (least(low, along), greatest(high, along))
        })
    };
    let ((west, east), (south, north)) = (bounds(x), bounds(y));
    Frame {
        x,
        y,
        origin: shift(shift(o, x, west), y, south),
        along: east - west,
        across: north - south,
    }
}

impl Frame {
    /// The point `u` along the box and `v` across it
    pub fn point(&self, u: f64, v: f64) -> Point {
        shift(shift(self.origin, self.x, u), self.y, v)
    }

    /// How far a point is along the box
    pub fn u(&self, p: Point) -> f64 {
        dot(sub(p, self.origin), self.x)
    }

    /// How far a point is across the box
    pub fn v(&self, p: Point) -> f64 {
        dot(sub(p, self.origin), self.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeros_are_equal_and_so_are_infinities() {
        assert_eq!(order(-0.0, 0.0), Ordering::Equal);
        assert_eq!(order(f64::INFINITY, f64::INFINITY), Ordering::Equal);
        assert_eq!(order(-1.0, 0.5), Ordering::Less);
    }

    #[test]
    fn a_ring_with_a_number_that_is_not_finite_is_not_simple() {
        for n in [f64::NAN, f64::INFINITY] {
            assert!(!simple(&[[0.0, 0.0], [6.0, 0.0], [6.0, n], [0.0, 8.0]]));
        }
    }

    #[test]
    #[should_panic(expected = "empty sequence")]
    fn an_empty_ring_has_no_corner_to_turn_at() {
        turn(&[], 0);
    }
}
