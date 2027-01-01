//! Paths to try for a house whose lot has none on record.
//!
//! Each function lists them from the best. The caller takes the first that fits, and leaves the path
//! out if none does.

use tenure_buildings::geometry::{
    Point, clip, dot, greatest, hypot, inside, least, left, length, shift, snap, sub,
};
use tenure_buildings::site::Site;
use tenure_town::town::Route;

use crate::access::{
    Gate, PANEL, POST, REACH, Segment, WALK, WELL_STEP, Well, exit, fit_gate, hit,
};
use crate::plot::Plot;

/// A path, and the gates that it needs
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub route: Route,
    pub gates: Vec<Gate>,
}

/// The space between the end of a path and a building
const GAP: f64 = 0.6;
/// The nearest that a lane can be to the rear boundary, beside a fence on it
pub const SHALLOWEST: f64 = WALK / 2.0 + PANEL + 0.01;

fn to_well(structure: &str, path: Vec<Point>, well: &Well) -> Candidate {
    Candidate {
        route: Route {
            structure: structure.to_owned(),
            path,
            gate: None,
            well: Some(well.id.clone()),
        },
        gates: Vec::new(),
    }
}

/// The ways from a door to the wells straight behind it, from the nearest
pub fn well_routes<'w>(
    lot: &[Point],
    structure: &str,
    door: Point,
    out: Point,
    wells: impl IntoIterator<Item = &'w Well>,
) -> Vec<Candidate> {
    let mut found: Vec<_> = wells
        .into_iter()
        .map(|well| {
            let d = sub(well.point, door);
            (well, dot(d, out), dot(d, left(out)))
        })
        .filter(|&(well, depth, aside)| {
            depth > 0.0 && aside.abs() < WELL_STEP + WALK / 2.0 && inside(lot, well.point, false)
        })
        .collect();
    found.sort_by(|a, b| a.1.total_cmp(&b.1));
    let routes = found.into_iter().map(|(well, depth, aside)| {
        // A door beside the apron needs only the step to the well.
        let mut path = vec![door];
        if hypot([depth, aside]) > REACH {
            let approach = least(2.0, (REACH * REACH - aside * aside).sqrt() - 1e-6);
            path.push(shift(door, out, depth - approach));
        }
        to_well(structure, path, well)
    });
    routes.collect()
}

/// The distance from the middle of a lane to a well that it passes
pub(crate) const LANE_ASIDE: f64 = WELL_STEP + WALK / 2.0 + 0.01;

/// The distances from the rear boundary at which a lane can pass the wells, from the best. The lane
/// runs from one distance to another along the boundary, which is the first side of the box.
pub fn lane_depths<'w>(
    yard: &Plot,
    from: f64,
    to: f64,
    depth: f64,
    wells: impl IntoIterator<Item = &'w Well>,
) -> Vec<f64> {
    let aside = LANE_ASIDE;
    let mut depths = vec![2.0];
    for well in wells {
        let (u, v) = (yard.u(well.point), yard.v(well.point));
        if u > from - aside && u < to + aside {
            depths.extend([snap(v - aside), snap(v + aside)]);
        }
    }
    let mut depths: Vec<_> = depths
        .into_iter()
        .map(|v| greatest(v, SHALLOWEST))
        .filter(|&v| v <= depth - WALK / 2.0 - 0.1)
        .collect();
    depths.sort_by(|a, b| (a - 2.0).abs().total_cmp(&(b - 2.0).abs()));
    depths
}

/// The ways from some doors to a lane, and along it to a well. `join` gives where the path from a door
/// meets the lane, and `end` is where the lane ends.
pub fn lane_routes(
    structure: &str,
    doors: &[Point],
    join: impl Fn(Point) -> Point,
    end: Point,
    well: &Well,
) -> Vec<Candidate> {
    let routes = doors.iter().map(|&door| {
        let start = join(door);
        let mut path = vec![door, start];
        if length(sub(well.point, start)) > REACH {
            path.push(end);
        }
        to_well(structure, path, well)
    });
    routes.collect()
}

/// What a path across a lot can meet
#[derive(Clone, Copy, Debug)]
pub struct Surroundings<'a> {
    pub lot: &'a [Point],
    pub sites: &'a [&'a Site],
    pub wells: &'a [&'a Well],
    pub fences: &'a [Segment],
}

/// The ways straight out of the doors of a site, which is one of the surrounding ones itself. If `gated`
/// is set, a door comes first whose path has room for a gate in each fence that it crosses. A path
/// without gates ends at the boundary, or short of the first building, well or fence.
pub fn straight_routes(
    around: &Surroundings,
    site: &Site,
    doors: &[Point],
    out: Point,
    gated: bool,
) -> Vec<Candidate> {
    let candidate = |path, gates: Vec<Gate>| Candidate {
        route: Route {
            structure: site.id.clone(),
            path,
            gate: gates.last().map(|gate| gate.at),
            well: None,
        },
        gates,
    };
    let (mut closed, mut open) = (Vec::new(), Vec::new());
    for &door in doors {
        let Some(rear) = exit(around.lot, door, out) else {
            continue;
        };
        let end = length(sub(rear, door));
        let limit = least(
            building_distance(around.sites, site, door, out) - GAP,
            well_distance(around.wells, door, out),
        );
        let fences = around.fences.iter();
        let mut crossings: Vec<_> = fences
            .filter_map(|&fence| Some((hit(door, out, fence)?, fence)))
            .filter(|&(h, _)| h <= end + 1e-6)
            .collect();
        crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
        if gated && limit >= end && !crossings.is_empty() {
            let gates = crossings.iter();
            let gates = gates.map(|&(h, fence)| fit_gate(fence, shift(door, out, h), out));
            if let Ok(gates) = gates.collect() {
                closed.push(candidate(vec![door, rear], gates));
            }
        }
        let fence = crossings.first().map_or(f64::INFINITY, |&(h, _)| h);
        // An oblique fence or boundary can need more room.
        let first = least(least(limit, fence - POST), end);
        for d in [first, first - POST, first - 2.0 * POST] {
            if snap(d) >= 0.5 {
                let stop = if d == end { rear } else { shift(door, out, d) };
                open.push(candidate(vec![door, stop], Vec::new()));
            }
        }
    }
    closed.append(&mut open);
    closed
}

/// The distance from a door to the first building in the way. It is measured over the whole width of
/// the path, because a building can project into it without reaching the middle line.
fn building_distance(sites: &[&Site], own: &Site, door: Point, out: Point) -> f64 {
    let (side, half) = (left(out), WALK / 2.0 - 1e-3);
    let across = |p: Point| dot(sub(p, door), side);
    let mut depth = f64::INFINITY;
    for &site in sites {
        let strip = clip(&site.ring, |p| half + across(p));
        let strip = clip(&strip, |p| half - across(p));
        // The wall around the door is at 0.
        let nearest = if std::ptr::eq(site, own) { 1e-6 } else { -1e-6 };
        for p in strip {
            let h = dot(sub(p, door), out);
            if h > nearest {
                depth = least(depth, h);
            }
        }
    }
    depth
}

/// The distance from a door to the step of the first well in the way
fn well_distance(wells: &[&Well], door: Point, out: Point) -> f64 {
    let mut depth = f64::INFINITY;
    for well in wells {
        let d = sub(well.point, door);
        let h = dot(d, out);
        let aside = greatest(0.0, dot(d, left(out)).abs() - WALK / 2.0);
        if aside >= WELL_STEP || h <= -WELL_STEP {
            continue;
        }
        let rim = (WELL_STEP * WELL_STEP - aside * aside).sqrt();
        depth = least(depth, h - rim - 0.01);
    }
    depth
}
