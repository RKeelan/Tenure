//! Queries about the place: what is at a point, where a point lies along a street, the distance
//! and walking time between two places, the band of wealth each building starts with, and what a
//! person is to the head of their household. `docs/specs/queries.md` specifies them.
//!
//! Every query is computed in integers from the document, and the last two from its ruleset too.
//! Every choice between equals is made by identifier, or for bands by the ruleset's order, so the
//! answers do not depend on the order in which the document's rows are stored.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fmt;
use std::str::FromStr;

use serde::Serialize;

use crate::document::{FeatureTable, Id};
use crate::geom::{
    Location, Orientation, Point, Rect, SpatialIndex, SquaredDistance, locate, on_segment, orient,
    squared_distance, squared_distance_to_segment,
};
use crate::layers::fortifications::FortificationShape;
use crate::layers::position::Side;
use crate::layers::streets::StreetNode;
use crate::layers::{PhysicalLayers, Shape};
use crate::table::{Columns, Handle};

mod bands;
mod relation;

pub use self::bands::starting_bands;
pub use self::relation::relation_to_head;

/// The default walking speed, in metres an hour.
pub const DEFAULT_WALKING_SPEED: u32 = 5000;

/// Why a query has no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QueryError {
    /// A point is more than the coordinate limit from the origin on an axis.
    PointBeyondLimit(Point),
    /// No feature of the physical layers has the identifier.
    UnknownFeature(String),
    /// The feature is of a layer the query cannot use there.
    WrongLayer {
        /// The feature.
        id: String,
        /// Its layer.
        layer: &'static str,
        /// What the query needs, such as "a street segment".
        expected: &'static str,
    },
    /// A structure without entrances on a walked street, or a parcel without frontage on one.
    NoAccess {
        /// The structure or parcel.
        id: String,
        /// What it lacks: "entrances" or "frontage".
        lacks: &'static str,
    },
    /// A street segment whose kind is not walked.
    NotWalked {
        /// The segment.
        segment: Id,
        /// Its kind.
        kind: Id,
    },
    /// An offset beyond the end of a street segment.
    BeyondEnd {
        /// The segment.
        segment: Id,
        /// The offset, in decimetres.
        offset: u64,
        /// The segment's measured length, in decimetres.
        length: u64,
    },
    /// There is no street segment, or none of the kinds walked, to measure or snap to.
    NoStreet,
    /// No way along the streets joins the two places.
    Unreachable,
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PointBeyondLimit(p) => write!(
                f,
                "the point [{}, {}] is beyond the coordinate limit",
                p.x, p.y
            ),
            Self::UnknownFeature(id) => write!(f, "there is no feature `{id}`"),
            Self::WrongLayer {
                id,
                layer,
                expected,
            } => write!(f, "`{id}` is in {layer}, not {expected}"),
            Self::NoAccess { id, lacks } => {
                write!(f, "`{id}` has no {lacks} on a street that is walked")
            }
            Self::NotWalked { segment, kind } => {
                write!(
                    f,
                    "the street segment `{segment}` is a {kind}, which is not walked"
                )
            }
            Self::BeyondEnd {
                segment,
                offset,
                length,
            } => write!(
                f,
                "the offset {offset} is beyond the end of `{segment}`, which is {length} dm long"
            ),
            Self::NoStreet => f.write_str("there is no street segment to measure along or walk to"),
            Self::Unreachable => f.write_str("no way along the streets joins the two places"),
        }
    }
}

impl std::error::Error for QueryError {}

fn check_point(p: Point) -> Result<(), QueryError> {
    if p.is_within_limit() {
        Ok(())
    } else {
        Err(QueryError::PointBeyondLimit(p))
    }
}

// Measuring.

/// A distance rounded to the nearest decimetre, halves up.
#[must_use]
pub fn round_distance(squared: SquaredDistance) -> u64 {
    // The distance rounds to r when (2r - 1)² ≤ 4d² < (2r + 1)², and the floor of the root of
    // 4d² is the integer root of its floor.
    let s = (4 * squared.numerator() / u128::from(squared.denominator())).isqrt();
    s.div_ceil(2) as u64
}

/// The measured length of the straight piece from `a` to `b`: its length rounded to the nearest
/// decimetre.
#[must_use]
pub fn piece_length(a: Point, b: Point) -> u64 {
    round_distance(SquaredDistance::from_integer(squared_distance(a, b)))
}

/// The straight pieces of a line, from each vertex to the next, leaving out those of zero length,
/// where a vertex repeats the one before. A line whose vertices are all one point is one piece of
/// zero length, and a line without vertices has no pieces.
pub(crate) fn pieces(line: &[Point]) -> Vec<(Point, Point)> {
    let pieces: Vec<_> = line
        .windows(2)
        .map(|w| (w[0], w[1]))
        .filter(|(a, b)| a != b)
        .collect();
    match (pieces.is_empty(), line.first()) {
        (true, Some(&p)) => vec![(p, p)],
        _ => pieces,
    }
}

/// The measured length of a line: the sum of the measured lengths of its pieces.
#[must_use]
pub fn line_length(line: &[Point]) -> u64 {
    pieces(line).iter().map(|&(a, b)| piece_length(a, b)).sum()
}

/// The nearest point of a line to a point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Projection {
    squared: SquaredDistance,
    pub(crate) offset: u64,
    pub(crate) side: Side,
}

/// The nearest point of `line` to `p`: on the first piece at the least distance, at the offset of
/// the foot of the perpendicular, or of the nearer end, measured as [`piece_length`] measures. The
/// side is that of the piece, or, where the nearest point is a vertex between two pieces,
/// [`side_at_vertex`].
pub(crate) fn project(line: &[Point], p: Point) -> Option<Projection> {
    let mut best: Option<Projection> = None;
    let mut start = 0;
    let pieces = pieces(line);
    for (i, &(a, b)) in pieces.iter().enumerate() {
        let length = piece_length(a, b);
        let squared = squared_distance_to_segment(p, a, b);
        if best.is_none_or(|best| squared < best.squared) {
            let length2 = i128::from(squared_distance(a, b));
            let dot = (i128::from(p.x) - i128::from(a.x)) * (i128::from(b.x) - i128::from(a.x))
                + (i128::from(p.y) - i128::from(a.y)) * (i128::from(b.y) - i128::from(a.y));
            let within = if length2 == 0 {
                0
            } else {
                let dot = dot.clamp(0, length2);
                (2 * dot * i128::from(length) + length2) / (2 * length2)
            };
            // If the next piece is nearer still, it replaces this one, so a vertex reached here
            // is the nearest point of both pieces that meet at it.
            let side = match pieces.get(i + 1) {
                Some(&(_, c)) if dot >= length2 => side_at_vertex(a, b, c, p),
                _ => side_of(a, b, p),
            };
            best = Some(Projection {
                squared,
                offset: start + within as u64,
                side,
            });
        }
        start += length;
    }
    best
}

/// The distance along `line` of its nearest point to `p`, and the side of the line that `p` is on
/// there, measured as [`along`] measures them. It is `None` for a line without points.
#[must_use]
pub fn nearest_offset(line: &[Point], p: Point) -> Option<(u64, Side)> {
    project(line, p).map(|nearest| (nearest.offset, nearest.side))
}

/// The side of the line through `a` and `b`, directed from `a` to `b`, that `p` is on.
fn side_of(a: Point, b: Point, p: Point) -> Side {
    match orient(a, b, p) {
        Orientation::CounterClockwise => Side::Left,
        Orientation::Clockwise => Side::Right,
        Orientation::Collinear => Side::Centre,
    }
}

/// The side that `p` is on where its nearest point of the pieces from `a` to `b` and from `b` to
/// `c` is the vertex `b`. Such a point is on the outside of the turn at `b`, whatever its side of
/// either piece alone. Where the line turns straight back on itself there is no outside, and `p`
/// is on the centre, as is `b` itself.
fn side_at_vertex(a: Point, b: Point, c: Point, p: Point) -> Side {
    if p == b {
        return Side::Centre;
    }
    match orient(a, b, c) {
        Orientation::CounterClockwise => Side::Right,
        Orientation::Clockwise => Side::Left,
        Orientation::Collinear if on_segment(b, a, c) => side_of(a, b, p),
        Orientation::Collinear => Side::Centre,
    }
}

/// Each live row of a table with its identifier, in identifier order.
pub(crate) fn rows<L, C: Columns + Clone>(
    table: &FeatureTable<L, C>,
) -> impl Iterator<Item = (&Id, C::Row)> {
    table.index().iter().map(|(id, handle)| {
        let (_, row) = table.get(handle).expect("the index holds only live rows");
        (id, row)
    })
}

/// The centreline of a street segment, from its first node through its vertices to its second.
fn segment_line(from: Point, to: Point, via: &[Point]) -> Vec<Point> {
    let mut line = Vec::with_capacity(via.len() + 2);
    line.push(from);
    line.extend_from_slice(via);
    line.push(to);
    line
}

/// The point of a street node.
fn node_point(layers: &PhysicalLayers, handle: Handle<StreetNode>) -> Point {
    layers
        .streets
        .nodes
        .get(handle)
        .expect("a segment's nodes are in the place")
        .1
        .0
}

/// The layer of the feature `id`, if the physical layers have it.
#[must_use]
pub fn layer_of(layers: &PhysicalLayers, id: &str) -> Option<&'static str> {
    let found = [
        ("districts", layers.districts.handle(id).is_some()),
        ("terraces", layers.terrain.terraces.handle(id).is_some()),
        (
            "spot-heights",
            layers.terrain.spot_heights.handle(id).is_some(),
        ),
        ("breaklines", layers.terrain.breaklines.handle(id).is_some()),
        ("water", layers.water.handle(id).is_some()),
        ("fortifications", layers.fortifications.handle(id).is_some()),
        ("street-nodes", layers.streets.nodes.handle(id).is_some()),
        (
            "street-segments",
            layers.streets.segments.handle(id).is_some(),
        ),
        (
            "city-blocks",
            layers.cadastre.city_blocks.handle(id).is_some(),
        ),
        ("parcels", layers.cadastre.parcels.handle(id).is_some()),
        ("structures", layers.structures.handle(id).is_some()),
    ];
    found
        .into_iter()
        .find(|(_, has)| *has)
        .map(|(layer, _)| layer)
}

/// The error for a feature that is not of the layer a query expects.
fn wrong_layer(layers: &PhysicalLayers, id: &str, expected: &'static str) -> QueryError {
    match layer_of(layers, id) {
        Some(layer) => QueryError::WrongLayer {
            id: id.to_owned(),
            layer,
            expected,
        },
        None => QueryError::UnknownFeature(id.to_owned()),
    }
}

// What is at a point.

/// How a feature is at a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Where {
    /// Strictly inside an area, or strictly within half a line's width of its centreline.
    Inside,
    /// On the edge of an area, or exactly half a line's width from its centreline.
    Edge,
    /// On a feature without extent: a point, or a line without a width.
    On,
}

/// A feature at a point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Found {
    /// The feature's layer.
    pub layer: &'static str,
    /// The feature.
    pub id: Id,
    /// How it is at the point.
    #[serde(rename = "where")]
    pub location: Where,
}

/// The extent of a feature on the plane.
#[derive(Clone, Debug)]
enum Geometry {
    Point(Point),
    Line {
        line: Vec<Point>,
        width: Option<u32>,
    },
    Ring(Vec<Point>),
}

impl Geometry {
    fn of_shape(shape: Shape) -> Self {
        match shape {
            Shape::Point(p) => Self::Point(p),
            Shape::Line { line, width } => Self::Line {
                line,
                width: Some(width),
            },
            Shape::Area(ring) => Self::Ring(ring),
        }
    }

    fn bounds(&self) -> Option<Rect> {
        match self {
            Self::Point(p) => Some(Rect::of_point(*p)),
            Self::Line { line, width } => {
                Rect::of_points(line).map(|r| r.expanded(width.unwrap_or(0).div_ceil(2)))
            }
            Self::Ring(ring) => Rect::of_points(ring),
        }
    }

    fn test(&self, p: Point) -> Option<Where> {
        match self {
            Self::Point(q) => (*q == p).then_some(Where::On),
            Self::Ring(ring) => match locate(p, ring) {
                Location::Inside => Some(Where::Inside),
                Location::Boundary => Some(Where::Edge),
                Location::Outside => None,
            },
            Self::Line { line, width } => {
                let squared = pieces(line)
                    .into_iter()
                    .map(|(a, b)| squared_distance_to_segment(p, a, b))
                    .min()?;
                match width {
                    None => (squared == SquaredDistance::from_integer(0)).then_some(Where::On),
                    Some(width) => {
                        // Compare the distance with half the width: 4d² against w².
                        let w = u128::from(*width);
                        let left = 4 * squared.numerator();
                        let right = w * w * u128::from(squared.denominator());
                        match left.cmp(&right) {
                            std::cmp::Ordering::Less => Some(Where::Inside),
                            std::cmp::Ordering::Equal => Some(Where::Edge),
                            std::cmp::Ordering::Greater => None,
                        }
                    }
                }
            }
        }
    }
}

/// The extents of every feature of the physical layers, with a spatial index over them, for
/// finding what is at a point.
pub struct Lookup {
    features: Vec<(&'static str, Id, Geometry)>,
    index: SpatialIndex<usize>,
}

impl Lookup {
    /// The extents of the features of `layers`, layer by layer from the bottom and in identifier
    /// order within each layer.
    #[must_use]
    pub fn new(layers: &PhysicalLayers) -> Self {
        let mut features = Vec::new();
        let mut add = |layer: &'static str, id: &Id, geometry: Geometry| {
            features.push((layer, id.clone(), geometry));
        };
        for (id, row) in rows(&layers.districts) {
            add("districts", id, Geometry::Ring(row.ring));
        }
        for (id, row) in rows(&layers.terrain.terraces) {
            add("terraces", id, Geometry::Ring(row.ring));
        }
        for (id, (at, _)) in rows(&layers.terrain.spot_heights) {
            add("spot-heights", id, Geometry::Point(at));
        }
        for (id, row) in rows(&layers.terrain.breaklines) {
            let line = row.vertices.iter().map(|&(p, _)| p).collect();
            add("breaklines", id, Geometry::Line { line, width: None });
        }
        for (id, row) in rows(&layers.water) {
            add("water", id, Geometry::of_shape(row.shape));
        }
        for (id, row) in rows(&layers.fortifications) {
            // A fortification placed on another has no extent of its own.
            if let FortificationShape::Shape(shape) = row.shape {
                add("fortifications", id, Geometry::of_shape(shape));
            }
        }
        for (id, (at, _)) in rows(&layers.streets.nodes) {
            add("street-nodes", id, Geometry::Point(at));
        }
        for (id, row) in rows(&layers.streets.segments) {
            let line = segment_line(
                node_point(layers, row.from),
                node_point(layers, row.to),
                &row.via,
            );
            let width = Some(row.width);
            add("street-segments", id, Geometry::Line { line, width });
        }
        for (id, row) in rows(&layers.cadastre.city_blocks) {
            add("city-blocks", id, Geometry::Ring(row.ring));
        }
        for (id, row) in rows(&layers.cadastre.parcels) {
            add("parcels", id, Geometry::Ring(row.ring));
        }
        for (id, row) in rows(&layers.structures) {
            add("structures", id, Geometry::Ring(row.footprint));
        }
        let mut index = SpatialIndex::new();
        for (key, (_, _, geometry)) in features.iter().enumerate() {
            if let Some(bounds) = geometry.bounds() {
                index.insert(key, bounds);
            }
        }
        Self { features, index }
    }

    /// The features at `p`, layer by layer from the bottom and in identifier order within each
    /// layer.
    ///
    /// # Errors
    ///
    /// [`QueryError::PointBeyondLimit`] if `p` is beyond the coordinate limit.
    pub fn at(&self, p: Point) -> Result<Vec<Found>, QueryError> {
        check_point(p)?;
        Ok(self
            .index
            .query_point(p)
            .into_iter()
            .filter_map(|key| {
                let (layer, id, geometry) = &self.features[key];
                geometry.test(p).map(|location| Found {
                    layer,
                    id: id.clone(),
                    location,
                })
            })
            .collect())
    }
}

// Where a point lies along a street.

/// Where a point lies along a street segment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Along {
    /// The segment.
    pub along: Id,
    /// The side of the segment the point lies on.
    pub side: Side,
    /// The offset of the nearest point of the segment's centreline, in decimetres.
    pub offset: u64,
    /// The segment's measured length, in decimetres.
    pub length: u64,
    /// The distance from the point to the centreline, in decimetres.
    pub distance: u64,
}

/// Where `p` lies along the street segment `street`, or along the nearest segment if `street` is
/// `None`.
///
/// # Errors
///
/// A point beyond the coordinate limit, a `street` that is not a street segment, or a city
/// without street segments.
pub fn along(layers: &PhysicalLayers, p: Point, street: Option<&str>) -> Result<Along, QueryError> {
    check_point(p)?;
    let graph = Graph::new(layers, None);
    let found = match street {
        Some(id) => {
            let index = graph
                .segment(id)
                .ok_or_else(|| wrong_layer(layers, id, "street-segments"))?;
            Some((index, project(&graph.segments[index].line, p)))
        }
        None => graph
            .nearest(p)
            .map(|(index, projection)| (index, Some(projection))),
    };
    let (index, projection) = found.ok_or(QueryError::NoStreet)?;
    let segment = &graph.segments[index];
    let projection = projection.expect("a segment's line has two or more vertices");
    Ok(Along {
        along: segment.id.clone(),
        side: projection.side,
        offset: projection.offset,
        length: segment.length,
        distance: round_distance(projection.squared),
    })
}

// Distance and walking time.

/// A place a walk starts or ends at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// A point, which is joined to the nearest street.
    Point(Point),
    /// A feature: a structure, at its entrances; a parcel, along its frontage; or a street node.
    Feature(String),
    /// A position along a street segment.
    Position {
        /// The segment.
        segment: String,
        /// The offset along it, in decimetres.
        offset: u64,
    },
}

/// Parses a point written `x,y`, in decimetres.
///
/// # Errors
///
/// A message saying what is wrong.
pub fn parse_point(text: &str) -> Result<Point, String> {
    let (x, y) = text
        .split_once(',')
        .ok_or_else(|| format!("`{text}` is not a point written as x,y"))?;
    let coordinate = |c: &str| {
        c.parse::<i32>()
            .map_err(|_| format!("`{c}` is not a whole number of decimetres"))
    };
    Ok(Point::new(coordinate(x)?, coordinate(y)?))
}

impl FromStr for Place {
    type Err = String;

    /// Parses `x,y` as a point, `<segment>@<offset>` as a position, and anything else as a
    /// feature's identifier.
    fn from_str(text: &str) -> Result<Self, String> {
        if text.contains(',') {
            parse_point(text).map(Place::Point)
        } else if let Some((segment, offset)) = text.split_once('@') {
            let offset = offset
                .parse()
                .map_err(|_| format!("`{offset}` is not a whole number of decimetres"))?;
            Ok(Place::Position {
                segment: segment.to_owned(),
                offset,
            })
        } else if text.is_empty() {
            Err("a place cannot be empty".to_owned())
        } else {
            Ok(Place::Feature(text.to_owned()))
        }
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Place::Point(p) => write!(f, "{},{}", p.x, p.y),
            Place::Feature(id) => f.write_str(id),
            Place::Position { segment, offset } => write!(f, "{segment}@{offset}"),
        }
    }
}

/// Where a step of a route is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Waypoint {
    /// A point off the streets, where a walk from a point starts or ends.
    Point {
        /// The point.
        point: Point,
    },
    /// A position along a street segment, where the walk joins or leaves it.
    Position {
        /// The segment.
        along: Id,
        /// The offset along it, in decimetres.
        offset: u64,
    },
    /// A street node.
    Node {
        /// The node.
        node: Id,
        /// The segment walked to reach it, unless the walk starts there.
        #[serde(skip_serializing_if = "Option::is_none")]
        by: Option<Id>,
    },
}

/// A step of a route: a waypoint and the distance walked to reach it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Step {
    /// Where the step is.
    #[serde(flatten)]
    pub waypoint: Waypoint,
    /// The distance from the start of the route, in decimetres.
    pub distance: u64,
}

/// The shortest walk between two places.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Route {
    /// Its length, in decimetres.
    pub distance: u64,
    /// Its steps, from the start.
    pub steps: Vec<Step>,
}

/// The time to walk `distance` decimetres at `speed` metres an hour, in seconds, rounded to the
/// nearest second, halves up.
///
/// # Panics
///
/// If `speed` is 0.
#[must_use]
pub fn walking_time(distance: u64, speed: u32) -> u64 {
    assert!(speed > 0, "the walking speed is positive");
    let (distance, speed) = (u128::from(distance), u128::from(speed));
    ((2 * 360 * distance + speed) / (2 * speed)) as u64
}

/// A street segment of the graph.
struct Segment {
    id: Id,
    kind: Id,
    from: usize,
    to: usize,
    line: Vec<Point>,
    length: u64,
    walked: bool,
}

/// The street graph, with its nodes and segments each in identifier order.
struct Graph {
    nodes: Vec<Id>,
    segments: Vec<Segment>,
    /// For each node, the walked segments that meet it and the nodes at their other ends, in
    /// order of segment.
    adjacent: Vec<Vec<(usize, usize)>>,
}

impl Graph {
    /// The graph of `layers`, walking only segments of `kinds` if it is given.
    fn new(layers: &PhysicalLayers, kinds: Option<&[String]>) -> Self {
        let nodes: Vec<Id> = rows(&layers.streets.nodes)
            .map(|(id, _)| id.clone())
            .collect();
        let node_index = |handle| {
            let id = layers
                .streets
                .nodes
                .id(handle)
                .expect("a segment's nodes are in the place");
            nodes.binary_search(id).expect("every node is listed")
        };
        let segments: Vec<Segment> = rows(&layers.streets.segments)
            .map(|(id, row)| {
                let line = segment_line(
                    node_point(layers, row.from),
                    node_point(layers, row.to),
                    &row.via,
                );
                Segment {
                    id: id.clone(),
                    walked: kinds.is_none_or(|kinds| kinds.iter().any(|k| k == row.kind.as_str())),
                    kind: row.kind,
                    from: node_index(row.from),
                    to: node_index(row.to),
                    length: line_length(&line),
                    line,
                }
            })
            .collect();
        let mut adjacent = vec![Vec::new(); nodes.len()];
        for (index, segment) in segments.iter().enumerate().filter(|(_, s)| s.walked) {
            adjacent[segment.from].push((segment.to, index));
            if segment.to != segment.from {
                adjacent[segment.to].push((segment.from, index));
            }
        }
        Self {
            nodes,
            segments,
            adjacent,
        }
    }

    fn segment(&self, id: &str) -> Option<usize> {
        self.segments
            .binary_search_by(|s| s.id.as_str().cmp(id))
            .ok()
    }

    /// The walked segment nearest to `p`, the first in identifier order among equals, and the
    /// nearest point of it.
    fn nearest(&self, p: Point) -> Option<(usize, Projection)> {
        let mut best: Option<(usize, Projection)> = None;
        for (index, segment) in self.segments.iter().enumerate().filter(|(_, s)| s.walked) {
            let Some(projection) = project(&segment.line, p) else {
                continue;
            };
            if best.is_none_or(|(_, best)| projection.squared < best.squared) {
                best = Some((index, projection));
            }
        }
        best
    }

    /// The stops of a place: where a walk from or to it joins the graph.
    fn stops(&self, layers: &PhysicalLayers, place: &Place) -> Result<Vec<Stop>, QueryError> {
        match place {
            Place::Point(p) => {
                check_point(*p)?;
                let (segment, projection) = self.nearest(*p).ok_or(QueryError::NoStreet)?;
                Ok(vec![Stop {
                    at: StopAt::On {
                        segment,
                        from: projection.offset,
                        to: projection.offset,
                    },
                    access: round_distance(projection.squared),
                    point: Some(*p),
                }])
            }
            Place::Position { segment, offset } => {
                let index = self
                    .segment(segment)
                    .ok_or_else(|| wrong_layer(layers, segment, "street-segments"))?;
                let found = &self.segments[index];
                if !found.walked {
                    return Err(QueryError::NotWalked {
                        segment: found.id.clone(),
                        kind: found.kind.clone(),
                    });
                }
                Ok(vec![self.on(index, *offset, *offset)?])
            }
            Place::Feature(id) => {
                let spans: Vec<(Id, u64, u64)>;
                let lacks;
                if let Some(handle) = layers.structures.handle(id.as_str()) {
                    let (_, row) = layers.structures.get(handle).expect("the handle is live");
                    lacks = "entrances";
                    spans = row
                        .entrances
                        .iter()
                        .map(|e| {
                            let along = layers
                                .streets
                                .segments
                                .id(e.along)
                                .expect("an entrance's segment is in the place");
                            (along.clone(), u64::from(e.offset), u64::from(e.offset))
                        })
                        .collect();
                } else if let Some(handle) = layers.cadastre.parcels.handle(id.as_str()) {
                    let (_, row) = layers
                        .cadastre
                        .parcels
                        .get(handle)
                        .expect("the handle is live");
                    lacks = "frontage";
                    spans = row
                        .frontage
                        .iter()
                        .map(|s| {
                            let along = layers
                                .streets
                                .segments
                                .id(s.along)
                                .expect("a frontage's segment is in the place");
                            let (from, to) = (u64::from(s.from), u64::from(s.to));
                            (along.clone(), from.min(to), from.max(to))
                        })
                        .collect();
                } else if let Ok(node) = self.nodes.binary_search_by(|n| n.as_str().cmp(id)) {
                    return Ok(vec![Stop {
                        at: StopAt::Node(node),
                        access: 0,
                        point: None,
                    }]);
                } else {
                    return Err(wrong_layer(
                        layers,
                        id,
                        "structures, parcels or street-nodes",
                    ));
                }
                let mut stops = Vec::new();
                for (along, from, to) in spans {
                    let index = self
                        .segment(along.as_str())
                        .expect("every segment is listed");
                    if self.segments[index].walked {
                        stops.push(self.on(index, from, to)?);
                    }
                }
                if stops.is_empty() {
                    return Err(QueryError::NoAccess {
                        id: id.clone(),
                        lacks,
                    });
                }
                Ok(stops)
            }
        }
    }

    /// The stop along segment `index` from offset `from` to `to`.
    fn on(&self, index: usize, from: u64, to: u64) -> Result<Stop, QueryError> {
        let segment = &self.segments[index];
        if to > segment.length {
            return Err(QueryError::BeyondEnd {
                segment: segment.id.clone(),
                offset: to,
                length: segment.length,
            });
        }
        Ok(Stop {
            at: StopAt::On {
                segment: index,
                from,
                to,
            },
            access: 0,
            point: None,
        })
    }
}

/// Where a walk joins or leaves the graph.
#[derive(Clone, Copy, Debug)]
enum StopAt {
    Node(usize),
    /// A stretch of a segment, from one offset to another; a position when they are equal.
    On {
        segment: usize,
        from: u64,
        to: u64,
    },
}

/// A stop of a place, with the distance between the place and the stop.
#[derive(Clone, Copy, Debug)]
struct Stop {
    at: StopAt,
    access: u64,
    point: Option<Point>,
}

/// How the search reached a node.
#[derive(Clone, Copy, Debug)]
enum Reached {
    /// From the start's stop `stop`, along its segment from `offset`, or at the stop itself.
    Start { stop: usize, offset: Option<u64> },
    /// From node `node` along segment `segment`.
    From { node: usize, segment: usize },
}

/// How the walk ends.
#[derive(Clone, Copy, Debug)]
enum Arrival {
    /// Along one segment from the start's stop to the end's, without passing a node.
    Direct {
        start: usize,
        leave: u64,
        arrive: u64,
    },
    /// At node `node`, then along the end's segment to `arrive`, or at the node itself.
    Via { node: usize, arrive: Option<u64> },
}

/// The shortest walk along the street graph from `from` to `to`, walking only segments of
/// `kinds` if it is given.
///
/// # Errors
///
/// A place that does not resolve to stops on walked streets, or [`QueryError::Unreachable`].
pub fn route(
    layers: &PhysicalLayers,
    from: &Place,
    to: &Place,
    kinds: Option<&[String]>,
) -> Result<Route, QueryError> {
    let graph = Graph::new(layers, kinds);
    let starts = graph.stops(layers, from)?;
    let ends = graph.stops(layers, to)?;

    // Seed the nodes from the start's stops, keeping the first stop among equals.
    let n = graph.nodes.len();
    let mut distance: Vec<Option<u64>> = vec![None; n];
    let mut reached: Vec<Option<Reached>> = vec![None; n];
    let mut seed = |node: usize, d: u64, how: Reached| {
        if distance[node].is_none_or(|old| d < old) {
            distance[node] = Some(d);
            reached[node] = Some(how);
        }
    };
    for (k, stop) in starts.iter().enumerate() {
        match stop.at {
            StopAt::Node(node) => seed(
                node,
                stop.access,
                Reached::Start {
                    stop: k,
                    offset: None,
                },
            ),
            StopAt::On { segment, from, to } => {
                let s = &graph.segments[segment];
                seed(
                    s.from,
                    stop.access + from,
                    Reached::Start {
                        stop: k,
                        offset: Some(from),
                    },
                );
                seed(
                    s.to,
                    stop.access + (s.length - to),
                    Reached::Start {
                        stop: k,
                        offset: Some(to),
                    },
                );
            }
        }
    }

    // Dijkstra's search, settling nodes in order of distance and then of identifier.
    let mut heap: BinaryHeap<Reverse<(u64, usize)>> = distance
        .iter()
        .enumerate()
        .filter_map(|(node, d)| d.map(|d| Reverse((d, node))))
        .collect();
    let mut settled = vec![false; n];
    while let Some(Reverse((d, node))) = heap.pop() {
        if settled[node] || distance[node] != Some(d) {
            continue;
        }
        settled[node] = true;
        for &(next, segment) in &graph.adjacent[node] {
            let nd = d + graph.segments[segment].length;
            if !settled[next] && distance[next].is_none_or(|old| nd < old) {
                distance[next] = Some(nd);
                reached[next] = Some(Reached::From { node, segment });
                heap.push(Reverse((nd, next)));
            }
        }
    }

    // The best way to each of the end's stops, keeping the first among equals.
    let mut best: Option<(u64, usize, Arrival)> = None;
    let mut consider = |total: u64, end: usize, arrival: Arrival| {
        if best.is_none_or(|(old, _, _)| total < old) {
            best = Some((total, end, arrival));
        }
    };
    for (j, end) in ends.iter().enumerate() {
        match end.at {
            StopAt::Node(node) => {
                if let Some(d) = distance[node] {
                    consider(d + end.access, j, Arrival::Via { node, arrive: None });
                }
            }
            StopAt::On { segment, from, to } => {
                for (k, start) in starts.iter().enumerate() {
                    if let StopAt::On {
                        segment: s,
                        from: a,
                        to: b,
                    } = start.at
                        && s == segment
                    {
                        let (leave, arrive) = if b < from {
                            (b, from)
                        } else if to < a {
                            (a, to)
                        } else {
                            let at = a.max(from);
                            (at, at)
                        };
                        consider(
                            start.access + leave.abs_diff(arrive) + end.access,
                            j,
                            Arrival::Direct {
                                start: k,
                                leave,
                                arrive,
                            },
                        );
                    }
                }
                let s = &graph.segments[segment];
                if let Some(d) = distance[s.from] {
                    let arrival = Arrival::Via {
                        node: s.from,
                        arrive: Some(from),
                    };
                    consider(d + from + end.access, j, arrival);
                }
                if let Some(d) = distance[s.to] {
                    let arrival = Arrival::Via {
                        node: s.to,
                        arrive: Some(to),
                    };
                    consider(d + (s.length - to) + end.access, j, arrival);
                }
            }
        }
    }
    let (total, end, arrival) = best.ok_or(QueryError::Unreachable)?;
    let end = ends[end];

    // The steps, from the start.
    let position = |segment: usize, offset: u64| Waypoint::Position {
        along: graph.segments[segment].id.clone(),
        offset,
    };
    let mut steps = Vec::new();
    let begin = |steps: &mut Vec<Step>, stop: &Stop, leave: Option<u64>| {
        if let Some(point) = stop.point {
            steps.push(Step {
                waypoint: Waypoint::Point { point },
                distance: 0,
            });
        }
        let waypoint = match (stop.at, leave) {
            (StopAt::On { segment, .. }, Some(offset)) => position(segment, offset),
            (StopAt::Node(node), _) => Waypoint::Node {
                node: graph.nodes[node].clone(),
                by: None,
            },
            (StopAt::On { .. }, None) => unreachable!("a walk leaves a stretch at an offset"),
        };
        steps.push(Step {
            waypoint,
            distance: stop.access,
        });
    };
    let arrive = match arrival {
        Arrival::Direct {
            start,
            leave,
            arrive,
        } => {
            begin(&mut steps, &starts[start], Some(leave));
            Some(arrive)
        }
        Arrival::Via { node, arrive } => {
            // Follow the search back from the node to the start.
            let mut nodes = Vec::new();
            let mut at = node;
            let (start, leave) = loop {
                match reached[at].expect("a node with a distance was reached") {
                    Reached::From { node, segment } => {
                        nodes.push((at, Some(segment)));
                        at = node;
                    }
                    Reached::Start { stop, offset } => {
                        let by = match starts[stop].at {
                            StopAt::On { segment, .. } => Some(segment),
                            StopAt::Node(_) => None,
                        };
                        if by.is_some() {
                            nodes.push((at, by));
                        }
                        break (stop, offset);
                    }
                }
            };
            begin(&mut steps, &starts[start], leave);
            for &(node, by) in nodes.iter().rev() {
                steps.push(Step {
                    waypoint: Waypoint::Node {
                        node: graph.nodes[node].clone(),
                        by: by.map(|segment| graph.segments[segment].id.clone()),
                    },
                    distance: distance[node].expect("the node was reached"),
                });
            }
            arrive
        }
    };
    if let (Some(offset), StopAt::On { segment, .. }) = (arrive, end.at) {
        steps.push(Step {
            waypoint: position(segment, offset),
            distance: total - end.access,
        });
    }
    if let Some(point) = end.point {
        steps.push(Step {
            waypoint: Waypoint::Point { point },
            distance: total,
        });
    }
    Ok(Route {
        distance: total,
        steps,
    })
}

#[cfg(test)]
mod tests;
