//! Paths between doors, wells and gates, and what is in their way.
//!
//! Coordinates and distances are in metres. The functions check nothing, like those of
//! [`geometry`](tenure_buildings::geometry): a number that isn't finite gives a wrong answer.

use tenure_buildings::catalogue::{Part, Vector};
use tenure_buildings::geometry::{
    Point, area, at, before, clamp, clip, cross, crosses, dot, edge, greatest, inside, least, left,
    length, on, overlap, shift, snap, sub, unit,
};
use tenure_buildings::names::Names;
use tenure_buildings::site::Site;
use tenure_town::town::Route;

use crate::outdoors::corridor;

/// The clear width of a path
pub const WALK: f64 = 1.14;
/// The greatest distance from the end of a route to the centre of its well
pub const REACH: f64 = 2.45;
/// The clearance between the centre of a well and a path that passes it
pub const WELL_STEP: f64 = 1.25;
/// The distance from the centre of a gate to the end of the fence beside it
pub const POST: f64 = 0.76;
/// Half the depth of a fence panel
pub const PANEL: f64 = 0.12;
/// The radius of the raised step around a well
pub const RIM: f64 = 1.2;

/// A line between two points, such as a fence
pub type Segment = [Point; 2];

/// Why a path or a gate doesn't fit
pub type Reason = &'static str;

#[derive(Clone, Debug, PartialEq)]
pub struct Well {
    pub id: String,
    pub point: Point,
    /// The direction that its right is in
    pub axis: Point,
}

/// An area kept for a path, and the middle line of the path through it
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strip {
    pub shape: [Point; 4],
    pub line: Segment,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    pub at: Point,
    /// The direction that its right is in
    pub axis: Point,
}

/// The strip of a path between two points
pub fn strip(a: Point, b: Point) -> Strip {
    Strip {
        shape: corridor(a, b, WALK),
        line: [a, b],
    }
}

/// How a path meets a fence
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contact {
    /// Its middle line does, from one side to the other.
    Crosses,
    /// Its middle line has one end on the line of the fence.
    Touches,
    /// It runs along the fence, or passes too close to it.
    Beside,
}

/// Where a path meets a fence, as distances along the fence
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meeting {
    pub from: f64,
    pub to: f64,
    pub how: Contact,
}

/// Finds where a path meets a fence, if it does.
pub fn meeting(path: &Strip, [a, b]: Segment) -> Option<Meeting> {
    let axis = unit(sub(b, a));
    let along = |p: Point| dot(sub(p, a), axis);
    let across = |p: Point| dot(sub(p, a), left(axis));
    let band = clip(&path.shape, |p| PANEL + across(p));
    let band = clip(&band, |p| PANEL - across(p));
    if band.len() < 3 || area(&band).abs() < 1e-6 {
        return None;
    }
    let from = band.iter().map(|&p| along(p)).fold(f64::INFINITY, least);
    let to = band
        .iter()
        .map(|&p| along(p))
        .fold(f64::NEG_INFINITY, greatest);
    if to <= 1e-6 || from >= length(sub(b, a)) - 1e-6 {
        return None;
    }
    let [s, t] = path.line.map(across);
    let ends = [s, t].iter().filter(|d| d.abs() < 1e-6).count();
    let how = match ends {
        0 if s * t < 0.0 => Contact::Crosses,
        1 => Contact::Touches,
        2 if length(sub(path.line[1], path.line[0])) <= 1e-6 => Contact::Touches,
        _ => Contact::Beside,
    };
    Some(Meeting { from, to, how })
}

/// Whether a path meets any of some fences
pub fn hits(path: &Strip, fences: &[Segment]) -> bool {
    fences.iter().any(|&line| meeting(path, line).is_some())
}

/// The last step from the end of a path to the rim of its well, if it has one
pub fn approach(end: Point, well: &Well) -> Option<Strip> {
    let delta = sub(end, well.point);
    (length(delta) > RIM + 1e-3).then(|| strip(end, shift(well.point, unit(delta), RIM)))
}

/// The corners of a lot. A survey can put points along a straight side, such as where two
/// neighbouring lots meet, and they aren't corners.
pub fn outline(ring: &[Point]) -> Vec<Point> {
    let corners = ring.iter().enumerate();
    corners
        .filter(|&(i, &p)| !on(*before(ring, i), *at(ring, i + 1), p))
        .map(|(_, &p)| p)
        .collect()
}

/// Where a line out of a door first meets a ring, which can turn back on itself. It is `None` if the
/// line never does.
pub fn exit(ring: &[Point], door: Point, out: Point) -> Option<Point> {
    let edges = ring.iter().enumerate();
    let distances = edges.filter_map(|(i, &p)| hit(door, out, [p, *at(ring, i + 1)]));
    let depth = distances.fold(f64::INFINITY, least);
    depth.is_finite().then(|| shift(door, out, depth))
}

/// The distance along a ray to a segment, or `None` if it misses
pub fn hit(origin: Point, out: Point, [a, b]: Segment) -> Option<f64> {
    let d = sub(b, a);
    let den = cross(out, d);
    if den.abs() < 1e-8 {
        return None;
    }
    let v = sub(a, origin);
    let (t, h) = (cross(v, out) / den, cross(v, d) / den);
    ((-1e-6..=1.0 + 1e-6).contains(&t) && h > 1e-6).then_some(h)
}

pub(crate) fn contains(ring: &[Point], shape: &[Point]) -> bool {
    let crossed = |p: Point, q: Point| {
        let mut sides = shape.iter().enumerate();
        sides.any(|(j, &a)| crosses(a, *at(shape, j + 1), p, q))
    };
    let mut edges = ring.iter().enumerate();
    shape.iter().all(|&p| inside(ring, p, true))
        && !edges.any(|(i, &p)| inside(shape, p, false) || crossed(p, *at(ring, i + 1)))
}

/// Fits a gate in a fence, across a path in the direction `out`.
pub fn fit_gate([a, b]: Segment, p: Point, out: Point) -> Result<Gate, Reason> {
    if snap(least(length(sub(p, a)), length(sub(p, b)))) < POST {
        return Err("Narrow gate");
    }
    let axis = unit(sub(b, a));
    let turn = cross(axis, out);
    if snap(WALK / 2.0 / turn.abs()) > 0.62 {
        return Err("Oblique gate too narrow");
    }
    let axis = if turn > 0.0 { axis.map(|n| -n) } else { axis };
    Ok(Gate { at: p, axis })
}

/// The exposed stretch of a wall around a door
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// The edge of the building that the wall is on
    pub edge: usize,
    pub start: f64,
    pub end: f64,
    /// Whether it is one of the site's court faces already
    pub known: bool,
}

/// Finds the exposed stretch of a wall around a door. A neighbour or a street can take up another
/// part of the same wall.
fn door_face(site: &Site, wall: usize, door: Point) -> Option<Face> {
    let offset = length(sub(door, *at(&site.ring, wall)));
    let mut faces = site.court_faces.iter();
    let known = faces
        .find(|f| f.edge == wall && offset >= f.start - 1e-6 && offset <= f.end + 1e-6)
        .map(|f| Face {
            edge: f.edge,
            start: f.start,
            end: f.end,
            known: true,
        });
    if known.is_some() {
        return known;
    }
    let (mut start, mut end) = (0.0, length(edge(&site.ring, wall)));
    let shared = site.shared.iter().map(|s| (s.edge, s.start, s.end));
    let streets = site.streets.iter().map(|s| (s.edge, s.start, s.end));
    for (edge, from, to) in shared.chain(streets) {
        if edge != wall {
            continue;
        }
        if to <= offset - 0.5 + 1e-6 {
            start = greatest(start, to);
        } else if from >= offset + 0.5 - 1e-6 {
            end = least(end, from);
        } else {
            return None;
        }
    }
    Some(Face {
        edge: wall,
        start,
        end,
        known: false,
    })
}

/// The clear areas along a route, and the exposed wall at its door
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub strips: Vec<Strip>,
    pub face: Face,
}

/// Lays out a route without changing the town, or says why it doesn't fit. A surveyed route that
/// doesn't fit is an error, and an inferred one gives way to another candidate. A lane can continue
/// outside the lot.
///
/// Each point of the path is compared with every corner of the buildings, and there is no limit on how
/// many that is.
pub fn fit_route(
    lot: &[Point],
    sites: &[&Site],
    route: &Route,
    wells: &[Well],
    lane: Option<&[Point]>,
) -> Result<Fit, Reason> {
    let goal = route.well.as_ref();
    let goal = goal.and_then(|id| wells.iter().find(|well| well.id == *id));
    fit_among(
        lot,
        sites,
        route,
        &wells.iter().collect::<Vec<_>>(),
        goal,
        lane,
    )
    .map(|(_, fit)| fit)
}

/// Fits a route in the same way, given the well that it leads to and the wells that could be in its way.
/// Also gives the place in `sites` of the building whose face it fits.
pub(crate) fn fit_among(
    lot: &[Point],
    sites: &[&Site],
    route: &Route,
    wells: &[&Well],
    goal: Option<&Well>,
    lane: Option<&[Point]>,
) -> Result<(usize, Fit), Reason> {
    let path = &route.path;
    let site = sites.iter().position(|site| site.id == route.structure);
    let (Some(home), Some(&door)) = (site, path.first()) else {
        return Err("Invalid court door");
    };
    let site = sites[home];
    let mut walls = site.ring.iter().enumerate();
    let wall = walls
        .position(|(i, &p)| on(p, *at(&site.ring, i + 1), door))
        .ok_or("Invalid court door")?;
    if site
        .court_door
        .is_some_and(|known| length(sub(known, door)) > 1e-6)
    {
        return Err("Conflicting court doors");
    }
    let face = door_face(site, wall, door).ok_or("Court door on shared or street wall")?;
    let ring = outline(lot);
    let mut strips = lay(&ring, path)?;
    for Strip { shape, .. } in &strips {
        if !contains(&ring, shape) && !lane.is_some_and(|lane| contains(lane, shape)) {
            return Err("Path leaves parcel");
        }
        clear(shape, sites.iter().copied(), wells.iter().copied())?;
    }
    if route.well.as_ref().is_none_or(String::is_empty) {
        return Ok((home, Fit { strips, face }));
    }
    // The route ends on the apron. The last step to the rim has to be clear too. It can start beside
    // the house if the door is within reach.
    let end = *at(path, path.len() - 1);
    let goal = goal
        .filter(|well| length(sub(end, well.point)) <= REACH)
        .ok_or("Unreachable well")?;
    if let Some(step) = approach(end, goal) {
        let sites = sites.iter().enumerate();
        let sites = sites.filter(|&(i, _)| path.len() > 1 || i != home);
        let wells = wells.iter().copied();
        let wells = wells.filter(|&well| !std::ptr::eq(well, goal));
        clear(&step.shape, sites.map(|(_, &site)| site), wells)?;
        strips.push(step);
    }
    Ok((home, Fit { strips, face }))
}

/// The strips of a path and of its bends
fn lay(ring: &[Point], path: &[Point]) -> Result<Vec<Strip>, Reason> {
    let mut strips = Vec::new();
    for (i, pair) in path.windows(2).enumerate() {
        let [a, b] = [pair[0], pair[1]];
        let v = sub(b, a);
        if length(v) < 1e-6 {
            return Err("Empty path segment");
        }
        let mut part = strip(a, b);
        // The path ends flush with an oblique boundary instead of projecting past it.
        let mut edges = ring.iter().enumerate();
        let last = i + 2 == path.len();
        let boundary = edges.position(|(j, &p)| last && on(p, *at(ring, j + 1), b));
        if let Some(j) = boundary {
            let d = edge(ring, j);
            for corner in &mut part.shape[1..3] {
                let t = cross(sub(b, *corner), d) / cross(v, d);
                if !t.is_finite() || t <= -1.0 {
                    return Err("Path leaves parcel");
                }
                *corner = shift(*corner, v, t);
            }
        }
        strips.push(part);
        // This fills the outer corner of the bend.
        if i > 0 {
            let along = unit(sub(a, path[i - 1]));
            let [from, to] = [-WALK / 2.0, WALK / 2.0].map(|t| shift(a, along, t));
            strips.push(Strip {
                shape: strip(from, to).shape,
                line: [a, a],
            });
        }
    }
    Ok(strips)
}

/// Fails if a path is on a building or too close to a well.
fn clear<'s, 'w>(
    shape: &[Point],
    sites: impl IntoIterator<Item = &'s Site>,
    wells: impl IntoIterator<Item = &'w Well>,
) -> Result<(), Reason> {
    obstruction(shape, sites, wells).map_or(Ok(()), Err)
}

/// A box that holds everything that could block a path
pub(crate) fn reach(path: &[Point]) -> Bounds {
    bounds(path, WELL_STEP + 1e-3)
}

/// What a path is blocked by, if it is
pub fn obstruction<'s, 'w>(
    shape: &[Point],
    sites: impl IntoIterator<Item = &'s Site>,
    wells: impl IntoIterator<Item = &'w Well>,
) -> Option<Reason> {
    let reach = reach(shape);
    let near = |site: &&Site| !bounds(&site.ring, 0.0).apart(&reach);
    let mut sites = sites.into_iter().filter(near);
    if sites.any(|site| overlap(shape, &site.ring)) {
        return Some("Path crosses building");
    }
    let mut wells = wells
        .into_iter()
        .filter(|well| !bounds(&[well.point], 0.0).apart(&reach));
    wells
        .any(|well| overlaps_well(shape, well.point))
        .then_some("Path crosses well")
}

/// Whether a shape is on the raised step of a well. The apron round the step can be walked on.
pub fn overlaps_well(shape: &[Point], well: Point) -> bool {
    inside(shape, well, true) || distance(well, shape) < WELL_STEP
}

/// The distance from a point to an outline
pub fn distance(p: Point, ring: &[Point]) -> f64 {
    let distances = ring.iter().enumerate().map(|(i, &a)| {
        let d = sub(*at(ring, i + 1), a);
        let t = clamp(dot(sub(p, a), d) / dot(d, d), 0.0, 1.0);
        length(sub(p, shift(a, d, t)))
    });
    distances.fold(f64::INFINITY, least)
}

/// The space on the plan that a part takes, with whatever its model has beyond its size at either
/// level of detail. There can be no parts, and then it is 2 m square, and fences and their posts are
/// narrower.
pub fn footprint(
    parts: Option<&Names<Part>>,
    part: &str,
    p: Point,
    axis: Point,
    scale: Option<Vector>,
) -> [Point; 4] {
    let half = if part == "end-post" { 0.06 } else { 1.0 };
    let depth = if ["fence", "hurdle", "end-post"].contains(&part) {
        PANEL
    } else {
        1.0
    };
    let known = parts.and_then(|parts| parts.get(part));
    let [low, high] = known.map_or([[-half, 0.0, -depth], [half, 1.0, depth]], |part| {
        part.clearance
    });
    let [wide, _, deep] = scale.unwrap_or([1.0; 3]);
    let corner = |u: f64, v: f64| shift(shift(p, axis, u * wide), left(axis), -v * deep);
    [
        corner(low[0], low[2]),
        corner(high[0], low[2]),
        corner(high[0], high[2]),
        corner(low[0], high[2]),
    ]
}

/// Whether a shape is in a ring and clear of some others
pub fn fits<R: AsRef<[Point]>>(shape: &[Point], ring: &[Point], blocked: &[R]) -> bool {
    contains(ring, shape) && !blocked.iter().any(|other| overlap(shape, other.as_ref()))
}

/// A box that is square to the axes
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub west: f64,
    pub east: f64,
    pub south: f64,
    pub north: f64,
}

/// The box round some points, with a margin
pub fn bounds(shape: &[Point], margin: f64) -> Bounds {
    let low = |i: usize| shape.iter().map(|p| p[i]).fold(f64::INFINITY, least);
    let high = |i: usize| {
        let numbers = shape.iter().map(|p| p[i]);
        numbers.fold(f64::NEG_INFINITY, greatest)
    };
    Bounds {
        west: low(0) - margin,
        east: high(0) + margin,
        south: low(1) - margin,
        north: high(1) + margin,
    }
}

impl Bounds {
    /// Whether a point is in the box and not on its sides
    pub(crate) fn holds(&self, [x, y]: Point) -> bool {
        self.west < x && x < self.east && self.south < y && y < self.north
    }

    /// Whether nothing in the box can touch anything in another. Too little is known of a box that isn't
    /// finite to say so.
    pub(crate) fn apart(&self, other: &Self) -> bool {
        self.is_finite() && other.is_finite() && !self.meet(other)
    }

    /// A box round two others. A side that isn't a number is left out, because its box meets no other.
    pub(crate) fn with(&self, other: &Self) -> Self {
        Self {
            west: self.west.min(other.west),
            east: self.east.max(other.east),
            south: self.south.min(other.south),
            north: self.north.max(other.north),
        }
    }

    pub(crate) fn is_finite(&self) -> bool {
        let sides = [self.west, self.east, self.south, self.north];
        sides.into_iter().all(f64::is_finite)
    }

    /// Whether two boxes share more than a side
    pub fn meet(&self, other: &Self) -> bool {
        self.west < other.east
            && self.east > other.west
            && self.south < other.north
            && self.north > other.south
    }
}
