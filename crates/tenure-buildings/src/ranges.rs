//! The ranges that a plan puts on a footprint, and the storeys of each.

use crate::catalogue::{Dimension, Jetty, JettyEdge, JettyMode, Ridge, Rule, Storey};
use crate::draws::{Place, draw};
use crate::failure::{Failure, Rejection, require_fit};
use crate::footprint::{Footprint, Side, Stretch, allowance, sides, split};
use crate::geometry::{
    Point, area, at, before, dot, frame, greatest, least, length, micro, overlap, right, shift,
    simple, sub, unit,
};
use crate::numbers::round;
use crate::roofs::{RoofPlan, ridge_axis, roof_plan};
use crate::site::Site;

/// A storey of a range
#[derive(Clone, Debug, PartialEq)]
pub struct Floor<'a> {
    /// Counted from 1
    pub level: usize,
    pub spec: &'a Storey,
    /// The least and the greatest height that it can have
    pub limits: Dimension,
    /// The elevation of its floor
    pub base: f64,
    pub height: f64,
    pub ring: Vec<Point>,
    pub sides: Vec<Side>,
}

/// A part of a building with a roof of its own
#[derive(Clone, Debug, PartialEq)]
pub struct Range<'a> {
    pub index: usize,
    /// At least one
    pub floors: Vec<Floor<'a>>,
    pub roof: RoofPlan<'a>,
    pub hall: Option<Hall>,
}

/// The posts of a hall
#[derive(Clone, Debug, PartialEq)]
pub struct Hall {
    /// The number of bays
    pub count: usize,
    /// The line of each row of posts
    pub rows: Vec<[Point; 2]>,
}

/// The most storeys that a building can have, and the most bays that a hall can. Real ones have far
/// fewer, and a faulty site or plan could ask for enough to use up the memory.
pub(crate) const MOST_STOREYS: usize = 1000;
const MOST_BAYS: f64 = 10_000.0;

pub(crate) fn too_many_storeys() -> Failure {
    Failure::Faulty("Too many storeys".to_owned())
}

/// Works out the ranges of a building with a number of storeys. The first is at the front. If
/// `nominal`, each size is half way between its limits, and the building can miss its site's height.
pub fn plan_ranges<'a, R>(
    f: &Footprint,
    rule: &'a Rule<R>,
    count: usize,
    nominal: bool,
) -> Result<Vec<Range<'a>>, Failure> {
    let storeys = &rule.storeys;
    let Some(last) = storeys.last() else {
        return Err(Failure::empty());
    };
    require_fit(
        count == storeys.len() || count > storeys.len() && last.repeat,
        "Storey sequence does not fit",
    )?;
    if count > MOST_STOREYS {
        return Err(too_many_storeys());
    }
    let rings = split(f, rule)?;
    let ranges = (0..rings.len()).map(|index| plan_range(f, rule, &rings, index, count, nominal));
    ranges.collect()
}

fn plan_range<'a, R>(
    f: &Footprint,
    rule: &'a Rule<R>,
    rings: &[Vec<Point>],
    index: usize,
    count: usize,
    nominal: bool,
) -> Result<Range<'a>, Failure> {
    let (site, rear) = (f.site, rule.ranges.as_ref().filter(|_| index > 0));
    let base = sides(f, rings, index)?;
    let levels = rear.map_or(count, |rear| {
        usize::try_from(rear.rear_storeys.get()).map_or(count, |n| n.min(count))
    });
    let mut floors: Vec<Floor> = Vec::new();
    for level in 1..=levels {
        let spec = &rule.storeys[(level - 1).min(rule.storeys.len() - 1)];
        let limits = rear.and_then(|rear| rear.rear_height);
        let limits = limits.unwrap_or(spec.height);
        let place = Place {
            range: Some(index),
            storey: Some(level),
            ..Place::default()
        };
        let u = if nominal {
            0.5
        } else {
            draw(site.seed, "height", place)
        };
        let below = floors.last();
        let sides = match (below, &spec.jetty) {
            (None, _) => base.clone(),
            (Some(below), None) => below.sides.clone(),
            (Some(below), Some(jetty)) => project(site, &base, below, jetty, place)?,
        };
        floors.push(Floor {
            level,
            spec,
            limits,
            base: below.map_or(site.floor, |below| below.base + below.height),
            height: limits.sample(u),
            ring: sides.iter().map(|side| side.a).collect(),
            sides,
        });
    }
    let spec = rear.and_then(|rear| rear.rear_roof.as_ref());
    let roof = roof_plan(f, index, &mut floors, spec.unwrap_or(&rule.roof), nominal)?;
    check_projections(site, &base, &floors[1..])?;
    let hall = rule.bays.map(|bays| -> Result<Hall, Failure> {
        let frame = frame(
            &rings[index],
            ridge_axis(&rings[index], f.front, Ridge::Long),
        );
        let place = Place {
            range: Some(index),
            ..Place::default()
        };
        let spacing = bays.spacing.sample(draw(site.seed, "bays.spacing", place));
        let least = (micro(frame.along) / micro(bays.maximum)).ceil();
        let row = |y: f64| {
            let across = y * frame.across;
            [frame.point(0.0, across), frame.point(frame.along, across)]
        };
        let count = greatest(greatest(1.0, round(frame.along / spacing)), least);
        if count.is_nan() || count > MOST_BAYS {
            return Err(Failure::Faulty("Too many bays".to_owned()));
        }
        Ok(Hall {
            count: count as usize,
            rows: match bays.aisle.filter(|&aisle| aisle != 0.0) {
                Some(aisle) => [0.0, aisle, 1.0 - aisle, 1.0].map(row).to_vec(),
                None => [0.0, 1.0].map(row).to_vec(),
            },
        })
    });
    Ok(Range {
        index,
        floors,
        roof,
        hall: hall.transpose()?,
    })
}

/// Fails if a storey projects further than the site allows at the height that it ends up at.
fn check_projections(site: &Site, base: &[Side], upper: &[Floor]) -> Result<(), Rejection> {
    for floor in upper {
        for (source, side) in base.iter().zip(&floor.sides) {
            let used = [source.reach(side.a), source.reach(side.b)];
            if micro(greatest(used[0], used[1])) <= 0.0 {
                continue;
            }
            let stretch = Stretch {
                used,
                ..Stretch::whole(source)
            };
            let remaining = allowance(site, source, floor.base, stretch);
            require_fit(micro(remaining) >= 0.0, "Projection exceeds clearance")?;
        }
    }
    Ok(())
}

/// Moves the walls of a storey out over the storey below.
fn project(
    site: &Site,
    base: &[Side],
    below: &Floor,
    jetty: &Jetty,
    place: Place,
) -> Result<Vec<Side>, Rejection> {
    let mut points = below.ring.clone();
    let mut moved = vec![false; points.len()];
    for (i, side) in base.iter().enumerate() {
        let mut spans = side.spans.iter();
        let projects = spans.any(|span| match jetty.edge {
            JettyEdge::Principal => span.principal,
            JettyEdge::Street => span.street.is_some(),
        });
        if !projects {
            continue;
        }
        let (current, next) = (&below.sides[i], at(&below.sides, i + 1));
        let place = Place {
            edge: side.spans[0].edge,
            ..place
        };
        let distance = jetty
            .distance
            .sample(draw(site.seed, "jetty.distance", place));
        // How far each corner moves for each metre, which is along the wall next to it
        let mut deltas = [before(&below.sides, i).axis, unit(sub(next.a, next.b))];
        for delta in &mut deltas {
            require_fit(
                dot(side.out, *delta) > 1e-9,
                "Jetty has no outward direction",
            )?;
            let scale = match jetty.mode {
                JettyMode::AlongSides => 1.0,
                JettyMode::Perpendicular => 1.0 / dot(current.out, *delta),
            };
            *delta = shift([0.0, 0.0], *delta, scale);
        }
        let stretch = Stretch {
            used: [side.reach(current.a), side.reach(current.b)],
            rate: deltas.map(|delta| dot(delta, side.out)),
            ..Stretch::whole(side)
        };
        let limit = allowance(site, side, below.base + below.height, stretch);
        let advance = least(distance, limit);
        if micro(advance) <= 0.0 {
            continue;
        }
        for (corner, delta) in [i, (i + 1) % base.len()].into_iter().zip(deltas) {
            require_fit(!moved[corner], "Conflicting jetty corners")?;
            moved[corner] = true;
            points[corner] = shift(points[corner], delta, advance);
        }
    }
    require_fit(is_clear(site, &points), "Invalid jetty outline")?;
    let moved = base.iter().enumerate();
    Ok(moved
        .map(|(i, side)| remap(side, points[i], *at(&points, i + 1)))
        .collect())
}

/// Whether a ring is sound, anticlockwise and clear of the site's courts
pub fn is_clear(site: &Site, ring: &[Point]) -> bool {
    simple(ring) && area(ring) > 0.0 && !site.courts.iter().any(|court| overlap(ring, court))
}

/// The same wall between other corners
fn remap(side: &Side, a: Point, b: Point) -> Side {
    let (axis, len) = (unit(sub(b, a)), length(sub(b, a)));
    let scale = len / side.length;
    let mut spans = side.spans.clone();
    for span in &mut spans {
        span.start *= scale;
        span.end *= scale;
    }
    Side {
        a,
        b,
        axis,
        out: right(axis),
        length: len,
        spans,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::footprint::orient;

    /// Plans a rectangular hall with a flat roof.
    fn hall(count: usize, bays: Value) -> Result<Option<Hall>, Failure> {
        let site = Site {
            ring: vec![[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [0.0, 10.0]],
            ..Site::default()
        };
        let rule: Rule = serde_json::from_value(json!({
            "layout": "hall",
            "storeys": [{ "height": 3, "support": "wall", "surface": "stone", "repeat": true }],
            "roof": { "family": "flat", "surface": "tile" },
            "bays": bays,
        }))
        .unwrap();
        let ranges = plan_ranges(&orient(&site).unwrap(), &rule, count, true)?;
        Ok(ranges.into_iter().next().unwrap().hall)
    }

    #[test]
    fn a_building_with_too_many_storeys_is_refused() {
        let refused = Err(Failure::Faulty("Too many storeys".to_owned()));
        assert!(hall(1000, Value::Null).is_ok());
        assert_eq!(hall(1001, Value::Null), refused);
        assert_eq!(hall(usize::MAX, Value::Null), refused);
    }

    #[test]
    fn a_hall_with_too_many_bays_is_refused() {
        let bays = |spacing: f64, maximum: f64| {
            let bays = json!({ "axis": "long", "spacing": spacing, "maximum": maximum });
            hall(1, bays).map(|hall| hall.unwrap().count)
        };
        let refused = Err(Failure::Faulty("Too many bays".to_owned()));
        assert_eq!(bays(0.002, 20.0), Ok(10_000));
        assert_eq!(bays(0.001, 20.0), refused);
        assert_eq!(bays(0.0, 20.0), refused);
        assert_eq!(bays(4.0, 1e-7), refused);
        assert_eq!(bays(4.0, 0.001), refused);
    }
}
