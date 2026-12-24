//! The wall, its towers and gates, and the street nodes at the gates.

use tenure_core::document::Id;
use tenure_core::geom::{
    Point, SegmentIntersection, segment_intersection, squared_distance_to_segment,
};
use tenure_core::layers::fortifications::{Fortification, FortificationRecord};
use tenure_core::layers::position::{Position, Side};
use tenure_core::layers::streets::{StreetNode, StreetNodeRecord};

use super::super::{Error, Gate, Mark, Wall, WallCourse};
use super::junctions::Route;
use super::land::band;
use super::{Builder, Expanded, drawn, external, fault, id, key, no_street};
use crate::line::Line;

/// A wall whose parts and gates have been placed on the plane.
pub(super) struct PlacedWall<'a> {
    pub(super) wall: &'a Wall,
    mark: Mark,
    /// Its parts, each from the end of the one before.
    pub(super) parts: Vec<Part>,
    /// The land it stands on, in convex parts.
    pub(super) band: Vec<Vec<Point>>,
    /// Its gates.
    pub(super) gates: Vec<PlacedGate<'a>>,
}

/// A part of the line of a wall.
pub(super) struct Part {
    id: Id,
    /// The points of its centreline.
    points: Vec<Point>,
    /// The same, measured.
    pub(super) line: Line,
}

/// A gate placed where its street meets the wall.
pub(super) struct PlacedGate<'a> {
    pub(super) gate: &'a Gate,
    pub(super) id: Id,
    /// The street node at the gate.
    pub(super) node: Id,
    /// Where its street meets the wall.
    pub(super) at: Point,
    /// The place among the wall's parts of the one it is in.
    pub(super) part: usize,
    /// Its distance along that part.
    pub(super) offset: u32,
    /// The mark of its street, if not the town's.
    pub(super) street_mark: Option<Mark>,
}

impl PlacedWall<'_> {
    /// Its centreline, which ends where it starts if the wall is closed.
    pub(super) fn line(&self) -> Vec<Point> {
        let points = self.parts.iter().flat_map(|part| &part.points);
        let mut line: Vec<Point> = points.copied().collect();
        line.dedup();
        line
    }

    /// Whether the wall ends where it starts.
    pub(super) fn is_closed(&self) -> bool {
        let line = self.line();
        line[0] == line[line.len() - 1]
    }

    /// Its width, in decimetres.
    pub(super) fn width(&self) -> u32 {
        self.wall.width
    }
}

/// Places the wall `wall` of the town `expanded`. Its gates are placed with their streets.
pub(super) fn place<'a>(expanded: &Expanded, wall: &'a Wall) -> Result<PlacedWall<'a>, Error> {
    if wall.width == 0 {
        return Err(fault(format!("the wall `{}` has no width", wall.id)));
    }
    let WallCourse::Along(centreline) = &wall.course else {
        unreachable!("the grid is written out, with the wall around it")
    };
    for gate in &wall.gates {
        if !expanded.town.ways.iter().any(|way| way.id == gate.street) {
            return Err(no_street(&gate.street));
        }
    }
    let lines = drawn(&format!("the wall `{}`", wall.id), centreline)?;
    let mut parts = Vec::with_capacity(lines.len());
    for (n, points) in lines.into_iter().enumerate() {
        let Some(line) = Line::new(&points) else {
            return Err(fault(format!("the wall `{}` is too long", wall.id)));
        };
        parts.push(Part {
            id: id(&expanded.wall_part(&wall.id, n))?,
            points,
            line,
        });
    }
    let mut placed = PlacedWall {
        wall,
        mark: wall.mark.unwrap_or(expanded.town.mark),
        parts,
        band: Vec::new(),
        gates: Vec::new(),
    };
    check_line(&placed)?;
    placed.band = band(&placed.line(), wall.width)
        .map_err(|error| error.of(&format!("the wall `{}`", wall.id)))?;
    Ok(placed)
}

/// Checks that the line of the wall `placed` does not cross or touch itself, but where it closes.
fn check_line(placed: &PlacedWall<'_>) -> Result<(), Error> {
    let line = placed.line();
    let last = line.len() - 2;
    let closed = placed.is_closed();
    for (i, a) in line.windows(2).enumerate() {
        for (j, b) in line.windows(2).enumerate().skip(i + 1) {
            let allowed = match segment_intersection(a[0], a[1], b[0], b[1]) {
                SegmentIntersection::Disjoint => true,
                SegmentIntersection::Touching => j == i + 1 || (closed && i == 0 && j == last),
                SegmentIntersection::Crossing | SegmentIntersection::Overlapping => false,
            };
            if !allowed {
                return Err(fault(format!(
                    "the wall `{}` crosses or touches itself near [{}, {}]",
                    placed.wall.id, b[0].x, b[0].y
                )));
            }
        }
    }
    Ok(())
}

/// A fortification of the kind `kind` that has yet to be given a place.
fn fortification(kind: &str) -> Result<FortificationRecord, Error> {
    Ok(FortificationRecord {
        kind: key(kind)?,
        on: None,
        at: None,
        line: None,
        width: None,
        ring: None,
    })
}

/// Adds the wall's parts, its towers, its gates with their street nodes, and their names. The streets
/// are `routes`.
pub(super) fn add(
    builder: &mut Builder<'_>,
    placed: &PlacedWall<'_>,
    routes: &[Route<'_>],
) -> Result<(), Error> {
    let PlacedWall { wall, mark, .. } = *placed;
    for (n, part) in placed.parts.iter().enumerate() {
        let record = FortificationRecord {
            line: Some(part.points.clone()),
            width: Some(wall.width),
            ..fortification(&wall.kind)?
        };
        let external = external(wall.external.as_ref())?;
        builder.add::<Fortification>(part.id.clone(), mark, external, record)?;
        towers(builder, placed, n, routes)?;
    }
    if let Some(name) = &wall.name {
        let parts = placed.parts.iter().map(|part| part.id.clone()).collect();
        builder.name(id(&wall.id)?, mark, name, parts)?;
    }
    for gate in &placed.gates {
        gate_features(builder, placed, gate)?;
    }
    Ok(())
}

/// Adds the towers of the `n`th part of the wall: one at its start and the rest evenly along it, and
/// one at the end of an open wall, but none in a street that passes through the wall.
fn towers(
    builder: &mut Builder<'_>,
    placed: &PlacedWall<'_>,
    n: usize,
    routes: &[Route<'_>],
) -> Result<(), Error> {
    let Some(towers) = &placed.wall.towers else {
        return Ok(());
    };
    if towers.spacing == 0 {
        return Err(fault(format!(
            "the towers of the wall `{}` have no spacing",
            placed.wall.id
        )));
    }
    let part = &placed.parts[n];
    let length = part.line.length();
    let count = length.div_ceil(towers.spacing);
    let is_end = n + 1 == placed.parts.len() && !placed.is_closed();
    for i in 0..count + u32::from(is_end) {
        let tower = format!("{}-tower-{}", part.id, i + 1);
        // No more than the length, so it is in range.
        // No more than the length, so it is in range.
        let offset = (u64::from(length) * u64::from(i) / u64::from(count)) as u32;
        let Some(at) = part.line.beside(offset, Side::Centre, 0) else {
            return Err(fault(format!("`{tower}` lies beyond the coordinate limit")));
        };
        if in_way(routes, at) {
            continue;
        }
        let record = FortificationRecord {
            at: Some(at),
            ..fortification(&towers.kind)?
        };
        builder.add::<Fortification>(id(&tower)?, placed.mark, None, record)?;
    }
    Ok(())
}

/// Whether the point `at` is in one of the streets `routes`.
fn in_way(routes: &[Route<'_>], at: Point) -> bool {
    routes.iter().any(|route| {
        let mut stretches = route.stretches.iter().zip(&route.way.stretches);
        stretches.any(|(line, stretch)| {
            let half = stretch.width.div_ceil(2);
            line.windows(2)
                .any(|w| squared_distance_to_segment(at, w[0], w[1]).is_within(half))
        })
    })
}

/// Adds a gate in its part of the wall, the street node at it, and its name.
fn gate_features(
    builder: &mut Builder<'_>,
    placed: &PlacedWall<'_>,
    gate: &PlacedGate<'_>,
) -> Result<(), Error> {
    let mark = gate.gate.mark.unwrap_or(placed.mark);
    let record = FortificationRecord {
        on: Some(Position {
            along: placed.parts[gate.part].id.clone(),
            side: Side::Centre,
            offset: gate.offset,
        }),
        ..fortification(&gate.gate.kind)?
    };
    let external = external(gate.gate.external.as_ref())?;
    builder.add::<Fortification>(gate.id.clone(), mark, external, record)?;
    builder.name_of(&gate.id, mark, gate.gate.name.as_ref())?;
    let street_mark = gate.street_mark.unwrap_or(builder.town.mark);
    let node_mark = if mark == Mark::Canon && street_mark == Mark::Canon {
        Mark::Canon
    } else {
        Mark::Placeholder
    };
    let node = StreetNodeRecord {
        gate: Some(gate.id.clone()),
        at: gate.at,
    };
    builder.add::<StreetNode>(gate.node.clone(), node_mark, None, node)
}
