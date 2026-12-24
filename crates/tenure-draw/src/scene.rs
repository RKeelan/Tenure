//! The physical layers as the sheets draw them: each feature's identifier, status and geometry in
//! millimetres on the ground, with references resolved to the points they name, in identifier
//! order within each layer, but for street segments and structures, which are in the order they are
//! painted.

use std::cmp::Reverse;

use tenure_core::document::{FeatureTable, Id, Status};
use tenure_core::geom::{Point, twice_area};
use tenure_core::layers::PhysicalLayers;
use tenure_core::layers::Shape as LayerShape;
use tenure_core::layers::fortifications::{Fortification, FortificationShape};
use tenure_core::layers::position::Side;
use tenure_core::layers::streets::{StreetSegment, StreetSegmentRow, Streets};
use tenure_core::table::{Columns, Handle};

use crate::geometry::{length, point_along, stretch};
use crate::page::Bounds;
use crate::style;
use crate::svg::{Mm, P};

/// A feature to draw: its identifier, its status and what is drawn of it.
pub struct Item<T> {
    /// The identifier.
    pub id: Id,
    /// The status.
    pub status: Status,
    /// What is drawn.
    pub data: T,
}

/// The shape of water or a fortification.
pub enum Shape {
    /// A point.
    Point(P),
    /// A line of a width.
    Line(Vec<P>, Mm),
    /// An area.
    Area(Vec<P>),
}

/// Water or a fortification: its kind and shape.
pub struct Kinded {
    /// The kind, a ruleset key.
    pub kind: String,
    /// The shape. A fortification placed on another is a point.
    pub shape: Shape,
}

/// A street segment.
pub struct Street {
    /// The kind, a ruleset key.
    pub kind: String,
    /// The rank, a ruleset key.
    pub rank: Option<String>,
    /// The width.
    pub width: Mm,
    /// The line, from its `from` node through its vertices to its `to` node.
    pub line: Vec<P>,
}

/// A parcel.
pub struct Parcel {
    /// The edge.
    pub ring: Vec<P>,
    /// The frontage, as pieces of line along the edges of the streets it faces.
    pub frontage: Vec<[P; 2]>,
}

/// A structure.
pub struct Structure {
    /// The kind, a ruleset key.
    pub kind: String,
    /// Whether it is open ground, such as a market place, which has no height.
    pub open: bool,
    /// The footprint.
    pub footprint: Vec<P>,
    /// The entrances, as points on the edges of the streets they open onto.
    pub entrances: Vec<P>,
}

impl Structure {
    /// The colour it is filled with.
    #[must_use]
    pub fn colour(&self) -> &'static str {
        if self.open {
            style::open_ground(&self.kind)
        } else {
            style::structure(&self.kind)
        }
    }
}

/// Every physical feature, layer by layer from the bottom.
pub struct Scene {
    /// Each district's edge.
    pub districts: Vec<Item<Vec<P>>>,
    /// Each terrace's height in centimetres and its edge.
    pub terraces: Vec<Item<(i32, Vec<P>)>>,
    /// Each spot height's height in centimetres and its point.
    pub spot_heights: Vec<Item<(i32, P)>>,
    /// Each breakline's line.
    pub breaklines: Vec<Item<Vec<P>>>,
    pub water: Vec<Item<Kinded>>,
    pub fortifications: Vec<Item<Kinded>>,
    /// Each street node's point.
    pub street_nodes: Vec<Item<P>>,
    /// The street segments in the order they are painted: those on water first, so that a street
    /// crosses over a canal, and then the rest, so that the round end of a narrow street does not
    /// cover a wider one it meets. Each group runs from the narrowest to the widest, and in
    /// identifier order among those of one width.
    pub streets: Vec<Item<Street>>,
    /// Each city block's edge.
    pub city_blocks: Vec<Item<Vec<P>>>,
    pub parcels: Vec<Item<Parcel>>,
    /// The structures in the order they are painted: from the largest footprint to the smallest, so
    /// that a building shows on the open ground it stands on, and in identifier order among those of
    /// one area.
    pub structures: Vec<Item<Structure>>,
}

/// The rows of a table in identifier order, each with its identifier and status.
fn rows<L, C: Columns + Clone>(
    table: &FeatureTable<L, C>,
) -> impl Iterator<Item = (Id, Status, C::Row)> + '_ {
    table.index().iter().map(|(id, handle)| {
        let (frame, row) = table.get(handle).expect("the index holds only live rows");
        (id.clone(), frame.status, row)
    })
}

fn item<T>(id: Id, status: Status, data: T) -> Item<T> {
    Item { id, status, data }
}

fn points(points: &[Point]) -> Vec<P> {
    points.iter().copied().map(P::from).collect()
}

fn shape(shape: &LayerShape) -> Shape {
    match shape {
        LayerShape::Point(at) => Shape::Point(P::from(*at)),
        LayerShape::Line { line, width } => Shape::Line(points(line), Mm::dm(i64::from(*width))),
        LayerShape::Area(ring) => Shape::Area(points(ring)),
    }
}

/// How far to the left of a line a side of it lies, for a feature of width `width`: half the width
/// to the left or the right, or nothing for the centre.
#[allow(clippy::cast_precision_loss)]
fn lateral(side: Side, width: Mm) -> f64 {
    let half = width.0 as f64 / 2.0;
    match side {
        Side::Left => half,
        Side::Right => -half,
        Side::Centre => 0.0,
    }
}

/// The line of a street segment and its width.
fn segment_line(streets: &Streets, segment: Handle<StreetSegment>) -> Option<(Vec<P>, Mm)> {
    let (_, row) = streets.segments.get(segment)?;
    Some((street_line(streets, &row)?, Mm::dm(i64::from(row.width))))
}

/// The line of a street segment's row, from its `from` node through its vertices to its `to`
/// node.
fn street_line(streets: &Streets, row: &StreetSegmentRow) -> Option<Vec<P>> {
    let node = |handle| streets.nodes.get(handle).map(|(_, (at, _))| P::from(at));
    let mut line = vec![node(row.from)?];
    line.extend(row.via.iter().copied().map(P::from));
    line.push(node(row.to)?);
    Some(line)
}

/// The line a feature placed on a fortification is measured along, with the fortification's
/// width: a wall's centreline, or a tower's edge taken round from its first vertex.
fn fortification_line(
    layers: &PhysicalLayers,
    fortification: Handle<Fortification>,
) -> Option<(Vec<P>, Mm)> {
    let (_, row) = layers.fortifications.get(fortification)?;
    match row.shape {
        FortificationShape::Shape(LayerShape::Line { line, width }) => {
            Some((points(&line), Mm::dm(i64::from(width))))
        }
        FortificationShape::Shape(LayerShape::Area(mut ring)) => {
            ring.push(*ring.first()?);
            Some((points(&ring), Mm(0)))
        }
        FortificationShape::Shape(LayerShape::Point(at)) => Some((vec![P::from(at)], Mm(0))),
        FortificationShape::On(_) => None,
    }
}

#[allow(clippy::cast_precision_loss)]
fn distance(dm: u32) -> f64 {
    f64::from(dm) * 100.0
}

impl Scene {
    /// The scene of a city's physical layers. A fortification placed on one that is itself placed
    /// on another, and a position or span along a feature with no line, are not drawn; static
    /// validation reports them.
    #[must_use]
    pub fn of(layers: &PhysicalLayers) -> Self {
        let streets = &layers.streets;
        let mut segments: Vec<Item<Street>> = rows(&streets.segments)
            .filter_map(|(id, status, row)| {
                let line = street_line(streets, &row)?;
                let street = Street {
                    kind: row.kind.as_str().to_owned(),
                    rank: row.rank.map(|rank| rank.as_str().to_owned()),
                    width: Mm::dm(i64::from(row.width)),
                    line,
                };
                Some(item(id, status, street))
            })
            .collect();
        // The sort is stable, so it keeps the identifier order of segments of one width.
        segments.sort_by_key(|Item { data, .. }| (!style::is_waterway(&data.kind), data.width));
        let mut structures: Vec<_> = rows(&layers.structures).collect();
        structures
            .sort_by_cached_key(|(_, _, row)| Reverse(twice_area(&row.footprint).unsigned_abs()));
        Self {
            districts: rows(&layers.districts)
                .map(|(id, status, row)| item(id, status, points(&row.ring)))
                .collect(),
            terraces: rows(&layers.terrain.terraces)
                .map(|(id, status, row)| item(id, status, (row.height, points(&row.ring))))
                .collect(),
            spot_heights: rows(&layers.terrain.spot_heights)
                .map(|(id, status, (at, height))| item(id, status, (height, P::from(at))))
                .collect(),
            breaklines: rows(&layers.terrain.breaklines)
                .map(|(id, status, row)| {
                    let line = row.vertices.iter().map(|&(at, _)| P::from(at)).collect();
                    item(id, status, line)
                })
                .collect(),
            water: rows(&layers.water)
                .map(|(id, status, row)| {
                    let kind = row.kind.as_str().to_owned();
                    let shape = shape(&row.shape);
                    item(id, status, Kinded { kind, shape })
                })
                .collect(),
            fortifications: rows(&layers.fortifications)
                .filter_map(|(id, status, row)| {
                    let shape = match &row.shape {
                        FortificationShape::Shape(s) => shape(s),
                        FortificationShape::On(on) => {
                            let (line, width) = fortification_line(layers, on.along)?;
                            let at = distance(on.offset);
                            Shape::Point(point_along(&line, at, lateral(on.side, width))?)
                        }
                    };
                    let kind = row.kind.as_str().to_owned();
                    Some(item(id, status, Kinded { kind, shape }))
                })
                .collect(),
            street_nodes: rows(&streets.nodes)
                .map(|(id, status, (at, _))| item(id, status, P::from(at)))
                .collect(),
            streets: segments,
            city_blocks: rows(&layers.cadastre.city_blocks)
                .map(|(id, status, row)| item(id, status, points(&row.ring)))
                .collect(),
            parcels: rows(&layers.cadastre.parcels)
                .map(|(id, status, row)| {
                    let frontage = row
                        .frontage
                        .iter()
                        .filter_map(|span| {
                            let (line, width) = segment_line(streets, span.along)?;
                            let (from, to) = (distance(span.from), distance(span.to));
                            Some(stretch(&line, from, to, lateral(span.side, width)))
                        })
                        .flatten()
                        .collect();
                    let ring = points(&row.ring);
                    item(id, status, Parcel { ring, frontage })
                })
                .collect(),
            structures: structures
                .into_iter()
                .map(|(id, status, row)| {
                    let entrances = row
                        .entrances
                        .iter()
                        .filter_map(|entrance| {
                            let (line, width) = segment_line(streets, entrance.along)?;
                            let at = distance(entrance.offset);
                            point_along(&line, at, lateral(entrance.side, width))
                        })
                        .collect();
                    let structure = Structure {
                        kind: row.kind.as_str().to_owned(),
                        open: row.height == 0,
                        footprint: points(&row.footprint),
                        entrances,
                    };
                    item(id, status, structure)
                })
                .collect(),
        }
    }

    /// The rectangle every feature covers, lines widened by half their widths.
    #[must_use]
    pub fn bounds(&self) -> Bounds {
        let mut bounds = Bounds::default();
        let zero = Mm(0);
        for item in self
            .districts
            .iter()
            .chain(&self.breaklines)
            .chain(&self.city_blocks)
        {
            bounds.add_all(&item.data, zero);
        }
        for item in &self.terraces {
            bounds.add_all(&item.data.1, zero);
        }
        for item in &self.spot_heights {
            bounds.add(item.data.1, zero);
        }
        for item in self.water.iter().chain(&self.fortifications) {
            match &item.data.shape {
                Shape::Point(p) => bounds.add(*p, zero),
                Shape::Line(line, width) => add_line(&mut bounds, line, *width),
                Shape::Area(ring) => bounds.add_all(ring, zero),
            }
        }
        for item in &self.street_nodes {
            bounds.add(item.data, zero);
        }
        for item in &self.streets {
            // Streets have round ends.
            bounds.add_all(&item.data.line, Mm(item.data.width.0 / 2));
        }
        for item in &self.parcels {
            bounds.add_all(&item.data.ring, zero);
        }
        for item in &self.structures {
            bounds.add_all(&item.data.footprint, zero);
        }
        bounds
    }
}

/// Extends `bounds` to cover a line drawn at `width` with square-cut ends: each of its segments
/// moved half the width to either side.
#[allow(clippy::cast_precision_loss)]
fn add_line(bounds: &mut Bounds, line: &[P], width: Mm) {
    bounds.add_all(line, Mm(0));
    let half = width.0 as f64 / 2.0;
    for lateral in [half, -half] {
        for piece in stretch(line, 0.0, length(line), lateral) {
            bounds.add_all(&piece, Mm(0));
        }
    }
}
