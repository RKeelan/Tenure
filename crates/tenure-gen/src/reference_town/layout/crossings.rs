//! Where the streets off the grid cross the wall and lines of open water: the gates in the wall, and
//! the bridges over the water. No street of the grid crosses either.

use tenure_core::geom::{
    Location, Point, Rect, SegmentIntersection, locate, segment_intersection, squared_distance,
    squared_distance_to_segment,
};
use tenure_core::layers::position::Side;
use tenure_core::query::piece_length;

use super::super::{Bridge, Error, GatePlace, Way};
use super::junctions::{Node, Route, grid_segments};
use super::land::meets;
use super::walls::{PlacedGate, PlacedWall};
use super::water::WaterLine;
use super::{Grid, fault, id};
use crate::line::{Line, between, checked, round_div};

/// Adds a node to each of `routes` at each of its gates in the wall `wall`, and at each end of its
/// bridges over the lines of water `water`. It gives the wall those gates.
///
/// Where a street crosses the wall it must have a gate, and where it crosses open water, a bridge.
pub(super) fn add<'a>(
    grid: &Grid<'_>,
    routes: &mut [Route<'a>],
    wall: Option<&mut PlacedWall<'a>>,
    water: &[WaterLine],
) -> Result<(), Error> {
    let open: Vec<&WaterLine> = water.iter().filter(|water| !water.conduit).collect();
    check_grid(grid, wall.as_deref(), &open)?;
    if let Some(wall) = wall {
        for route in routes.iter_mut() {
            gates(route, wall)?;
        }
    }
    routes
        .iter_mut()
        .try_for_each(|route| bridges(route, &open))
}

/// Checks that no street of the grid reaches the wall, other than at a gate in a wall around the
/// grid, or crosses the open water `water` on its way to its gates. Only a street off the grid has
/// gates in any other wall, and bridges.
fn check_grid(
    grid: &Grid<'_>,
    wall: Option<&PlacedWall<'_>>,
    water: &[&WaterLine],
) -> Result<(), Error> {
    let mut segments = grid_segments(grid);
    if let Some(wall) = wall {
        for (street, segment) in &segments {
            if wall.band.iter().any(|part| meets(part, segment)) {
                return Err(fault(format!(
                    "the street `{street}` of the grid meets the wall `{}`, which only a street off \
                     the grid can cross",
                    wall.wall.id
                )));
            }
        }
        // The road from the grid to each gate starts at the nearest crossing of its street.
        for gate in &wall.gates {
            let street = &gate.gate.street;
            let own = segments.iter().filter(|(of, _)| of == street);
            let nodes = own.flat_map(|(_, segment)| segment.iter().copied());
            if let Some(node) = nodes.min_by_key(|&node| squared_distance(node, gate.at)) {
                segments.push((street.clone(), vec![node, gate.at]));
            }
        }
    }
    for (street, segment) in &segments {
        for river in water {
            if river.band.iter().any(|part| meets(part, segment)) {
                return Err(fault(format!(
                    "the street `{street}` of the grid crosses the water `{}`, and only a street \
                     off the grid can have a bridge",
                    river.id
                )));
            }
        }
    }
    Ok(())
}

/// A point where a street meets a line.
struct Meeting {
    /// Its distance along the street.
    offset: u32,
    /// The point, to the nearest decimetre.
    at: Point,
    /// Its distance along the line.
    on: u32,
}

/// The points where the lines `street` and `line` meet, other than where they run together.
fn meetings(street: &Line, line: &Line) -> Vec<Meeting> {
    let mut found = Vec::new();
    for a in street.vertices().windows(2) {
        for b in line.vertices().windows(2) {
            let Some(at) = meeting([a[0].1, a[1].1], [b[0].1, b[1].1]) else {
                continue;
            };
            let along = |piece: &[(u32, Point)]| {
                let length = u32::try_from(piece_length(piece[0].1, at)).unwrap_or(u32::MAX);
                piece[0].0.saturating_add(length).min(piece[1].0)
            };
            found.push(Meeting {
                offset: along(a),
                at,
                on: along(b),
            });
        }
    }
    found.sort_by_key(|meeting| meeting.offset);
    found
}

/// The point where the line between the points `a` meets that between the points `b`, to the nearest
/// decimetre, if they meet at only one.
fn meeting(a: [Point; 2], b: [Point; 2]) -> Option<Point> {
    match segment_intersection(a[0], a[1], b[0], b[1]) {
        SegmentIntersection::Disjoint | SegmentIntersection::Overlapping => return None,
        SegmentIntersection::Touching | SegmentIntersection::Crossing => {}
    }
    let (u, v, w) = (
        between(a[0], a[1]),
        between(b[0], b[1]),
        between(a[0], b[0]),
    );
    let whole = u.0 * v.1 - u.1 * v.0;
    if whole == 0 {
        // They lie end to end.
        return a.into_iter().find(|p| b.contains(p));
    }
    let part = (w.0 * v.1 - w.1 * v.0) * whole.signum();
    let along = |from: i32, way: i128| i128::from(from) + round_div(way * part, whole.abs());
    checked(along(a[0].x, u.0), along(a[0].y, u.1))
}

/// Whether the point `p` is on the land `band` or at its edge.
fn is_in(band: &[Vec<Point>], p: Point) -> bool {
    band.iter().any(|part| locate(p, part) != Location::Outside)
}

/// The first distance along `street` at which it is on the land `band` or at its edge, and `allowed`
/// does not allow it to be, given that distance and the point there.
fn within(street: &Line, band: &[Vec<Point>], allowed: impl Fn(u32, Point) -> bool) -> Option<u32> {
    street.vertices().windows(2).find_map(|piece| {
        let line = [piece[0].1, piece[1].1];
        let parts = band.iter().filter(|part| meets(part, &line)).cloned();
        let parts: Vec<Vec<Point>> = parts.collect();
        if parts.is_empty() {
            return None;
        }
        (piece[0].0..=piece[1].0).find(|&offset| {
            let p = street.beside(offset, Side::Centre, 0);
            p.is_some_and(|p| is_in(&parts, p) && !allowed(offset, p))
        })
    })
}

/// Adds the gates of the street `route` to it and to `wall`.
fn gates<'a>(route: &mut Route<'a>, wall: &mut PlacedWall<'a>) -> Result<(), Error> {
    let (way, described) = (route.way, wall.wall);
    let mut found: Vec<(usize, Meeting)> = Vec::new();
    for (n, part) in wall.parts.iter().enumerate() {
        let meetings = meetings(&route.line, &part.line);
        found.extend(meetings.into_iter().map(|meeting| (n, meeting)));
    }
    found.sort_by_key(|(part, meeting)| (meeting.offset, *part));
    // A street through a corner meets two parts of the wall there.
    found.dedup_by(|(_, a), (_, b)| a.offset == b.offset || a.at == b.at);

    let ends = [(0, "starts"), (route.line.length(), "ends")];
    for (offset, what) in ends {
        let end = route.line.beside(offset, Side::Centre, 0);
        if end.is_some_and(|end| is_in(&wall.band, end)) {
            return Err(fault(format!(
                "the street `{}` {what} in the wall `{}`",
                way.id, described.id
            )));
        }
    }
    let mut own = Vec::new();
    for gate in &described.gates {
        let GatePlace::Crossing(number) = gate.at else {
            continue;
        };
        if gate.street != way.id {
            continue;
        }
        if !(1..=found.len()).contains(&number) {
            return Err(fault(format!(
                "the street `{}` has a gate at its crossing {number} of the wall `{}`, but the \
                 number of its crossings is {}",
                way.id,
                described.id,
                found.len()
            )));
        }
        if own.iter().any(|&(other, _)| other == number) {
            return Err(fault(format!(
                "the street `{}` has two gates at its crossing {number} of the wall `{}`",
                way.id, described.id
            )));
        }
        own.push((number, gate));
    }
    let mut points = Vec::with_capacity(found.len());
    for (n, (part, meeting)) in found.into_iter().enumerate() {
        let number = n + 1;
        let Some(&(_, gate)) = own.iter().find(|&&(other, _)| other == number) else {
            return Err(fault(format!(
                "the street `{}` crosses the wall `{}` {} dm along it, at its crossing {number}, \
                 and has no gate there",
                way.id, described.id, meeting.offset
            )));
        };
        let gate_id = match &gate.id {
            Some(text) => id(text)?,
            None => id(&format!("{}-{number}-gate", way.id))?,
        };
        let node = id(&format!("{gate_id}-node"))?;
        let i = route.vertex_at(meeting.offset, meeting.at);
        if i == 0 || i + 1 == route.vertices.len() {
            return Err(fault(format!(
                "the gate `{gate_id}` is at an end of the street `{}`, which must pass through it",
                way.id
            )));
        }
        let vertex = &mut route.vertices[i];
        let at = vertex.at;
        if let Node::Junction(junction) = &vertex.node {
            return Err(fault(format!(
                "the gate `{gate_id}` is at the junction `{junction}`, and only one street can pass \
                 through a gate"
            )));
        }
        if let Some(other) = wall.gates.iter().find(|other| other.at == at) {
            return Err(fault(format!(
                "the streets `{}` and `{}` have gates at one point of the wall `{}`",
                other.gate.street, way.id, described.id
            )));
        }
        vertex.node = Node::Gate(node.clone());
        points.push(at);
        wall.gates.push(PlacedGate {
            gate,
            id: gate_id,
            node,
            at,
            part,
            offset: meeting.on,
            street_mark: way.mark,
        });
    }
    // A street at 30° to the wall is in it for as far as this on either side of its gate, but for
    // rounding.
    let clear = 2 * wall.width().div_ceil(2) + 10;
    let at_gate = |_: u32, p: Point| {
        let mut points = points.iter();
        points.any(|&gate| squared_distance_to_segment(p, gate, gate).is_within(clear))
    };
    match within(&route.line, &wall.band, at_gate) {
        Some(offset) => Err(fault(format!(
            "the street `{}` is in the wall `{}` {offset} dm along it, too far from a gate: a street \
             can only cross a wall, at 30 degrees or more",
            way.id, described.id
        ))),
        None => Ok(()),
    }
}

/// A bridge, placed.
struct Span<'a> {
    bridge: &'a Bridge,
    /// Where it starts and ends along its street.
    along: (u32, u32),
}

/// Adds the bridges of the street `route` to it.
fn bridges(route: &mut Route<'_>, water: &[&WaterLine]) -> Result<(), Error> {
    let way = route.way;
    let unknown = |bridge: &&Bridge| !water.iter().any(|river| river.id == bridge.water);
    if let Some(bridge) = way.bridges.iter().find(unknown) {
        return Err(fault(format!(
            "the street `{}` has a bridge over `{}`, which is not a line of open water of the town",
            way.id, bridge.water
        )));
    }
    let mut spans: Vec<Span<'_>> = Vec::new();
    for river in water {
        spans.extend(over(route, river)?);
    }
    spans.sort_by_key(|span| span.along);
    for pair in spans.windows(2) {
        if pair[0].along.1 > pair[1].along.0 {
            return Err(fault(format!(
                "the bridges of the street `{}` over `{}` and `{}` overlap",
                way.id, pair[0].bridge.water, pair[1].bridge.water
            )));
        }
    }
    for Span { bridge, along } in spans {
        let mut ends = [0; 2];
        for (end, offset) in ends.iter_mut().zip([along.0, along.1]) {
            let Some(at) = route.line.beside(offset, Side::Centre, 0) else {
                return Err(fault(format!(
                    "the street `{}` lies beyond the coordinate limit",
                    way.id
                )));
            };
            *end = route.vertex_at(offset, at);
            let node = &mut route.vertices[*end].node;
            if *node == Node::None {
                *node = Node::Own;
            }
        }
        let on = route.vertices[ends[0] + 1..ends[1]]
            .iter()
            .find_map(|vertex| match &vertex.node {
                Node::Junction(junction) => Some(format!("the junction `{junction}`")),
                Node::Gate(node) => Some(format!("the gate whose node is `{node}`")),
                Node::None | Node::Own => None,
            });
        if let Some(on) = on {
            return Err(fault(format!(
                "{on} is on the bridge of the street `{}` over `{}`",
                way.id, bridge.water
            )));
        }
        route.vertices[ends[0]].bridge = Some(bridge.kind.as_str());
    }
    Ok(())
}

/// The bridges of the street `route` over the water `river`, one for each time it crosses it.
/// Crossings that one bridge covers, as at a bend of the river, are one crossing.
fn over<'a>(route: &Route<'a>, river: &WaterLine) -> Result<Vec<Span<'a>>, Error> {
    let way: &'a Way = route.way;
    let own = || way.bridges.iter().filter(|bridge| bridge.water == river.id);
    let mut spans: Vec<Span<'a>> = Vec::new();
    for meeting in meetings(&route.line, &river.line) {
        if spans
            .last()
            .is_some_and(|last| meeting.offset <= last.along.1)
        {
            continue;
        }
        let number = spans.len() + 1;
        let mut here = own().filter(|bridge| bridge.crossing == number);
        let Some(bridge) = here.next() else {
            return Err(fault(format!(
                "the street `{}` crosses the water `{}` {} dm along it, at its crossing {number}, \
                 and has no bridge there",
                way.id, river.id, meeting.offset
            )));
        };
        if here.next().is_some() {
            return Err(fault(format!(
                "the street `{}` has two bridges at its crossing {number} of the water `{}`",
                way.id, river.id
            )));
        }
        let along = banks(route, river, meeting.offset)?;
        spans.push(Span { bridge, along });
    }
    if let Some(bridge) = own().find(|bridge| !(1..=spans.len()).contains(&bridge.crossing)) {
        return Err(fault(format!(
            "the street `{}` has a bridge at its crossing {} of the water `{}`, but the number of \
             its crossings is {}",
            way.id,
            bridge.crossing,
            river.id,
            spans.len()
        )));
    }
    let on_bridge = |offset: u32, _: Point| {
        let mut spans = spans.iter();
        spans.any(|span| (span.along.0..=span.along.1).contains(&offset))
    };
    match within(&route.line, &river.band, on_bridge) {
        Some(offset) => Err(fault(format!(
            "the street `{}` is in the water `{}` {offset} dm along it, where it has no bridge",
            way.id, river.id
        ))),
        None => Ok(spans),
    }
}

/// The nearest distances along the street `route`, before and after `offset`, at which the street is
/// clear of the water `river` across its whole width. The street is straight between them.
fn banks(route: &Route<'_>, river: &WaterLine, offset: u32) -> Result<(u32, u32), Error> {
    let way = route.way;
    let short = || {
        fault(format!(
            "the bridge of the street `{}` over `{}` does not reach both banks before the street \
             bends, changes or ends: a bridge is straight",
            way.id, river.id
        ))
    };
    let pieces = route.line.vertices().windows(2);
    let mut here = pieces.filter(|piece| piece[1].0 >= offset);
    let piece = here.next().ok_or_else(short)?;
    let (start, end) = (piece[0], piece[1]);
    // The street's direction is that of this piece all along the bridge.
    let line = Line::new(&[start.1, end.1]).ok_or_else(short)?;
    let half = way.stretches[route.stretch_after(start.0)]
        .width
        .div_ceil(2);
    // The parts of the water that a street as wide as this one can reach along this piece.
    let near = |part: &&Vec<Point>| {
        let piece = Rect::new(start.1, end.1).expanded(half);
        Rect::of_points(part).is_some_and(|part| part.intersects(&piece))
    };
    let parts: Vec<&Vec<Point>> = river.band.iter().filter(near).collect();
    let is_clear = |offset: u32| {
        let edge = |side| line.beside(offset - start.0, side, half);
        let (Some(left), Some(right)) = (edge(Side::Left), edge(Side::Right)) else {
            return false;
        };
        !parts.iter().any(|part| meets(part, &[left, right]))
    };
    // The street is in the water where it crosses its centreline, even if rounding puts it outside.
    let before = (start.0..offset).rev().find(|&at| is_clear(at));
    let after = (offset + 1..=end.0).find(|&at| is_clear(at));
    before.zip(after).ok_or_else(short)
}

#[cfg(test)]
mod tests {
    use super::super::land::band;
    use super::*;

    fn line(points: &[(i32, i32)]) -> Line {
        let points: Vec<Point> = points.iter().map(|&(x, y)| Point::new(x, y)).collect();
        Line::new(&points).unwrap()
    }

    #[test]
    fn lines_meet_at_the_nearest_decimetre_to_where_they_cross() {
        let street = line(&[(0, 0), (100, 0), (100, 300)]);
        let wall = line(&[(33, -50), (34, 50), (200, 50)]);
        let found: Vec<_> = meetings(&street, &wall)
            .iter()
            .map(|meeting| (meeting.offset, meeting.at, meeting.on))
            .collect();
        // The wall is 100 dm long to its corner. Half a decimetre is rounded up.
        assert_eq!(
            found,
            [(34, Point::new(34, 0), 50), (150, Point::new(100, 50), 166)]
        );
    }

    #[test]
    fn lines_end_to_end_meet_at_their_shared_end_and_lines_that_run_together_do_not() {
        let street = line(&[(0, 0), (100, 0)]);
        let found = meetings(&street, &line(&[(100, 0), (300, 0)]));
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].offset, found[0].on), (100, 0));
        assert!(meetings(&street, &line(&[(50, 0), (300, 0)])).is_empty());
    }

    #[test]
    fn a_street_is_on_land_that_is_square_at_the_ends_of_its_line() {
        let street = line(&[(0, 0), (500, 0)]);
        let wall = |points: &[(i32, i32)]| {
            let points: Vec<Point> = points.iter().map(|&(x, y)| Point::new(x, y)).collect();
            band(&points, 16).unwrap()
        };
        let beside = wall(&[(200, 300), (200, 8), (500, 8)]);
        // The corner of the wall is filled out to 192.
        assert_eq!(within(&street, &beside, |_, _| false), Some(192));
        assert_eq!(within(&street, &beside, |at, _| at < 300), Some(300));
        let further = wall(&[(200, 300), (200, 9), (500, 9)]);
        assert_eq!(within(&street, &further, |_, _| false), None);
        // It ends 1 dm short of the street.
        let end = wall(&[(200, 300), (200, 1)]);
        assert_eq!(within(&street, &end, |_, _| false), None);
        let end = wall(&[(200, 300), (200, 0)]);
        assert_eq!(within(&street, &end, |_, _| false), Some(192));
    }
}
