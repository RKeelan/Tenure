//! The land that is taken before a strip is laid out: streets, the wall, water, the blocks of the grid
//! and the strips before it.
//!
//! A street takes a rectangle along each straight piece of its line, as wide as the street and
//! square at both ends, and at a bend the corner between the edges of the two rectangles that meet
//! there. A street that ends on another ends in the middle of it. What a wide street, or one at a
//! slant, reaches there past the line of the other is not its land.
//!
//! What stands beside a street must also pass the check of validation, whose measure of a street is
//! narrower along its sides, but can reach past the street it ends on at a sharp angle.

use std::cmp::Ordering;

use tenure_core::geom::{
    Location, Orientation, Point, SegmentIntersection, check_ring, locate, orient, rings_overlap,
    segment_intersection, squared_distance_to_segment,
};
use tenure_core::layers::position::Side;
use tenure_core::validate::plausibility::reaches_carriageway;

use super::super::{Error, Town, WaterSite};
use super::junctions::Route;
use super::walls::PlacedWall;
use super::water::WaterLine;
use super::{Face, Grid, cell, fault, rectangle};
use crate::line::{Line, between, checked, round_div};

/// A part of a street that has one width.
pub(super) struct Stretch {
    pub(super) line: Vec<Point>,
    pub(super) width: u32,
}

/// How far validation lets a lot reach into each side of a street `width` wide.
fn tolerance(width: u32) -> u32 {
    10.min(width / 4)
}

/// Why the land along a line cannot be laid out: some of it is beyond the coordinate limit.
#[derive(Debug)]
pub(super) struct BeyondLimit;

impl BeyondLimit {
    /// The error of the feature `what`.
    pub(super) fn of(self, what: &str) -> Error {
        fault(format!("{what} lies beyond the coordinate limit"))
    }
}

/// A street.
struct Street {
    /// Its identifier.
    id: String,
    /// Whether it is off the grid.
    off_grid: bool,
    /// Its stretches as they are described, before junctions part-way along it add points to its
    /// line.
    stretches: Vec<Stretch>,
    /// Its line with those junctions, which other streets can stop at.
    line: Vec<Point>,
    /// Its segments as they are in the document.
    segments: Vec<Stretch>,
}

impl Street {
    /// Whether the land within `ring` reaches further into the street than validation allows.
    fn is_reached(&self, ring: &[Point]) -> bool {
        let mut segments = self.segments.iter();
        segments.any(|segment| reaches_carriageway(ring, &segment.line, segment.width))
    }
}

/// A convex part of the land that a street takes.
struct Part {
    ring: Vec<Point>,
    /// The ends of the piece of the street's line that it lies along, or `None` for the corner at a
    /// bend.
    along: Option<[Point; 2]>,
    /// Whether it reaches the line of the street that this street ends on, at its start and at its
    /// end, so that some of it can be past that line.
    past: [bool; 2],
}

/// The land that a street takes.
struct Land {
    parts: Vec<Part>,
    /// The line that it stops at, at its start and at its end, with the street on the right.
    ends: [Option<Vec<Point>>; 2],
}

impl Land {
    /// The land of the `n`th of `streets`, as if each of its stretches had the width that `width`
    /// gives for its own.
    fn new(streets: &[Street], n: usize, width: impl Fn(u32) -> u32) -> Result<Self, Error> {
        let street = &streets[n];
        let mut parts = parts(&street.stretches, width)
            .map_err(|error| error.of(&format!("the street `{}`", street.id)))?;
        let ends = [0, 1].map(|end| across(streets, n, end));
        for (end, line) in ends.iter().enumerate() {
            let Some(line) = line else { continue };
            let (start, last) = (street.line[0], street.line[street.line.len() - 1]);
            let order: Vec<usize> = if end == 0 {
                (0..parts.len()).collect()
            } else {
                (0..parts.len()).rev().collect()
            };
            for i in order {
                let part = &mut parts[i];
                // Beyond a crossing, or round an end of the line, the street can be on the other side
                // of it. Both ends of the street can be on the line.
                if let Some([a, b]) = part.along
                    && (is_left(line, a)
                        || is_left(line, b)
                        || line.windows(2).any(|w| {
                            let ends_on = |p| w.contains(&p) && (a == p || b == p);
                            !(ends_on(start) || ends_on(last))
                                && segment_intersection(w[0], w[1], a, b)
                                    != SegmentIntersection::Disjoint
                        }))
                {
                    break;
                }
                part.past[end] = meets(&part.ring, line);
            }
        }
        Ok(Self { parts, ends })
    }

    /// Whether any of the land within `ring`, which does not cross the line at either end of the
    /// street, is the street's.
    fn takes(&self, ring: &[Point]) -> bool {
        let is_past = |end: usize| {
            let line = self.ends[end].as_ref();
            line.is_some_and(|line| ring.iter().all(|&p| is_left(line, p)))
        };
        self.parts.iter().any(|part| {
            rings_overlap(&part.ring, ring) && !(0..2).any(|end| part.past[end] && is_past(end))
        })
    }
}

/// The land along `stretches`, each of the width that `width` gives for its own.
fn parts(stretches: &[Stretch], width: impl Fn(u32) -> u32) -> Result<Vec<Part>, BeyondLimit> {
    let pieces: Vec<(Point, Point, u32)> = stretches
        .iter()
        .flat_map(|stretch| {
            let width = width(stretch.width);
            stretch.line.windows(2).map(move |w| (w[0], w[1], width))
        })
        .filter(|(a, b, _)| a != b)
        .collect();
    let mut parts = Vec::with_capacity(2 * pieces.len());
    let part = |ring, along| Part {
        ring,
        along,
        past: [false; 2],
    };
    for (i, &(a, b, width)) in pieces.iter().enumerate() {
        if let Some(&(before, _, other)) = i.checked_sub(1).and_then(|i| pieces.get(i)) {
            let ring = corner(before, a, b, width.min(other))?;
            parts.extend(ring.map(|ring| part(ring, None)));
        }
        parts.push(part(beside(a, b, width)?, Some([a, b])));
    }
    Ok(parts)
}

/// The land of a wall or of water along `line`, `width` wide, in convex parts that are square at both
/// ends of the line.
pub(super) fn band(line: &[Point], width: u32) -> Result<Vec<Vec<Point>>, BeyondLimit> {
    let mut line = line.to_vec();
    line.dedup();
    if line.len() > 2 && line[0] == line[line.len() - 1] {
        // Past its first corner again, so that the corner there is filled too.
        line.push(line[1]);
    }
    let parts = parts(&[Stretch { line, width }], |width| width)?;
    Ok(parts.into_iter().map(|part| part.ring).collect())
}

/// The rectangle along the line from `a` to `b`, `width` wide, counter-clockwise.
fn beside(a: Point, b: Point, width: u32) -> Result<Vec<Point>, BeyondLimit> {
    let line = Line::new(&[a, b]).ok_or(BeyondLimit)?;
    let half = width.div_ceil(2);
    [
        (0, Side::Right),
        (line.length(), Side::Right),
        (line.length(), Side::Left),
        (0, Side::Left),
    ]
    .into_iter()
    .map(|(offset, side)| line.beside(offset, side, half).ok_or(BeyondLimit))
    .collect()
}

/// The land on the outside of the bend at `b` of a street `width` wide, between the rectangles along
/// its lines from `a` and to `c`. It runs out to where their edges meet, or not as far if the
/// street turns by more than a right angle. It is `None` if there is none.
fn corner(a: Point, b: Point, c: Point, width: u32) -> Result<Option<Vec<Point>>, BeyondLimit> {
    let outside = match orient(a, b, c) {
        Orientation::CounterClockwise => Side::Right,
        Orientation::Clockwise => Side::Left,
        Orientation::Collinear => return Ok(None),
    };
    let half = width.div_ceil(2);
    let line = |from, to| Line::new(&[from, to]).ok_or(BeyondLimit);
    let (before, after) = (line(a, b)?, line(b, c)?);
    let end = before.beside(before.length(), outside, half);
    let first = end.ok_or(BeyondLimit)?;
    let last = after.beside(0, outside, half).ok_or(BeyondLimit)?;
    let (u, v) = (between(b, first), between(b, last));
    let square = u.0 * u.0 + u.1 * u.1;
    let least = square + (u.0 * v.0 + u.1 * v.1).max(0);
    if least == 0 {
        return Ok(None);
    }
    let part = |from: i32, sum: i128| i128::from(from) + round_div(sum * square, least);
    let furthest = checked(part(b.x, u.0 + v.0), part(b.y, u.1 + v.1)).ok_or(BeyondLimit)?;
    let mut ring = vec![b, first, furthest, last];
    if outside == Side::Left {
        ring.reverse();
    }
    // At a slight bend the corners can round to one point.
    Ok(check_ring(&ring).is_ok().then_some(ring))
}

/// The line that the `n`th of `streets` stops at, at its start if `end` is 0 and otherwise at its
/// end, with the street on the right. It is made of the two lines from there that are next to the
/// street's own, on either side. It is `None` if there are not two.
fn across(streets: &[Street], n: usize, end: usize) -> Option<Vec<Point>> {
    let own = &streets[n].line;
    let last = own.len() - 1;
    let (at, along) = if end == 0 {
        (own[0], own[1])
    } else {
        (own[last], own[last - 1])
    };
    let mut lines: Vec<Vec<Point>> = Vec::new();
    for (i, street) in streets.iter().enumerate() {
        for (j, _) in street.line.iter().enumerate().filter(|&(_, &p)| p == at) {
            if j > 0 && (i, j, end) != (n, last, 1) {
                lines.push(street.line[..=j].iter().rev().copied().collect());
            }
            if j + 1 < street.line.len() && (i, j, end) != (n, 0, 0) {
                lines.push(street.line[j..].to_vec());
            }
        }
    }
    if lines.len() < 2 {
        return None;
    }
    // The order of the lines counter-clockwise from the street's own.
    let half = |p: Point| match orient(at, along, p) {
        Orientation::CounterClockwise => 0,
        Orientation::Collinear => 1,
        Orientation::Clockwise => 2,
    };
    let turn = |a: &Vec<Point>, b: &Vec<Point>| {
        let (a, b) = (a[1], b[1]);
        half(a).cmp(&half(b)).then_with(|| match orient(at, a, b) {
            Orientation::CounterClockwise => Ordering::Less,
            Orientation::Collinear => Ordering::Equal,
            Orientation::Clockwise => Ordering::Greater,
        })
    };
    lines.sort_by(turn);
    let from = lines.pop()?;
    Some(
        from.into_iter()
            .rev()
            .chain(lines[0][1..].to_vec())
            .collect(),
    )
}

/// Whether the ring `ring` and the line `line` share a point.
pub(super) fn meets(ring: &[Point], line: &[Point]) -> bool {
    let edges = || ring.iter().zip(ring.iter().cycle().skip(1));
    line.iter().any(|&p| locate(p, ring) != Location::Outside)
        || line.windows(2).any(|w| {
            edges().any(|(&c, &d)| {
                segment_intersection(w[0], w[1], c, d) != SegmentIntersection::Disjoint
            })
        })
}

/// Whether `p` lies to the left of `line`, by the piece of it that is nearest. A point past either
/// end of the line does not.
fn is_left(line: &[Point], p: Point) -> bool {
    let distance = |i: usize| squared_distance_to_segment(p, line[i], line[i + 1]);
    let left = |i: usize| orient(line[i], line[i + 1], p) == Orientation::CounterClockwise;
    let Some(nearest) = (0..line.len() - 1).min_by_key(|&i| distance(i)) else {
        return false;
    };
    let ends = [line[0], line[line.len() - 1]];
    if ends
        .iter()
        .any(|&end| squared_distance_to_segment(p, end, end) == distance(nearest))
    {
        return false;
    }
    if nearest + 2 == line.len() || distance(nearest) != distance(nearest + 1) {
        return left(nearest);
    }
    // The nearest point is where two pieces meet.
    match orient(line[nearest], line[nearest + 1], line[nearest + 2]) {
        Orientation::CounterClockwise => left(nearest) && left(nearest + 1),
        _ => left(nearest) || left(nearest + 1),
    }
}

/// The land that a strip must be clear of.
pub(super) struct Taken {
    streets: Vec<(Street, Land)>,
    /// The land of the wall and of lines of water, in convex parts.
    barriers: Vec<Vec<Point>>,
    /// The water at points of the plane, which no lot of a strip surrounds.
    wells: Vec<Point>,
    /// The rings of the blocks of the grid and of the strips laid out.
    blocks: Vec<Vec<Point>>,
}

impl Taken {
    /// The land taken by the grid, with the wall `wall` and its gates, by the water of the town,
    /// whose lines are `water`, and by the streets `routes`, each given with its segments.
    /// Neither a street off the grid nor the wall may run through a block of it.
    pub(super) fn new<'a>(
        town: &Town,
        grid: &Grid<'_>,
        wall: Option<&PlacedWall<'_>>,
        water: &[WaterLine],
        routes: impl IntoIterator<Item = (&'a Route<'a>, Vec<Stretch>)>,
    ) -> Result<Self, Error> {
        let mut streets = on_grid(grid, wall);
        let routes = routes.into_iter();
        streets.extend(routes.map(|(route, segments)| off_grid(route, segments)));
        let blocks = town
            .blocks
            .iter()
            .map(|block| {
                let (west, south, east, north) = cell(grid, block)?;
                Ok(rectangle(west, south, east, north))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        for (n, street) in streets.iter().enumerate() {
            if !street.off_grid {
                continue;
            }
            let within = Land::new(&streets, n, |width| width - 2 * tolerance(width))?;
            if let Some(n) = blocks
                .iter()
                .position(|ring| within.takes(ring) || street.is_reached(ring))
            {
                return Err(fault(format!(
                    "the street `{}` runs through the block `{}`",
                    street.id, town.blocks[n].id
                )));
            }
        }
        let lands = (0..streets.len())
            .map(|n| Land::new(&streets, n, |width| width))
            .collect::<Result<Vec<_>, _>>()?;
        let mut barriers = Vec::new();
        if let Some(wall) = wall {
            barriers.extend(wall.band.iter().cloned());
            let through = |ring: &Vec<Point>| {
                let mut parts = barriers.iter();
                parts.any(|part| rings_overlap(part, ring))
            };
            if let Some(n) = blocks.iter().position(through) {
                return Err(fault(format!(
                    "the wall `{}` runs through the block `{}`",
                    wall.wall.id, town.blocks[n].id
                )));
            }
        }
        for river in water {
            barriers.extend(river.band.iter().cloned());
        }
        let wells = town.water.iter().filter_map(|water| match water.site {
            WaterSite::Point(at) => Some(at),
            _ => None,
        });
        Ok(Self {
            streets: streets.into_iter().zip(lands).collect(),
            barriers,
            wells: wells.collect(),
            blocks,
        })
    }

    /// Takes the land within `ring`.
    pub(super) fn take(&mut self, ring: Vec<Point>) {
        self.blocks.push(ring);
    }

    /// Whether the land within `ring`, on the street `way`, is clear. It reaches no further into any
    /// street than validation allows, and is out of every street but its own altogether.
    pub(super) fn is_clear(&self, way: &str, ring: &[Point]) -> bool {
        let in_street = |(street, land): &(Street, Land)| {
            (street.id != way && land.takes(ring)) || street.is_reached(ring)
        };
        !self.streets.iter().any(in_street) && self.is_free(ring)
    }

    /// Whether the land within `ring` is clear of the wall, of water and of the other blocks.
    pub(super) fn is_free(&self, ring: &[Point]) -> bool {
        !self.barriers.iter().any(|part| rings_overlap(part, ring))
            && !self
                .wells
                .iter()
                .any(|&well| locate(well, ring) == Location::Inside)
            && !self.blocks.iter().any(|block| rings_overlap(block, ring))
    }
}

/// The streets of the grid, each out to its gates.
fn on_grid(grid: &Grid<'_>, wall: Option<&PlacedWall<'_>>) -> Vec<Street> {
    let north = (0..grid.north_south.len()).map(|n| (true, n));
    let east = (0..grid.east_west.len()).map(|n| (false, n));
    north
        .chain(east)
        .map(|(runs_north, n)| {
            let (street, _) = grid.street(runs_north, n);
            let gate = |side: Face| {
                let mut gates = wall.into_iter().flat_map(|wall| &wall.gates);
                let gate = gates.find(|gate| gate.is_at(&street.id, side));
                gate.map(|gate| gate.at)
            };
            let (first, last) = if runs_north {
                (Face::South, Face::North)
            } else {
                (Face::West, Face::East)
            };
            let nodes = grid.nodes(runs_north, n).into_iter();
            let nodes = nodes.map(|(along, _, _)| grid.point(runs_north, n, along));
            let line: Vec<Point> = gate(first)
                .into_iter()
                .chain(nodes)
                .chain(gate(last))
                .collect();
            Street {
                id: street.id.clone(),
                off_grid: false,
                segments: line
                    .windows(2)
                    .map(|segment| Stretch {
                        line: segment.to_vec(),
                        width: street.width,
                    })
                    .collect(),
                stretches: vec![Stretch {
                    line: line.clone(),
                    width: street.width,
                }],
                line,
            }
        })
        .collect()
}

/// The street `route`, off the grid, with the segments `segments`.
fn off_grid(route: &Route<'_>, segments: Vec<Stretch>) -> Street {
    let stretches = route.stretches.iter().zip(&route.way.stretches);
    Street {
        id: route.way.id.clone(),
        off_grid: true,
        stretches: stretches
            .map(|(line, stretch)| Stretch {
                line: line.clone(),
                width: stretch.width,
            })
            .collect(),
        line: route.vertices.iter().map(|vertex| vertex.at).collect(),
        segments,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(points: &[(i32, i32)]) -> Vec<Point> {
        points.iter().map(|&(x, y)| Point::new(x, y)).collect()
    }

    /// A street through the points of its stretches, each given with its width.
    fn street(stretches: &[(&[(i32, i32)], u32)]) -> Street {
        let stretches: Vec<Stretch> = stretches
            .iter()
            .map(|&(line, width)| Stretch {
                line: points(line),
                width,
            })
            .collect();
        let mut line: Vec<Point> = stretches.iter().flat_map(|s| s.line.clone()).collect();
        line.dedup();
        Street {
            id: String::new(),
            off_grid: true,
            stretches,
            line,
            segments: Vec::new(),
        }
    }

    /// Whether the first of `streets` takes some of the land within `ring`.
    fn takes(streets: &[Street], ring: &[(i32, i32)]) -> bool {
        let ring = points(ring);
        check_ring(&ring).unwrap();
        Land::new(streets, 0, |width| width).unwrap().takes(&ring)
    }

    #[test]
    fn a_street_that_ends_at_a_slant_takes_nothing_past_the_one_it_ends_on() {
        // A street 80 dm wide ends at 30° on a lane 40 dm wide, and its corner is 35 dm past the
        // middle of the lane.
        let lane = || street(&[(&[(-500, 0), (0, 0), (500, 0)], 40)]);
        let opposite = &[(-100, 20), (100, 20), (100, 220), (-100, 220)];
        let beside = &[(100, -220), (300, -220), (300, -20), (100, -20)];
        for ends in [&[(0, 0), (866, -500)], &[(866, -500), (0, 0)]] {
            let streets = [street(&[(ends, 80)]), lane()];
            assert!(!takes(&streets, opposite));
            assert!(takes(&streets, beside));
        }
        // It goes on past the lane.
        let streets = [street(&[(&[(-866, 500), (0, 0), (866, -500)], 80)]), lane()];
        assert!(takes(&streets, opposite));
        // The lane is two streets that meet there.
        let streets = [
            street(&[(&[(0, 0), (866, -500)], 80)]),
            street(&[(&[(0, 0), (-500, 0)], 40)]),
            street(&[(&[(0, 0), (500, 0)], 40)]),
        ];
        assert!(!takes(&streets, opposite));
        assert!(takes(&streets, beside));
    }

    #[test]
    fn a_street_is_square_where_it_ends_on_no_other() {
        // A road 90 dm wide to a gate in the middle of a wall 10 dm wide, whose inner face is at
        // 995, and a lot with a corner of 60° against the wall.
        let road = [street(&[(&[(0, 0), (0, 1000)], 90)])];
        let lot = |x: i32| [(x, 995), (x + 100, 822), (x + 200, 995)];
        assert!(takes(&road, &lot(29)));
        assert!(takes(&road, &lot(44)));
        assert!(!takes(&road, &lot(45)));
        assert!(!takes(&road, &[(-45, 1000), (45, 1000), (0, 1100)]));
    }

    #[test]
    fn a_street_that_joins_another_at_both_ends_takes_nothing_past_it() {
        // It cuts off the corner of the other, and its own corner is 35 dm past that one's line.
        let bend = || street(&[(&[(0, 0), (250, 0), (500, 0), (500, 250), (500, 500)], 40)]);
        for ends in [&[(250, 0), (500, 250)], &[(500, 250), (250, 0)]] {
            let streets = [street(&[(ends, 100)]), bend()];
            assert!(!takes(
                &streets,
                &[(200, -220), (400, -220), (400, -20), (200, -20)]
            ));
            assert!(!takes(
                &streets,
                &[(520, 100), (720, 100), (720, 300), (520, 300)]
            ));
            assert!(takes(
                &streets,
                &[(300, 20), (360, 20), (360, 80), (300, 80)]
            ));
        }
    }

    #[test]
    fn a_street_takes_its_land_past_the_end_of_the_one_it_forks_from() {
        // The lot's corner is 24 dm from the middle of a street 80 dm wide.
        let streets = [
            street(&[(&[(0, 0), (1000, -176)], 80)]),
            street(&[(&[(-500, 0), (0, 0), (100, 0)], 20)]),
        ];
        assert!(takes(
            &streets,
            &[(110, 5), (260, 5), (260, 105), (110, 105)]
        ));
    }

    #[test]
    fn a_street_that_widens_near_its_end_takes_nothing_past_the_one_it_ends_on() {
        // It is 40 dm wide for 30 dm, and then 160.
        let narrow: &[(i32, i32)] = &[(0, 0), (0, -30)];
        let streets = [
            street(&[(narrow, 40), (&[(0, -30), (0, -500)], 160)]),
            street(&[(&[(-500, 0), (0, 0), (500, 0)], 60)]),
        ];
        assert!(!takes(
            &streets,
            &[(-100, 30), (100, 30), (100, 230), (-100, 230)]
        ));
        // Nor does its wide part reach back beside the narrow one.
        assert!(!takes(&streets, &[(20, -30), (80, -30), (80, 0), (20, 0)]));
        assert!(takes(&streets, &[(20, -31), (80, -31), (80, 0), (20, 0)]));
    }

    #[test]
    fn a_street_takes_the_outside_of_its_bends() {
        let bend = |width| {
            [street(&[
                (&[(0, 0), (500, 0)], width),
                (&[(500, 0), (500, 500)], 60),
            ])]
        };
        let outside = &[(525, -25), (600, -25), (600, 0), (525, 0)];
        assert!(takes(&bend(60), outside));
        // It is filled only as far as the edges of the narrower stretch.
        assert!(!takes(&bend(40), outside));
        let further = &[(530, -100), (600, -100), (600, 0), (530, 0)];
        assert!(!takes(&bend(60), further));
    }

    #[test]
    fn a_point_is_beside_the_nearest_piece_of_a_line() {
        let line = points(&[(0, 0), (100, 0), (100, 100)]);
        let left = |x, y| is_left(&line, Point::new(x, y));
        assert!(left(50, 20) && left(80, 20) && left(80, 90));
        assert!(!left(50, -20) && !left(120, 50) && !left(120, -20));
        assert!(!left(120, -10) && !left(110, -20));
        assert!(!left(-10, 20) && !left(80, 120));
        let line = points(&[(100, 100), (100, 0), (0, 0)]);
        let left = |x, y| is_left(&line, Point::new(x, y));
        assert!(left(120, -20) && left(110, -20) && left(50, -20));
        assert!(!left(80, 20));
    }
}
