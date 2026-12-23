//! The wall, its towers and gates, and the street nodes at the gates.

use tenure_core::document::Id;
use tenure_core::geom::{
    Point, SegmentIntersection, segment_intersection, squared_distance_to_segment,
};
use tenure_core::layers::fortifications::{Fortification, FortificationRecord};
use tenure_core::layers::position::{Position, Side};
use tenure_core::layers::streets::{StreetNode, StreetNodeRecord};

use super::super::{Error, Face, Gate, GatePlace, Mark, Street, Town, Wall, WallCourse};
use super::junctions::Route;
use super::land::band;
use super::{Builder, Grid, drawn, external, fault, half, id, key, point};
use crate::line::Line;

/// The sides of a wall around the grid, counter-clockwise from its south-west corner.
const SIDES: [Face; 4] = [Face::South, Face::East, Face::North, Face::West];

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

/// A side of a wall around the grid, or a part of the line of another.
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

impl PlacedGate<'_> {
    /// Whether the gate is at the end of the street `street` on the side `side` of the grid.
    pub(super) fn is_at(&self, street: &str, side: Face) -> bool {
        self.gate.street == street && self.gate.at == GatePlace::Side(side)
    }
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

/// Places `wall`, and each of its gates that is on a street of the grid.
pub(super) fn place<'a>(
    town: &'a Town,
    grid: &Grid<'a>,
    wall: &'a Wall,
) -> Result<PlacedWall<'a>, Error> {
    if wall.width == 0 {
        return Err(fault(format!("the wall `{}` has no width", wall.id)));
    }
    let lines: Vec<(String, Vec<Point>)> = match &wall.course {
        WallCourse::AroundGrid { distance } => {
            if grid.north_south.is_empty() {
                return Err(fault(format!(
                    "the wall `{}` is around the grid, but the town has none",
                    wall.id
                )));
            }
            let (south_west, north_east) = corners(grid, wall, *distance)?;
            SIDES
                .map(|side| {
                    let (a, b) = side_ends(south_west, north_east, side);
                    (side.name().to_owned(), vec![a, b])
                })
                .to_vec()
        }
        WallCourse::Along(centreline) => {
            let parts = drawn(&format!("the wall `{}`", wall.id), centreline)?;
            let names = (1..).map(|n: usize| n.to_string());
            names.zip(parts).collect()
        }
    };
    let mut parts = Vec::with_capacity(lines.len());
    for (name, points) in lines {
        let Some(line) = Line::new(&points) else {
            return Err(fault(format!("the wall `{}` is too long", wall.id)));
        };
        parts.push(Part {
            id: id(&format!("{}-{name}", wall.id))?,
            points,
            line,
        });
    }
    let mut placed = PlacedWall {
        wall,
        mark: wall.mark.unwrap_or(town.mark),
        parts,
        band: Vec::new(),
        gates: Vec::new(),
    };
    check_line(&placed)?;
    placed.band = band(&placed.line(), wall.width)
        .map_err(|error| error.of(&format!("the wall `{}`", wall.id)))?;
    for gate in &wall.gates {
        if let Some(gate) = on_grid(town, grid, &placed, gate)? {
            placed.gates.push(gate);
        }
    }
    Ok(placed)
}

/// The south-west and north-east corners of the wall `wall`, whose inner face is `distance` outside
/// the edges of the outer streets of the grid.
fn corners(grid: &Grid<'_>, wall: &Wall, distance: u32) -> Result<(Point, Point), Error> {
    // How far the wall's centreline lies outside the centreline of an outer street.
    let out = |street: &Street| {
        i64::from(half(street.width)) + i64::from(distance) + i64::from(half(wall.width))
    };
    let (west, east) = (
        &grid.north_south[0],
        &grid.north_south[grid.north_south.len() - 1],
    );
    let (south, north) = (
        &grid.east_west[0],
        &grid.east_west[grid.east_west.len() - 1],
    );
    let south_west = point(
        &wall.id,
        i64::from(west.at) - out(west),
        i64::from(south.at) - out(south),
    )?;
    let north_east = point(
        &wall.id,
        i64::from(east.at) + out(east),
        i64::from(north.at) + out(north),
    )?;
    Ok((south_west, north_east))
}

/// The ends of the side `side` of the wall with the corners `sw` and `ne`, in the direction that runs
/// counter-clockwise.
fn side_ends(sw: Point, ne: Point, side: Face) -> (Point, Point) {
    let (se, nw) = (Point::new(ne.x, sw.y), Point::new(sw.x, ne.y));
    match side {
        Face::South => (sw, se),
        Face::East => (se, ne),
        Face::North => (ne, nw),
        Face::West => (nw, sw),
    }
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

/// Places `gate` in the wall `placed`, if it is at a side of the grid. It is `None` if it is where a
/// street off the grid crosses the wall, whose line is not known yet.
fn on_grid<'a>(
    town: &Town,
    grid: &Grid<'a>,
    placed: &PlacedWall<'a>,
    gate: &'a Gate,
) -> Result<Option<PlacedGate<'a>>, Error> {
    let is_way = town.ways.iter().any(|way| way.id == gate.street);
    let side = match gate.at {
        GatePlace::Side(side) if !is_way => side,
        GatePlace::Side(side) => {
            return Err(fault(format!(
                "the street `{}` is off the grid, so its gate is at one of its crossings of the \
                 wall `{}`, not at a {} end",
                gate.street,
                placed.wall.id,
                side.name()
            )));
        }
        GatePlace::Crossing(_) if is_way => return Ok(None),
        GatePlace::Crossing(_) => {
            grid.find(&gate.street)?;
            return Err(fault(format!(
                "the street `{}` is of the grid, so its gate is at a side of the grid, not at a \
                 crossing of the wall `{}`",
                gate.street, placed.wall.id
            )));
        }
    };
    let (street, _) = grid.end(&gate.street, side)?;
    let WallCourse::AroundGrid { .. } = placed.wall.course else {
        return Err(fault(format!(
            "the gate of the street `{}` is at the {} side of the grid, but the wall `{}` is not \
             around the grid",
            street.id,
            side.name(),
            placed.wall.id
        )));
    };
    if placed.gates.iter().any(|gate| gate.is_at(&street.id, side)) {
        return Err(fault(format!(
            "the street `{}` has two gates at its {} end",
            street.id,
            side.name()
        )));
    }
    let id_of_gate = match &gate.id {
        Some(text) => id(text)?,
        None => id(&format!("{}-{}-gate", street.id, side.name()))?,
    };
    let part = SIDES.iter().position(|&other| other == side).unwrap_or(0);
    let start = placed.parts[part].points[0];
    let at = match side {
        Face::South | Face::North => Point::new(street.at, start.y),
        Face::West | Face::East => Point::new(start.x, street.at),
    };
    Ok(Some(PlacedGate {
        gate,
        node: id(&format!("{id_of_gate}-node"))?,
        id: id_of_gate,
        at,
        part,
        offset: start.x.abs_diff(at.x) + start.y.abs_diff(at.y),
        street_mark: street.mark,
    }))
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
/// off the grid are `routes`.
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
        let offset = (u64::from(length) * u64::from(i) / u64::from(count)) as u32;
        let Some(at) = part.line.beside(offset, Side::Centre, 0) else {
            return Err(fault(format!("`{tower}` lies beyond the coordinate limit")));
        };
        if in_grid_street(builder.town, placed, n, offset) || in_way(routes, at) {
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

/// Whether the point `offset` along the `n`th part of the wall is in a street of the grid that passes
/// through a gate in that part.
fn in_grid_street(town: &Town, placed: &PlacedWall<'_>, n: usize, offset: u32) -> bool {
    let mut gates = placed.gates.iter().filter(|gate| gate.part == n);
    gates.any(|gate| {
        let mut streets = town.north_south.iter().chain(&town.east_west);
        streets.any(|street| {
            street.id == gate.gate.street
                && gate.offset.abs_diff(offset) <= street.width.div_ceil(2)
        })
    })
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
