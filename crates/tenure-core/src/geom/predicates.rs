//! Orientation, segment intersection and distance.

use std::cmp::Ordering;

use super::Point;

/// Which way a path turns, or the side of a directed line a point lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Orientation {
    /// A right turn: the point is to the right of the line.
    Clockwise,
    /// No turn: the three points lie on one line, or two of them coincide.
    Collinear,
    /// A left turn: the point is to the left of the line.
    CounterClockwise,
}

/// Twice the signed area of the triangle `o`, `a`, `b`: the cross product of `a - o` and `b - o`.
///
/// It is positive when `o`, `a`, `b` turn counter-clockwise, negative when they turn clockwise and
/// zero when they are collinear. Its magnitude is at most 2<sup>51</sup> inside [`COORD_LIMIT`].
///
/// [`COORD_LIMIT`]: super::COORD_LIMIT
pub fn cross(o: Point, a: Point, b: Point) -> i64 {
    debug_assert!(o.is_within_limit() && a.is_within_limit() && b.is_within_limit());
    let (ax, ay) = (
        i64::from(a.x) - i64::from(o.x),
        i64::from(a.y) - i64::from(o.y),
    );
    let (bx, by) = (
        i64::from(b.x) - i64::from(o.x),
        i64::from(b.y) - i64::from(o.y),
    );
    ax * by - ay * bx
}

/// The side of the directed line from `a` to `b` that `c` lies on.
pub fn orient(a: Point, b: Point, c: Point) -> Orientation {
    match cross(a, b, c).cmp(&0) {
        Ordering::Less => Orientation::Clockwise,
        Ordering::Equal => Orientation::Collinear,
        Ordering::Greater => Orientation::CounterClockwise,
    }
}

/// Whether `p` lies on the closed segment from `a` to `b`, its endpoints included. A segment of
/// zero length is the single point `a`.
pub fn on_segment(p: Point, a: Point, b: Point) -> bool {
    cross(a, b, p) == 0
        && a.x.min(b.x) <= p.x
        && p.x <= a.x.max(b.x)
        && a.y.min(b.y) <= p.y
        && p.y <= a.y.max(b.y)
}

/// How two closed segments meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SegmentIntersection {
    /// The segments share no point.
    Disjoint,
    /// The segments share exactly one point, which is an endpoint of at least one of them. This
    /// includes two edges meeting at a common vertex, a T-junction, and segments of zero length
    /// that lie on the other segment.
    Touching,
    /// The segments share exactly one point, which is interior to both: each passes from one side
    /// of the other to the other side.
    Crossing,
    /// The segments are collinear and share a stretch of positive length.
    Overlapping,
}

/// How the closed segment from `a1` to `a2` meets the closed segment from `b1` to `b2`.
///
/// The result does not depend on the order of the two segments or of the endpoints within each.
/// A segment of zero length is a point, so it is either `Disjoint` from the other segment or
/// `Touching` it.
pub fn segment_intersection(a1: Point, a2: Point, b1: Point, b2: Point) -> SegmentIntersection {
    use SegmentIntersection::*;

    let d1 = cross(b1, b2, a1).signum();
    let d2 = cross(b1, b2, a2).signum();
    let d3 = cross(a1, a2, b1).signum();
    let d4 = cross(a1, a2, b2).signum();

    if d1 == 0 && d2 == 0 && d3 == 0 && d4 == 0 {
        // All four points lie on one line. Compare the segments as intervals along an axis on
        // which the line is not constant; if it is constant on x, it is vertical or a point.
        let use_y = a1.x == a2.x && a2.x == b1.x && b1.x == b2.x;
        let key = |p: Point| if use_y { p.y } else { p.x };
        let (alo, ahi) = (key(a1).min(key(a2)), key(a1).max(key(a2)));
        let (blo, bhi) = (key(b1).min(key(b2)), key(b1).max(key(b2)));
        let lo = alo.max(blo);
        let hi = ahi.min(bhi);
        return match lo.cmp(&hi) {
            Ordering::Greater => Disjoint,
            Ordering::Equal => Touching,
            Ordering::Less => Overlapping,
        };
    }

    if d1 * d2 > 0 || d3 * d4 > 0 {
        return Disjoint;
    }
    if d1 != 0 && d2 != 0 && d3 != 0 && d4 != 0 {
        Crossing
    } else {
        Touching
    }
}

/// The squared distance between two points, in square decimetres.
pub fn squared_distance(p: Point, q: Point) -> u64 {
    debug_assert!(p.is_within_limit() && q.is_within_limit());
    let dx = i64::from(p.x) - i64::from(q.x);
    let dy = i64::from(p.y) - i64::from(q.y);
    (dx * dx + dy * dy) as u64
}

/// The squared distance from `p` to the nearest point of the closed segment from `a` to `b`.
///
/// The nearest point may not lie on the decimetre grid, so the result is an exact fraction.
pub fn squared_distance_to_segment(p: Point, a: Point, b: Point) -> SquaredDistance {
    let (dx, dy) = (
        i64::from(b.x) - i64::from(a.x),
        i64::from(b.y) - i64::from(a.y),
    );
    let (px, py) = (
        i64::from(p.x) - i64::from(a.x),
        i64::from(p.y) - i64::from(a.y),
    );
    let length2 = dx * dx + dy * dy;
    let along = px * dx + py * dy;
    if length2 == 0 || along <= 0 {
        return SquaredDistance::from_integer(squared_distance(p, a));
    }
    if along >= length2 {
        return SquaredDistance::from_integer(squared_distance(p, b));
    }
    // The foot of the perpendicular lies inside the segment; the distance is |cross| / length.
    let c = u128::from(cross(a, b, p).unsigned_abs());
    SquaredDistance::new(c * c, length2 as u64)
}

/// An exact squared distance in square decimetres: a fraction with a positive denominator.
///
/// Distances compare exactly with each other, and with whole numbers through
/// [`from_integer`](Self::from_integer). Equal values compare equal whatever their numerators and
/// denominators.
#[derive(Clone, Copy, Debug)]
pub struct SquaredDistance {
    numerator: u128,
    denominator: u64,
}

impl SquaredDistance {
    fn new(numerator: u128, denominator: u64) -> SquaredDistance {
        debug_assert!(denominator > 0);
        SquaredDistance {
            numerator,
            denominator,
        }
    }

    /// The whole number of square decimetres `value`.
    pub fn from_integer(value: u64) -> SquaredDistance {
        SquaredDistance::new(u128::from(value), 1)
    }

    /// The numerator of the fraction.
    pub fn numerator(&self) -> u128 {
        self.numerator
    }

    /// The denominator of the fraction, always positive.
    pub fn denominator(&self) -> u64 {
        self.denominator
    }

    /// The squared distance rounded down to a whole number of square decimetres.
    pub fn floor(&self) -> u128 {
        self.numerator / u128::from(self.denominator)
    }

    /// The distance itself rounded down to a whole number of decimetres.
    pub fn distance_floor(&self) -> u64 {
        // The floor of the root of x equals the integer root of the floor of x.
        self.floor().isqrt() as u64
    }

    /// Whether the distance is at most `distance` decimetres.
    pub fn is_within(&self, distance: u32) -> bool {
        let d = u64::from(distance);
        *self <= SquaredDistance::from_integer(d * d)
    }
}

/// The 192-bit product of `a` and `b`, as its high 128 bits and low 64 bits.
fn wide_product(a: u128, b: u64) -> (u128, u64) {
    let b = u128::from(b);
    let low = (a & u128::from(u64::MAX)) * b;
    let high = (a >> 64) * b + (low >> 64);
    (high, low as u64)
}

impl Ord for SquaredDistance {
    fn cmp(&self, other: &Self) -> Ordering {
        wide_product(self.numerator, other.denominator)
            .cmp(&wide_product(other.numerator, self.denominator))
    }
}

impl PartialOrd for SquaredDistance {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for SquaredDistance {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for SquaredDistance {}

#[cfg(test)]
mod tests {
    use super::super::COORD_LIMIT;
    use super::super::test_support::Sequence;
    use super::SegmentIntersection::*;
    use super::*;

    fn p(x: i32, y: i32) -> Point {
        Point::new(x, y)
    }

    #[test]
    fn orientation_of_turns() {
        assert_eq!(
            orient(p(0, 0), p(10, 0), p(5, 1)),
            Orientation::CounterClockwise
        );
        assert_eq!(orient(p(0, 0), p(10, 0), p(5, -1)), Orientation::Clockwise);
        assert_eq!(orient(p(0, 0), p(10, 0), p(20, 0)), Orientation::Collinear);
        assert_eq!(orient(p(3, 3), p(3, 3), p(9, 1)), Orientation::Collinear);
        assert_eq!(cross(p(0, 0), p(10, 0), p(0, 10)), 100);
    }

    #[test]
    fn cross_is_exact_at_the_limit() {
        let l = COORD_LIMIT;
        // A near-degenerate turn across the whole range, which floating point would misjudge.
        assert_eq!(cross(p(-l, -l), p(l, l), p(l - 1, l)), 2 * i64::from(l));
        assert_eq!(
            cross(p(-l, -l), p(l, l), p(l, -l)),
            -4 * i64::from(l) * i64::from(l)
        );
        assert_eq!(cross(p(-l, -l), p(l, l), p(0, 0)), 0);
    }

    #[test]
    fn points_on_segments() {
        assert!(on_segment(p(5, 5), p(0, 0), p(10, 10)));
        assert!(on_segment(p(0, 0), p(0, 0), p(10, 10)));
        assert!(on_segment(p(10, 10), p(0, 0), p(10, 10)));
        assert!(!on_segment(p(11, 11), p(0, 0), p(10, 10)));
        assert!(!on_segment(p(5, 6), p(0, 0), p(10, 10)));
        assert!(on_segment(p(2, 2), p(2, 2), p(2, 2)));
        assert!(!on_segment(p(2, 3), p(2, 2), p(2, 2)));
    }

    /// Checks a case and every equivalent ordering of its segments and endpoints.
    fn check(a1: Point, a2: Point, b1: Point, b2: Point, expected: SegmentIntersection) {
        for (s, t) in [((a1, a2), (b1, b2)), ((b1, b2), (a1, a2))] {
            for (u1, u2) in [s, (s.1, s.0)] {
                for (v1, v2) in [t, (t.1, t.0)] {
                    assert_eq!(
                        segment_intersection(u1, u2, v1, v2),
                        expected,
                        "{u1:?}-{u2:?} with {v1:?}-{v2:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn crossing_segments() {
        check(p(0, 0), p(10, 10), p(0, 10), p(10, 0), Crossing);
        check(p(0, 0), p(10, 1), p(5, -5), p(5, 5), Crossing);
    }

    #[test]
    fn disjoint_segments() {
        check(p(0, 0), p(10, 0), p(0, 1), p(10, 1), Disjoint);
        check(p(0, 0), p(10, 10), p(6, 4), p(20, -10), Disjoint);
        // The lines cross, but beyond the end of one segment.
        check(p(0, 0), p(4, 4), p(0, 10), p(10, 0), Disjoint);
    }

    #[test]
    fn touching_segments() {
        // Sharing an endpoint, as consecutive edges do.
        check(p(0, 0), p(10, 0), p(10, 0), p(10, 10), Touching);
        // A T-junction.
        check(p(0, 0), p(10, 0), p(5, 0), p(5, 10), Touching);
        // End to end on one line.
        check(p(0, 0), p(10, 0), p(10, 0), p(20, 0), Touching);
        check(p(0, 0), p(0, 10), p(0, 10), p(0, 20), Touching);
    }

    #[test]
    fn collinear_segments() {
        check(p(0, 0), p(10, 0), p(5, 0), p(20, 0), Overlapping);
        check(p(0, 0), p(10, 10), p(2, 2), p(4, 4), Overlapping);
        check(p(0, 0), p(0, 10), p(0, 3), p(0, 30), Overlapping);
        check(p(0, 0), p(10, 0), p(0, 0), p(10, 0), Overlapping);
        check(p(0, 0), p(10, 0), p(11, 0), p(20, 0), Disjoint);
        check(p(0, 0), p(0, 10), p(0, 11), p(0, 20), Disjoint);
    }

    #[test]
    fn zero_length_segments() {
        check(p(5, 0), p(5, 0), p(0, 0), p(10, 0), Touching);
        check(p(0, 0), p(0, 0), p(0, 0), p(10, 0), Touching);
        check(p(5, 1), p(5, 1), p(0, 0), p(10, 0), Disjoint);
        check(p(11, 0), p(11, 0), p(0, 0), p(10, 0), Disjoint);
        check(p(3, 3), p(3, 3), p(3, 3), p(3, 3), Touching);
        check(p(3, 3), p(3, 3), p(3, 4), p(3, 4), Disjoint);
        check(p(3, 3), p(3, 3), p(4, 3), p(4, 3), Disjoint);
    }

    /// Classifies by solving `a1 + t (a2 - a1) = b1 + u (b2 - b1)` for the parameters as exact
    /// fractions, which is independent of the orientation tests.
    fn parametric(a1: Point, a2: Point, b1: Point, b2: Point) -> SegmentIntersection {
        let v = |q: Point, r: Point| {
            (
                i64::from(r.x) - i64::from(q.x),
                i64::from(r.y) - i64::from(q.y),
            )
        };
        let det = |(x1, y1): (i64, i64), (x2, y2): (i64, i64)| x1 * y2 - y1 * x2;
        let dot = |(x1, y1): (i64, i64), (x2, y2): (i64, i64)| x1 * x2 + y1 * y2;
        let (r, s, w) = (v(a1, a2), v(b1, b2), v(a1, b1));
        match (a1 == a2, b1 == b2) {
            (true, true) => return if a1 == b1 { Touching } else { Disjoint },
            (true, false) => {
                return if on_segment(a1, b1, b2) {
                    Touching
                } else {
                    Disjoint
                };
            }
            (false, true) => {
                return if on_segment(b1, a1, a2) {
                    Touching
                } else {
                    Disjoint
                };
            }
            (false, false) => {}
        }
        let den = det(r, s);
        if den == 0 {
            if det(w, r) != 0 {
                return Disjoint;
            }
            // Collinear: the parameters of b1 and b2 along a, scaled by |r|^2.
            let rr = dot(r, r);
            let t0 = dot(w, r);
            let t1 = dot(v(a1, b2), r);
            let lo = t0.min(t1).max(0);
            let hi = t0.max(t1).min(rr);
            return match lo.cmp(&hi) {
                Ordering::Greater => Disjoint,
                Ordering::Equal => Touching,
                Ordering::Less => Overlapping,
            };
        }
        // t = det(w, s) / den and u = det(w, r) / den; make the denominator positive.
        let (mut tn, mut un, mut d) = (det(w, s), det(w, r), den);
        if d < 0 {
            (tn, un, d) = (-tn, -un, -d);
        }
        if tn < 0 || tn > d || un < 0 || un > d {
            Disjoint
        } else if tn == 0 || tn == d || un == 0 || un == d {
            Touching
        } else {
            Crossing
        }
    }

    #[test]
    fn segment_intersection_agrees_with_parametric_solution() {
        let mut seq = Sequence::new(1);
        for _ in 0..5000 {
            let (a1, a2, b1, b2) = (
                seq.point(0, 5),
                seq.point(0, 5),
                seq.point(0, 5),
                seq.point(0, 5),
            );
            assert_eq!(
                segment_intersection(a1, a2, b1, b2),
                parametric(a1, a2, b1, b2),
                "{a1:?}-{a2:?} with {b1:?}-{b2:?}"
            );
        }
    }

    #[test]
    fn segment_intersection_is_symmetric() {
        let mut seq = Sequence::new(2);
        for _ in 0..2000 {
            let (a1, a2, b1, b2) = (
                seq.point(-6, 6),
                seq.point(-6, 6),
                seq.point(-6, 6),
                seq.point(-6, 6),
            );
            check(a1, a2, b1, b2, segment_intersection(a1, a2, b1, b2));
        }
    }

    #[test]
    fn distance_between_points() {
        assert_eq!(squared_distance(p(0, 0), p(3, 4)), 25);
        let l = COORD_LIMIT;
        assert_eq!(
            squared_distance(p(-l, -l), p(l, l)),
            8 * (l as u64) * (l as u64)
        );
    }

    #[test]
    fn distance_to_segments() {
        let a = p(0, 0);
        let b = p(10, 0);
        // The perpendicular foot inside the segment.
        assert_eq!(
            squared_distance_to_segment(p(4, 3), a, b),
            SquaredDistance::from_integer(9)
        );
        // Beyond each end.
        assert_eq!(
            squared_distance_to_segment(p(-3, 4), a, b),
            SquaredDistance::from_integer(25)
        );
        assert_eq!(
            squared_distance_to_segment(p(13, -4), a, b),
            SquaredDistance::from_integer(25)
        );
        // On the segment.
        assert_eq!(
            squared_distance_to_segment(p(7, 0), a, b),
            SquaredDistance::from_integer(0)
        );
        // A segment of zero length.
        assert_eq!(
            squared_distance_to_segment(p(3, 4), a, a),
            SquaredDistance::from_integer(25)
        );
        // A diagonal: the distance from (0, 1) to the line y = x is 1/sqrt(2), squared 1/2.
        let d = squared_distance_to_segment(p(0, 1), p(-5, -5), p(5, 5));
        assert_eq!(d, SquaredDistance::new(1, 2));
        assert_eq!((d.numerator(), d.denominator()), (100, 200));
        assert_eq!(d.floor(), 0);
        assert!(d < SquaredDistance::from_integer(1));
        assert!(d > SquaredDistance::from_integer(0));
        assert!(d.is_within(1));
        assert!(!d.is_within(0));
    }

    #[test]
    fn distance_floor_takes_the_root() {
        let d = squared_distance_to_segment(p(0, 30), p(-100, 0), p(100, 1));
        // The exact distance is just under 29.5.
        assert_eq!(d.distance_floor(), 29);
        assert_eq!(SquaredDistance::from_integer(99).distance_floor(), 9);
        assert_eq!(SquaredDistance::from_integer(100).distance_floor(), 10);
    }

    #[test]
    fn distances_compare_exactly_near_the_limit() {
        let l = COORD_LIMIT;
        // Two long, nearly parallel segments whose distances from a point differ by a hair, with
        // numerators near 2^102 and denominators near 2^51.
        let a = squared_distance_to_segment(p(0, 1), p(-l, -l), p(l, l - 1));
        let b = squared_distance_to_segment(p(0, 1), p(-l, -l), p(l, l - 2));
        assert!(a.numerator() > 1 << 40 || a.denominator() > 1 << 40);
        assert!(a < b);
        assert!(b > a);
        assert_ne!(a, b);
        let c = squared_distance_to_segment(p(1, 0), p(-l, -l + 1), p(l, l));
        assert_eq!(a.cmp(&a), Ordering::Equal);
        assert_eq!(c.partial_cmp(&c), Some(Ordering::Equal));
    }

    #[test]
    fn equal_fractions_compare_equal() {
        let half = SquaredDistance::new(1, 2);
        let also_half = SquaredDistance::new(3, 6);
        assert_eq!(half, also_half);
        assert_eq!(half.cmp(&also_half), Ordering::Equal);
        let big = SquaredDistance::new(u128::MAX, u64::MAX);
        let bigger = SquaredDistance::new(u128::MAX, u64::MAX - 1);
        assert!(big < bigger);
    }

    #[test]
    fn distance_to_segment_is_never_more_than_to_its_ends() {
        let mut seq = Sequence::new(3);
        for _ in 0..2000 {
            let (q, a, b) = (
                seq.point(-1000, 1000),
                seq.point(-1000, 1000),
                seq.point(-1000, 1000),
            );
            let d = squared_distance_to_segment(q, a, b);
            assert!(d <= SquaredDistance::from_integer(squared_distance(q, a)));
            assert!(d <= SquaredDistance::from_integer(squared_distance(q, b)));
            assert_eq!(d == SquaredDistance::from_integer(0), on_segment(q, a, b));
        }
    }
}
