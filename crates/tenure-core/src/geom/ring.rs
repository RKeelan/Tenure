//! Rings: area, centroid, point location, validity, containment and overlap.

use super::predicates::{SegmentIntersection, cross, on_segment, segment_intersection};
use super::{Point, Rect};

/// Twice the signed area of a ring, in square decimetres: positive when its vertices run
/// counter-clockwise, negative when clockwise, and zero for fewer than three vertices.
///
/// Halving it would lose half a square decimetre, so areas are kept doubled. For a ring that is
/// not simple it is the sum of the areas of its loops, each signed by its direction.
pub fn twice_area(ring: &[Point]) -> i128 {
    let Some(&origin) = ring.first() else {
        return 0;
    };
    edges(ring)
        .map(|(a, b)| i128::from(cross(origin, a, b)))
        .sum()
}

/// The centroid of a ring's area, as an exact fraction.
///
/// It is `(x_numerator / denominator, y_numerator / denominator)`, with a positive denominator
/// and the three integers sharing no common factor, so equal centroids have equal fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Centroid {
    x_numerator: i128,
    y_numerator: i128,
    denominator: i128,
}

impl Centroid {
    /// The numerator of the x coordinate.
    pub fn x_numerator(&self) -> i128 {
        self.x_numerator
    }

    /// The numerator of the y coordinate.
    pub fn y_numerator(&self) -> i128 {
        self.y_numerator
    }

    /// The shared denominator, always positive.
    pub fn denominator(&self) -> i128 {
        self.denominator
    }

    /// The centroid rounded to the nearest decimetre on each axis, with halves rounded up
    /// (towards north and east). The rounding commutes with moving the ring by whole decimetres.
    ///
    /// The rounded point of a concave ring can lie outside it, as the exact centroid can.
    pub fn round(&self) -> Point {
        let round = |n: i128| {
            let r = (2 * n + self.denominator).div_euclid(2 * self.denominator);
            i32::try_from(r).expect("a centroid lies within the bounds of its ring")
        };
        Point::new(round(self.x_numerator), round(self.y_numerator))
    }
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The centroid of a ring's area, or `None` if its signed area is zero.
///
/// The ring should be simple; for one that is not, this is the centroid of its loops weighted by
/// their signed areas. That may lie outside the ring's bounds, and is then moved, on each axis, to the
/// nearest edge of them.
pub fn centroid(ring: &[Point]) -> Option<Centroid> {
    let &origin = ring.first()?;
    let bounds = Rect::of_points(ring)?;
    // Sum over the triangles fanned from the first vertex, relative to it to keep values small.
    let (mut sx, mut sy, mut twice) = (0_i128, 0_i128, 0_i128);
    for (a, b) in edges(ring) {
        let c = i128::from(cross(origin, a, b));
        let ax = i128::from(a.x) - i128::from(origin.x);
        let ay = i128::from(a.y) - i128::from(origin.y);
        let bx = i128::from(b.x) - i128::from(origin.x);
        let by = i128::from(b.y) - i128::from(origin.y);
        sx += (ax + bx) * c;
        sy += (ay + by) * c;
        twice += c;
    }
    if twice == 0 {
        return None;
    }
    let mut den = 3 * twice;
    let mut x = sx + i128::from(origin.x) * den;
    let mut y = sy + i128::from(origin.y) * den;
    if den < 0 {
        (x, y, den) = (-x, -y, -den);
    }
    let within =
        |n: i128, min: i32, max: i32| n.clamp(i128::from(min) * den, i128::from(max) * den);
    let x = within(x, bounds.min().x, bounds.max().x);
    let y = within(y, bounds.min().y, bounds.max().y);
    let g = gcd(gcd(x.unsigned_abs(), y.unsigned_abs()), den.unsigned_abs()) as i128;
    Some(Centroid {
        x_numerator: x / g,
        y_numerator: y / g,
        denominator: den / g,
    })
}

/// Where a point lies relative to a ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Location {
    /// Strictly inside the ring.
    Inside,
    /// On one of the ring's edges, vertices included.
    Boundary,
    /// Strictly outside the ring.
    Outside,
}

/// Where `p` lies relative to `ring`, in either winding.
///
/// For a ring that is not simple, a point is inside when a ray from it crosses the ring an odd
/// number of times. A ring with fewer than three vertices has no inside.
pub fn locate(p: Point, ring: &[Point]) -> Location {
    locate_scaled((i64::from(p.x), i64::from(p.y)), ring, 1)
}

/// [`locate`] for the point `p / scale`, so that half-decimetre points can be located exactly
/// with a scale of 2.
fn locate_scaled(p: (i64, i64), ring: &[Point], scale: i64) -> Location {
    let (px, py) = p;
    let mut inside = false;
    for (a, b) in edges(ring) {
        let (ax, ay) = (i64::from(a.x) * scale, i64::from(a.y) * scale);
        let (bx, by) = (i64::from(b.x) * scale, i64::from(b.y) * scale);
        let c = (bx - ax) * (py - ay) - (by - ay) * (px - ax);
        if c == 0 && ax.min(bx) <= px && px <= ax.max(bx) && ay.min(by) <= py && py <= ay.max(by) {
            return Location::Boundary;
        }
        // Count the edges that cross the horizontal ray east of p. Each edge includes its lower
        // end and excludes its upper end, so a vertex on the ray is counted once or not at all,
        // as the ring passes through or only touches the ray. An edge that straddles the ray
        // cannot have c == 0 here, since that would put p on the edge.
        if (ay > py) != (by > py) {
            let upward = by > ay;
            if (c > 0) == upward {
                inside = !inside;
            }
        }
    }
    if inside {
        Location::Inside
    } else {
        Location::Outside
    }
}

/// Why a ring is not valid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RingError {
    /// The ring has fewer than three vertices.
    TooFewVertices,
    /// Edge `edge` has zero length: two consecutive vertices coincide.
    ZeroLengthEdge {
        /// The index of the first such edge.
        edge: usize,
    },
    /// Edges `first` and `second` meet where they should not: edges that are not consecutive
    /// share a point, or consecutive edges double back over each other. `first < second`, and
    /// the pair is the least such pair in that order.
    SelfIntersection {
        /// The lower edge index.
        first: usize,
        /// The higher edge index.
        second: usize,
    },
    /// The ring is simple but its vertices run clockwise.
    Clockwise,
}

/// Checks that a ring is valid: at least three vertices, no edge of zero length, simple, and
/// counter-clockwise. It reports the first problem in that order, so a ring that fails only on
/// winding gives [`RingError::Clockwise`] and is otherwise simple.
///
/// It sorts the edges by their west ends and compares each with the edges that overlap it from
/// west to east, which is close to linear for the shapes of parcels and buildings and quadratic
/// at worst.
pub fn check_ring(ring: &[Point]) -> Result<(), RingError> {
    let n = ring.len();
    if n < 3 {
        return Err(RingError::TooFewVertices);
    }
    if let Some(edge) = edges(ring).position(|(a, b)| a == b) {
        return Err(RingError::ZeroLengthEdge { edge });
    }

    let bounds: Vec<Rect> = edges(ring).map(|(a, b)| Rect::new(a, b)).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| (bounds[i].min().x, i));
    let mut worst: Option<(usize, usize)> = None;
    for (k, &i) in order.iter().enumerate() {
        for &j in &order[k + 1..] {
            if bounds[j].min().x > bounds[i].max().x {
                break;
            }
            if !bounds[i].intersects(&bounds[j]) {
                continue;
            }
            let (lo, hi) = (i.min(j), i.max(j));
            let adjacent = hi == lo + 1 || (lo == 0 && hi == n - 1);
            let (a1, a2) = (ring[lo], ring[(lo + 1) % n]);
            let (b1, b2) = (ring[hi], ring[(hi + 1) % n]);
            let meet = segment_intersection(a1, a2, b1, b2);
            let bad = if adjacent {
                meet == SegmentIntersection::Overlapping
            } else {
                meet != SegmentIntersection::Disjoint
            };
            if bad && worst.is_none_or(|w| (lo, hi) < w) {
                worst = Some((lo, hi));
            }
        }
    }
    if let Some((first, second)) = worst {
        return Err(RingError::SelfIntersection { first, second });
    }
    if twice_area(ring) < 0 {
        return Err(RingError::Clockwise);
    }
    Ok(())
}

/// The most pairs of edges that [`check_ring`] compares, found by sorting the edges.
pub(crate) fn check_ring_pairs(ring: &[Point]) -> u64 {
    let bounds: Vec<Rect> = edges(ring).map(|(a, b)| Rect::new(a, b)).collect();
    let mut wests: Vec<i32> = bounds.iter().map(|edge| edge.min().x).collect();
    wests.sort_unstable();
    // The edges that begin before each one ends are those that it is compared with, itself, and
    // those before it in the order. Over all the edges, the last two are 1 + 2 + … + n.
    let begun = |edge: &Rect| wests.partition_point(|&west| west <= edge.max().x) as u64;
    let n = bounds.len() as u64;
    bounds.iter().map(begun).sum::<u64>() - n * (n + 1) / 2
}

/// Whether the closed region of `inner` lies within the closed region of `outer`. Shared edges
/// and vertices are allowed, so a ring contains itself and a building may stand on its parcel's
/// boundary.
///
/// Both rings must be simple, in either winding; the result is unspecified otherwise. The cost is
/// proportional to the product of their vertex counts.
pub fn ring_contains(outer: &[Point], inner: &[Point]) -> bool {
    let (Some(ob), Some(ib)) = (Rect::of_points(outer), Rect::of_points(inner)) else {
        return false;
    };
    if !ob.contains_rect(&ib) || any_crossing(outer, inner) {
        return false;
    }
    // With no crossing, the inner ring lies within the outer region exactly when each of its
    // edge pieces does, and the outer ring has no holes, so neither does what it encloses.
    !boundary_pieces(inner, outer).outside
}

/// Whether the interiors of two rings share any area. Rings that only share edges or vertices,
/// such as neighbouring parcels, do not overlap; identical rings do.
///
/// Both rings must be simple, in either winding; the result is unspecified otherwise. The cost is
/// proportional to the product of their vertex counts.
pub fn rings_overlap(a: &[Point], b: &[Point]) -> bool {
    let (Some(ab), Some(bb)) = (Rect::of_points(a), Rect::of_points(b)) else {
        return false;
    };
    if !ab.intersects(&bb) {
        return false;
    }
    // Where two edges cross properly, the interiors beside them overlap.
    if any_crossing(a, b) {
        return true;
    }
    let pieces_of_a = boundary_pieces(a, b);
    if pieces_of_a.inside || boundary_pieces(b, a).inside {
        return true;
    }
    // Neither boundary enters the other's interior, so the interiors are disjoint unless the
    // boundaries are the same curve.
    !pieces_of_a.outside
}

/// The edges of a ring as pairs of vertices, the last closing back to the first.
fn edges(ring: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    let n = ring.len();
    (0..n).map(move |i| (ring[i], ring[(i + 1) % n]))
}

/// Whether an edge of `a` crosses an edge of `b` at a point interior to both.
fn any_crossing(a: &[Point], b: &[Point]) -> bool {
    edges(a).any(|(a1, a2)| {
        let ea = Rect::new(a1, a2);
        edges(b).any(|(b1, b2)| {
            ea.intersects(&Rect::new(b1, b2))
                && segment_intersection(a1, a2, b1, b2) == SegmentIntersection::Crossing
        })
    })
}

/// Where the pieces of one ring's boundary lie relative to another ring.
struct Pieces {
    /// Some piece lies inside the other ring.
    inside: bool,
    /// Some piece lies outside the other ring.
    outside: bool,
}

/// Splits each edge of `ring` at the vertices of `other` that lie on it, and locates the midpoint
/// of each piece relative to `other`.
///
/// When no edges of the two rings cross, the interior of each piece meets the other ring's
/// boundary nowhere or everywhere, so its midpoint places the whole piece. The split points are
/// vertices, so the midpoints are half-decimetre points, located exactly at double scale.
fn boundary_pieces(ring: &[Point], other: &[Point]) -> Pieces {
    let mut result = Pieces {
        inside: false,
        outside: false,
    };
    let mut splits: Vec<(i64, Point)> = Vec::new();
    for (a, b) in edges(ring) {
        let (dx, dy) = (
            i64::from(b.x) - i64::from(a.x),
            i64::from(b.y) - i64::from(a.y),
        );
        splits.clear();
        splits.extend(
            other
                .iter()
                .filter(|&&v| v != a && v != b && on_segment(v, a, b))
                .map(|&v| {
                    let along = (i64::from(v.x) - i64::from(a.x)) * dx
                        + (i64::from(v.y) - i64::from(a.y)) * dy;
                    (along, v)
                }),
        );
        splits.sort_unstable();
        splits.dedup();
        let mut start = a;
        for end in splits.iter().map(|&(_, v)| v).chain([b]) {
            let mid = (
                i64::from(start.x) + i64::from(end.x),
                i64::from(start.y) + i64::from(end.y),
            );
            match locate_scaled(mid, other, 2) {
                Location::Inside => result.inside = true,
                Location::Outside => result.outside = true,
                Location::Boundary => {}
            }
            start = end;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::super::test_support::{Sequence, star_ring};
    use super::*;

    fn p(x: i32, y: i32) -> Point {
        Point::new(x, y)
    }

    fn ring(coords: &[(i32, i32)]) -> Vec<Point> {
        coords.iter().map(|&(x, y)| p(x, y)).collect()
    }

    fn rect_ring(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<Point> {
        ring(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
    }

    /// An L-shape with a reflex vertex at (10, 10).
    fn l_shape() -> Vec<Point> {
        ring(&[(0, 0), (20, 0), (20, 10), (10, 10), (10, 20), (0, 20)])
    }

    /// A comb with three teeth pointing north, whose tips and notches share y coordinates.
    fn comb() -> Vec<Point> {
        ring(&[
            (0, 0),
            (50, 0),
            (50, 20),
            (40, 20),
            (40, 10),
            (30, 10),
            (30, 20),
            (20, 20),
            (20, 10),
            (10, 10),
            (10, 20),
            (0, 20),
        ])
    }

    fn reversed(r: &[Point]) -> Vec<Point> {
        r.iter().rev().copied().collect()
    }

    fn translated(r: &[Point], dx: i32, dy: i32) -> Vec<Point> {
        r.iter().map(|v| p(v.x + dx, v.y + dy)).collect()
    }

    #[test]
    fn the_pairs_of_a_check_are_the_edges_that_overlap_from_west_to_east() {
        assert_eq!(check_ring_pairs(&[]), 0);
        // All but the west and the east side.
        assert_eq!(check_ring_pairs(&rect_ring(0, 0, 10, 10)), 5);
    }

    #[test]
    fn areas() {
        assert_eq!(twice_area(&[]), 0);
        assert_eq!(twice_area(&ring(&[(0, 0), (5, 5)])), 0);
        assert_eq!(twice_area(&rect_ring(0, 0, 10, 20)), 400);
        assert_eq!(twice_area(&reversed(&rect_ring(0, 0, 10, 20))), -400);
        assert_eq!(twice_area(&ring(&[(0, 0), (3, 0), (0, 3)])), 9);
        assert_eq!(twice_area(&l_shape()), 600);
        assert_eq!(twice_area(&comb()), 2 * (50 * 10 + 3 * 100));
        // A bow-tie's loops cancel.
        assert_eq!(twice_area(&ring(&[(0, 0), (10, 10), (10, 0), (0, 10)])), 0);
    }

    #[test]
    fn area_at_the_limit() {
        let l = super::super::COORD_LIMIT;
        let big = rect_ring(-l, -l, l, l);
        assert_eq!(twice_area(&big), 2 * (2 * i128::from(l)).pow(2));
    }

    #[test]
    fn centroids() {
        let c = centroid(&rect_ring(0, 0, 10, 20)).unwrap();
        assert_eq!(
            (c.x_numerator(), c.y_numerator(), c.denominator()),
            (5, 10, 1)
        );
        assert_eq!(c.round(), p(5, 10));

        // The L-shape: a 20 x 10 bar with centroid (10, 5) and a 10 x 10 square at (5, 15).
        let c = centroid(&l_shape()).unwrap();
        assert_eq!(
            (c.x_numerator(), c.y_numerator(), c.denominator()),
            (25, 25, 3)
        );
        assert_eq!(c.round(), p(8, 8));
        assert_eq!(centroid(&reversed(&l_shape())), Some(c));

        // The triangle (0, 0), (3, 0), (0, 3) has its centroid at (1, 1).
        assert_eq!(
            centroid(&ring(&[(0, 0), (3, 0), (0, 3)])).unwrap().round(),
            p(1, 1)
        );

        assert_eq!(centroid(&[]), None);
        assert_eq!(centroid(&ring(&[(0, 0), (4, 4), (8, 8)])), None);
    }

    #[test]
    fn centroid_rounds_halves_up() {
        // Centred on (0.5, -0.5).
        let c = centroid(&rect_ring(0, -1, 1, 0)).unwrap();
        assert_eq!(
            (c.x_numerator(), c.y_numerator(), c.denominator()),
            (1, -1, 2)
        );
        assert_eq!(c.round(), p(1, 0));
        // Centred on (-1.5, -2.5).
        assert_eq!(
            centroid(&rect_ring(-2, -3, -1, -2)).unwrap().round(),
            p(-1, -2)
        );
    }

    #[test]
    fn centroid_of_a_ring_that_crosses_itself_is_within_its_bounds() {
        // Its loops nearly cancel, and the weighted centroid is over 3 billion decimetres south.
        let crossed = ring(&[(0, 0), (100_000, 0), (1, 100_000), (100_000, 1)]);
        assert_eq!(twice_area(&crossed), 1);
        let c = centroid(&crossed).unwrap();
        assert_eq!(c.round(), p(33_334, 0));
        assert_eq!(centroid(&reversed(&crossed)), Some(c));
        let moved = centroid(&translated(&crossed, -7, 9)).unwrap();
        assert_eq!(moved.round(), p(33_327, 9));
    }

    #[test]
    fn centroid_moves_with_the_ring() {
        let mut seq = Sequence::new(10);
        for _ in 0..200 {
            let r = star_ring(&mut seq, p(0, 0), 50, 7);
            let (dx, dy) = (seq.range(-100_000, 100_000), seq.range(-100_000, 100_000));
            let c = centroid(&r).unwrap();
            let moved = centroid(&translated(&r, dx, dy)).unwrap();
            assert_eq!(moved.round(), p(c.round().x + dx, c.round().y + dy));
            // Starting the ring at another vertex changes nothing.
            let mut rotated = r.clone();
            rotated.rotate_left(3);
            assert_eq!(centroid(&rotated), Some(c));
        }
    }

    #[test]
    fn locating_in_a_square() {
        let sq = rect_ring(0, 0, 10, 10);
        assert_eq!(locate(p(5, 5), &sq), Location::Inside);
        assert_eq!(locate(p(0, 5), &sq), Location::Boundary);
        assert_eq!(locate(p(10, 10), &sq), Location::Boundary);
        assert_eq!(locate(p(11, 5), &sq), Location::Outside);
        assert_eq!(locate(p(-1, 0), &sq), Location::Outside);
        assert_eq!(locate(p(5, 10), &reversed(&sq)), Location::Boundary);
        assert_eq!(locate(p(5, 5), &reversed(&sq)), Location::Inside);
    }

    #[test]
    fn locating_through_vertices() {
        // A ray east from each point passes through vertices of the comb.
        let c = comb();
        assert_eq!(locate(p(-5, 10), &c), Location::Outside);
        assert_eq!(locate(p(-5, 20), &c), Location::Outside);
        assert_eq!(locate(p(5, 10), &c), Location::Inside);
        assert_eq!(locate(p(15, 10), &c), Location::Boundary);
        assert_eq!(locate(p(15, 15), &c), Location::Outside);
        assert_eq!(locate(p(25, 15), &c), Location::Inside);
        assert_eq!(locate(p(35, 20), &c), Location::Outside);
        assert_eq!(locate(p(45, 20), &c), Location::Boundary);
        // Through the reflex vertex of the L-shape.
        let l = l_shape();
        assert_eq!(locate(p(5, 10), &l), Location::Inside);
        assert_eq!(locate(p(15, 10), &l), Location::Boundary);
        assert_eq!(locate(p(15, 15), &l), Location::Outside);
        assert_eq!(locate(p(10, 10), &l), Location::Boundary);
        // A diamond, whose ray grazes its east vertex.
        let d = ring(&[(10, 0), (20, 10), (10, 20), (0, 10)]);
        assert_eq!(locate(p(-5, 10), &d), Location::Outside);
        assert_eq!(locate(p(5, 10), &d), Location::Inside);
        assert_eq!(locate(p(25, 20), &d), Location::Outside);
    }

    #[test]
    fn locating_in_degenerate_rings() {
        assert_eq!(locate(p(0, 0), &[]), Location::Outside);
        assert_eq!(locate(p(0, 0), &[p(0, 0)]), Location::Boundary);
        let segment = ring(&[(0, 0), (10, 0)]);
        assert_eq!(locate(p(5, 0), &segment), Location::Boundary);
        assert_eq!(locate(p(5, 1), &segment), Location::Outside);
    }

    /// The winding number of a ring about `q`, counted by quadrants: an independent check on
    /// [`locate`]. `q` must not lie on the ring.
    fn winding_number(q: Point, r: &[Point]) -> i64 {
        let quadrant = |v: Point| -> i64 {
            if v.x > q.x && v.y >= q.y {
                0
            } else if v.x <= q.x && v.y > q.y {
                1
            } else if v.x < q.x && v.y <= q.y {
                2
            } else {
                3
            }
        };
        let mut quarter_turns = 0;
        for (a, b) in edges(r) {
            let mut delta = (quadrant(b) - quadrant(a)).rem_euclid(4);
            if delta == 3 {
                delta = -1;
            } else if delta == 2 {
                // Opposite quadrants: the side of q decides which way the edge went round.
                delta = if cross(a, b, q) > 0 { 2 } else { -2 };
            }
            quarter_turns += delta;
        }
        quarter_turns / 4
    }

    #[test]
    fn locate_agrees_with_the_winding_number() {
        let mut seq = Sequence::new(11);
        for round in 0..300 {
            let count = 3 + round % 12;
            let r = star_ring(&mut seq, p(0, 0), 40, count);
            for _ in 0..40 {
                let q = seq.point(-45, 45);
                let on_boundary = edges(&r).any(|(a, b)| on_segment(q, a, b));
                let expected = if on_boundary {
                    Location::Boundary
                } else if winding_number(q, &r) != 0 {
                    Location::Inside
                } else {
                    Location::Outside
                };
                assert_eq!(locate(q, &r), expected, "{q:?} in {r:?}");
                assert_eq!(locate(q, &reversed(&r)), expected);
            }
            // Every vertex is on the boundary.
            assert!(r.iter().all(|&v| locate(v, &r) == Location::Boundary));
        }
    }

    #[test]
    fn valid_rings() {
        assert_eq!(check_ring(&rect_ring(0, 0, 10, 10)), Ok(()));
        assert_eq!(check_ring(&l_shape()), Ok(()));
        assert_eq!(check_ring(&comb()), Ok(()));
        assert_eq!(check_ring(&ring(&[(0, 0), (1, 0), (0, 1)])), Ok(()));
        // Collinear vertices along an edge, where neighbours meet it.
        assert_eq!(
            check_ring(&ring(&[(0, 0), (5, 0), (10, 0), (10, 10), (0, 10), (0, 5)])),
            Ok(())
        );
    }

    #[test]
    fn invalid_rings() {
        assert_eq!(check_ring(&[]), Err(RingError::TooFewVertices));
        assert_eq!(
            check_ring(&ring(&[(0, 0), (1, 1)])),
            Err(RingError::TooFewVertices)
        );
        assert_eq!(
            check_ring(&ring(&[(0, 0), (10, 0), (10, 0), (0, 10)])),
            Err(RingError::ZeroLengthEdge { edge: 1 })
        );
        assert_eq!(
            check_ring(&ring(&[(0, 0), (10, 0), (0, 10), (0, 0)])),
            Err(RingError::ZeroLengthEdge { edge: 3 })
        );
        assert_eq!(
            check_ring(&reversed(&rect_ring(0, 0, 10, 10))),
            Err(RingError::Clockwise)
        );
        // A bow-tie: edges 0 and 2 cross.
        assert_eq!(
            check_ring(&ring(&[(0, 0), (10, 10), (10, 0), (0, 10)])),
            Err(RingError::SelfIntersection {
                first: 0,
                second: 2
            })
        );
        // Three collinear vertices: the closing edge doubles back over the other two.
        assert_eq!(
            check_ring(&ring(&[(0, 0), (5, 0), (10, 0)])),
            Err(RingError::SelfIntersection {
                first: 0,
                second: 2
            })
        );
        // A spike: edge 2 runs out and edge 3 straight back over it.
        assert_eq!(
            check_ring(&ring(&[
                (0, 0),
                (10, 0),
                (10, 10),
                (15, 10),
                (10, 10),
                (0, 10)
            ])),
            Err(RingError::SelfIntersection {
                first: 1,
                second: 3
            })
        );
        // Two squares joined at one vertex, (10, 10), which the ring visits twice.
        assert_eq!(
            check_ring(&ring(&[
                (0, 0),
                (10, 0),
                (10, 10),
                (20, 10),
                (20, 20),
                (10, 20),
                (10, 10),
                (0, 10)
            ])),
            Err(RingError::SelfIntersection {
                first: 1,
                second: 5
            })
        );
        // A vertex touching a non-adjacent edge.
        assert_eq!(
            check_ring(&ring(&[(0, 0), (10, 0), (10, 10), (5, 0), (0, 10)])),
            Err(RingError::SelfIntersection {
                first: 0,
                second: 2
            })
        );
    }

    #[test]
    fn star_rings_are_valid_and_scrambled_ones_usually_not() {
        let mut seq = Sequence::new(12);
        let mut invalid = 0;
        for round in 0..300 {
            let r = star_ring(&mut seq, p(0, 0), 60, 3 + round % 20);
            assert_eq!(check_ring(&r), Ok(()), "{r:?}");
            assert_eq!(check_ring(&reversed(&r)), Err(RingError::Clockwise));
            // Swapping two vertices usually breaks the ring; a valid result must still have a
            // nonzero area and pass the brute-force pairwise check.
            let mut s = r.clone();
            let i = seq.range(0, s.len() as i32 - 1) as usize;
            let j = seq.range(0, s.len() as i32 - 1) as usize;
            s.swap(i, j);
            match check_ring(&s) {
                Ok(()) | Err(RingError::Clockwise) => {
                    assert_ne!(twice_area(&s), 0);
                    assert!(brute_force_simple(&s), "{s:?}");
                }
                Err(_) => {
                    invalid += 1;
                    assert!(!brute_force_simple(&s), "{s:?}");
                }
            }
        }
        assert!(invalid > 100);
    }

    /// Simplicity by comparing every pair of edges.
    fn brute_force_simple(r: &[Point]) -> bool {
        let n = r.len();
        let e: Vec<(Point, Point)> = edges(r).collect();
        if e.iter().any(|(a, b)| a == b) {
            return false;
        }
        for i in 0..n {
            for j in i + 1..n {
                let adjacent = j == i + 1 || (i == 0 && j == n - 1);
                let meet = segment_intersection(e[i].0, e[i].1, e[j].0, e[j].1);
                let ok = if adjacent {
                    meet == SegmentIntersection::Touching
                } else {
                    meet == SegmentIntersection::Disjoint
                };
                if !ok {
                    return false;
                }
            }
        }
        true
    }

    #[test]
    fn containment() {
        let outer = rect_ring(0, 0, 100, 100);
        assert!(ring_contains(&outer, &rect_ring(10, 10, 20, 20)));
        assert!(ring_contains(&outer, &outer));
        assert!(ring_contains(&outer, &reversed(&outer)));
        // Flush against two sides.
        assert!(ring_contains(&outer, &rect_ring(0, 0, 30, 30)));
        // Across the boundary.
        assert!(!ring_contains(&outer, &rect_ring(90, 10, 110, 20)));
        // Outside, touching.
        assert!(!ring_contains(&outer, &rect_ring(100, 0, 110, 10)));
        // The larger in the smaller.
        assert!(!ring_contains(&rect_ring(10, 10, 20, 20), &outer));
        // Empty rings.
        assert!(!ring_contains(&outer, &[]));
        assert!(!ring_contains(&[], &outer));
    }

    #[test]
    fn containment_in_concave_rings() {
        let l = l_shape();
        assert!(ring_contains(&l, &rect_ring(0, 0, 10, 20)));
        assert!(ring_contains(&l, &rect_ring(0, 0, 20, 10)));
        // A triangle whose vertices all lie on the L's boundary but whose long edge cuts across
        // the notch: no edges cross, yet it is not contained.
        assert!(!ring_contains(&l, &ring(&[(0, 0), (20, 10), (10, 20)])));
        // A square filling the notch, sharing two edges with the L.
        assert!(!ring_contains(&l, &rect_ring(10, 10, 20, 20)));
        // The square spanning the whole L's bounds.
        assert!(!ring_contains(&l, &rect_ring(0, 0, 20, 20)));
        // A rectangle from tooth to tooth, crossing the comb's notches.
        let c = comb();
        assert!(!ring_contains(&c, &rect_ring(10, 10, 40, 15)));
        assert!(ring_contains(&c, &rect_ring(0, 0, 50, 10)));
        assert!(ring_contains(&c, &rect_ring(20, 5, 30, 20)));
    }

    #[test]
    fn overlap() {
        let a = rect_ring(0, 0, 10, 10);
        assert!(rings_overlap(&a, &a));
        assert!(rings_overlap(&a, &reversed(&a)));
        assert!(rings_overlap(&a, &rect_ring(5, 5, 15, 15)));
        assert!(rings_overlap(&a, &rect_ring(2, 2, 4, 4)));
        assert!(rings_overlap(&rect_ring(2, 2, 4, 4), &a));
        // A cross: no vertex of either is inside the other.
        assert!(rings_overlap(
            &rect_ring(0, 4, 10, 6),
            &rect_ring(4, 0, 6, 10)
        ));
        // Neighbours sharing an edge, part of an edge, or a vertex.
        assert!(!rings_overlap(&a, &rect_ring(10, 0, 20, 10)));
        assert!(!rings_overlap(&a, &rect_ring(10, 5, 20, 30)));
        assert!(!rings_overlap(&a, &rect_ring(10, 10, 20, 20)));
        // A T-junction: the neighbour's vertex lies on this ring's edge.
        assert!(!rings_overlap(
            &rect_ring(0, 0, 20, 10),
            &ring(&[(0, 10), (10, 10), (20, 10), (20, 20), (0, 20)])
        ));
        // Apart.
        assert!(!rings_overlap(&a, &rect_ring(30, 30, 40, 40)));
        assert!(!rings_overlap(&a, &rect_ring(11, 0, 20, 10)));
        assert!(!rings_overlap(&a, &[]));
    }

    #[test]
    fn overlap_with_concave_rings() {
        let l = l_shape();
        // The notch square shares two edges with the L but no area.
        assert!(!rings_overlap(&l, &rect_ring(10, 10, 20, 20)));
        assert!(!rings_overlap(&l, &ring(&[(10, 10), (20, 10), (20, 20)])));
        assert!(rings_overlap(&l, &rect_ring(9, 9, 20, 20)));
        assert!(rings_overlap(&l, &ring(&[(0, 0), (20, 10), (10, 20)])));
        // Something fitting between the comb's teeth.
        let c = comb();
        assert!(!rings_overlap(&c, &rect_ring(10, 10, 20, 30)));
        assert!(!rings_overlap(&c, &ring(&[(10, 20), (15, 10), (20, 20)])));
        assert!(rings_overlap(&c, &ring(&[(10, 20), (15, 9), (20, 20)])));
    }

    /// Splits a rectangle into a random tiling of smaller rectangles by guillotine cuts.
    fn guillotine(
        seq: &mut Sequence,
        r: (i32, i32, i32, i32),
        depth: u32,
        out: &mut Vec<Vec<Point>>,
    ) {
        let (x0, y0, x1, y1) = r;
        if depth == 0 || (x1 - x0 < 2 && y1 - y0 < 2) {
            out.push(rect_ring(x0, y0, x1, y1));
            return;
        }
        if x1 - x0 >= y1 - y0 {
            let cut = seq.range(x0 + 1, x1 - 1);
            guillotine(seq, (x0, y0, cut, y1), depth - 1, out);
            guillotine(seq, (cut, y0, x1, y1), depth - 1, out);
        } else {
            let cut = seq.range(y0 + 1, y1 - 1);
            guillotine(seq, (x0, y0, x1, cut), depth - 1, out);
            guillotine(seq, (x0, cut, x1, y1), depth - 1, out);
        }
    }

    /// Adds every vertex of the other tiles that lies on a tile's edges, as a cadastre would.
    fn with_junctions(tiles: &[Vec<Point>]) -> Vec<Vec<Point>> {
        tiles
            .iter()
            .map(|t| {
                let mut out = Vec::new();
                for (a, b) in edges(t) {
                    out.push(a);
                    let mut extra: Vec<Point> = tiles
                        .iter()
                        .flatten()
                        .copied()
                        .filter(|&v| v != a && v != b && on_segment(v, a, b))
                        .collect();
                    extra.sort_by_key(|v| {
                        (i64::from(v.x) - i64::from(a.x)).abs()
                            + (i64::from(v.y) - i64::from(a.y)).abs()
                    });
                    extra.dedup();
                    out.extend(extra);
                }
                out
            })
            .collect()
    }

    #[test]
    fn random_tilings_pass_the_tiling_recipe() {
        let mut seq = Sequence::new(13);
        for _ in 0..30 {
            let block = rect_ring(0, 0, 200, 120);
            let mut tiles = Vec::new();
            guillotine(&mut seq, (0, 0, 200, 120), 5, &mut tiles);
            let tiles = with_junctions(&tiles);
            let mut total = 0;
            for (i, t) in tiles.iter().enumerate() {
                assert_eq!(check_ring(t), Ok(()), "{t:?}");
                assert!(ring_contains(&block, t));
                total += twice_area(t);
                for u in &tiles[i + 1..] {
                    assert!(!rings_overlap(t, u), "{t:?} and {u:?}");
                }
            }
            assert_eq!(total, twice_area(&block));
        }
    }

    #[test]
    fn rectangles_agree_with_interval_arithmetic() {
        let mut seq = Sequence::new(14);
        for _ in 0..3000 {
            let (a, b) = (seq.point(0, 12), seq.point(0, 12));
            let (c, d) = (seq.point(0, 12), seq.point(0, 12));
            if a.x == b.x || a.y == b.y || c.x == d.x || c.y == d.y {
                continue;
            }
            let (ra, rb) = (Rect::new(a, b), Rect::new(c, d));
            let ring_a = rect_ring(ra.min().x, ra.min().y, ra.max().x, ra.max().y);
            let ring_b = rect_ring(rb.min().x, rb.min().y, rb.max().x, rb.max().y);
            let overlap = ra.min().x.max(rb.min().x) < ra.max().x.min(rb.max().x)
                && ra.min().y.max(rb.min().y) < ra.max().y.min(rb.max().y);
            assert_eq!(rings_overlap(&ring_a, &ring_b), overlap, "{ra:?} {rb:?}");
            assert_eq!(
                ring_contains(&ring_a, &ring_b),
                ra.contains_rect(&rb),
                "{ra:?} {rb:?}"
            );
        }
    }

    #[test]
    fn star_rings_against_sampled_points() {
        // If a contains b, no point inside b is outside a; if they do not overlap, no point is
        // inside both. Check both against a grid of sample points.
        let mut seq = Sequence::new(15);
        for _ in 0..200 {
            let centre_a = seq.point(-10, 10);
            let a = star_ring(&mut seq, centre_a, 30, 6);
            let centre_b = seq.point(-10, 10);
            let b = star_ring(&mut seq, centre_b, 30, 6);
            let contains = ring_contains(&a, &b);
            let overlap = rings_overlap(&a, &b);
            for x in -45..=45 {
                for y in -45..=45 {
                    let q = p(x, y);
                    let (la, lb) = (locate(q, &a), locate(q, &b));
                    if contains {
                        assert!(lb == Location::Outside || la != Location::Outside);
                    }
                    if !overlap {
                        assert!(la != Location::Inside || lb != Location::Inside);
                    }
                }
            }
            if contains {
                assert!(overlap);
            }
        }
    }
}
