//! A lot of a block: its frontage, and where a building stands on it. Both are worked out from its
//! ring and the streets alone.

use std::cmp::Reverse;

use tenure_core::geom::{
    Location, Orientation, Point, Rect, centroid, locate, orient, ring_contains, squared_distance,
    squared_distance_to_segment, twice_area,
};
use tenure_core::layers::position::{Side, Span};
use tenure_core::query::{line_length, nearest_offset};
use tenure_core::validate::plausibility::{frontage_gap, side_of_street};
use tenure_core::validate::topology::span_fault;

use super::Street;
use super::partition::{Partition, foot, joined, on_edge, straightened, stretch};
use super::rows::{CORNER, PASSAGE};
use super::shape::{cross, dot, edges, left, length, moved, shoot, unit};
use crate::line::{Line, Vector, between, checked};
use crate::strip::{LEAST_SIZE, LONGEST_STEP, check_quad, least_width, nearest_step};

/// The least length of a span of frontage along a street that a lot lies beside, in decimetres. A
/// shorter one would be only the corner of another street.
const LEAST_SPAN: u32 = 10;

/// The length of the span of frontage of a lot at the end of a street, in decimetres.
const END_SPAN: u32 = 8;

/// The depth of the building that a lot must have room for, if not less, in decimetres.
const LEAST_BUILDING: u32 = 60;

/// How many of the edges behind a passage are tried as places for a building, the nearest first.
const NEAREST: usize = 8;

/// How far along the front from its end a building can start, in decimetres, where the lot's own
/// side does not let it fill the corner.
const INSETS: [u32; 3] = [30, 60, 90];

/// How far along the front from its end a building can start, in decimetres, where there is no room
/// for one nearer, as at a corner of a block under about 20°.
const FAR_INSETS: [u32; 3] = [150, 250, 400];

/// How far inside its lot a point on it stands, where there is room, in decimetres.
const INSIDE: u32 = 10;

/// The distance between the places that are tried for a point that has to be moved, on each axis, in
/// decimetres.
const POINT_STEP: usize = 2;

/// A stretch of a street that a lot faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frontage {
    /// The street, by its place among those of the block.
    pub street: usize,
    /// The side of the street that the lot is on.
    pub side: Side,
    /// Where the stretch starts along the street's line, in decimetres.
    pub from: u32,
    /// Where it ends.
    pub to: u32,
}

/// A place in a street's line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entrance {
    /// The street, by its place among those of the block.
    pub street: usize,
    /// The side of the street that the building is on, or the centre if it is on neither.
    pub side: Side,
    /// The distance along the street's line, in decimetres.
    pub offset: u32,
}

/// A lot: a piece of a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lot {
    /// Its ring, counter-clockwise.
    pub ring: Vec<Point>,
    /// Its frontage: at most one stretch of each street. Every lot of a block that is cut has some, if
    /// the block has. The open ground in the middle of a block has that of the passage to it.
    pub frontage: Vec<Frontage>,
    /// The place of its kind in the mix that it was cut from, or its own in the list, or `None` for open
    /// ground, and for a lot that was cut from neither.
    pub kind: Option<usize>,
    /// The stretch of its edge at which its building stands, with the lot on the left. It is empty if
    /// the lot is on no street.
    pub(super) front: Vec<Point>,
}

/// The span of `line` between two offsets on the side `side`.
fn span(side: Side, (from, to): (u32, u32)) -> Span<()> {
    Span {
        along: (),
        side,
        from,
        to,
    }
}

/// The frontage of the lot with the ring `ring` on `streets`, as validation takes it to be right: the
/// longest stretch of each street that it lies beside. A lot opposite the point where one street gives
/// way to the next has a stretch of each.
pub(super) fn frontage(ring: &[Point], streets: &[Street]) -> Vec<Frontage> {
    let Some(inside) = centroid(ring).map(|c| c.round()) else {
        return Vec::new();
    };
    let fronting = |n: usize, (from, to): (u32, u32)| {
        let street = &streets[n];
        let (_, side) = nearest_offset(&street.line, inside)?;
        let is_right = from < to
            && u64::from(to) <= line_length(&street.line)
            && span_fault(
                &street.line,
                street.width,
                &span(side, (from, to)),
                ring,
                inside,
            )
            .is_none()
            && frontage_gap(&street.line, street.width, (from, to), ring).is_none();
        is_right.then_some(Frontage {
            street: n,
            side,
            from,
            to,
        })
    };
    let near = move || (0..streets.len()).filter(move |&n| streets[n].is_near(ring));
    let beside: Vec<Frontage> = near()
        .filter_map(|n| {
            let mut stretches = streets[n].opposite(ring);
            let from = stretches.iter().map(|&(from, _)| from).min()?;
            let to = stretches.iter().map(|&(_, to)| to).max()?;
            stretches.extend(joined(stretches.clone(), LEAST_SPAN));
            stretches.push((from, to));
            stretches.retain(|&(from, to)| to - from >= LEAST_SPAN);
            stretches.sort_unstable_by_key(|&(from, to)| (Reverse(to - from), from));
            stretches.dedup();
            // Rounding can put an end just out of reach.
            stretches.into_iter().find_map(|(from, to)| {
                fronting(n, (from, to)).or_else(|| fronting(n, (from + 2, to - 2)))
            })
        })
        .collect();
    if !beside.is_empty() {
        return beside;
    }
    // Only a lot across the end of a street can be on no more of it than this.
    near()
        .filter_map(|n| {
            let whole = u32::try_from(line_length(&streets[n].line)).ok()?;
            let at_end = [
                (whole.saturating_sub(END_SPAN), whole),
                (0, END_SPAN.min(whole)),
            ];
            at_end.into_iter().find_map(|stretch| fronting(n, stretch))
        })
        .collect()
}

/// The greatest whole number that divides both parts of `v`.
fn divisor(v: Vector) -> i128 {
    let (mut a, mut b) = (v.0.abs(), v.1.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The nearest whole point to `p` that is on the land of `ring`, within 2 dm on each axis.
fn settled(ring: &[Point], p: Point) -> Option<Point> {
    (-2..=2)
        .flat_map(|dx| (-2..=2).map(move |dy| (dx, dy)))
        .filter_map(|(dx, dy)| checked(i128::from(p.x) + dx, i128::from(p.y) + dy))
        .filter(|&q| locate(q, ring) != Location::Outside)
        .min_by_key(|&q| (squared_distance(p, q), q))
}

/// A line that the side of a building can follow back from the street.
struct Back {
    front: Point,
    /// The step between the points on it that a building can have a corner at, or the whole of the
    /// line if it has no such points.
    step: Vector,
    /// The number of steps.
    count: i128,
}

impl Back {
    /// The side of the lot with the ring `ring` that runs back from the corner `front`, onwards round
    /// the ring or back round it, as far as it is straight.
    fn side(ring: &[Point], front: Point, onwards: bool) -> Option<Self> {
        let n = ring.len();
        let start = ring.iter().position(|&p| p == front)?;
        let after = |k: usize| ring[(start + if onwards { k } else { n - k }) % n];
        let mut end = after(1);
        for k in 2..n {
            let next = after(k);
            let is_straight = orient(front, end, next) == Orientation::Collinear
                && dot(between(front, end), between(end, next)) > 0;
            if !is_straight {
                break;
            }
            end = next;
        }
        let way = between(front, end);
        let count = divisor(way).max(1);
        let step = (way.0 / count, way.1 / count);
        let longest = i128::from(LONGEST_STEP);
        Some(if dot(step, step) <= longest * longest {
            Self { front, step, count }
        } else {
            Self {
                front,
                step: way,
                count: 1,
            }
        })
    }

    /// Whether the line has points at whole steps, at which neighbours can both have corners.
    fn has_steps(&self) -> bool {
        let longest = i128::from(LONGEST_STEP);
        dot(self.step, self.step) <= longest * longest
    }

    /// The corners on this line of a building `depth` deep that stands `set_back` decimetres back from
    /// the street, and `back` steps more, or metres where there are none, on the land of `ring`. It is
    /// `None` if the line is too short for the least building.
    fn corners(
        &self,
        ring: &[Point],
        set_back: u32,
        back: u32,
        depth: u32,
    ) -> Option<(Point, Point)> {
        if self.has_steps() {
            let squared = u128::try_from(dot(self.step, self.step)).ok()?;
            // The number of whole steps nearest to a distance.
            let steps_in = |distance: u32| {
                let doubled = (4 * u128::from(distance) * u128::from(distance) / squared).isqrt();
                i128::try_from(doubled.div_ceil(2)).ok()
            };
            let steps = steps_in(depth)?.max(1);
            // The fewest steps that are as long as the least building is deep.
            let least = u128::from(LEAST_SIZE * LEAST_SIZE).div_ceil(squared);
            let root = least.isqrt();
            let least = i128::try_from(root + u128::from(root * root < least)).ok()?;
            let steps = steps.max(least);
            let back = steps_in(set_back)? + i128::from(back);
            let last = (back + steps).min(self.count);
            let at = |steps: i128| {
                checked(
                    i128::from(self.front.x) + self.step.0 * steps,
                    i128::from(self.front.y) + self.step.1 * steps,
                )
            };
            return if back + least <= last {
                Some((at(back)?, at(last)?))
            } else {
                None
            };
        }
        let (along, whole) = (unit(self.step), length(self.step));
        let at = |by: u32| settled(ring, moved(self.front, along, i128::from(by.min(whole)))?);
        let back = set_back.saturating_add(10 * back);
        if back.saturating_add(LEAST_SIZE) > whole {
            return None;
        }
        Some((at(back)?, at(back.saturating_add(depth))?))
    }
}

/// The part of a lot that a building stands on.
#[derive(Clone, Copy)]
struct Part {
    /// Where it starts and ends along the lot's front, in decimetres.
    along: (u32, u32),
    /// How far back from the front it starts, in decimetres.
    back: u32,
    /// Whether a side at an end of the front runs back about square to it where no side of the lot starts
    /// there, as at the ends of a line across open ground.
    has_square_ends: bool,
}

impl Part {
    /// The part of a lot that is as wide as its front `front`, at the street.
    fn whole(front: &[Point]) -> Option<Self> {
        Some(Self {
            along: (0, Line::new(front)?.length()),
            back: 0,
            has_square_ends: false,
        })
    }
}

/// The footprint, counter-clockwise from its front, of a building no more than `depth` deep on the
/// lot with the ring `ring` and the front `front`. It has four corners and is as wide as the lot
/// where the lot lets it be. Its sides run along the lot's, so that those of neighbours are on one
/// line whatever their depths, unless a side is at too sharp an angle to the front. It stands at the
/// front, or a little back from one that bends inwards.
pub(super) fn footprint(ring: &[Point], front: &[Point], depth: u32) -> Option<Vec<Point>> {
    footprint_where(ring, front, Part::whole(front)?, depth, |_| true)
}

/// The first footprint that [`footprint`] tries of those that `is_right` accepts, but of a building on
/// the part `part` of the lot. A side of it that is not at an end of the front runs back about square to
/// the front.
fn footprint_where(
    ring: &[Point],
    front: &[Point],
    part: Part,
    depth: u32,
    is_right: impl Fn(&[Point]) -> bool,
) -> Option<Vec<Point>> {
    [INSETS, FAR_INSETS]
        .into_iter()
        .find_map(|insets| footprint_within(ring, front, part, depth, insets, &is_right))
}

/// The footprint that [`footprint_where`] gives, of a building whose sides are at the ends of the part
/// `part` or start at one of the distances `insets` from them.
fn footprint_within(
    ring: &[Point],
    front: &[Point],
    part: Part,
    depth: u32,
    insets: [u32; 3],
    is_right: impl Fn(&[Point]) -> bool,
) -> Option<Vec<Point>> {
    let line = Line::new(front)?;
    let (first, last) = (*front.first()?, *front.last()?);
    let (from, to) = part.along;
    let narrowest = if part.along == (0, line.length()) {
        LEAST_SIZE
    } else {
        least_width(to.saturating_sub(from))
    };
    // The line that runs back from the place `at` decimetres along the front.
    let square = |at: u32| {
        let (x, y) = line.heading(at);
        let (x, y) = nearest_step((-y, x), LONGEST_STEP);
        Some(Back {
            front: settled(ring, line.beside(at, Side::Centre, 0)?)?,
            step: (i128::from(x), i128::from(y)),
            count: i128::from(depth) + i128::from(part.back) + 10,
        })
    };
    let inset = |from_start: bool| {
        let square = &square;
        insets.into_iter().filter_map(move |inset| {
            let at = if from_start {
                from + inset
            } else {
                to.checked_sub(inset)?
            };
            square(at)
        })
    };
    let at_end = |corner: Point, onwards: bool, at: u32| {
        let side = Back::side(ring, corner, onwards);
        side.or_else(|| square(at).filter(|_| part.has_square_ends))
    };
    let start = if from == 0 {
        at_end(first, false, from)
    } else {
        square(from)
    };
    let end = if to == line.length() {
        at_end(last, true, to)
    } else {
        square(to)
    };
    let starts: Vec<Back> = start.into_iter().chain(inset(true)).collect();
    let ends: Vec<Back> = end.into_iter().chain(inset(false)).collect();
    let least = [LEAST_BUILDING, LEAST_BUILDING * 3 / 4, LEAST_SIZE];
    let quarters = [4, 3, 2, 1].map(|quarters| depth / 4 * quarters + depth % 4);
    let mut depths = [&quarters[..], &least].concat();
    depths.retain(|&d| (LEAST_SIZE..=depth).contains(&d));
    depths.sort_unstable_by_key(|&d| Reverse(d));
    depths.dedup();
    let mut pairs: Vec<(usize, usize)> = (0..starts.len())
        .flat_map(|i| (0..ends.len()).map(move |j| (i, j)))
        .collect();
    pairs.sort_by_key(|&(i, j)| (i + j, i));
    for depth in depths {
        for &(i, j) in &pairs {
            for back in 0..=2 {
                let corners = |side: &Back| side.corners(ring, part.back, back, depth);
                let sides = corners(&starts[i]).zip(corners(&ends[j]));
                let Some(((a, d), (b, c))) = sides else {
                    continue;
                };
                let quad = vec![a, b, c, d];
                if check_quad(&quad, narrowest).is_ok()
                    && ring_contains(ring, &quad)
                    && is_right(&quad)
                {
                    return Some(quad);
                }
            }
        }
    }
    None
}

/// The path across the lot with the ring `ring`, `depth` back from its front `front`, from the side at
/// the end of the front to the side at its start. Both of its ends are at whole steps along sides that
/// the lot shares. It is `None` if a side has no whole steps, or runs less than two past the path.
pub(super) fn line_across(ring: &[Point], front: &[Point], depth: u32) -> Option<Vec<Point>> {
    let across = |corner: Point, onwards: bool| {
        let side = Back::side(ring, corner, onwards).filter(Back::has_steps)?;
        let (_, at) = side.corners(ring, 0, 0, depth)?;
        let past = (side.count - 2) * side.step.0.abs().max(side.step.1.abs());
        let reached = between(corner, at);
        (reached.0.abs().max(reached.1.abs()) <= past).then_some(at)
    };
    Some(vec![
        across(*front.last()?, true)?,
        across(*front.first()?, false)?,
    ])
}

/// Whether the lot with the ring `ring` and the front `front` is ground that is reached by a passage: a
/// front as narrow as one, and behind it a side that turns out, by more than about 15°, until it is as
/// far to the side as the passage is wide. A lot whose sides run straight back is not, however wide it
/// is behind.
fn has_passage(ring: &[Point], front: &[Point]) -> bool {
    // The mouth is wider than the passage where its side has moved to a corner, and by rounding.
    let is_narrow = Line::new(front).is_some_and(|front| front.length() <= PASSAGE + CORNER + 1);
    let turns_out = |end: Option<&Point>, onwards: bool| {
        // The side from the end of the front, as offsets from there.
        let Some(start) = ring.iter().position(|p| Some(p) == end) else {
            return false;
        };
        let n = ring.len();
        let side: Vec<Vector> = (1..n)
            .map(|k| ring[(start + if onwards { k } else { n - k }) % n])
            .take_while(|p| !front.contains(p))
            .map(|p| between(ring[start], p))
            .collect();
        for (k, &way) in side.iter().enumerate() {
            let long = length(way);
            // How far the side goes on from here to `to`, and how far outwards, both times `long`.
            let on = |to: Vector| {
                let step = (to.0 - way.0, to.1 - way.1);
                let turn = cross(step, way);
                (dot(way, step), if onwards { turn } else { -turn })
            };
            for &to in &side[k + 1..] {
                let (ahead, out) = on(to);
                let is_far = out >= i128::from(PASSAGE) * i128::from(long);
                if long >= LEAST_SIZE && is_far && 4 * out > ahead {
                    return true;
                }
                // The side ends where it turns in.
                if long >= LEAST_SIZE && out < 0 && -out > ahead {
                    break;
                }
            }
        }
        false
    };
    is_narrow && (turns_out(front.last(), true) || turns_out(front.first(), false))
}

/// Whether the buildings `buildings` on the ground within `ring` shut off more than a tenth of it from its
/// front `front`: the ground that is no part of them, and that no way as wide as a passage leads to
/// between them and the edge of the ground. Those with less than that between them shut ground off
/// together.
///
/// It is about the ground between the buildings and the edge. A yard inside a ring of buildings, or an
/// alley between two of them, with no way into it as wide as a passage counts as theirs, not as shut off.
fn shuts_off(ring: &[Point], front: &[Point], buildings: &[&[Point]]) -> bool {
    let mut groups: Vec<Vec<Point>> = Vec::new();
    for building in buildings {
        let mut group = building.to_vec();
        let mut apart = Vec::new();
        for other in groups {
            if let Some(joined) = joined_walls(&group, &other) {
                group = joined;
            } else {
                apart.push(other);
            }
        }
        apart.push(group);
        groups = apart;
    }
    let mut groups: Vec<Vec<Point>> = groups.into_iter().map(with_yards).collect();
    // Buildings in the yard of others are part of what is theirs.
    let is_in_yard = |group: &[Point], others: &[Vec<Point>]| {
        let mut others = others.iter();
        others.any(|other| locate(group[0], other) == Location::Inside)
    };
    let all = groups.clone();
    groups.retain(|group| !is_in_yard(group, &all));
    let whole = twice_area(ring);
    let area = |rings: &[Vec<Point>]| rings.iter().map(|ring| twice_area(ring)).sum::<i128>();
    let open: Vec<Vec<Vec<Point>>> = groups
        .iter()
        .map(|group| open_beside(ring, front, group))
        .collect();
    if open.iter().any(Vec::is_empty) {
        return true;
    }
    // The ground that a group behind another shuts off is part of what the other does.
    let is_behind = |n: usize| {
        let is_in = |open: &Vec<Vec<Point>>| {
            let mut open = open.iter();
            open.any(|open| locate(groups[n][0], open) != Location::Outside)
        };
        open.iter()
            .enumerate()
            .any(|(m, open)| m != n && !is_in(open))
    };
    let (behind, first): (Vec<usize>, Vec<usize>) = (0..groups.len()).partition(|&n| is_behind(n));
    let shut: i128 = first
        .iter()
        .map(|&n| (whole - twice_area(&groups[n]) - area(&open[n])).max(0))
        .sum();
    // The ground under the buildings behind is not shut off.
    let built: i128 = behind.iter().map(|&n| twice_area(&groups[n])).sum();
    10 * (shut - built) > whole
}

/// The walls `a` and `b` of buildings that do not overlap as one ring, joined by a line there and back
/// where they are nearest. It is `None` if a passage fits between them.
fn joined_walls(a: &[Point], b: &[Point]) -> Option<Vec<Point>> {
    // Two rings that do not cross are nearest at a corner of one of them.
    let to_b = a.iter().enumerate().filter_map(|(k, &p)| {
        let (away, (wall, _), at) = on_walls(b, p)?;
        Some((away, (k, p), (wall, at)))
    });
    let to_a = b.iter().enumerate().filter_map(|(k, &p)| {
        let (away, (wall, _), at) = on_walls(a, p)?;
        Some((away, (wall, at), (k, p)))
    });
    let (away, from, to) = to_b.chain(to_a).min()?;
    if away >= u64::from(PASSAGE * PASSAGE) {
        return None;
    }
    let mut around = Vec::with_capacity(a.len() + b.len() + 4);
    for (ring, (wall, at)) in [(a, from), (b, to)] {
        around.push(at);
        around.extend((1..=ring.len()).map(|k| ring[(wall + k) % ring.len()]));
        around.push(at);
    }
    Some(without_repeats(around))
}

/// The walls `walls` of buildings that stand together, round their yards and alleys as well: the ground
/// between them that no way as wide as a passage leads into.
fn with_yards(mut walls: Vec<Point>) -> Vec<Point> {
    loop {
        let n = walls.len();
        let pairs = (0..n).flat_map(|k| (0..n).map(move |wall| (k, wall)));
        // A corner is on the walls that meet there.
        let pairs = pairs.filter(|&(k, wall)| wall != k && (wall + 1) % n != k);
        let parts = pairs.filter_map(|(k, wall)| {
            let (p, c, d) = (walls[k], walls[wall], walls[(wall + 1) % n]);
            let at = on_edge(c, d, foot(c, d, p), length(between(c, d)));
            if squared_distance(p, at) >= u64::from(PASSAGE * PASSAGE) {
                return None;
            }
            // A line from the corner to the wall parts the ring in two. If it is across the mouth of a
            // yard, one part goes round the yard, clockwise, and the other round all the rest.
            let on = (wall + n - k) % n + 1;
            let part = |from: usize, count: usize| {
                let corners = (from..from + count).map(|i| walls[i % n]);
                without_repeats(std::iter::once(at).chain(corners).collect())
            };
            Some([part(k, on), part(wall + 1, n + 1 - on)])
        });
        let largest = parts.flatten().max_by_key(|part| twice_area(part));
        match largest {
            Some(part) if twice_area(&part) > twice_area(&walls) => walls = part,
            _ => return walls,
        }
    }
}

/// The ring `ring` without the points that are the same as the one before.
fn without_repeats(mut ring: Vec<Point>) -> Vec<Point> {
    ring.dedup();
    if ring.len() > 1 && ring.first() == ring.last() {
        ring.pop();
    }
    ring
}

/// The parts of the ground within `ring` that a way as wide as a passage leads to from its front `front`,
/// between its edge and the walls `walls` of buildings that stand together. There are none if they shut
/// the front off.
fn open_beside(ring: &[Point], front: &[Point], walls: &[Point]) -> Vec<Vec<Point>> {
    // The edge of the ground, in stretches that are near the walls and stretches that are not.
    let mut stretches: Vec<(Point, Point, bool)> = Vec::new();
    for (a, b) in edges(ring) {
        let long = length(between(a, b));
        let at = |k: u32| on_edge(a, b, k, long);
        // Two lines that do not cross are nearest at an end of one of them.
        let near = edges(walls).filter_map(|(c, d)| {
            stretch(long, &[0, long, foot(a, b, c), foot(a, b, d)], |k| {
                squared_distance_to_segment(at(k), c, d).is_within(PASSAGE - 1)
            })
        });
        let mut parts = Vec::new();
        let mut done = 0;
        for (from, to) in joined(near.collect(), 1) {
            parts.extend([(done, from, false), (from, to, true)]);
            done = to;
        }
        parts.push((done, long, false));
        let parts = parts.into_iter().filter(|&(from, to, _)| from < to);
        stretches.extend(parts.map(|(from, to, is_near)| (at(from), at(to), is_near)));
    }
    let Some(start) = stretches.iter().position(|&(_, _, is_near)| is_near) else {
        return vec![ring.to_vec()];
    };
    stretches.rotate_left(start);
    // Each run of the edge that is not near the walls has ground of its own, between the edge and the
    // walls. That of the front is open.
    let runs = stretches.split(|&(_, _, is_near)| is_near);
    runs.filter(|run| !run.is_empty())
        .filter_map(|run| {
            let mut around = vec![run[0].0];
            around.extend(run.iter().map(|&(_, to, _)| to));
            if !front.iter().any(|p| around.contains(p)) {
                return None;
            }
            close(&mut around, walls);
            (twice_area(&around) > 0).then_some(around)
        })
        .collect()
}

/// Whether `p` is outside the ring `walls` as seen from its corner `at`, between the walls that meet there.
/// Where buildings are joined, the walls come to one point more than once, each time with ground of its own
/// outside them, or none.
fn is_outside_corner(walls: &[Point], at: usize, p: Point) -> bool {
    let n = walls.len();
    let to = |p| between(walls[at], p);
    let (before, after, way) = (to(walls[(at + n - 1) % n]), to(walls[(at + 1) % n]), to(p));
    // The ground outside is to the left of the wall before and to the right of the one after, as seen
    // from the corner.
    let (left, right) = (cross(before, way) >= 0, cross(way, after) >= 0);
    match cross(before, after).signum() {
        1 => left && right,
        -1 => left || right,
        // The walls are in line, or run back along each other with no ground between.
        _ => dot(before, after) < 0 && left,
    }
}

/// The place on the walls `walls` that is nearest to `p`, after its squared distance: the wall, the
/// distance along it, and the point there.
fn on_walls(walls: &[Point], p: Point) -> Option<(u64, (usize, u32), Point)> {
    let places = edges(walls).enumerate().map(|(wall, (c, d))| {
        let (long, along) = (length(between(c, d)), foot(c, d, p));
        let at = on_edge(c, d, along, long);
        let (wall, along) = if along == long {
            ((wall + 1) % walls.len(), 0)
        } else {
            (wall, along)
        };
        let is_behind = along == 0 && !is_outside_corner(walls, wall, p);
        (squared_distance(p, at), is_behind, (wall, along), at)
    });
    let nearest = places.min();
    nearest.map(|(away, _, place, at)| (away, place, at))
}

/// Closes `around`, a part of the edge of the ground that the buildings with the walls `walls` stand on,
/// along those walls: from the place on them nearest to the end of the part, clockwise round them, to the
/// one nearest to its start. That makes a ring of the ground between the two.
fn close(around: &mut Vec<Point>, walls: &[Point]) {
    let ends = around.last().zip(around.first());
    let ends = ends.and_then(|(&last, &first)| on_walls(walls, last).zip(on_walls(walls, first)));
    let Some(((_, (wall, along), from), (_, (last, end), to))) = ends else {
        return;
    };
    around.push(from);
    let n = walls.len();
    // From one place on a wall to another it is no way at all, or all the way round.
    let is_all_round = wall == last
        && (end > along
            || (end == along
                && centroid(walls).is_some_and(|c| locate(c.round(), around) == Location::Inside)));
    let corners = (wall + n - last) % n + if is_all_round { n } else { 0 };
    around.extend((0..corners).map(|k| walls[(wall + n - k % n) % n]));
    around.push(to);
}

/// The footprints of buildings no more than `depth` deep on the ground within `ring`, which is reached
/// by a passage from its front `front`: at most one at each of several places behind the passage, that
/// leaves the way out of it open.
fn footprints_behind(
    ring: &[Point],
    front: &[Point],
    depth: u32,
) -> impl Iterator<Item = Vec<Point>> {
    let reach = depth.saturating_add(INSETS[0]);
    let behind = behind_passage(ring, front).unwrap_or_default();
    behind.into_iter().take(NEAREST).flat_map(move |(a, b)| {
        // The whole of the ground beside the edge, then the edge alone, and then parts of it.
        let half = length(between(a, b)) / 2;
        let places = [
            (half, reach),
            (half, reach.min(half)),
            (half, reach.min(half.saturating_sub(10))),
            (half / 2, reach.min(half / 2)),
            (half + half / 2, reach.min(half / 2)),
        ];
        places.into_iter().filter_map(move |(at, reach)| {
            let line = across_from(ring, (a, b), at, reach)?;
            footprint_where(ring, &line, Part::whole(&line)?, depth, |quad| {
                !shuts_off(ring, front, &[quad])
            })
        })
    })
}

/// The footprint of a building no more than `depth` deep on the lot with the ring `ring` and the front
/// `front`, which was not cut from a mix. On ground that is reached by a passage it stands behind the
/// passage, and leaves the way out of it open.
fn footprint_on(ring: &[Point], front: &[Point], depth: u32) -> Option<Vec<Point>> {
    if !has_passage(ring, front) {
        return footprint(ring, front, depth);
    }
    // The first of the largest.
    let footprints = footprints_behind(ring, front, depth);
    footprints.reduce(|largest, quad| {
        if twice_area(&quad) > twice_area(&largest) {
            quad
        } else {
            largest
        }
    })
}

/// The longest line across the ground behind the passage from the front `front` of the land of `ring`,
/// beside an edge that a building can stand at.
fn longest_behind_passage(ring: &[Point], front: &[Point]) -> Option<Vec<Point>> {
    let edges = behind_passage(ring, front)?.into_iter().take(NEAREST);
    edges
        .filter_map(|(a, b)| across_from(ring, (a, b), length(between(a, b)) / 2, u32::MAX))
        .max_by_key(|&[a, b]| (squared_distance(a, b), Reverse(a)))
        .map(Vec::from)
}

/// The ends of a line beside the edge from `a` to `b` of the ground within `ring`, 2 dm inside it, that
/// runs along it for `reach` decimetres each way from the place `at` decimetres from `a`, or to the edge
/// of the ground if that is nearer.
fn across_from(ring: &[Point], (a, b): (Point, Point), at: u32, reach: u32) -> Option<[Point; 2]> {
    let way = unit(between(a, b));
    let from = moved(moved(a, way, i128::from(at))?, left(way), 2)?;
    let end = |way: Vector| {
        let clear = length(between(from, shoot(ring, from, way)?.at));
        moved(from, way, i128::from(clear.min(reach)))
    };
    Some([end((-way.0, -way.1))?, end(way)?])
}

/// The edges of the ground within `ring`, which is reached by a passage from its front `front`, that a
/// building can stand beside, the nearest to the front first. They face as the front does, within 45°.
fn behind_passage(ring: &[Point], front: &[Point]) -> Option<Vec<(Point, Point)>> {
    let line = Line::new(front)?;
    let middle = line.beside(line.length() / 2, Side::Centre, 0)?;
    let along = between(*front.first()?, *front.last()?);
    let faces = |way: Vector| dot(along, way) > 0 && cross(along, way).abs() <= dot(along, way);
    let mut behind: Vec<(Point, Point)> = edges(ring)
        .filter(|&(a, b)| {
            let way = between(a, b);
            let is_front = front.windows(2).any(|w| (w[0], w[1]) == (a, b));
            !is_front && length(way) >= LEAST_SIZE && faces(way)
        })
        .collect();
    behind.sort_by_cached_key(|&(a, b)| (squared_distance_to_segment(middle, a, b), a));
    Some(behind)
}

/// Whether the lot with the ring `ring` and the front `front` has room for a building.
pub(super) fn is_buildable(ring: &[Point], front: &[Point]) -> bool {
    footprint(ring, front, LEAST_BUILDING).is_some()
}

impl Lot {
    /// The lot with the ring `ring` and the front `front` on `streets`, of the kind `kind`.
    pub(super) fn new(
        ring: &[Point],
        front: Vec<Point>,
        streets: &[Street],
        kind: Option<usize>,
    ) -> Self {
        Self {
            frontage: frontage(&straightened(ring, &[]), streets),
            ring: straightened(ring, &front),
            kind,
            front,
        }
    }

    /// The length of its front, in decimetres.
    #[must_use]
    pub fn width(&self) -> u32 {
        Line::new(&self.front).map_or(0, |front| front.length())
    }

    /// The footprint of a building on the lot, `depth` decimetres deep or less if there is not room
    /// for that, counter-clockwise from its front. It has four corners, none under 60°. Its sides
    /// lie along the lot's own where they can, and there it shares them with the buildings of the
    /// neighbouring lots. It is `None` if the lot has no room for a building 3 m wide and deep.
    ///
    /// On open ground reached by a passage, the building stands on the ground behind the passage, not far
    /// from the end of it, and is no wider than twice `depth`. It shuts off no more than a tenth of the
    /// ground, and leaves a way as wide as the passage to the rest. It is `None` if there is no room for
    /// that, since a building in the passage would shut the ground off from the street.
    #[must_use]
    pub fn footprint(&self, depth: u32) -> Option<Vec<Point>> {
        if self.kind.is_some() {
            footprint(&self.ring, &self.front, depth)
        } else {
            footprint_on(&self.ring, &self.front, depth)
        }
    }

    /// The footprint of a building on part of the lot. It starts `along` decimetres along the lot's
    /// front and is `width` wide, or runs to the end of the front, and stands `back` decimetres back
    /// from it. It is `depth` deep, or reaches as far back as the lot is deep. It is narrower or
    /// shallower if there is not room for that, and `None` if there is no room for a building 3 m wide
    /// and deep. A side at an end of the front is on the lot's own, as those of
    /// [`footprint`](Self::footprint) are.
    ///
    /// On open ground reached by a passage, these are measured from the longest line across the ground
    /// behind the passage, and the building leaves the same way open.
    #[must_use]
    pub fn footprint_at(
        &self,
        (along, width): (u32, Option<u32>),
        back: u32,
        depth: Option<u32>,
    ) -> Option<Vec<Point>> {
        let base = self.base()?;
        let long = Line::new(&base)?.length();
        let end = width.map_or(long, |width| along.saturating_add(width).min(long));
        if along >= end {
            return None;
        }
        let part = Part {
            along: (along, end),
            back,
            has_square_ends: self.has_passage(),
        };
        let depth = depth.unwrap_or_else(|| self.depth().saturating_sub(back));
        let has_passage = part.has_square_ends;
        footprint_where(&self.ring, &base, part, depth, |quad| {
            !has_passage || !shuts_off(&self.ring, &self.front, &[quad])
        })
    }

    /// Whether the buildings with the footprints `buildings` together shut off no more than a tenth of open
    /// ground that is reached by a passage, as one that [`footprint`](Self::footprint) gives does. On any
    /// other lot they do.
    #[must_use]
    pub fn is_open_beside(&self, buildings: &[&[Point]]) -> bool {
        !self.has_passage() || !shuts_off(&self.ring, &self.front, buildings)
    }

    /// The point `along` decimetres along the line that [`footprint_at`](Self::footprint_at) measures
    /// from, and `back` from it. It is `None` if that is off the lot, but where only rounding puts it off,
    /// it is the nearest point on the lot.
    #[must_use]
    pub fn corner(&self, along: u32, back: u32) -> Option<Point> {
        let base = Line::new(&self.base()?).filter(|base| along <= base.length())?;
        let p = base.beside(along, Side::Left, back)?;
        let is_at_edge =
            || edges(&self.ring).any(|(a, b)| squared_distance_to_segment(p, a, b).is_within(1));
        if locate(p, &self.ring) != Location::Outside || is_at_edge() {
            settled(&self.ring, p)
        } else {
            None
        }
    }

    /// The line that places for buildings are measured from: the front, or the longest line across the
    /// ground behind a passage.
    fn base(&self) -> Option<Vec<Point>> {
        if self.has_passage() {
            longest_behind_passage(&self.ring, &self.front)
        } else {
            Some(self.front.clone())
        }
    }

    /// The depth of the lot, on average, in decimetres. For open ground reached by a passage it is that
    /// of a square as large.
    #[must_use]
    pub fn depth(&self) -> u32 {
        let area = twice_area(&self.ring) / 2;
        let depth = if self.has_passage() {
            area.max(0).isqrt()
        } else {
            area / i128::from(self.width().max(1))
        };
        u32::try_from(depth).unwrap_or(u32::MAX)
    }

    /// The stretch of its edge along a street that its building stands at, with the lot on the left. It is
    /// empty if the lot is on no street.
    #[must_use]
    pub fn front(&self) -> &[Point] {
        &self.front
    }

    /// The street that its front lies beside for the longest, by its place among `streets`, if it is beside
    /// any.
    #[must_use]
    pub fn street(&self, streets: &[Street]) -> Option<usize> {
        let long = |street: &Street| -> u32 {
            let edges = self.front.windows(2);
            let beside = edges.flat_map(|w| street.beside(w[0], w[1], 0));
            beside.map(|(from, to)| to - from).sum()
        };
        let streets = streets.iter().enumerate();
        let streets = streets.map(|(n, street)| (long(street), Reverse(n)));
        let longest = streets.filter(|&(long, _)| long > 0).max();
        longest.map(|(_, Reverse(n))| n)
    }

    /// The middle of its front.
    fn middle(&self) -> Option<Point> {
        let front = Line::new(&self.front)?;
        front.beside(front.length() / 2, Side::Centre, 0)
    }

    /// Whether the lot is open ground that is reached by a passage, so that its front is only the mouth
    /// of the passage. A lot that was cut from a mix is not.
    #[must_use]
    pub fn has_passage(&self) -> bool {
        self.kind.is_none() && has_passage(&self.ring, &self.front)
    }

    /// The point `along` the front from its start and `back` from it, in decimetres. The start of the
    /// front is on the right, seen from the lot. If that is off the lot or less than 1 m inside it, it
    /// is the nearest place to there that is 1 m inside, or as far in as there is room for. A point
    /// that is moved stands clear of `buildings`, the footprints of the lot's buildings, if the lot has
    /// any ground that is clear of them all. It is `None` if the lot has no front.
    #[must_use]
    pub fn point(&self, along: u32, back: u32, buildings: &[Vec<Point>]) -> Option<Point> {
        let front = Line::new(&self.front)?;
        let first = *self.front.first()?;
        let reach = self.ring.iter().map(|&p| length(between(first, p))).max()?;
        let wanted = front.beside(along.min(front.length()), Side::Left, back.min(reach))?;
        // How far inside the lot a point on it is, up to 1 m.
        let inside = |p: Point| {
            edges(&self.ring)
                .map(|(a, b)| squared_distance_to_segment(p, a, b).distance_floor())
                .min()
                .map_or(0, |distance| distance.min(u64::from(INSIDE)))
        };
        let is_on = |p: Point| locate(p, &self.ring) != Location::Outside;
        if is_on(wanted) && inside(wanted) == u64::from(INSIDE) {
            return Some(wanted);
        }
        // The walls of buildings can be on the edge of the lot.
        let is_clear = |p: Point| {
            let mut buildings = buildings.iter();
            buildings.all(|building| locate(p, building) != Location::Inside)
        };
        let worth = |p: Point| {
            let inside = inside(p);
            let is_clear = inside > 0 && is_clear(p);
            (is_clear, inside, Reverse((squared_distance(wanted, p), p)))
        };
        let bounds = Rect::of_points(&self.ring)?;
        let furthest = [bounds.min(), bounds.max()].map(|corner| {
            let away = between(wanted, corner);
            away.0.abs().max(away.1.abs())
        });
        let furthest = i32::try_from(furthest[0].max(furthest[1])).ok()?;
        // Squares round it, each larger than the last, until no place further out can be better.
        let mut best = None;
        for out in (0..=furthest).step_by(POINT_STEP) {
            let places = (-out..=out)
                .step_by(POINT_STEP)
                .flat_map(|by| [(by, -out), (by, out), (-out, by), (out, by)])
                .map(|(x, y)| Point::new(wanted.x + x, wanted.y + y))
                .filter(|&p| Rect::new(p, p).intersects(&bounds) && is_on(p));
            best = best.max(places.map(worth).max());
            let is_best = best.is_some_and(|(is_clear, inside, Reverse((away, _)))| {
                let out = out.unsigned_abs();
                is_clear && inside == u64::from(INSIDE) && away <= u64::from(out).pow(2)
            });
            if is_best {
                break;
            }
        }
        Some(best.map_or(first, |(_, _, Reverse((_, p)))| p))
    }

    /// Where on `streets` the entrance of the building or open ground with the footprint `footprint`
    /// is: opposite the middle of the lot's front, or of the footprint if that is more than 10 m from
    /// there, on the nearest street that the lot has frontage on and the footprint is beside. If it is
    /// beside none, the entrance is on the centre of one that the lot has frontage on. It is `None` if
    /// the lot is on no street.
    #[must_use]
    pub fn entrance(&self, streets: &[Street], footprint: &[Point]) -> Option<Entrance> {
        // A lot that was joined to others can have a building on each of several streets.
        let is_near = |p: &Point| {
            edges(footprint).any(|(a, b)| squared_distance_to_segment(*p, a, b).is_within(100))
        };
        let middle = self
            .middle()
            .filter(is_near)
            .or_else(|| centroid(footprint).map(|c| c.round()))?;
        self.entrance_near(streets, footprint, middle)
    }

    /// The entrance that [`entrance`](Self::entrance) gives, but opposite the point `at`, such as the
    /// mouth of the way to a building that stands behind another.
    #[must_use]
    pub fn entrance_near(
        &self,
        streets: &[Street],
        footprint: &[Point],
        at: Point,
    ) -> Option<Entrance> {
        self.frontage
            .iter()
            .filter_map(|frontage| {
                let line = &streets.get(frontage.street)?.line;
                let side = side_of_street(footprint, line);
                let is_across = side != Side::Centre && side != frontage.side;
                let (offset, _) = nearest_offset(line, at)?;
                let offset = u32::try_from(offset).ok()?;
                let pieces = line.windows(2);
                let away = pieces.map(|w| squared_distance_to_segment(at, w[0], w[1]));
                let entrance = Entrance {
                    street: frontage.street,
                    side: if is_across {
                        Side::Centre
                    } else {
                        frontage.side
                    },
                    offset: offset.clamp(frontage.from, frontage.to),
                };
                Some((is_across, away.min()?, entrance))
            })
            .min_by_key(|&(is_across, away, entrance)| (is_across, away, entrance.street))
            .map(|(_, _, entrance)| entrance)
    }
}

impl Partition<'_> {
    /// The stretches of the edge of the piece `n` that lie along a street, those on the side `side` of
    /// the block first, and the longest first among the rest.
    fn sorted_fronts(&self, n: usize, side: Option<usize>) -> Vec<(usize, Vec<Point>)> {
        let mut fronts = self.fronts(n);
        fronts.sort_by_key(|(of, front)| {
            let length = Line::new(front).map_or(0, |front| front.length());
            (Some(*of) != side, Reverse(length))
        });
        fronts
    }

    /// The longest stretch of the edge of the piece `n` that lies along a street, on the side `side`
    /// of the block if that is given. It is empty if there is none.
    pub(super) fn longest_front(&self, n: usize, side: Option<usize>) -> Vec<Point> {
        let fronts = self.sorted_fronts(n, side).into_iter();
        let mut on_side = fronts.filter(|&(of, _)| side.is_none_or(|side| of == side));
        on_side.next().map(|(_, front)| front).unwrap_or_default()
    }

    /// The front of the piece `n`: the longest stretch of its edge along a street that a building can
    /// stand at, on the side `side` of the block if there is one there, or the longest there is if no
    /// building can. It is empty if the piece is on no street.
    pub(super) fn front(&self, n: usize, side: Option<usize>) -> Vec<Point> {
        let fronts = self.sorted_fronts(n, side);
        let buildable = fronts
            .iter()
            .position(|(_, front)| is_buildable(&self.pieces[n], front));
        fronts
            .into_iter()
            .nth(buildable.unwrap_or(0))
            .map(|(_, front)| front)
            .unwrap_or_default()
    }

    /// The front of the piece `n`, as [`front`](Self::front) gives it for no side of the block, but for
    /// a lot that was not cut from a mix, which can be ground that is reached by a passage.
    pub(super) fn front_of_open(&self, n: usize) -> Vec<Point> {
        let mut fronts = self
            .sorted_fronts(n, None)
            .into_iter()
            .map(|(_, front)| front);
        let longest = fronts.next().unwrap_or_default();
        if self.has_room(n, &longest) {
            return longest;
        }
        let buildable = fronts.find(|front| self.has_room(n, front));
        buildable.unwrap_or(longest)
    }

    /// Whether the piece `n` with the front `front`, as a lot that was not cut from a mix, has room for a
    /// building.
    fn has_room(&self, n: usize, front: &[Point]) -> bool {
        let ring = straightened(&self.pieces[n], front);
        if has_passage(&ring, front) {
            footprints_behind(&ring, front, LEAST_BUILDING)
                .next()
                .is_some()
        } else {
            is_buildable(&ring, front)
        }
    }

    /// The pieces, as lots without a kind, in order.
    #[must_use]
    pub fn lots(&self) -> Vec<Lot> {
        (0..self.pieces.len())
            .map(|n| Lot::new(&self.pieces[n], self.front_of_open(n), self.streets, None))
            .collect()
    }

    /// Whether the piece `n` has frontage on a street.
    pub(super) fn is_on_street(&self, n: usize) -> bool {
        !frontage(&straightened(&self.pieces[n], &[]), self.streets).is_empty()
    }

    /// Whether the piece `n` is on a street, and whether it has room for a building beside one.
    pub(super) fn worth(&self, n: usize) -> (bool, bool) {
        let on_street = self.is_on_street(n);
        let has_room = on_street && self.has_room(n, &self.front_of_open(n));
        (on_street, has_room)
    }

    /// Whether each of `buildings` that stands on one lot of `before` stands on one lot here.
    fn keeps(&self, before: &Self, buildings: &[Vec<Point>]) -> bool {
        let is_on_one = |partition: &Self, building: &[Point]| {
            let mut pieces = partition.pieces.iter();
            pieces.any(|piece| ring_contains(piece, building))
        };
        buildings
            .iter()
            .all(|building| is_on_one(self, building) || !is_on_one(before, building))
    }

    /// Divides the lot `n` in two across the middle of its front, or as near to it as leaves both
    /// parts on a street with room for a building, and leaves each building that is on one lot on one
    /// lot. `buildings` are the footprints of the buildings on the lots, of which those on `n` and its
    /// neighbours matter. The place of the new lot is given. It is `None`, and nothing changes, if
    /// there is no such place.
    ///
    /// It answers for the ground alone. Who holds each part, and which lot a building is on, are for
    /// the caller to settle.
    pub fn divide(&mut self, n: usize, buildings: &[Vec<Point>]) -> Option<usize> {
        self.pieces.get(n)?;
        let front = self.front_of_open(n);
        let line = Line::new(&front)?;
        let long = line.length();
        let last = long.checked_sub(LEAST_SIZE)?;
        // Beside a building, the cut can run along its wall.
        let walls = buildings
            .iter()
            .filter(|building| ring_contains(&self.pieces[n], building))
            .flatten()
            .filter_map(|&corner| u32::try_from(nearest_offset(&front, corner)?.0).ok());
        let mut places: Vec<u32> = (0..=long / 20)
            .flat_map(|step| [long / 2 - 10 * step, long / 2 + 10 * step])
            .chain(walls)
            .filter(|at| (LEAST_SIZE..=last).contains(at))
            .collect();
        places.sort_by_key(|&at| (at.abs_diff(long / 2), at));
        places.dedup();
        places.into_iter().find_map(|at| {
            let mut next = self.clone();
            let path = next.path_back(n, &front, &line, at)?;
            let new = next.split(n, &path)?;
            let is_right = next.worth(n) == (true, true)
                && next.worth(new) == (true, true)
                && next.keeps(self, buildings);
            if !is_right {
                return None;
            }
            *self = next;
            Some(new)
        })
    }

    /// Joins the lot `b` to its neighbour `a`. The lots after `b` move down by one place. It gives
    /// whether they were joined. They are not if they share no unbroken stretch of edge, or if the
    /// lot that they would make had no street or no room for a building where one of them has. No edge
    /// moves, so every building stays on its lot. As with [`divide`](Self::divide), what becomes of
    /// holdings is for the caller to settle.
    pub fn join(&mut self, a: usize, b: usize) -> bool {
        if a >= self.pieces.len() || b >= self.pieces.len() {
            return false;
        }
        let (of_a, of_b) = (self.worth(a), self.worth(b));
        let mut next = self.clone();
        if !next.merge(a, b) {
            return false;
        }
        let worth = next.worth(if b < a { a - 1 } else { a });
        let is_kept = (worth.0 || !(of_a.0 || of_b.0)) && (worth.1 || !(of_a.1 || of_b.1));
        if is_kept {
            *self = next;
        }
        is_kept
    }
}
