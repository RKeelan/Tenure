//! Geometry in whole decimetres, and the spatial index over it.
//!
//! A city is one flat plane with x east and y north. Every coordinate is a whole number of
//! decimetres held in an `i32`, and every predicate here is exact: it is computed in integers, never
//! in floating point, so it gives the same answer on every platform.
//!
//! # Coordinates
//!
//! [`Point`] is a pair of decimetre coordinates. The predicates and measures require every
//! coordinate to lie within [`COORD_LIMIT`] of the origin, which is about 1,700 km and far larger
//! than any plane. Inside that limit a difference of two coordinates fits in 26 bits, a product of
//! two differences in `i64` and the larger products in `i128`, so nothing can overflow. Checking
//! that features fall inside the plane rejects anything beyond the limit, so validation should do
//! that first. Debug builds assert the limit in [`cross`] and [`squared_distance`], on which most
//! of the rest is built; beyond it, results are unspecified.
//! [`Rect`] and [`SpatialIndex`] accept any `i32` coordinates.
//!
//! # Rings
//!
//! A polygon is a ring: a slice of vertices, `&[Point]`, closed implicitly from the last vertex
//! back to the first, which is not repeated. Edge `i` runs from vertex `i` to vertex `i + 1`, and
//! the last edge from the last vertex to vertex 0. The functions take slices, so callers can keep
//! vertices in whatever columns their tables use.
//!
//! A valid ring, as [`check_ring`] defines it, has at least three vertices, no edge of zero
//! length, no two edges meeting except consecutive edges at their shared vertex, and its vertices
//! in counter-clockwise order, which gives it a positive signed area. Consecutive collinear
//! vertices are allowed, so a parcel can carry a vertex where a neighbour's boundary meets its
//! edge. Rings have no holes: parcels, blocks and structures are simple polygons, and a courtyard
//! is a feature of its own rather than a hole in the building around it.
//!
//! # Predicates and measures
//!
//! - [`orient`] and [`cross`]: which side of a directed line a point lies on.
//! - [`on_segment`] and [`segment_intersection`]: whether segments meet, distinguishing a proper
//!   crossing, touching at one point, and collinear overlap. A segment of zero length is a point.
//! - [`squared_distance`] and [`squared_distance_to_segment`]: exact squared distances, the latter
//!   a [`SquaredDistance`] fraction that compares exactly with other distances and with integers.
//! - [`twice_area`]: twice the signed area of a ring, exactly; positive when counter-clockwise.
//! - [`centroid`]: the centroid as an exact fraction, a [`Centroid`], with [`Centroid::round`]
//!   rounding it to the nearest decimetre.
//! - [`locate`]: whether a point is inside, on the boundary of, or outside a ring.
//! - [`check_ring`]: whether a ring is valid, and if not, the first problem.
//! - [`ring_contains`] and [`rings_overlap`]: containment and interior overlap of two simple rings.
//!   Shared edges and vertices count as containment and do not count as overlap, which is what
//!   tiling and building to the parcel line need.
//!
//! # Validation recipes
//!
//! - A feature is inside the plane when the plane's [`Rect`] contains its bounding box.
//! - A structure sits inside its parcel when `ring_contains(parcel, structure)`.
//! - A block's parcels tile it, without gaps or overlaps, exactly when every parcel is contained in
//!   the block, no two parcels overlap, and the parcels' areas from [`twice_area`] add up to the
//!   block's. The areas are exact, so the sum is an exact test.
//! - What is at a point: [`SpatialIndex::query_point`], then [`locate`] on each candidate.
//!
//! # The spatial index
//!
//! [`SpatialIndex`] maps caller-supplied keys, such as row handles, to bounding boxes, and finds
//! the keys whose boxes meet a box or a point. Validating an edit queries it for the neighbours of
//! the changed features and checks only those. Results are sorted by key, so they do not depend on
//! the order of insertion; the index's internal structure is a function of its contents alone.

mod index;
mod predicates;
mod ring;
#[cfg(test)]
mod test_support;

pub use index::SpatialIndex;
pub use predicates::{
    Orientation, SegmentIntersection, SquaredDistance, cross, on_segment, orient,
    segment_intersection, squared_distance, squared_distance_to_segment,
};
pub(crate) use ring::check_ring_pairs;
pub use ring::{
    Centroid, Location, RingError, centroid, check_ring, locate, ring_contains, rings_overlap,
    twice_area,
};

/// The largest coordinate magnitude, in decimetres, that the predicates and measures accept.
pub const COORD_LIMIT: i32 = 1 << 24;

/// A point on the plane, in whole decimetres, with x east and y north.
///
/// Points order by x, then y.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point {
    /// Decimetres east of the origin.
    pub x: i32,
    /// Decimetres north of the origin.
    pub y: i32,
}

impl Point {
    /// The point `(x, y)`.
    pub const fn new(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    /// Whether both coordinates are within [`COORD_LIMIT`] of the origin.
    pub const fn is_within_limit(self) -> bool {
        self.x.unsigned_abs() <= COORD_LIMIT as u32 && self.y.unsigned_abs() <= COORD_LIMIT as u32
    }
}

/// A point is written as the JSON array `[x, y]`.
impl serde::Serialize for Point {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        [self.x, self.y].serialize(serializer)
    }
}

/// A point is read from the JSON array `[x, y]` of two integers.
impl<'de> serde::Deserialize<'de> for Point {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let [x, y] = <[i32; 2]>::deserialize(deserializer)?;
        Ok(Point { x, y })
    }
}

/// An axis-aligned box, closed on every side, so that it contains its edges and corners.
///
/// The corners are kept ordered: `min().x <= max().x` and `min().y <= max().y`. A box can have
/// zero width or height; the box of a single point is that point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rect {
    min: Point,
    max: Point,
}

impl Rect {
    /// The box with corners `a` and `b`, in either order.
    pub fn new(a: Point, b: Point) -> Rect {
        Rect {
            min: Point::new(a.x.min(b.x), a.y.min(b.y)),
            max: Point::new(a.x.max(b.x), a.y.max(b.y)),
        }
    }

    /// The box holding only `p`.
    pub const fn of_point(p: Point) -> Rect {
        Rect { min: p, max: p }
    }

    /// The smallest box holding every point, or `None` if there are none.
    pub fn of_points(points: &[Point]) -> Option<Rect> {
        let (first, rest) = points.split_first()?;
        Some(
            rest.iter()
                .fold(Rect::of_point(*first), |r, &p| r.union(Rect::of_point(p))),
        )
    }

    /// The south-west corner.
    pub const fn min(&self) -> Point {
        self.min
    }

    /// The north-east corner.
    pub const fn max(&self) -> Point {
        self.max
    }

    /// The extent from west to east, in decimetres.
    pub const fn width(&self) -> i64 {
        self.max.x as i64 - self.min.x as i64
    }

    /// The extent from south to north, in decimetres.
    pub const fn height(&self) -> i64 {
        self.max.y as i64 - self.min.y as i64
    }

    /// Whether `p` lies in the box or on its edge.
    pub const fn contains_point(&self, p: Point) -> bool {
        self.min.x <= p.x && p.x <= self.max.x && self.min.y <= p.y && p.y <= self.max.y
    }

    /// Whether `other` lies wholly in this box; its edges may lie on this box's edges.
    pub const fn contains_rect(&self, other: &Rect) -> bool {
        self.contains_point(other.min) && self.contains_point(other.max)
    }

    /// Whether the two boxes share at least one point, counting edges and corners.
    pub const fn intersects(&self, other: &Rect) -> bool {
        self.min.x <= other.max.x
            && other.min.x <= self.max.x
            && self.min.y <= other.max.y
            && other.min.y <= self.max.y
    }

    /// The smallest box holding both boxes.
    pub fn union(self, other: Rect) -> Rect {
        Rect {
            min: Point::new(self.min.x.min(other.min.x), self.min.y.min(other.min.y)),
            max: Point::new(self.max.x.max(other.max.x), self.max.y.max(other.max.y)),
        }
    }

    /// The box grown by `margin` decimetres on every side, saturating at the range of `i32`.
    ///
    /// Querying the index with a grown box finds every item within `margin` of the box by the
    /// chessboard measure, a superset of those within `margin` by straight-line distance.
    pub fn expanded(self, margin: u32) -> Rect {
        let m = i32::try_from(margin).unwrap_or(i32::MAX);
        Rect {
            min: Point::new(self.min.x.saturating_sub(m), self.min.y.saturating_sub(m)),
            max: Point::new(self.max.x.saturating_add(m), self.max.y.saturating_add(m)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_orders_its_corners() {
        let r = Rect::new(Point::new(5, -2), Point::new(-3, 7));
        assert_eq!(r.min(), Point::new(-3, -2));
        assert_eq!(r.max(), Point::new(5, 7));
        assert_eq!(r.width(), 8);
        assert_eq!(r.height(), 9);
    }

    #[test]
    fn rect_of_points_covers_them_all() {
        assert_eq!(Rect::of_points(&[]), None);
        let pts = [Point::new(1, 1), Point::new(-4, 3), Point::new(2, -6)];
        let r = Rect::of_points(&pts).unwrap();
        assert_eq!(r, Rect::new(Point::new(-4, -6), Point::new(2, 3)));
        assert!(pts.iter().all(|&p| r.contains_point(p)));
    }

    #[test]
    fn rect_tests_are_closed() {
        let r = Rect::new(Point::new(0, 0), Point::new(10, 10));
        assert!(r.contains_point(Point::new(10, 0)));
        assert!(!r.contains_point(Point::new(11, 0)));
        assert!(r.contains_rect(&r));
        assert!(r.contains_rect(&Rect::new(Point::new(0, 2), Point::new(10, 3))));
        assert!(!r.contains_rect(&Rect::new(Point::new(-1, 2), Point::new(10, 3))));
        let touching = Rect::new(Point::new(10, 10), Point::new(20, 20));
        assert!(r.intersects(&touching));
        assert!(touching.intersects(&r));
        let apart = Rect::new(Point::new(11, 0), Point::new(20, 20));
        assert!(!r.intersects(&apart));
        assert!(!r.intersects(&Rect::of_point(Point::new(5, 11))));
    }

    #[test]
    fn rect_union_and_expansion() {
        let a = Rect::of_point(Point::new(0, 0));
        let b = Rect::of_point(Point::new(3, -4));
        assert_eq!(a.union(b), Rect::new(Point::new(0, -4), Point::new(3, 0)));
        assert_eq!(
            a.expanded(2),
            Rect::new(Point::new(-2, -2), Point::new(2, 2))
        );
        let edge = Rect::of_point(Point::new(i32::MAX - 1, i32::MIN + 1));
        let grown = edge.expanded(u32::MAX);
        assert_eq!(grown.min(), Point::new(-1, i32::MIN));
        assert_eq!(grown.max(), Point::new(i32::MAX, 0));
    }

    #[test]
    fn point_limit() {
        assert!(Point::new(COORD_LIMIT, -COORD_LIMIT).is_within_limit());
        assert!(!Point::new(COORD_LIMIT + 1, 0).is_within_limit());
        assert!(!Point::new(0, i32::MIN).is_within_limit());
    }
}
