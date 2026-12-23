//! The water of the town: wells, fountains and channels in the streets, on the plane and on lots.

use tenure_core::geom::Point;
use tenure_core::layers::position::Side;
use tenure_core::layers::water::{self, WaterRecord};

use super::super::{Error, Mark, Town, Water, WaterSite};
use super::junctions::Route;
use super::land::band;
use super::{Builder, Grid, drawn, external, fault, id, key, point, work_keys};
use crate::line::Line;

/// The shape of a feature of water, placed on the plane.
pub(super) enum Shape {
    /// A point.
    Point(Point),
    /// A line along the centre, and its width in decimetres.
    Line(Vec<Point>, u32),
}

/// Water given as a line, placed on the plane.
pub(super) struct WaterLine {
    /// The place of the water in the description.
    n: usize,
    /// Its identifier.
    pub(super) id: String,
    /// The points of the line along its centre.
    points: Vec<Point>,
    /// The same, measured.
    pub(super) line: Line,
    /// Its width, in decimetres.
    width: u32,
    /// The land it covers, in convex parts.
    pub(super) band: Vec<Vec<Point>>,
    /// Whether it is carried above or below the ground, so that streets pass it without a bridge.
    pub(super) conduit: bool,
}

/// The identifier of the water `water`, which is `n`th in the description.
fn water_id<S>(n: usize, water: &Water<S>) -> String {
    let own = water.id.clone();
    own.unwrap_or_else(|| format!("water-{}", n + 1))
}

/// Places the water of the town that is given as lines.
pub(super) fn lines(town: &Town) -> Result<Vec<WaterLine>, Error> {
    let mut lines = Vec::new();
    for (n, water) in town.water.iter().enumerate() {
        let id = water_id(n, water);
        let (points, width) = match &water.site {
            WaterSite::Street { .. } | WaterSite::Point(_) => continue,
            WaterSite::Line { line, width } => {
                if line.iter().all(|at| *at == line[0]) {
                    return Err(fault(format!("the line of the water `{id}` has no length")));
                }
                for at in line {
                    checked(&id, *at)?;
                }
                (line.clone(), *width)
            }
            WaterSite::Along { centreline, width } => {
                let parts = drawn(&format!("the water `{id}`"), centreline)?;
                let mut points = parts.concat();
                points.dedup();
                (points, *width)
            }
        };
        if width == 0 {
            return Err(fault(format!("the water `{id}` has no width")));
        }
        let Some(line) = Line::new(&points) else {
            return Err(fault(format!("the line of the water `{id}` is too long")));
        };
        let band = band(&points, width).map_err(|error| error.of(&format!("the water `{id}`")))?;
        lines.push(WaterLine {
            n,
            id,
            points,
            line,
            width,
            band,
            conduit: water.conduit,
        });
    }
    Ok(lines)
}

/// Adds the water the description gives of the town, apart from that on its lots. Its lines are
/// `lines`, and the streets off the grid are `routes`.
pub(super) fn add(
    builder: &mut Builder<'_>,
    grid: &Grid<'_>,
    routes: &[Route<'_>],
    lines: &[WaterLine],
) -> Result<(), Error> {
    let town = builder.town;
    for (n, water) in town.water.iter().enumerate() {
        let of = water_id(n, water);
        let shape = match &water.site {
            WaterSite::Street {
                street,
                offset,
                side,
            } => {
                let route = routes.iter().find(|route| route.way.id == *street);
                Shape::Point(match route {
                    Some(route) => on_way(route, &of, *offset, *side)?,
                    None => on_street(grid, &of, street, *offset, *side)?,
                })
            }
            WaterSite::Point(at) => Shape::Point(checked(&of, *at)?),
            WaterSite::Line { .. } | WaterSite::Along { .. } => {
                let Some(line) = lines.iter().find(|line| line.n == n) else {
                    unreachable!("every line of water is placed")
                };
                Shape::Line(line.points.clone(), line.width)
            }
        };
        feature(builder, &of, water, shape, town.mark)?;
    }
    Ok(())
}

/// The point `at`, which must lie within the coordinate limit.
fn checked(of: &str, at: Point) -> Result<Point, Error> {
    point(of, i64::from(at.x), i64::from(at.y))
}

/// The error of the water `of` at the distance `offset` along the street `street`, which is `length`
/// long.
fn beyond(of: &str, offset: u32, street: &str, length: impl std::fmt::Display) -> Error {
    fault(format!(
        "the water `{of}` is {offset} dm along the street `{street}`, which is {length} dm long"
    ))
}

/// The point `offset` along the street `route`, off the grid, from its start: on its centreline, or
/// inside its edge on the side `side`.
fn on_way(route: &Route<'_>, of: &str, offset: u32, side: Side) -> Result<Point, Error> {
    let length = route.line.length();
    if offset > length {
        return Err(beyond(of, offset, &route.way.id, length));
    }
    let at = route.line.beside(offset, side, route.width_at(offset) / 2);
    at.ok_or_else(|| fault(format!("`{of}` lies beyond the coordinate limit")))
}

/// The point `offset` along the street `street` from its first crossing: on its centreline, or
/// inside its edge on the side `side`.
fn on_street(
    grid: &Grid<'_>,
    of: &str,
    street: &str,
    offset: u32,
    side: Side,
) -> Result<Point, Error> {
    let (runs_north, n) = grid.find(street)?;
    let (street, crossed) = if runs_north {
        (&grid.north_south[n], grid.east_west)
    } else {
        (&grid.east_west[n], grid.north_south)
    };
    let start = i64::from(crossed[0].at);
    let length = i64::from(crossed[crossed.len() - 1].at) - start;
    if i64::from(offset) > length {
        return Err(beyond(of, offset, &street.id, length));
    }
    let along = start + i64::from(offset);
    let half = i64::from(street.width / 2);
    let left = match side {
        Side::Left => half,
        Side::Right => -half,
        Side::Centre => 0,
    };
    // The left of a street running north is to its west, and of one running east to its north.
    let centre = i64::from(street.at);
    if runs_north {
        point(of, centre - left, along)
    } else {
        point(of, along, centre + left)
    }
}

/// Adds the feature `water` with the shape `shape`, and its name. Its identifier is `made` unless
/// it has its own, and its mark is `mark` unless it has its own.
pub(super) fn feature<S>(
    builder: &mut Builder<'_>,
    made: &str,
    water: &Water<S>,
    shape: Shape,
    mark: Mark,
) -> Result<(), Error> {
    let feature = id(water.id.as_deref().unwrap_or(made))?;
    let mark = water.mark.unwrap_or(mark);
    let (at, line, width) = match shape {
        Shape::Point(at) => (Some(at), None, None),
        Shape::Line(line, width) => (None, Some(line), Some(width)),
    };
    let record = WaterRecord {
        kind: key(&water.kind)?,
        works: work_keys(feature.as_str(), water.works.iter().map(String::as_str))?,
        fed_by: water
            .fed_by
            .iter()
            .map(|feeder| id(feeder))
            .collect::<Result<_, _>>()?,
        at,
        line,
        width,
        ring: None,
    };
    let external = external(water.external.as_ref())?;
    builder.add::<water::Water>(feature.clone(), mark, external, record)?;
    builder.name_of(&feature, mark, water.name.as_ref())
}
