//! The plane of a city: the ground that its height grid covers, worked out from where the city's
//! features are, since no document says how large it is.
//!
//! `docs/specs/terrain.md` specifies it. The bounds of the city are the box around every point of
//! its physical features, and the plane goes [`MARGIN`] cells further on each side, for what is
//! built later.

use crate::geom::{COORD_LIMIT, Point, Rect};
use crate::height_grid::{CELL_SIZE, MAX_CELLS_PER_SIDE, PlaneError};
use crate::layers::PhysicalLayers;
use crate::layers::fortifications::FortificationShape;
use crate::query::rows;

/// How far the plane goes beyond the bounds of the city on each side, in cells: 1 km.
pub const MARGIN: i32 = 250;

/// The plane of a city, and the bounds of the city that it was worked out from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plane {
    bounds: Rect,
    extent: Rect,
}

impl Plane {
    /// The plane of a city, from where its features are now.
    ///
    /// # Errors
    ///
    /// As [`Plane::around`].
    pub fn of(city: &PhysicalLayers) -> Result<Self, PlaneError> {
        Self::around(bounds(city).unwrap_or(Rect::of_point(Point::new(0, 0))))
    }

    /// The plane of a city with these bounds, which are first rounded outwards to whole cells.
    ///
    /// # Errors
    ///
    /// If the bounds have more than [`MAX_CELLS_PER_SIDE`] cells on a side, or reach beyond
    /// [`COORD_LIMIT`].
    pub fn around(bounds: Rect) -> Result<Self, PlaneError> {
        let (min, max) = (bounds.min(), bounds.max());
        let (west, east, columns) = axis(min.x, max.x);
        let (south, north, rows) = axis(min.y, max.y);
        if columns.max(rows) > i64::from(MAX_CELLS_PER_SIDE) {
            return Err(PlaneError::TooLarge {
                columns: columns.unsigned_abs(),
                rows: rows.unsigned_abs(),
            });
        }
        let bounds = rect(west[0], south[0], east[0], north[0]);
        let extent = rect(west[1], south[1], east[1], north[1]);
        let (bounds, extent) = bounds.zip(extent).ok_or(PlaneError::OutOfRange)?;
        Ok(Self { bounds, extent })
    }

    /// The bounds of the city, rounded outwards to whole cells. They may have no width or height.
    #[must_use]
    pub const fn bounds(&self) -> Rect {
        self.bounds
    }

    /// The whole plane.
    #[must_use]
    pub const fn extent(&self) -> Rect {
        self.extent
    }
}

/// The box around every point of the physical features of a city, or `None` if it has none.
///
/// The width of a line doesn't count, and a fortification that is placed on another has no point
/// of its own.
fn bounds(city: &PhysicalLayers) -> Option<Rect> {
    let mut bounds: Option<Rect> = None;
    let mut add = |points: &[Point]| {
        if let Some(around) = Rect::of_points(points) {
            bounds = Some(bounds.map_or(around, |bounds| bounds.union(around)));
        }
    };
    // Every layer is named, so that a new one cannot be left out unseen.
    let PhysicalLayers {
        districts,
        terrain,
        water,
        fortifications,
        streets,
        cadastre,
        structures,
    } = city;
    rows(districts).for_each(|(_, row)| add(&row.ring));
    rows(&terrain.terraces).for_each(|(_, row)| add(&row.ring));
    rows(&terrain.spot_heights).for_each(|(_, (at, _))| add(&[at]));
    for (_, row) in rows(&terrain.breaklines) {
        row.vertices.iter().for_each(|&(at, _)| add(&[at]));
    }
    rows(water).for_each(|(_, row)| add(row.shape.points()));
    for (_, row) in rows(fortifications) {
        if let FortificationShape::Shape(shape) = row.shape {
            add(shape.points());
        }
    }
    rows(&streets.nodes).for_each(|(_, (at, _))| add(&[at]));
    rows(&streets.segments).for_each(|(_, row)| add(&row.via));
    rows(&cadastre.city_blocks).for_each(|(_, row)| add(&row.ring));
    for (_, row) in rows(&cadastre.parcels) {
        add(&row.ring);
        row.points.iter().for_each(|work| add(&[work.at]));
    }
    rows(structures).for_each(|(_, row)| add(&row.footprint));
    bounds
}

/// Along one axis, the least and the greatest coordinate of the bounds and of the plane, in that
/// order, and the cells across the bounds, given the least and the greatest of the features.
fn axis(least: i32, greatest: i32) -> ([i64; 2], [i64; 2], i64) {
    let (size, limit) = (i64::from(CELL_SIZE), i64::from(COORD_LIMIT));
    let least = i64::from(least).div_euclid(size);
    let greatest = -(-i64::from(greatest)).div_euclid(size);
    let cells = greatest - least;
    let room = (i64::from(MAX_CELLS_PER_SIDE) - cells) / 2;
    let margin = room.clamp(0, MARGIN.into());
    // The coordinates are cut at the limit, in whole cells, but never within the bounds.
    let last = limit / size;
    let first = [least, (least - margin).max(-last).min(least)];
    let end = [greatest, (greatest + margin).min(last).max(greatest)];
    (first.map(|at| at * size), end.map(|at| at * size), cells)
}

/// The box with these sides, or `None` if it reaches beyond the coordinate limit.
fn rect(west: i64, south: i64, east: i64, north: i64) -> Option<Rect> {
    let point = |x: i64, y: i64| {
        let point = Point::new(i32::try_from(x).ok()?, i32::try_from(y).ok()?);
        point.is_within_limit().then_some(point)
    };
    Some(Rect::new(point(west, south)?, point(east, north)?))
}

#[cfg(test)]
mod tests;
