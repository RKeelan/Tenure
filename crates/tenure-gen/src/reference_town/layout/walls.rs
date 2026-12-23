//! The wall around the grid, its towers and gates, and the street nodes at the gates.

use tenure_core::document::Id;
use tenure_core::geom::Point;
use tenure_core::layers::fortifications::{Fortification, FortificationRecord};
use tenure_core::layers::position::{Position, Side};
use tenure_core::layers::streets::{StreetNode, StreetNodeRecord};

use super::super::{Error, Face, Gate, Mark, Street, Town, Wall};
use super::{Builder, Grid, external, fault, half, id, key, point};

/// The sides of a wall, counter-clockwise from its south-west corner.
const SIDES: [Face; 4] = [Face::South, Face::East, Face::North, Face::West];

/// A wall whose sides and gates have been placed on the plane.
pub(super) struct PlacedWall<'a> {
    wall: &'a Wall,
    mark: Mark,
    /// Its south-west corner.
    south_west: Point,
    /// Its north-east corner.
    north_east: Point,
    /// Its gates.
    pub(super) gates: Vec<PlacedGate<'a>>,
}

/// A gate placed where its street meets the wall.
pub(super) struct PlacedGate<'a> {
    gate: &'a Gate,
    street: &'a Street,
    id: Id,
    /// The street node at the gate.
    pub(super) node: Id,
    /// Where its street meets the wall.
    pub(super) at: Point,
}

impl PlacedGate<'_> {
    /// Whether the gate is at the end of the street `street` on the side `side`.
    pub(super) fn is_at(&self, street: &str, side: Face) -> bool {
        self.gate.street == street && self.gate.side == side
    }
}

impl PlacedWall<'_> {
    /// Its centreline, all the way round.
    pub(super) fn line(&self) -> Vec<Point> {
        let mut line: Vec<Point> = SIDES.map(|side| self.ends(side).0).to_vec();
        line.push(line[0]);
        line
    }

    /// Its width, in decimetres.
    pub(super) fn width(&self) -> u32 {
        self.wall.width
    }

    /// The ends of the wall's side `side`, in the direction that runs counter-clockwise.
    fn ends(&self, side: Face) -> (Point, Point) {
        let (sw, ne) = (self.south_west, self.north_east);
        let (se, nw) = (Point::new(ne.x, sw.y), Point::new(sw.x, ne.y));
        match side {
            Face::South => (sw, se),
            Face::East => (se, ne),
            Face::North => (ne, nw),
            Face::West => (nw, sw),
        }
    }
}

/// The distance between two points on one side of a wall.
fn distance(a: Point, b: Point) -> u32 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

/// Places `wall` around the grid, and each of its gates where its street meets it.
pub(super) fn place<'a>(
    town: &'a Town,
    grid: &Grid<'a>,
    wall: &'a Wall,
) -> Result<PlacedWall<'a>, Error> {
    if wall.width == 0 {
        return Err(fault(format!("the wall `{}` has no width", wall.id)));
    }
    // How far the wall's centreline lies outside the centreline of an outer street.
    let out = |street: &Street| {
        i64::from(half(street.width)) + i64::from(wall.distance) + i64::from(half(wall.width))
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
    let mut gates: Vec<PlacedGate<'a>> = Vec::new();
    for gate in &wall.gates {
        let (street, _) = grid.end(&gate.street, gate.side)?;
        if gates.iter().any(|other| other.is_at(&street.id, gate.side)) {
            return Err(fault(format!(
                "the street `{}` has two gates at its {} end",
                street.id,
                gate.side.name()
            )));
        }
        let gate_id = match &gate.id {
            Some(text) => id(text)?,
            None => id(&format!("{}-{}-gate", street.id, gate.side.name()))?,
        };
        gates.push(PlacedGate {
            gate,
            street,
            node: id(&format!("{gate_id}-node"))?,
            id: gate_id,
            at: match gate.side {
                Face::South => Point::new(street.at, south_west.y),
                Face::North => Point::new(street.at, north_east.y),
                Face::West => Point::new(south_west.x, street.at),
                Face::East => Point::new(north_east.x, street.at),
            },
        });
    }
    Ok(PlacedWall {
        wall,
        mark: wall.mark.unwrap_or(town.mark),
        south_west,
        north_east,
        gates,
    })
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

/// Adds the wall's sides, its towers, its gates with their street nodes, and their names.
pub(super) fn add(builder: &mut Builder<'_>, placed: &PlacedWall<'_>) -> Result<(), Error> {
    let PlacedWall { wall, mark, .. } = *placed;
    let mut sides = Vec::new();
    for side in SIDES {
        let (a, b) = placed.ends(side);
        let side_id = id(&format!("{}-{}", wall.id, side.name()))?;
        let record = FortificationRecord {
            line: Some(vec![a, b]),
            width: Some(wall.width),
            ..fortification(&wall.kind)?
        };
        let external = external(wall.external.as_ref())?;
        builder.add::<Fortification>(side_id.clone(), mark, external, record)?;
        towers(builder, placed, side, &side_id)?;
        sides.push(side_id);
    }
    if let Some(name) = &wall.name {
        builder.name(id(&wall.id)?, mark, name, sides)?;
    }
    for gate in &placed.gates {
        gate_features(builder, placed, gate)?;
    }
    Ok(())
}

/// Adds the towers of the side `side` of the wall, whose identifier is `side_id`: one at its
/// start and the rest evenly along it, but none in a gate's street.
fn towers(
    builder: &mut Builder<'_>,
    placed: &PlacedWall<'_>,
    side: Face,
    side_id: &Id,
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
    let (start, end) = placed.ends(side);
    let count = distance(start, end).div_ceil(towers.spacing);
    let along = |a: i32, b: i32, n: u32| {
        i64::from(a) + (i64::from(b) - i64::from(a)) * i64::from(n) / i64::from(count)
    };
    for n in 0..count {
        let tower = format!("{side_id}-tower-{}", n + 1);
        let at = point(&tower, along(start.x, end.x, n), along(start.y, end.y, n))?;
        let in_street = |gate: &PlacedGate<'_>| {
            gate.gate.side == side && distance(gate.at, at) <= gate.street.width.div_ceil(2)
        };
        if placed.gates.iter().any(in_street) {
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

/// Adds a gate in its side of the wall, the street node at it, and its name.
fn gate_features(
    builder: &mut Builder<'_>,
    placed: &PlacedWall<'_>,
    gate: &PlacedGate<'_>,
) -> Result<(), Error> {
    let side = gate.gate.side;
    let mark = gate.gate.mark.unwrap_or(placed.mark);
    let record = FortificationRecord {
        on: Some(Position {
            along: id(&format!("{}-{}", placed.wall.id, side.name()))?,
            side: Side::Centre,
            offset: distance(placed.ends(side).0, gate.at),
        }),
        ..fortification(&gate.gate.kind)?
    };
    let external = external(gate.gate.external.as_ref())?;
    builder.add::<Fortification>(gate.id.clone(), mark, external, record)?;
    builder.name_of(&gate.id, mark, gate.gate.name.as_ref())?;
    let street_mark = gate.street.mark.unwrap_or(builder.town.mark);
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
