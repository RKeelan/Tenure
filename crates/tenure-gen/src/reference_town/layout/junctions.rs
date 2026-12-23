//! The junctions of the streets off the grid: where each is, and the lines of the streets through
//! them.

use std::collections::{BTreeMap, BTreeSet};

use tenure_core::geom::{Point, SegmentIntersection, segment_intersection};
use tenure_core::layers::position::Side;
use tenure_core::query::piece_length;

use super::super::{Course, Error, Junction, Place, Stop, Town, Way};
use super::{Along, Grid, fault};
use crate::line::{LONGEST_CURVE, Line, LineError, Step, trace};

/// The junctions part-way along the streets of the grid, as [`Grid`] holds them.
pub(super) fn on_grid<'a>(town: &'a Town, grid: &Grid<'a>) -> Result<Along<'a>, Error> {
    let mut found = Along::new();
    for junction in &town.junctions {
        let Place::Along { street, offset } = &junction.place else {
            continue;
        };
        let Ok((runs_north, n)) = grid.find(street) else {
            continue;
        };
        let (street, crossed) = grid.street(runs_north, n);
        let (start, end) = (crossed[0].at, crossed[crossed.len() - 1].at);
        let at = i32::try_from(*offset)
            .ok()
            .and_then(|offset| start.checked_add(offset))
            .filter(|&at| at <= end)
            .ok_or_else(|| beyond(junction, &street.id, start.abs_diff(end)))?;
        if let Some((_, node, _)) = grid
            .nodes(runs_north, n)
            .into_iter()
            .find(|&(node, _, _)| node == at)
        {
            return Err(fault(format!(
                "the junction `{}` is at the crossing `{node}`, which streets can stop at by that \
                 name",
                junction.id
            )));
        }
        let along = found.entry(&street.id).or_default();
        if let Some((_, other)) = along.iter().find(|&&(other, _)| other == at) {
            return Err(together(other, &junction.id));
        }
        along.push((at, &junction.id));
    }
    Ok(found)
}

/// The error of a junction beyond the end of its street, which is `length` long.
fn beyond(junction: &Junction, street: &str, length: u32) -> Error {
    fault(format!(
        "the junction `{}` is beyond the end of the street `{street}`, which is {length} dm long",
        junction.id
    ))
}

/// The error of two junctions at one point.
fn together(a: &str, b: &str) -> Error {
    fault(format!("the junctions `{a}` and `{b}` are at one point"))
}

/// The segments of the streets of the grid, between its outermost crossings: the identifier of each
/// one's street, and its line.
fn grid_segments(grid: &Grid<'_>) -> Vec<(String, Vec<Point>)> {
    let north = (0..grid.north_south.len()).map(|n| (true, n));
    let east = (0..grid.east_west.len()).map(|n| (false, n));
    north
        .chain(east)
        .flat_map(|(runs_north, n)| {
            let (street, _) = grid.street(runs_north, n);
            let nodes = grid.nodes(runs_north, n);
            let segments = nodes.windows(2).map(|pair| {
                [&pair[0], &pair[1]].map(|(along, _, _)| grid.point(runs_north, n, *along))
            });
            segments
                .map(|line| (street.id.clone(), line.to_vec()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The node of a street at a vertex of its line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Node {
    /// There is none.
    None,
    /// One that is only this street's.
    Own,
    /// A junction, or a crossing of the grid, by its identifier.
    Junction(String),
}

/// A vertex of a street's line.
pub(super) struct Vertex {
    pub(super) at: Point,
    pub(super) node: Node,
    /// The place of the stretch that the line after the vertex belongs to, counting from 0.
    pub(super) stretch: usize,
    /// Its distance along the street's [`line`](Route::line).
    pub(super) offset: u32,
}

/// A street off the grid, placed.
pub(super) struct Route<'a> {
    pub(super) way: &'a Way,
    /// Its line as it is described. Distances along the street are measured on it, so that a
    /// junction part-way along the street, whose point is rounded, moves nothing else.
    pub(super) line: Line,
    /// The points of that line in each stretch, ends included.
    pub(super) stretches: Vec<Vec<Point>>,
    /// The vertices of the line with the junctions on it.
    pub(super) vertices: Vec<Vertex>,
}

impl<'a> Route<'a> {
    /// The street `way`, or `None` if it stops at a junction that is not among `points`.
    fn new(way: &'a Way, points: &BTreeMap<&str, Point>) -> Result<Option<Self>, Error> {
        let refuse = |what: String| Err(fault(format!("the street `{}` {what}", way.id)));
        if way.stretches.is_empty() {
            return refuse("has no stretches".into());
        }
        // The stops of the street, and the steps between them, each with the place of its stretch.
        let (mut stops, mut steps) = (vec![&way.start], Vec::new());
        for (n, stretch) in way.stretches.iter().enumerate() {
            if stretch.width == 0 {
                return refuse("has a stretch of no width".into());
            }
            let (through, step) = match &stretch.course {
                Course::Straight(to) => (std::slice::from_ref(to), Step::Straight),
                Course::Curve(through) => (through.as_slice(), Step::Curved),
            };
            if through.is_empty() {
                return refuse("has a curve through no points".into());
            }
            stops.extend(through);
            steps.resize(stops.len() - 1, (step, n));
        }
        let at = |stop: &&Stop| match stop {
            Stop::Point(point) => Some(*point),
            Stop::Junction(junction) => points.get(junction.as_str()).copied(),
        };
        let Some(places) = stops.iter().map(at).collect::<Option<Vec<Point>>>() else {
            return Ok(None);
        };
        let kinds: Vec<Step> = steps.iter().map(|&(step, _)| step).collect();
        let lines = match trace(&places, &kinds) {
            Ok(lines) => lines,
            Err(LineError::NoLength(i)) => {
                return refuse(format!("passes the point {} twice running", i + 1));
            }
            Err(LineError::LongCurve(i)) => {
                return refuse(format!(
                    "curves over more than {LONGEST_CURVE} dm after its point {}",
                    i + 1
                ));
            }
            Err(LineError::TurnsBack(i)) => {
                return refuse(format!(
                    "turns by more than a right angle where its curve after the point {} meets a \
                     straight stretch",
                    i + 1
                ));
            }
            Err(LineError::BeyondLimit(_)) => {
                return refuse("lies beyond the coordinate limit".into());
            }
        };
        let mut vertices = Vec::new();
        let mut offset: u64 = 0;
        for (i, (line, &(_, stretch))) in lines.iter().zip(&steps).enumerate() {
            let starts = i == 0 || steps[i - 1].1 != stretch;
            for (n, pair) in line.windows(2).enumerate() {
                let node = match stops[i] {
                    _ if n > 0 => Node::None,
                    Stop::Junction(junction) => Node::Junction(junction.clone()),
                    Stop::Point(_) if starts => Node::Own,
                    Stop::Point(_) => Node::None,
                };
                vertices.push(Vertex {
                    at: pair[0],
                    node,
                    stretch,
                    offset: u32::try_from(offset).unwrap_or(u32::MAX),
                });
                offset += piece_length(pair[0], pair[1]);
            }
        }
        vertices.push(Vertex {
            at: places[places.len() - 1],
            node: match stops[stops.len() - 1] {
                Stop::Junction(junction) => Node::Junction(junction.clone()),
                Stop::Point(_) => Node::Own,
            },
            stretch: way.stretches.len() - 1,
            offset: u32::try_from(offset).unwrap_or(u32::MAX),
        });
        let points: Vec<Point> = vertices.iter().map(|vertex| vertex.at).collect();
        let Some(line) = Line::new(&points) else {
            return refuse("is too long".into());
        };
        let mut stretches: Vec<Vec<Point>> = vec![Vec::new(); way.stretches.len()];
        for pair in vertices.windows(2) {
            let stretch = &mut stretches[pair[0].stretch];
            if stretch.is_empty() {
                stretch.push(pair[0].at);
            }
            stretch.push(pair[1].at);
        }
        Ok(Some(Self {
            way,
            line,
            stretches,
            vertices,
        }))
    }

    /// Adds the junctions `junctions`, each at a distance along the street's line, to its vertices,
    /// and gives their points.
    fn join(
        &mut self,
        mut junctions: Vec<(u32, &'a Junction)>,
    ) -> Result<Vec<(&'a Junction, Point)>, Error> {
        junctions.sort_by_key(|&(offset, junction)| (offset, &junction.id));
        let line = &self.line;
        let vertices = &mut self.vertices;
        let mut placed = Vec::with_capacity(junctions.len());
        for (offset, junction) in junctions {
            let point = line.beside(offset, Side::Centre, 0);
            let Some(at) = point.filter(|_| offset <= line.length()) else {
                return Err(beyond(junction, &self.way.id, line.length()));
            };
            let after = vertices.partition_point(|vertex| vertex.offset <= offset);
            let before = after - 1;
            let node = Node::Junction(junction.id.clone());
            let there = [before, after]
                .into_iter()
                .find(|&i| vertices.get(i).is_some_and(|vertex| vertex.at == at));
            match there {
                Some(i) => {
                    let vertex = &mut vertices[i];
                    if let Node::Junction(other) = &vertex.node {
                        return Err(together(other, &junction.id));
                    }
                    vertex.node = node;
                }
                None => {
                    let stretch = vertices[before].stretch;
                    let vertex = Vertex {
                        at,
                        node,
                        stretch,
                        offset,
                    };
                    vertices.insert(after, vertex);
                }
            }
            placed.push((junction, at));
        }
        Ok(placed)
    }

    /// The identifiers of its junctions, with their points.
    fn junctions(&self) -> impl Iterator<Item = (&str, Point)> {
        self.vertices
            .iter()
            .filter_map(|vertex| match &vertex.node {
                Node::Junction(junction) => Some((junction.as_str(), vertex.at)),
                _ => None,
            })
    }
}

/// The streets off the grid and their junctions, placed.
pub(super) struct Network<'a> {
    /// The streets, in the order of the description.
    pub(super) routes: Vec<Route<'a>>,
    /// The junctions the description gives, and where each is.
    pub(super) junctions: Vec<(&'a Junction, Point)>,
}

/// Places the junctions of `town` and the lines of its streets off the grid, which must meet one
/// another and the grid only at junctions, and be joined to them all.
///
/// A junction along a street can be placed only after the street, and a street only after the
/// junctions it stops at, so the streets are placed in rounds, each round placing those whose
/// junctions are known.
pub(super) fn network<'a>(town: &'a Town, grid: &Grid<'a>) -> Result<Network<'a>, Error> {
    let crossings: Vec<(String, Point)> = grid
        .north_south
        .iter()
        .enumerate()
        .flat_map(|(i, north)| {
            let east = grid.east_west.iter().enumerate();
            east.map(move |(j, east)| (grid.node(i, j), Point::new(north.at, east.at)))
        })
        .collect();
    let mut points: BTreeMap<&str, Point> = BTreeMap::new();
    let mut junctions: Vec<(&Junction, Point)> = Vec::with_capacity(town.junctions.len());
    for (crossing, at) in &crossings {
        points.insert(crossing, *at);
    }
    let mut ids = BTreeSet::new();
    for junction in &town.junctions {
        if points.contains_key(junction.id.as_str()) || !ids.insert(&junction.id) {
            return Err(fault(format!(
                "the junction `{}` is not the only one of that name",
                junction.id
            )));
        }
        let at = match &junction.place {
            Place::Point(at) => *at,
            Place::Along { street, offset } => {
                if let Ok((runs_north, n)) = grid.find(street) {
                    let (_, crossed) = grid.street(runs_north, n);
                    let along = crossed[0].at.saturating_add_unsigned(*offset);
                    grid.point(runs_north, n, along)
                } else if town.ways.iter().any(|way| way.id == *street) {
                    continue;
                } else {
                    return Err(fault(format!(
                        "the junction `{}` is on `{street}`, which is not a street of the town",
                        junction.id
                    )));
                }
            }
        };
        junctions.push((junction, at));
    }
    points.extend(junctions.iter().map(|&(j, at)| (j.id.as_str(), at)));

    let mut routes: Vec<Option<Route<'a>>> = town.ways.iter().map(|_| None).collect();
    loop {
        let mut progress = false;
        for (way, placed) in town.ways.iter().zip(&mut routes) {
            if placed.is_some() {
                continue;
            }
            let Some(mut route) = Route::new(way, &points)? else {
                continue;
            };
            let along = town.junctions.iter().filter_map(|j| match &j.place {
                Place::Along { street, offset } if *street == way.id => Some((*offset, j)),
                _ => None,
            });
            for (junction, at) in route.join(along.collect())? {
                points.insert(&junction.id, at);
                junctions.push((junction, at));
            }
            *placed = Some(route);
            progress = true;
        }
        if !progress {
            break;
        }
    }
    if let Some((way, _)) = town.ways.iter().zip(&routes).find(|(_, r)| r.is_none()) {
        return Err(unplaced(way, &points, &ids));
    }
    let routes: Vec<Route<'_>> = routes.into_iter().flatten().collect();
    let passed: BTreeSet<&str> = routes
        .iter()
        .flat_map(|route| route.junctions().map(|(junction, _)| junction))
        .collect();
    for (junction, _) in &junctions {
        if matches!(junction.place, Place::Point(_)) && !passed.contains(junction.id.as_str()) {
            return Err(fault(format!(
                "no street stops at the junction `{}`",
                junction.id
            )));
        }
    }
    let mut at: BTreeMap<(i32, i32), &str> = BTreeMap::new();
    for (&junction, point) in &points {
        if let Some(other) = at.insert((point.x, point.y), junction) {
            return Err(together(other, junction));
        }
    }
    check_meetings(grid, &routes)?;
    let on_grid = grid.junctions.values().flatten().map(|&(_, id)| id);
    let crossings = crossings.iter().map(|(crossing, _)| crossing.as_str());
    check_joined(crossings.chain(on_grid).collect(), &routes)?;
    Ok(Network { routes, junctions })
}

/// The error of the street `way`, which stops at a junction that is not among `points`. The
/// junctions of the town are `ids`.
fn unplaced(way: &Way, points: &BTreeMap<&str, Point>, ids: &BTreeSet<&String>) -> Error {
    let through = way
        .stretches
        .iter()
        .flat_map(|stretch| match &stretch.course {
            Course::Straight(to) => std::slice::from_ref(to),
            Course::Curve(through) => through.as_slice(),
        });
    let missing = std::iter::once(&way.start)
        .chain(through)
        .find_map(|stop| match stop {
            Stop::Junction(junction) if !points.contains_key(junction.as_str()) => Some(junction),
            _ => None,
        });
    let missing = missing.map_or("", String::as_str);
    if ids.iter().any(|junction| *junction == missing) {
        fault(format!(
            "the street `{}` stops at the junction `{missing}`, whose own street depends on where \
             `{}` is",
            way.id, way.id
        ))
    } else {
        fault(format!(
            "the street `{}` stops at `{missing}`, which is not a junction of the town",
            way.id
        ))
    }
}

/// Checks that streets meet only where both have a node.
fn check_meetings(grid: &Grid<'_>, routes: &[Route<'_>]) -> Result<(), Error> {
    // Each street's line, and the points of its junctions. A segment of the grid ends at two.
    let ways = routes.iter().map(|route| {
        let junctions = route.junctions().map(|(_, at)| at).collect();
        let line = route.vertices.iter().map(|vertex| vertex.at).collect();
        (route.way.id.clone(), line, junctions)
    });
    let ways: Vec<(String, Vec<Point>, Vec<Point>)> = ways.collect();
    let grid = grid_segments(grid);
    let others = grid
        .iter()
        .map(|(street, line)| (street, line, line))
        .chain(ways.iter().map(|(way, line, at)| (way, line, at)));
    let others: Vec<_> = others.collect();
    for (i, (way, line, junctions)) in ways.iter().enumerate() {
        for (other, other_line, other_junctions) in &others[..grid.len() + i] {
            let shared = |p: Point| junctions.contains(&p) && other_junctions.contains(&p);
            let meets = line.windows(2).any(|a| {
                other_line
                    .windows(2)
                    .any(|b| match segment_intersection(a[0], a[1], b[0], b[1]) {
                        SegmentIntersection::Disjoint => false,
                        SegmentIntersection::Touching => {
                            !a.iter().any(|&p| b.contains(&p) && shared(p))
                        }
                        SegmentIntersection::Crossing | SegmentIntersection::Overlapping => true,
                    })
            });
            if meets {
                return Err(fault(format!(
                    "the streets `{other}` and `{way}` meet where there is no junction of the two"
                )));
            }
        }
    }
    Ok(())
}

/// Checks that every street is joined, through junctions, to the grid, whose nodes are `reached`, or
/// to the first street if there is no grid.
fn check_joined<'r>(mut reached: BTreeSet<&'r str>, routes: &'r [Route<'_>]) -> Result<(), Error> {
    let mut left: Vec<&Route<'_>> = routes.iter().collect();
    if reached.is_empty() && !left.is_empty() {
        reached.extend(left.remove(0).junctions().map(|(junction, _)| junction));
    }
    while let Some(next) = left.iter().position(|route| {
        route
            .junctions()
            .any(|(junction, _)| reached.contains(junction))
    }) {
        reached.extend(left.remove(next).junctions().map(|(junction, _)| junction));
    }
    match left[..] {
        [] => Ok(()),
        [route, ..] => Err(fault(format!(
            "the street `{}` is not joined to the other streets of the town",
            route.way.id
        ))),
    }
}
