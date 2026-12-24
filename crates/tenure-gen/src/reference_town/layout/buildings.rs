//! Where the buildings of a lot stand, and the way from the street to each of them.
//!
//! The buildings of a lot do not overlap, and there is a way at least 1 m wide over the lot from its
//! front to each of them that does not stand at the street.

use tenure_core::document::Id;
use tenure_core::geom::{
    Location, Point, centroid, check_ring, locate, ring_contains, rings_overlap, squared_distance,
    twice_area,
};

use super::super::{Building, Error, Spot};
use super::{fault, id, wrong_depth};
use crate::line::{Vector, are_near, between, checked, round_div};

/// The width of the way from the street to a building, in decimetres. A building no further than this
/// from the front of its lot stands at the street.
const WAY: u32 = 10;

/// The distance from the middle of a way to either edge of it, in decimetres. The middle is taken at whole
/// points, so a wall that is further from it than a decimetre less than this is clear of the way.
const HALF: u32 = WAY / 2;

/// How near to the front of a lot the middle of a way has to come, in decimetres, clear of the walls on
/// both sides. The part of a way that is this near has a whole point in it, whatever the angle of the front.
const AT_FRONT: u32 = 2;

/// The whole points that are [`HALF`] from the origin, in order round it. A way that turns round the corner
/// of a wall goes from one of those round the corner to the next.
const ROUND: [(i32, i32); 12] = [
    (5, 0),
    (4, 3),
    (3, 4),
    (0, 5),
    (-3, 4),
    (-4, 3),
    (-5, 0),
    (-4, -3),
    (-3, -4),
    (0, -5),
    (3, -4),
    (4, -3),
];

/// A building of a lot, placed.
#[derive(Clone)]
pub(super) struct Standing {
    /// The identifier of its structure.
    pub(super) structure: Id,
    /// Its footprint, counter-clockwise. It is empty if the building or its lot is left out.
    pub(super) footprint: Vec<Point>,
    /// The point that its entrance is opposite, if that is not the middle of the lot's front: the start
    /// of the way to it, or its own middle if it stands at the street.
    pub(super) door: Option<Point>,
    /// Whether it is left out because the lot has no room for it.
    pub(super) left_out: bool,
}

/// Why the buildings of a lot cannot stand where they are, each by its place among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Misfit {
    /// Some of the building is off the lot.
    OffLot(usize),
    /// The two buildings overlap.
    Overlap(usize, usize),
    /// There is no way from the street to the building.
    NoWay(usize),
}

/// The part of a lot that a building stands on, in decimetres.
pub(super) struct Extent {
    /// Where it starts and ends along the lot's width.
    pub(super) along: (u32, u32),
    /// How far back from the front of the lot its front and its rear are.
    pub(super) back: (u32, u32),
}

/// The identifier of the structure of the building in the place `n` among those of the lot `parcel`,
/// counting from 0.
pub(super) fn structure_id(parcel: &Id, n: usize) -> Result<Id, Error> {
    if n == 0 {
        id(&format!("{parcel}-building"))
    } else {
        id(&format!("{parcel}-building-{}", n + 1))
    }
}

/// Checks a building whose footprint is given as points, for the feature `of`: it gives no other size or
/// place, and its footprint is a simple shape.
pub(super) fn check_shape(of: &str, building: &Building) -> Result<(), Error> {
    let Some(corners) = &building.footprint else {
        return Ok(());
    };
    let has_place = building.along > 0 || building.back > 0;
    if has_place || building.width.is_some() || building.depth.is_some() {
        return Err(fault(format!(
            "{of} has a footprint given as points, and also a width, a depth or a distance"
        )));
    }
    let on_plane = |spot: &Spot| {
        let (x, y) = (i32::try_from(spot.along), i32::try_from(spot.back));
        let point = Point::new(x.ok()?, y.ok()?);
        point.is_within_limit().then_some(point)
    };
    let ring: Option<Vec<Point>> = corners.iter().map(on_plane).collect();
    if ring.is_none_or(|ring| wound(ring).is_none()) {
        return Err(fault(format!(
            "{of} has a footprint that is not a simple shape"
        )));
    }
    Ok(())
}

/// `ring` counter-clockwise, or `None` if it is not simple.
fn wound(mut ring: Vec<Point>) -> Option<Vec<Point>> {
    if twice_area(&ring) < 0 {
        ring.reverse();
    }
    check_ring(&ring).is_ok().then_some(ring)
}

/// The footprint of the building `structure` with the corners `corners`, each at the point that `point`
/// gives for it.
pub(super) fn cornered(
    structure: &Id,
    building: &Building,
    corners: &[Spot],
    point: impl Fn(Spot) -> Result<Point, Error>,
) -> Result<Vec<Point>, Error> {
    let of = format!("the building `{structure}`");
    check_shape(&of, building)?;
    let ring = corners.iter().map(|&corner| point(corner));
    wound(ring.collect::<Result<_, _>>()?)
        .ok_or_else(|| fault(format!("{of} has a footprint that is not a simple shape")))
}

/// The part of a lot `width` wide and `depth` deep that the building `structure` stands on.
pub(super) fn extent(
    structure: &Id,
    building: &Building,
    width: u32,
    depth: u32,
) -> Result<Extent, Error> {
    let room = depth.saturating_sub(building.back);
    let deep = building.depth.unwrap_or(room);
    let is_deep_enough = (1..=room).contains(&deep);
    if building.back == 0 && !is_deep_enough {
        return Err(wrong_depth(structure, depth));
    }
    let from = building.along;
    let to = building
        .width
        .map_or(Some(width), |width| from.checked_add(width));
    match to {
        Some(to) if from < to && to <= width && is_deep_enough => Ok(Extent {
            along: (from, to),
            back: (building.back, building.back + deep),
        }),
        _ => Err(fault(format!(
            "the building `{structure}` is not on its lot, which is {width} dm wide and {depth} dm \
             deep, or has no size"
        ))),
    }
}

/// Whether the buildings of a lot can be in the way of one another or stand where there is no way to them.
/// A lone one the width of its lot, at the street, cannot.
pub(super) fn need_ways(buildings: &[Building]) -> bool {
    match buildings {
        [] => false,
        [building] => !building.is_whole_width(),
        _ => true,
    }
}

/// Places the buildings `buildings` of the lot `parcel`, whose ring is `ring` and front `front`, on the
/// footprints that `footprint` gives them.
pub(super) fn stand(
    parcel: &Id,
    buildings: &[Building],
    ring: &[Point],
    front: &[Point],
    footprint: impl Fn(&Id, &Building) -> Result<Vec<Point>, Error>,
) -> Result<Vec<Standing>, Error> {
    let mut standing = Vec::with_capacity(buildings.len());
    for (n, building) in buildings.iter().enumerate() {
        let structure = structure_id(parcel, n)?;
        standing.push(Standing {
            footprint: footprint(&structure, building)?,
            structure,
            door: None,
            left_out: false,
        });
    }
    if !need_ways(buildings) {
        return Ok(standing);
    }
    let footprints: Vec<&[Point]> = standing.iter().map(|s| s.footprint.as_slice()).collect();
    let doors = ways(ring, front, &footprints).map_err(|misfit| {
        let name = |n: usize| &standing[n].structure;
        fault(match misfit {
            Misfit::OffLot(n) => format!("the building `{}` is not all on its lot", name(n)),
            Misfit::Overlap(a, b) => {
                format!("the buildings `{}` and `{}` overlap", name(a), name(b))
            }
            Misfit::NoWay(n) => format!(
                "there is no way {WAY} dm wide from the street to the building `{}`",
                name(n)
            ),
        })
    })?;
    for ((standing, building), door) in standing.iter_mut().zip(buildings).zip(doors) {
        standing.door = (!building.is_whole_width()).then_some(door);
    }
    Ok(standing)
}

/// A straight line between two points.
type Segment = (Point, Point);

/// The edges of `ring`, the last of which runs from its last point to its first.
fn edges(ring: &[Point]) -> impl Iterator<Item = Segment> + '_ {
    let after = ring.iter().copied().cycle().skip(1);
    ring.iter().copied().zip(after)
}

fn cross(u: Vector, v: Vector) -> i128 {
    u.0 * v.1 - u.1 * v.0
}

fn dot(u: Vector, v: Vector) -> i128 {
    u.0 * v.0 + u.1 * v.1
}

/// The nearest whole point to the place on the line from `a` to `b` that is nearest to `p`.
fn foot(p: Point, (a, b): Segment) -> Point {
    let way = between(a, b);
    let squared = dot(way, way).max(1);
    let along = dot(way, between(a, p)).clamp(0, squared);
    // It is between two points, so it is as near the origin as they are.
    let part = |from: i32, way: i128| from + round_div(way * along, squared) as i32;
    Point::new(part(a.x, way.0), part(a.y, way.1))
}

/// The nearest whole point to the place half the width of a way to the left of both of two lines, if
/// they went on without end. It is `None` if they are parallel or it is beyond the coordinate limit.
fn beside_both((a, b): Segment, (c, d): Segment) -> Option<Point> {
    /// The parts of a decimetre in which the distance to a line is held.
    const PARTS: i128 = 16;
    let (u, v) = (between(a, b), between(c, d));
    let over = PARTS * cross(u, v);
    if over == 0 {
        return None;
    }
    // The vector from `a` to the place has these cross products with the two lines.
    let half = PARTS * i128::from(HALF);
    let out = |way: Vector| (half * half * dot(way, way)).isqrt();
    let (first, second) = (out(u), out(v) + PARTS * cross(v, between(a, c)));
    let part = |from: i32, u: i128, v: i128| {
        let by = (first * v - second * u) * over.signum();
        i128::from(from) + round_div(by, over.abs())
    };
    checked(part(a.x, u.0, v.0), part(a.y, u.1, v.1))
}

/// The length of the line from `p` to `q`, in sixteenths of a decimetre.
fn distance(p: Point, q: Point) -> u64 {
    (256 * squared_distance(p, q)).isqrt()
}

/// The point of `lines` nearest to `p` that a way whose middle is at `p` can go straight on to, clear of
/// `walls`, after its distance.
fn reached(p: Point, lines: &[Segment], walls: &[Segment]) -> Option<(u64, Point)> {
    let on = |&line: &Segment| {
        let at = foot(p, line);
        // A way whose middle is half its width from a line is already there.
        let is_there = squared_distance(p, at) <= u64::from((HALF + 1) * (HALF + 1));
        let reach = if is_there { 0 } else { HALF - 1 };
        let mut walls = walls.iter();
        let is_clear = walls.all(|&wall| !are_near((p, at), wall, reach));
        is_clear.then(|| (distance(p, at), at))
    };
    lines.iter().filter_map(on).min()
}

/// The start of a way whose middle is at `p`, on one of the lines `fronts`, that it can go straight on to
/// clear of `walls`, after its distance: the nearest if there are several. The way is as wide there as
/// anywhere.
fn to_front(p: Point, fronts: &[Segment], walls: &[Segment]) -> Option<(u64, Point)> {
    let is_within = |p: Point, front: Segment, reach: u32| are_near((p, p), front, reach);
    let beside = HALF as i32 + 1;
    let ends = fronts.iter().flat_map(|&front| {
        // Near the front, a way can turn to go through an opening that is not opposite it.
        let is_near = is_within(p, front, HALF + 1);
        let rows = (-beside..=beside).filter(move |_| is_near);
        let around =
            rows.flat_map(move |y| (-beside..=beside).map(move |x| Point::new(p.x + x, p.y + y)));
        let around = around.filter(move |&q| is_within(q, front, AT_FRONT));
        let ends = std::iter::once(foot(p, front)).chain(around);
        ends.map(move |end| (end, foot(end, front)))
    });
    let is_clear = |end: Point| {
        let mut walls = walls.iter();
        walls.all(|&wall| !are_near((p, end), wall, HALF - 1))
    };
    ends.filter(|&(end, _)| is_clear(end))
        .map(|(end, start)| (distance(p, end) + distance(end, start), start))
        .min()
}

/// The length and the start of the shortest way from the lines `fronts` to each of the buildings
/// `footprints` that has none in `ways`, where there is one, over the lot with the ring `ring`.
///
/// The shortest way between walls runs straight from the corner of one to the corner of another, half its
/// width from each, and ends square to a wall or between two. Its middle is therefore looked for only at
/// points round the corners and between pairs of walls, so the size of the lot does not matter.
fn find_ways(
    ring: &[Point],
    fronts: &[Segment],
    footprints: &[&[Point]],
    ways: &mut [Option<(u64, Point)>],
) {
    let is_front = |&(a, b): &Segment| fronts.contains(&(a, b)) || fronts.contains(&(b, a));
    // The walls, each with the open ground on its left.
    let sides: Vec<Segment> = edges(ring).filter(|edge| !is_front(edge)).collect();
    let of_building = |n: usize| edges(footprints[n]).map(|(a, b)| (b, a));
    let all_but = |left_out: Option<usize>| -> Vec<Segment> {
        let others = (0..footprints.len()).filter(|&n| Some(n) != left_out);
        let sides = sides.iter().copied();
        sides.chain(others.flat_map(of_building)).collect()
    };
    let walls = all_but(None);
    let buildings: Vec<(Vec<Segment>, Vec<Segment>)> = (0..footprints.len())
        .map(|n| (of_building(n).collect(), all_but(Some(n))))
        .collect();
    let is_clear = |line: Segment| {
        let mut walls = walls.iter();
        walls.all(|&wall| !are_near(line, wall, HALF - 1))
    };

    let mut places: Vec<Point> = Vec::new();
    for (n, &(a, b)) in walls.iter().enumerate() {
        let round = [a, b].map(|p| ROUND.map(|(x, y)| Point::new(p.x + x, p.y + y)));
        places.extend(round.as_flattened());
        places.extend(
            walls[..n]
                .iter()
                .filter_map(|&wall| beside_both(wall, (a, b))),
        );
    }
    places.sort_unstable();
    places.dedup();
    places.retain(|&p| {
        let mut buildings = footprints.iter();
        p.is_within_limit()
            && is_clear((p, p))
            && locate(p, ring) != Location::Outside
            && buildings.all(|building| locate(p, building) == Location::Outside)
    });

    // The places whose shortest way is not known yet, each with the shortest found.
    let mut waiting: Vec<(Point, Option<(u64, Point)>)> = places
        .into_iter()
        .map(|p| (p, to_front(p, fronts, &walls)))
        .collect();
    loop {
        let known = waiting.iter().enumerate();
        let nearest = known.filter_map(|(k, &(_, way))| Some((way?, k))).min();
        let Some(((long, start), k)) = nearest else {
            break;
        };
        if ways.iter().all(|way| way.is_some_and(|way| way.0 <= long)) {
            break;
        }
        let (p, _) = waiting.swap_remove(k);
        for (way, (own, others)) in ways.iter_mut().zip(&buildings) {
            if let Some((further, _)) = reached(p, own, others) {
                let whole = (long + further, start);
                *way = Some(way.map_or(whole, |way| way.min(whole)));
            }
        }
        for (q, way) in &mut waiting {
            let whole = (long + distance(p, *q), start);
            if way.is_none_or(|way| whole < way) && is_clear((p, *q)) {
                *way = Some(whole);
            }
        }
    }
}

/// The point that the entrance of each of the buildings `footprints` is opposite: the start of the
/// shortest way to it over the lot with the ring `ring`, from the front `front`, or its own middle if it
/// stands at the front. The ring and the footprints are counter-clockwise.
pub(super) fn ways(
    ring: &[Point],
    front: &[Point],
    footprints: &[&[Point]],
) -> Result<Vec<Point>, Misfit> {
    for (n, footprint) in footprints.iter().enumerate() {
        if !ring_contains(ring, footprint) {
            return Err(Misfit::OffLot(n));
        }
        let mut earlier = footprints[..n].iter();
        if let Some(other) = earlier.position(|other| rings_overlap(other, footprint)) {
            return Err(Misfit::Overlap(other, n));
        }
    }
    let fronts: Vec<Segment> = front.windows(2).map(|w| (w[0], w[1])).collect();
    let is_at_front = |footprint: &[Point]| {
        let mut walls = edges(footprint);
        walls.any(|wall| fronts.iter().any(|&front| are_near(wall, front, WAY)))
    };
    let mut ways: Vec<Option<(u64, Point)>> = footprints
        .iter()
        .map(|footprint| {
            let middle = centroid(footprint).filter(|_| is_at_front(footprint))?;
            Some((0, middle.round()))
        })
        .collect();
    if ways.contains(&None) {
        find_ways(ring, &fronts, footprints, &mut ways);
    }
    let ways = ways.into_iter().enumerate();
    ways.map(|(n, way)| way.map(|(_, start)| start).ok_or(Misfit::NoWay(n)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(points: &[(i32, i32)]) -> Vec<Point> {
        points.iter().map(|&(x, y)| Point::new(x, y)).collect()
    }

    /// The ways to a house at the front of a lot 100 dm wide and 300 deep, `gap` from its western side,
    /// and to a cottage behind it.
    fn past_house(gap: i32) -> Result<Vec<Point>, Misfit> {
        let ring = points(&[(0, 0), (100, 0), (100, 300), (0, 300)]);
        let house = points(&[(gap, 0), (100, 0), (100, 90), (gap, 90)]);
        let cottage = points(&[(30, 200), (100, 200), (100, 260), (30, 260)]);
        ways(&ring, &ring[..2], &[&house, &cottage])
    }

    #[test]
    fn a_way_is_a_metre_wide() {
        let doors = past_house(10).unwrap();
        assert_eq!(doors[0], Point::new(55, 45));
        assert_eq!(doors[1], Point::new(5, 0));
        for gap in [0, 5, 9] {
            assert_eq!(past_house(gap), Err(Misfit::NoWay(1)));
        }
    }

    #[test]
    fn a_way_is_as_wide_at_the_street() {
        // An alley that is wide enough only further back, beside a house with a slanted side.
        let ring = points(&[(0, 0), (100, 0), (100, 300), (0, 300)]);
        let cottage = points(&[(30, 200), (100, 200), (100, 260), (30, 260)]);
        let past = |mouth: i32| {
            let house = points(&[(mouth, 0), (100, 0), (100, 94)]);
            ways(&ring, &ring[..2], &[&house, &cottage])
        };
        assert_eq!(past(6), Err(Misfit::NoWay(1)));
        // The middle of the way is within a decimetre of the middle of the opening.
        let start = past(10).unwrap()[1];
        assert!(start.y == 0 && (4..=6).contains(&start.x), "{start:?}");
    }

    #[test]
    fn a_way_as_wide_is_found_at_any_slant() {
        // An alley about 16 dm wide along the side of a lot, at each of many angles to the axes.
        for (x, y) in (-40..=40)
            .step_by(7)
            .map(|n| (400 - 3 * i32::abs(n), 10 * n))
        {
            // Along the front, and square to it, both about 400 long.
            let at = |along: i32, back: i32| {
                let part = |a: i32, b: i32| (a * along + b * back) / 400;
                Point::new(part(x, -y), part(y, x))
            };
            let shape = |from: (i32, i32), to: (i32, i32)| {
                vec![
                    at(from.0, from.1),
                    at(to.0, from.1),
                    at(to.0, to.1),
                    at(from.0, to.1),
                ]
            };
            let ring = shape((0, 0), (200, 400));
            // Its corners are rounded, so it stands a little inside the lot.
            let house = shape((16, 3), (197, 120));
            let shed = shape((60, 200), (160, 300));
            let doors = ways(&ring, &ring[..2], &[&house, &shed]);
            assert!(doors.is_ok(), "{x}, {y}: {doors:?}");
        }
    }

    #[test]
    fn a_way_leads_between_walls_at_any_angle() {
        let ring = points(&[(0, 0), (100, 0), (100, 300), (0, 300)]);
        let house = points(&[(10, 0), (100, 0), (100, 90), (10, 90)]);
        // Behind the house are a wall with a gap at its other end, and a building from side to side.
        let wall = |gap: i32| points(&[(0, 100), (100 - gap, 110), (100 - gap, 120), (0, 120)]);
        let hall = points(&[(0, 200), (100, 230), (100, 290), (0, 290)]);
        let doors = ways(&ring, &ring[..2], &[&house, &wall(10), &hall]).unwrap();
        assert_eq!(doors[1..], [Point::new(5, 0); 2]);
        let shut = ways(&ring, &ring[..2], &[&house, &wall(8), &hall]);
        assert_eq!(shut, Err(Misfit::NoWay(2)));
    }

    #[test]
    fn the_size_of_a_lot_does_not_matter() {
        let far = 10_000_000;
        let ring = points(&[(0, 0), (far, 0), (far, far), (0, far)]);
        let cottage = points(&[(300, far - 200), (400, far - 200), (400, far), (300, far)]);
        let past_house = |gap: i32| {
            let house = points(&[(gap, 0), (far, 0), (far, 90), (gap, 90)]);
            ways(&ring, &ring[..2], &[&house, &cottage])
        };
        // So far away, ways that start anywhere in the alley are as short as one another.
        let start = past_house(16).unwrap()[1];
        assert!((5..=11).contains(&start.x) && start.y == 0, "{start:?}");
        assert_eq!(past_house(9), Err(Misfit::NoWay(1)));
    }

    #[test]
    fn buildings_overlap_or_leave_the_lot() {
        let ring = points(&[(0, 0), (100, 0), (100, 300), (0, 300)]);
        let a = points(&[(0, 0), (60, 0), (60, 90), (0, 90)]);
        let ways_to = |b: &[(i32, i32)]| ways(&ring, &ring[..2], &[&a, &points(b)]);
        // Two that share a wall do not overlap.
        assert!(ways_to(&[(60, 0), (100, 0), (100, 90), (60, 90)]).is_ok());
        let over = ways_to(&[(59, 0), (100, 0), (100, 90), (59, 90)]);
        assert_eq!(over, Err(Misfit::Overlap(0, 1)));
        let off = ways_to(&[(70, 200), (101, 200), (101, 290), (70, 290)]);
        assert_eq!(off, Err(Misfit::OffLot(1)));
    }
}
