//! The water of the town: wells, fountains and channels in the streets, on the plane and on lots.

use tenure_core::geom::Point;
use tenure_core::layers::position::Side;
use tenure_core::layers::water::{self, WaterRecord};

use super::super::{Error, Mark, Water, WaterSite};
use super::{Builder, Grid, external, fault, id, key, point, work_keys};

/// The shape of a feature of water, placed on the plane.
pub(super) enum Shape {
    /// A point.
    Point(Point),
    /// A line along the centre, and its width in decimetres.
    Line(Vec<Point>, u32),
}

/// Adds the water the description gives of the town, apart from that on its lots.
pub(super) fn add(builder: &mut Builder<'_>, grid: &Grid<'_>) -> Result<(), Error> {
    let town = builder.town;
    for (n, water) in town.water.iter().enumerate() {
        let made = format!("water-{}", n + 1);
        let of = water.id.as_deref().unwrap_or(&made);
        let shape = match &water.site {
            WaterSite::Street {
                street,
                offset,
                side,
            } => Shape::Point(on_street(grid, of, street, *offset, *side)?),
            WaterSite::Point(at) => Shape::Point(checked(of, *at)?),
            WaterSite::Line { line, width } => {
                if *width == 0 {
                    return Err(fault(format!("the water `{of}` has no width")));
                }
                if line.iter().all(|at| *at == line[0]) {
                    return Err(fault(format!("the line of the water `{of}` has no length")));
                }
                for at in line {
                    checked(of, *at)?;
                }
                Shape::Line(line.clone(), *width)
            }
        };
        feature(builder, &made, water, shape, town.mark)?;
    }
    Ok(())
}

/// The point `at`, which must lie within the coordinate limit.
fn checked(of: &str, at: Point) -> Result<Point, Error> {
    point(of, i64::from(at.x), i64::from(at.y))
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
        return Err(fault(format!(
            "the water `{of}` is {offset} dm along the street `{}`, which is {length} dm long",
            street.id
        )));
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
