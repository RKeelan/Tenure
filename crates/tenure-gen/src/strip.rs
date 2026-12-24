//! A strip of lots along one side of a street, cut so that lots and buildings share their edges
//! exactly.
//!
//! The front corners of the lots lie half the street's width from its line. The side between two
//! lots runs back from the corner they share in a direction of whole numbers, such as 10 across and
//! 3 back, and every point on it lies a whole number of such steps from the corner. The points at
//! which neighbours of different depths end are therefore exactly in line, as are the back corners
//! of their buildings, so that every building has four corners.

use std::fmt;

use tenure_core::geom::{
    Location, Orientation, Point, check_ring, locate, orient, ring_contains, rings_overlap,
    squared_distance, squared_distance_to_segment,
};
use tenure_core::layers::position::Side;

use crate::line::{FINE, Line, between, checked, round_div};

/// The least width and depth of a lot and of a building, in decimetres.
pub const LEAST_SIZE: u32 = 30;

/// The longest step of a lot's side, in decimetres. Some step this long or shorter lies within
/// about 2° of any direction.
pub(crate) const LONGEST_STEP: i32 = 15;

/// The longest step of a side on which some front could not otherwise be set back to the edge of a
/// wider stretch of the street, in decimetres. Some step this long or shorter lies within about 7°
/// of any direction.
const SHORT_STEP: i32 = 5;

/// The furthest that a front may be set back past the edge of a wider stretch, in decimetres,
/// within the metre by which validation lets a lot's frontage miss its street's edge.
const PAST_EDGE: u32 = 8;

/// The furthest that a lot's straight front may lie from the edge of its street, in decimetres.
const FRONT_REACH: u32 = 5;

/// The size of a lot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    /// Its width, measured along the street's line, in decimetres.
    pub width: u32,
    /// Its depth back from the street, in decimetres, which is rounded to a whole number of steps
    /// along each of its sides.
    pub depth: u32,
}

/// Why a lot or a building cannot be laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// It is narrower than [`LEAST_SIZE`] along the street, at its front or at its rear.
    Narrow,
    /// It is shallower than [`LEAST_SIZE`].
    Shallow,
    /// One of its corners has an angle under 60°.
    Sharp,
    /// Its front would have to bend inwards to follow the street.
    BendsInward,
    /// The street curves too tightly for it: its sides cross, or it overlaps another lot.
    TooTight,
    /// It runs past the end of the street.
    BeyondEnd,
    /// It leaves the coordinate limit.
    BeyondLimit,
    /// It shares no side with the lot before it, since the street's width changes between them by
    /// more than the depth of one.
    Apart,
    /// Something else is on its land, and on that of the rest of its strip.
    NoRoom,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Narrow => write!(f, "is less than {LEAST_SIZE} dm wide at its front or rear"),
            Fault::Shallow => write!(f, "is less than {LEAST_SIZE} dm deep"),
            Fault::Sharp => f.write_str("has a corner of less than 60 degrees"),
            Fault::BendsInward => {
                f.write_str("has a front that bends inwards with its street, and must be split")
            }
            Fault::TooTight => f.write_str("is on a curve too tight for it"),
            Fault::BeyondEnd => f.write_str("runs past the end of its street"),
            Fault::BeyondLimit => f.write_str("lies beyond the coordinate limit"),
            Fault::Apart => f.write_str(
                "does not adjoin the lot before it, because the street's width changes by more \
                 than their depth",
            ),
            Fault::NoRoom => f.write_str("has no room beside its street"),
        }
    }
}

/// The refusal of a strip: a lot, by its place in the strip, counting from 0, and what is wrong
/// with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The lot.
    pub lot: usize,
    /// What is wrong with it.
    pub fault: Fault,
}

/// The side between two lots, or at the end of a strip: a front corner, and the step back from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cut {
    front: Point,
    step: (i32, i32),
}

impl Cut {
    /// The cut at the distance `offset` along `line`, on its side `side`, with its front `half`
    /// from the line.
    fn new(line: &Line, side: Side, half: u32, offset: u32, longest: i32) -> Option<Self> {
        let front = line.beside(offset, side, half)?;
        let (x, y) = line.heading(offset);
        let back = if side == Side::Left { (-y, x) } else { (y, -x) };
        let step = nearest_step(back, longest);
        Some(Self { front, step })
    }

    /// The cut with its front set back by about `by`: by the nearest whole number of steps that is
    /// no more than `short` less. It is `None` beyond the coordinate limit.
    fn set_back(self, by: u32, short: u32) -> Option<Self> {
        let least = u128::from(by.saturating_sub(short));
        let squared = u128::from(self.step_squared().unsigned_abs());
        let mut steps = self.steps(by);
        while steps * steps * squared < least * least {
            steps += 1;
        }
        let front = self.after(steps)?;
        Some(Self { front, ..self })
    }

    /// The square of the step's length.
    fn step_squared(&self) -> i32 {
        self.step.0 * self.step.0 + self.step.1 * self.step.1
    }

    /// The number of whole steps nearest to `depth`.
    fn steps(&self, depth: u32) -> u128 {
        let depth = u128::from(depth);
        let doubled = (4 * depth * depth / u128::from(self.step_squared().unsigned_abs())).isqrt();
        doubled.div_ceil(2)
    }

    /// The point `depth` back from the front, rounded to the nearest whole step. It is `None`
    /// beyond the coordinate limit.
    fn back(&self, depth: u32) -> Option<Point> {
        self.after(self.steps(depth))
    }

    /// The point `steps` steps back from the front. It is `None` beyond the coordinate limit.
    fn after(&self, steps: u128) -> Option<Point> {
        let steps = i64::try_from(steps).ok()?;
        let along = |from: i32, step: i32| i32::try_from(i64::from(from) + i64::from(step) * steps);
        let point = Point::new(
            along(self.front.x, self.step.0).ok()?,
            along(self.front.y, self.step.1).ok()?,
        );
        point.is_within_limit().then_some(point)
    }
}

/// The whole-number vector no longer than `longest` that lies nearest in direction to
/// `wanted`. It is the shortest of those that lie equally near on one side.
pub(crate) fn nearest_step(wanted: (i64, i64), longest: i32) -> (i32, i32) {
    let (x, y) = (i128::from(wanted.0), i128::from(wanted.1));
    let steep = y.abs() > x.abs();
    // The lengths of `wanted` along the axis it is nearer to and along the other.
    let (major, minor) = if steep {
        (y.abs(), x.abs())
    } else {
        (x.abs(), y.abs())
    };
    if major == 0 {
        return (0, 1);
    }
    let limit = i128::from(longest);
    let mut best: Option<(i128, i128, i128, (i128, i128))> = None;
    // Of the vectors that reach `u` along the first axis, only one next to `wanted` on either side
    // can be the nearest, or the longest one if those are too long.
    for u in 1..=limit {
        let most = (limit * limit - u * u).isqrt();
        let v = u * minor / major;
        for v in [v.min(most), (v + 1).min(most)] {
            let (a, b) = if steep { (v, u) } else { (u, v) };
            let step = (a * x.signum(), b * y.signum());
            let (dot, cross) = (u * major + v * minor, (u * minor - v * major).abs());
            let squared = u * u + v * v;
            // The tangents of the angles from `wanted` are `cross / dot`.
            let nearer = best.is_none_or(|(best_cross, best_dot, best_squared, best_step)| {
                let (this, that) = (cross * best_dot, best_cross * dot);
                this < that || (this == that && (squared, step) < (best_squared, best_step))
            });
            if nearer {
                best = Some((cross, dot, squared, step));
            }
        }
    }
    best.map_or((0, 1), |(_, _, _, (a, b))| (a as i32, b as i32))
}

/// A lot of a strip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plot {
    /// Its ring, counter-clockwise.
    pub ring: Vec<Point>,
    /// Where it starts and ends along the street's line, in decimetres.
    pub along: (u32, u32),
    /// Its depth as it was given, in decimetres.
    pub depth: u32,
    side: Side,
    start: Cut,
    end: Cut,
    /// Its front, from its start to its end.
    front: Vec<Point>,
}

impl Plot {
    /// The lot from `start` to `end`, whose front follows `edge`, the points of the street's edge
    /// between them. The street there is `width` wide, with the centreline `street`.
    fn new(
        (start, end): (Cut, Cut),
        along: (u32, u32),
        depth: u32,
        side: Side,
        edge: Vec<Point>,
        street: &[Point],
        width: u32,
    ) -> Result<Self, Fault> {
        if depth < LEAST_SIZE {
            return Err(Fault::Shallow);
        }
        let (Some(first), Some(last)) = (start.back(depth), end.back(depth)) else {
            return Err(Fault::BeyondLimit);
        };
        let quad = quad((start.front, first), (end.front, last), side, LEAST_SIZE)?;
        let whole: Vec<Point> = [vec![start.front], edge, vec![end.front]].concat();
        let mut front = vec![start.front];
        follow(&whole, FRONT_REACH, &mut front);
        front.push(end.front);
        let outwards = match side {
            Side::Left => Orientation::CounterClockwise,
            _ => Orientation::Clockwise,
        };
        if front
            .windows(3)
            .any(|w| orient(w[0], w[1], w[2]) != outwards)
        {
            return Err(Fault::BendsInward);
        }
        let mut ring = front.clone();
        ring.extend([end.back(depth), start.back(depth)].into_iter().flatten());
        wind(&mut ring, side);
        if check_ring(&ring).is_err() || !ring_contains(&ring, &quad) {
            return Err(Fault::TooTight);
        }
        if reaches_into(&front, street, width)
            || street
                .iter()
                .any(|&p| locate(p, &ring) != Location::Outside)
        {
            return Err(Fault::BendsInward);
        }
        Ok(Self {
            ring,
            along,
            depth,
            side,
            start,
            end,
            front,
        })
    }

    /// Its width along the street's line, in decimetres.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.along.1 - self.along.0
    }

    /// Whether the lot overlaps any of `others`.
    fn overlaps(&self, others: &[Plot]) -> bool {
        let mut others = others.iter();
        others.any(|other| rings_overlap(&other.ring, &self.ring))
    }

    /// Whether the lot shares some part of a side with `next`, the lot after it along the street.
    fn adjoins(&self, next: &Plot) -> bool {
        // How far back each end of the two sides is, along the line they are both on.
        let (x, y) = self.end.step;
        let back = |p: Point| i64::from(p.x) * i64::from(x) + i64::from(p.y) * i64::from(y);
        let side = |cut: &Cut, depth| Some((back(cut.front), back(cut.back(depth)?)));
        side(&self.end, self.depth)
            .zip(side(&next.start, next.depth))
            .is_some_and(|((a, b), (c, d))| a < d && c < b)
    }

    /// The footprint of a building the width of the lot, standing at the street and `depth`
    /// decimetres deep, which is no more than the lot's depth. It has four corners, the two at the
    /// street being the lot's own, and shares its sides with those of the neighbouring buildings.
    ///
    /// # Errors
    ///
    /// What is wrong with the building.
    pub fn footprint(&self, depth: u32) -> Result<Vec<Point>, Fault> {
        self.footprint_within((0, self.width()), (0, depth))
    }

    /// The footprint of a building on the part of the lot between the distances `from` and `to` along
    /// its width, and from `front` to `rear` decimetres back from its front. It has four corners. A
    /// side of it at a side of the lot is on the lot's own, and any other runs back in whole-number
    /// steps too, in a direction between those of the lot's sides. Two buildings that meet at one
    /// distance along the lot therefore share a wall exactly.
    ///
    /// # Errors
    ///
    /// What is wrong with the building.
    pub fn footprint_within(
        &self,
        (from, to): (u32, u32),
        (front, rear): (u32, u32),
    ) -> Result<Vec<Point>, Fault> {
        let rear = rear.min(self.depth);
        if rear.saturating_sub(front) < LEAST_SIZE {
            return Err(Fault::Shallow);
        }
        let whole = (0, self.width());
        let side = |along| {
            let cut = self.cut_at(along)?;
            // The most steps that a building has over the least depth.
            let spare = cut.steps(rear).saturating_sub(cut.steps(front));
            let spare = spare.saturating_sub(cut.steps(LEAST_SIZE));
            // Rounded to a whole step, a corner at the rear of the lot can be just past it. The rear is a
            // straight line between the lot's sides, so another line can reach it several steps sooner.
            let at = |back, most: u128| {
                let steps = cut.steps(back);
                (0..=most.min(steps))
                    .filter_map(|less| cut.after(steps - less))
                    .find(|&p| locate(p, &self.ring) != Location::Outside)
            };
            let is_own = along == whole.0 || along >= whole.1;
            Some((
                at(front, 2)?,
                at(rear, if is_own { 2 } else { spare.max(2) })?,
            ))
        };
        let (Some(start), Some(end)) = (side(from), side(to)) else {
            return Err(Fault::TooTight);
        };
        let narrowest = if (from, to) == whole {
            LEAST_SIZE
        } else {
            least_width(to.saturating_sub(from))
        };
        quad(start, end, self.side, narrowest)
    }

    /// The line that runs back from the front at the distance `along` the lot's width: its own side at
    /// either end.
    fn cut_at(&self, along: u32) -> Option<Cut> {
        if along == 0 {
            return Some(self.start);
        }
        if along >= self.width() {
            return Some(self.end);
        }
        let front = self.point(along, 0)?;
        let step = if self.start.step == self.end.step {
            self.start.step
        } else {
            let (x, y) = between(front, self.point(along, self.rounded_depth())?);
            nearest_step((x as i64, y as i64), LONGEST_STEP)
        };
        Some(Cut { front, step })
    }

    /// Its front, from its start to its end.
    #[must_use]
    pub fn front(&self) -> &[Point] {
        &self.front
    }

    /// The depth of the shallower of its two sides, rounded as they are to a whole number of steps
    /// and then down to the decimetre.
    #[must_use]
    pub fn rounded_depth(&self) -> u32 {
        let depth = |cut: &Cut| {
            let steps = cut.steps(self.depth);
            (steps * steps * u128::from(cut.step_squared().unsigned_abs())).isqrt()
        };
        u32::try_from(depth(&self.start).min(depth(&self.end))).unwrap_or(u32::MAX)
    }

    /// The point `along` the lot's width from its start and `back` from its front, between points
    /// that far back on its two sides, rounded to the nearest whole point on the lot. It is `None`
    /// if it is not on the lot, which every point no further back than
    /// [`rounded_depth`](Self::rounded_depth) is.
    #[must_use]
    pub fn point(&self, along: u32, back: u32) -> Option<Point> {
        let width = self.along.1 - self.along.0;
        if along > width {
            return None;
        }
        // A point on the lot can round to one just off it.
        let nudge = if back <= self.rounded_depth() { 2 } else { 0 };
        let on = |cut: &Cut| {
            let length = (i128::from(cut.step_squared()) * FINE * FINE).isqrt();
            let part = |front: i32, step: i32| {
                let back = i128::from(step) * i128::from(back) * FINE * FINE;
                i128::from(front) * FINE + round_div(back, length)
            };
            (part(cut.front.x, cut.step.0), part(cut.front.y, cut.step.1))
        };
        let (a, b) = (on(&self.start), on(&self.end));
        let (along, width) = (i128::from(along), i128::from(width));
        let across = |a: i128, b: i128| round_div(a * (width - along) + b * along, width);
        let (x, y) = (across(a.0, b.0), across(a.1, b.1));
        let (near_x, near_y) = (round_div(x, FINE), round_div(y, FINE));
        (-nudge..=nudge)
            .flat_map(|dx| (-nudge..=nudge).map(move |dy| (near_x + dx, near_y + dy)))
            .filter_map(|(x, y)| checked(x, y))
            .filter(|&point| locate(point, &self.ring) != Location::Outside)
            .min_by_key(|point| {
                let (dx, dy) = (
                    i128::from(point.x) * FINE - x,
                    i128::from(point.y) * FINE - y,
                );
                dx * dx + dy * dy
            })
    }
}

/// Reverses `ring`, which runs along the street from start to end and back at the rear, if that is
/// clockwise.
fn wind(ring: &mut [Point], side: Side) {
    if side != Side::Left {
        ring.reverse();
    }
}

/// The least distance between two corners of a building that is described as `width` wide and is on part
/// of its lot. Rounding both to whole points can bring them up to 1.5 dm nearer to each other.
pub(crate) fn least_width(width: u32) -> u32 {
    if width < LEAST_SIZE {
        LEAST_SIZE
    } else {
        LEAST_SIZE - 2
    }
}

/// The four corners of the land between the sides `start` and `end`, each given by its ends, the one
/// nearer the street first. They are counter-clockwise. The land is at least `narrowest` decimetres wide
/// and no corner is too sharp.
fn quad(
    start: (Point, Point),
    end: (Point, Point),
    side: Side,
    narrowest: u32,
) -> Result<Vec<Point>, Fault> {
    let mut ring = vec![start.0, end.0, end.1, start.1];
    wind(&mut ring, side);
    check_quad(&ring, narrowest)?;
    Ok(ring)
}

/// Checks a shape of four corners, counter-clockwise, whose first edge is its front or its rear: that
/// it is convex, is `narrowest` decimetres wide or more at both and has no corner that is too sharp.
pub(crate) fn check_quad(ring: &[Point], narrowest: u32) -> Result<(), Fault> {
    // The cross and dot products of the edges that meet at each corner.
    let corners: Vec<(i128, i128)> = (0..4)
        .map(|i| {
            let (before, at, after) = (ring[(i + 3) % 4], ring[i], ring[(i + 1) % 4]);
            let (u, v) = (between(at, after), between(at, before));
            (u.0 * v.1 - u.1 * v.0, u.0 * v.0 + u.1 * v.1)
        })
        .collect();
    if corners.iter().any(|&(cross, _)| cross <= 0) {
        return Err(Fault::TooTight);
    }
    let least = u64::from(narrowest) * u64::from(narrowest);
    if [(0, 1), (2, 3)]
        .iter()
        .any(|&(a, b)| squared_distance(ring[a], ring[b]) < least)
    {
        return Err(Fault::Narrow);
    }
    // The tangent of 60° is the root of 3.
    let sharp = |&(cross, dot): &(i128, i128)| dot > 0 && cross * cross < 3 * dot * dot;
    if corners.iter().any(sharp) {
        return Err(Fault::Sharp);
    }
    Ok(())
}

/// Adds to `kept` those of the points between the first and last of `edge` that a line from the one
/// to the other needs to pass through to stay within `reach` of them all.
pub(crate) fn follow(edge: &[Point], reach: u32, kept: &mut Vec<Point>) {
    let [first, between @ .., last] = edge else {
        return;
    };
    let furthest = between
        .iter()
        .enumerate()
        .map(|(i, &p)| (squared_distance_to_segment(p, *first, *last), i + 1))
        .max_by_key(|&(distance, _)| distance);
    if let Some((distance, i)) = furthest
        && !distance.is_within(reach)
    {
        follow(&edge[..=i], reach, kept);
        kept.push(edge[i]);
        follow(&edge[i..], reach, kept);
    }
}

/// Whether the front `front` comes nearer the centreline `street`, of a street `width` wide, than
/// validation allows: a lot can reach a metre into the street, or a quarter of its width if that is
/// less. It leaves 0.75 dm of that for the rounding of the points at which validation trims the
/// street.
fn reaches_into(front: &[Point], street: &[Point], width: u32) -> bool {
    // Four times the least distance from the centreline.
    let least = u128::from(width.max((2 * u64::from(width)).saturating_sub(40) as u32)) + 3;
    let near = |p: Point, line: &[Point]| {
        line.windows(2).any(|w| {
            let distance = squared_distance_to_segment(p, w[0], w[1]);
            16 * distance.numerator() < least * least * u128::from(distance.denominator())
        })
    };
    front.iter().any(|&p| near(p, street)) || street.iter().any(|&p| near(p, front))
}

/// One side of a street, along which lots are cut.
#[derive(Clone, Copy, Debug)]
pub struct Frontage<'a> {
    /// The street's centreline.
    pub line: &'a Line,
    /// The side, left or right.
    pub side: Side,
    /// The stretches of the street that have one width, in order: where each ends along the line,
    /// and its width, in decimetres. The first starts at the start of the line, and the last ends
    /// at its end or beyond.
    pub widths: &'a [(u32, u32)],
}

impl Frontage<'_> {
    /// The widths of the stretches that have some part between `from` and `to`, or that end or start
    /// there.
    fn widths(&self, from: u32, to: u32) -> impl Iterator<Item = u32> + '_ {
        let starts = std::iter::once(0).chain(self.widths.iter().map(|&(end, _)| end));
        starts
            .zip(self.widths)
            .filter(move |&(start, &(end, _))| start <= to && from <= end)
            .map(|(_, &(_, width))| width)
    }

    /// The side of a lot at the distance `offset` along the street, with its front at the edge of a
    /// stretch `width` wide. It is `None` beyond the coordinate limit.
    ///
    /// Its direction does not depend on `width`, so that it is one line for the lots on either side
    /// of it. It is a direction in which a whole number of steps leads near enough to the edge of
    /// every stretch of the street that is wider than it is there.
    fn side(&self, offset: u32, width: u32) -> Option<Cut> {
        let edge = self.widths(offset, offset).min()?.div_ceil(2);
        let set_back = |cut: Cut, width: u32| {
            // How far a front may be in the street, well within what validation allows.
            let short = 5.min((width / 4).saturating_sub(1));
            cut.set_back(width.div_ceil(2).checked_sub(edge)?, short)
        };
        let cut = |longest| Cut::new(self.line, self.side, edge, offset, longest);
        let long = cut(LONGEST_STEP)?;
        let near = |&(_, width): &(u32, u32)| {
            let past = u64::from(width.div_ceil(2).saturating_sub(edge) + PAST_EDGE);
            set_back(long, width)
                .is_none_or(|cut| squared_distance(cut.front, long.front) <= past * past)
        };
        let side = if self.widths.iter().all(near) {
            long
        } else {
            cut(SHORT_STEP)?
        };
        set_back(side, width)
    }

    /// The lot between the distances `from` and `to` along the street, `depth` deep. Its front lies
    /// half the street's width from the line. A lot that fronts stretches of different widths is as
    /// far back as the widest needs.
    ///
    /// Each of its sides starts at the edge of the street as it is there, so that it is the same
    /// line for the lots on either side of it, however far back their fronts are.
    ///
    /// # Errors
    ///
    /// What is wrong with the lot.
    pub fn lot(&self, (from, to): (u32, u32), depth: u32) -> Result<Plot, Fault> {
        if to.saturating_sub(from) < LEAST_SIZE {
            return Err(Fault::Narrow);
        }
        if to > self.line.length() {
            return Err(Fault::BeyondEnd);
        }
        let (line, side) = (self.line, self.side);
        let width = self.widths(from + 1, to - 1).max().unwrap_or_default();
        let half = width.div_ceil(2);
        let (Some(start), Some(end)) = (self.side(from, width), self.side(to, width)) else {
            return Err(Fault::BeyondLimit);
        };
        let edge = line
            .bends(from, to)
            .map(|offset| line.beside(offset, side, half))
            .collect::<Option<Vec<_>>>()
            .ok_or(Fault::BeyondLimit)?;
        let street: Vec<Point> = std::iter::once(from)
            .chain(line.bends(from, to))
            .chain([to])
            .filter_map(|offset| line.beside(offset, Side::Centre, 0))
            .collect();
        Plot::new((start, end), (from, to), depth, side, edge, &street, width)
    }
}

/// What is judged of a lot, or of a part of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judged {
    /// It can be laid out.
    Clear,
    /// Something is in its way, as it is in the way of any wider part of the lot.
    Blocked,
    /// Nothing is in its way, but it is too small for what is on it.
    TooSmall,
}

/// A row of lots along one side of a street, with no other row behind it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Strip {
    /// Its ring, counter-clockwise: the fronts of its lots, and their rears.
    pub ring: Vec<Point>,
    /// The place of its first lot among those it was to have, counting from 0.
    pub first: usize,
    /// Its lots, in order along the street.
    pub plots: Vec<Plot>,
}

impl Strip {
    /// Cuts a strip along `street`, starting at the distance `from` along it, into lots of the
    /// sizes `sizes`.
    ///
    /// Every lot is a convex shape whose front follows the street's edge. The lots tile the strip
    /// exactly.
    ///
    /// # Errors
    ///
    /// A [`Refusal`] naming the first lot that cannot be laid out.
    pub fn cut(street: &Frontage<'_>, from: u32, sizes: &[Size]) -> Result<Self, Refusal> {
        Self::of(street, 0, Self::lots(street, from, sizes)?)
    }

    /// The lots of the strip that [`Strip::cut`] would cut.
    ///
    /// # Errors
    ///
    /// A [`Refusal`] naming the first lot that cannot be laid out.
    pub fn lots(street: &Frontage<'_>, from: u32, sizes: &[Size]) -> Result<Vec<Plot>, Refusal> {
        let mut plots: Vec<Plot> = Vec::with_capacity(sizes.len());
        let mut at = from;
        for (lot, size) in sizes.iter().enumerate() {
            let refuse = |fault| Refusal { lot, fault };
            let end = at.checked_add(size.width).ok_or(refuse(Fault::BeyondEnd))?;
            let plot = street.lot((at, end), size.depth).map_err(refuse)?;
            if plot.overlaps(&plots) {
                return Err(refuse(Fault::TooTight));
            }
            if plots.last().is_some_and(|before| !before.adjoins(&plot)) {
                return Err(refuse(Fault::Apart));
            }
            plots.push(plot);
            at = end;
        }
        Ok(plots)
    }

    /// The longest part of the strip of the lots `lots`, as [`Strip::lots`] gives them, for each of
    /// whose lots `judge` gives [`Judged::Clear`], as where another street or strip is in the way.
    /// `judge` is given the place of a lot in `lots` and the lot, or a part of it.
    ///
    /// The part is a run of clear lots with the lot at each end of it, which is made narrower from
    /// its far side until it is clear, or left out if that would make it too narrow or part it from
    /// the others. It can also be a single lot made narrower on both sides. The other lots stay as
    /// they are.
    ///
    /// # Errors
    ///
    /// A [`Refusal`] of the fault [`Fault::NoRoom`] if no lot is left.
    pub fn fit(
        street: &Frontage<'_>,
        lots: &[Plot],
        judge: impl Fn(usize, &Plot) -> Judged,
    ) -> Result<Self, Refusal> {
        let clear = |n: usize, plot: &Plot| judge(n, plot) == Judged::Clear;
        let blocked: Vec<usize> = (0..lots.len()).filter(|&n| !clear(n, &lots[n])).collect();
        // The lot `n`, made narrower from its start or its end until it is clear beside `kept`.
        let narrowed = |n: usize, from_start: bool, kept: &[Plot]| {
            let (a, b) = lots[n].along;
            (1..=(b - a) / 2).find_map(|i| {
                let (along, next) = if from_start {
                    ((a + 2 * i, b), kept.first())
                } else {
                    ((a, b - 2 * i), kept.last())
                };
                let plot = street.lot(along, lots[n].depth).ok()?;
                let adjoins = next.is_none_or(|next| {
                    if from_start {
                        plot.adjoins(next)
                    } else {
                        next.adjoins(&plot)
                    }
                });
                (adjoins && !plot.overlaps(kept) && clear(n, &plot)).then_some(plot)
            })
        };
        let length = |plots: &[Plot]| match plots {
            [first, .., last] => last.along.1 - first.along.0,
            [plot] => plot.width(),
            [] => 0,
        };

        // The place of the first lot of the longest part, and its lots.
        let mut longest: (usize, Vec<Plot>) = (0, Vec::new());
        for k in 0..=blocked.len() {
            let before = k.checked_sub(1).map(|k| blocked[k]);
            let after = blocked.get(k).copied();
            let run = before.map_or(0, |n| n + 1)..after.unwrap_or(lots.len());
            let most = before.unwrap_or(run.start)..after.map_or(run.end, |n| n + 1);
            if length(&lots[most]) <= length(&longest.1) {
                continue;
            }
            let run_lots = &lots[run.clone()];
            let mut first = before.and_then(|n| narrowed(n, true, run_lots));
            let mut last = after.and_then(|n| narrowed(n, false, run_lots));
            if let (Some(a), Some(b)) = (&first, &last)
                && (a.overlaps(std::slice::from_ref(b)) || (run.is_empty() && !a.adjoins(b)))
            {
                if a.width() < b.width() {
                    first = None;
                } else {
                    last = None;
                }
            }
            let start = match (&first, before) {
                (Some(_), Some(n)) => n,
                _ => run.start,
            };
            let kept = run_lots.iter().cloned();
            let plots: Vec<Plot> = first.into_iter().chain(kept).chain(last).collect();
            if length(&plots) > length(&longest.1) {
                longest = (start, plots);
            }
        }
        for &n in &blocked {
            if lots[n].width() <= length(&longest.1) {
                continue;
            }
            // Of the parts of the lot, each is moved along if it is blocked and made wider if it is
            // not, so the widest that is clear is among them.
            let (mut from, end) = lots[n].along;
            let mut to = from + (end - from) % 2;
            loop {
                let part = street.lot((from, to), lots[n].depth);
                let judged = match &part {
                    Ok(plot) => judge(n, plot),
                    Err(Fault::Narrow) => Judged::TooSmall,
                    Err(_) => Judged::Blocked,
                };
                if judged == Judged::Blocked {
                    from += 2;
                    continue;
                }
                if let Ok(plot) = part
                    && judged == Judged::Clear
                    && plot.width() > length(&longest.1)
                {
                    longest = (n, vec![plot]);
                }
                if to == end {
                    break;
                }
                to += 2;
            }
        }

        let (first, plots) = longest;
        if plots.is_empty() {
            return Err(Refusal {
                lot: lots.len().saturating_sub(1),
                fault: Fault::NoRoom,
            });
        }
        Self::of(street, first, plots)
    }

    /// The strip of the lots `plots`, of which there is at least one and the first is in the place
    /// `first`.
    fn of(street: &Frontage<'_>, first: usize, plots: Vec<Plot>) -> Result<Self, Refusal> {
        let mut ring: Vec<Point> = plots.iter().flat_map(|p| p.front.clone()).collect();
        for plot in plots.iter().rev() {
            let rear = [plot.end.back(plot.depth), plot.start.back(plot.depth)];
            ring.extend(rear.into_iter().flatten());
        }
        ring.dedup();
        wind(&mut ring, street.side);
        if check_ring(&ring).is_err() {
            return Err(Refusal {
                lot: first + plots.len().saturating_sub(1),
                fault: Fault::TooTight,
            });
        }
        Ok(Self { ring, first, plots })
    }
}

#[cfg(test)]
mod tests {
    use tenure_core::geom::{on_segment, twice_area};

    use super::*;
    use crate::line::{Step, trace};

    /// A street that runs east, curves to the north-east and goes on straight.
    fn street() -> Line {
        let points = [(0, 0), (600, 0), (1010, 72), (1371, 281), (1831, 667)];
        let points = points.map(|(x, y)| Point::new(x, y));
        let steps = [Step::Straight, Step::Curved, Step::Curved, Step::Straight];
        Line::new(&trace(&points, &steps).unwrap().concat()).unwrap()
    }

    /// The lots of the sizes `sizes` along a street of one width.
    fn cut(
        line: &Line,
        side: Side,
        width: u32,
        from: u32,
        sizes: &[Size],
    ) -> Result<Strip, Refusal> {
        let widths = &[(line.length(), width)];
        Strip::cut(&Frontage { line, side, widths }, from, sizes)
    }

    /// A line through `points`.
    fn straight(points: &[(i32, i32)]) -> Line {
        let points: Vec<Point> = points.iter().map(|&(x, y)| Point::new(x, y)).collect();
        Line::new(&points).unwrap()
    }

    /// Lots of several widths and depths, about 190 m in all.
    fn sizes() -> Vec<Size> {
        let (widths, depths) = ([75, 85, 100, 70], [300, 250, 350, 350, 280]);
        (0..23)
            .map(|i| Size {
                width: widths[i % widths.len()],
                depth: depths[i % depths.len()],
            })
            .collect()
    }

    fn refusal(line: &Line, side: Side, from: u32, sizes: &[(u32, u32)]) -> (usize, Fault) {
        let sizes: Vec<Size> = sizes
            .iter()
            .map(|&(width, depth)| Size { width, depth })
            .collect();
        let refusal = cut(line, side, 60, from, &sizes).unwrap_err();
        (refusal.lot, refusal.fault)
    }

    #[test]
    fn lots_tile_their_strip_on_both_sides_of_a_curve() {
        for side in [Side::Left, Side::Right] {
            let strip = cut(&street(), side, 60, 40, &sizes()).unwrap();
            assert_eq!(strip, cut(&street(), side, 60, 40, &sizes()).unwrap());
            check_ring(&strip.ring).unwrap();
            let mut area = 0;
            for (i, plot) in strip.plots.iter().enumerate() {
                check_ring(&plot.ring).unwrap();
                assert!(ring_contains(&strip.ring, &plot.ring));
                area += twice_area(&plot.ring);
                for other in &strip.plots[..i] {
                    assert!(!rings_overlap(&plot.ring, &other.ring));
                }
            }
            assert_eq!(area, twice_area(&strip.ring));
        }
    }

    #[test]
    fn neighbours_share_a_party_wall_exactly() {
        for side in [Side::Left, Side::Right] {
            let strip = cut(&street(), side, 60, 40, &sizes()).unwrap();
            let mut depths = [90, 120, 105].into_iter().cycle();
            let footprints: Vec<Vec<Point>> = strip
                .plots
                .iter()
                .map(|plot| plot.footprint(depths.next().unwrap()).unwrap())
                .collect();
            for (pair, plots) in footprints.windows(2).zip(strip.plots.windows(2)) {
                assert!(pair.iter().all(|footprint| footprint.len() == 4));
                assert!(ring_contains(&plots[0].ring, &pair[0]));
                let front = plots[1].start.front;
                assert!(pair.iter().all(|footprint| footprint.contains(&front)));
                // The back corner of the shallower building is on the wall of the deeper.
                let back = |footprint: &[Point]| {
                    let on_side = |p: &&Point| **p != front && in_line(plots[1].start, **p);
                    *footprint.iter().find(on_side).unwrap()
                };
                let (a, b) = (back(&pair[0]), back(&pair[1]));
                assert!(on_segment(a, front, b) || on_segment(b, front, a));
            }
        }
    }

    #[test]
    fn a_building_can_reach_the_rear_of_a_lot_on_a_curve() {
        // The rear corners of this lot are 6 dm nearer to the street than its depth, and so is its rear.
        let p = Point::new;
        let ring = vec![p(0, 0), p(100, 0), p(121, 294), p(-21, 294)];
        let plot = Plot {
            ring: ring.clone(),
            along: (0, 100),
            depth: 300,
            side: Side::Left,
            start: Cut {
                front: ring[0],
                step: (-1, 14),
            },
            end: Cut {
                front: ring[1],
                step: (1, 14),
            },
            front: vec![ring[0], ring[1]],
        };
        let half = plot.footprint_within((50, 100), (150, 300)).unwrap();
        assert!(ring_contains(&ring, &half) && half.contains(&ring[2]));
        assert!(half.contains(&p(50, 294)), "{half:?}");
        for side in [Side::Left, Side::Right] {
            let strip = cut(&street(), side, 60, 40, &sizes()).unwrap();
            for plot in &strip.plots {
                for along in [(0, 35), (20, 55), (35, plot.width())] {
                    // On the inside of the curve, one can be too narrow at the rear.
                    match plot.footprint_within(along, (150, plot.depth)) {
                        Ok(building) => assert!(ring_contains(&plot.ring, &building)),
                        Err(fault) => assert_eq!(fault, Fault::Narrow, "{along:?} of {plot:?}"),
                    }
                }
            }
        }
    }

    #[test]
    fn rounding_does_not_make_the_least_building_too_narrow() {
        let line = straight(&[(0, 0), (710, 700)]);
        let size = Size {
            width: 100,
            depth: 150,
        };
        for side in [Side::Left, Side::Right] {
            let strip = cut(&line, side, 60, 100, &[size]).unwrap();
            for from in 0..=70 {
                let least = strip.plots[0].footprint_within((from, from + 30), (0, 60));
                assert!(least.is_ok(), "{from}: {least:?}");
                let narrow = strip.plots[0].footprint_within((from, from + 28), (0, 60));
                assert_eq!(narrow, Err(Fault::Narrow), "{from}");
            }
        }
    }

    /// Whether `p` is a whole number of steps along `cut`.
    fn in_line(cut: Cut, p: Point) -> bool {
        let (x, y) = (p.x - cut.front.x, p.y - cut.front.y);
        x * cut.step.1 == y * cut.step.0
    }

    #[test]
    fn a_step_lies_within_about_two_degrees_of_any_direction() {
        for i in 0..3600 {
            let angle = f64::from(i).to_radians() / 10.0;
            let wanted = (angle.cos() * 1e6, angle.sin() * 1e6);
            let (x, y) = nearest_step((wanted.0 as i64, wanted.1 as i64), LONGEST_STEP);
            let (x, y) = (f64::from(x), f64::from(y));
            assert!(x.hypot(y) <= 15.0);
            let off = (x * wanted.1 - y * wanted.0).atan2(x * wanted.0 + y * wanted.1);
            assert!(off.abs().to_degrees() < 2.1, "{} at {i}", off.to_degrees());
        }
        assert_eq!(nearest_step((0, 700), LONGEST_STEP), (0, 1));
        assert_eq!(nearest_step((-500, 0), LONGEST_STEP), (-1, 0));
        assert_eq!(nearest_step((-600, 200), LONGEST_STEP), (-3, 1));
    }

    #[test]
    fn lots_on_a_straight_street_along_an_axis_are_rectangles() {
        let line = straight(&[(0, 0), (500, 0)]);
        let sizes = [(100, 251), (80, 300)].map(|(width, depth)| Size { width, depth });
        let strip = cut(&line, Side::Right, 50, 20, &sizes).unwrap();
        let ring = |points: &[(i32, i32)]| -> Vec<Point> {
            points.iter().map(|&(x, y)| Point::new(x, y)).collect()
        };
        let expected = ring(&[(20, -276), (120, -276), (120, -25), (20, -25)]);
        assert_eq!(strip.plots[0].ring, expected);
        let footprint = strip.plots[1].footprint(95).unwrap();
        let expected = ring(&[(120, -120), (200, -120), (200, -25), (120, -25)]);
        assert_eq!(footprint, expected);
        assert_eq!(strip.plots[0].point(30, 40), Some(Point::new(50, -65)));
        assert_eq!(strip.plots[0].point(101, 40), None);
        assert_eq!(strip.plots[0].point(30, 252), None);
    }

    #[test]
    fn every_point_of_a_slanted_lot_can_be_found_on_it() {
        let line = straight(&[(0, 0), (700, 310)]);
        for side in [Side::Left, Side::Right] {
            for start in 0..20 {
                let size = Size {
                    width: 60,
                    depth: 93 + start,
                };
                let strip = cut(&line, side, 60, 100 + start, &[size]).unwrap();
                let plot = &strip.plots[0];
                let depth = plot.rounded_depth();
                assert!(depth.abs_diff(size.depth) <= 8);
                for back in 0..=depth {
                    for along in [0, 1, 30, 59, 60] {
                        let point = plot.point(along, back).unwrap();
                        assert_ne!(locate(point, &plot.ring), Location::Outside);
                    }
                }
                assert_eq!(plot.point(30, depth + 20), None);
            }
        }
    }

    #[test]
    fn ordinary_lots_fit_along_the_narrowest_lanes() {
        // Bends of two or three degrees, as a curve's pieces make.
        let line = straight(&[
            (0, 0),
            (97, 41),
            (190, 87),
            (287, 128),
            (380, 172),
            (475, 218),
        ]);
        for side in [Side::Left, Side::Right] {
            for width in [9, 10, 12, 16] {
                for from in 0..40 {
                    let sizes = [Size {
                        width: 60,
                        depth: 150,
                    }; 7];
                    cut(&line, side, width, from, &sizes).unwrap();
                }
            }
        }
    }

    #[test]
    fn a_front_bends_outwards_round_a_corner_and_a_building_there_keeps_four_corners() {
        // A left turn of about 53°, so that the lots on the left are inside it.
        let line = straight(&[(0, 0), (500, 0), (800, 400)]);
        let size = Size {
            width: 200,
            depth: 100,
        };
        let strip = cut(&line, Side::Left, 60, 400, &[size]).unwrap();
        assert_eq!(strip.plots[0].ring.len(), 5);
        let footprint = strip.plots[0].footprint(60).unwrap();
        assert_eq!(footprint.len(), 4);
        assert!(ring_contains(&strip.plots[0].ring, &footprint));
        // On the other side, the front would bend inwards.
        let inwards = refusal(&line, Side::Right, 400, &[(200, 100)]);
        assert_eq!(inwards, (0, Fault::BendsInward));
    }

    #[test]
    fn lots_that_do_not_fit_are_refused() {
        let line = straight(&[(0, 0), (500, 0)]);
        let refused = |sizes: &[(u32, u32)]| refusal(&line, Side::Left, 0, sizes);
        assert_eq!(refused(&[(60, 250), (29, 250)]), (1, Fault::Narrow));
        assert_eq!(refused(&[(60, 29)]), (0, Fault::Shallow));
        assert_eq!(refused(&[(60, 250), (441, 250)]), (1, Fault::BeyondEnd));
        assert_eq!(refused(&[(60, u32::MAX)]), (0, Fault::BeyondLimit));
        // The sides of lots inside a right angle meet at 45° to the street.
        let corner = straight(&[(0, 0), (500, 0), (500, 500)]);
        let sharp = refusal(&corner, Side::Left, 300, &[(200, 60)]);
        assert_eq!(sharp, (0, Fault::Sharp));
    }

    #[test]
    fn a_curve_too_tight_for_its_lots_is_refused() {
        // Half a turn of 15 m radius, whose lots are 30 m deep and so meet behind its middle.
        let points = [(0, 0), (300, 0), (450, 150), (300, 300), (0, 300)];
        let points = points.map(|(x, y)| Point::new(x, y));
        let steps = [Step::Straight, Step::Curved, Step::Curved, Step::Straight];
        let line = Line::new(&trace(&points, &steps).unwrap().concat()).unwrap();
        let (_, fault) = refusal(&line, Side::Left, 300, &[(80, 300); 5]);
        assert_eq!(fault, Fault::TooTight);
        // Narrow lots on the outside have room.
        let sizes = [Size {
            width: 45,
            depth: 300,
        }; 9];
        cut(&line, Side::Right, 60, 300, &sizes).unwrap();
    }

    #[test]
    fn lots_step_back_where_a_street_widens() {
        // Along an axis, along a slant with steps of 15 dm, and along one with steps of 5 dm.
        for (x, y) in [(1000, 0), (980, 200), (800, 600)] {
            let line = straight(&[(0, 0), (x, y)]);
            let sizes = [Size {
                width: 100,
                depth: 200,
            }; 8];
            for (side, first, second) in [
                (Side::Left, 40, 80),
                (Side::Left, 80, 40),
                (Side::Right, 24, 55),
            ] {
                let widths = &[(500, first), (2000, second)];
                let street = Frontage {
                    line: &line,
                    side,
                    widths,
                };
                // A lot ends where the width changes, and then one has it in its middle.
                for from in [100, 150] {
                    let strip = Strip::cut(&street, from, &sizes).unwrap();
                    let area: i128 = strip.plots.iter().map(|p| twice_area(&p.ring)).sum();
                    assert_eq!(area, twice_area(&strip.ring));
                    for pair in strip.plots.windows(2) {
                        let (a, b) = (pair[0].end, pair[1].start);
                        assert_eq!(a.step, b.step);
                        assert!(in_line(a, b.front));
                        if pair[0].along.1 != 500 {
                            continue;
                        }
                        // The fronts are as far apart as the street's edges, to within a step.
                        let apart = squared_distance(a.front, b.front).isqrt();
                        let edges = u64::from(first.abs_diff(second) / 2);
                        assert!(apart + 5 >= edges && apart <= edges + 10, "{apart}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_front_is_set_back_within_reach_of_the_edge_of_a_narrow_lane() {
        // Steps of 15 dm would leave the lot at 743, where the lane is 12 dm wide, 11 dm past the
        // edge of the stretch 19 dm wide.
        let line = straight(&[(0, 0), (700, 250), (1400, 500)]);
        let widths = &[(743, 12), (1487, 19)];
        let street = Frontage {
            line: &line,
            side: Side::Left,
            widths,
        };
        for from in [743, 723] {
            let plot = street.lot((from, from + 80), 200).unwrap();
            for p in [plot.start.front, plot.end.front] {
                let (a, b) = (Point::new(0, 0), Point::new(1400, 500));
                let distance = squared_distance_to_segment(p, a, b);
                assert!(!distance.is_within(5) && distance.is_within(19), "{p:?}");
            }
            let before = street.lot((from - 80, from), 200).unwrap();
            assert_eq!(before.end.step, plot.start.step);
            assert!(in_line(before.end, plot.start.front));
        }
    }

    #[test]
    fn a_strip_past_a_change_of_width_greater_than_its_depth_is_refused_there() {
        let line = straight(&[(0, 0), (1000, 0)]);
        let widths = &[(400, 40), (1000, 400)];
        let street = Frontage {
            line: &line,
            side: Side::Left,
            widths,
        };
        let size = |depth| Size { width: 100, depth };
        let refused = Strip::cut(&street, 0, &[size(150); 10]).unwrap_err();
        assert_eq!((refused.lot, refused.fault), (4, Fault::Apart));
        assert!(Strip::cut(&street, 0, &[size(200); 10]).is_ok());
    }

    /// The lots left of a strip of lots of the widths `widths` and the depth 150, from the distance
    /// `from` along a straight street 1000 dm long with the stretches `stretches`, where `clear`
    /// holds for the distances at which a lot starts and ends: the place of the first, and where
    /// each starts and ends.
    fn fitted(
        stretches: &[(u32, u32)],
        from: u32,
        widths: &[u32],
        clear: impl Fn(u32, u32) -> bool,
    ) -> Result<(usize, Vec<(u32, u32)>), Refusal> {
        let line = straight(&[(0, 0), (1000, 0)]);
        let street = Frontage {
            line: &line,
            side: Side::Left,
            widths: stretches,
        };
        let sizes = widths.iter().map(|&width| Size { width, depth: 150 });
        let lots = Strip::lots(&street, from, &sizes.collect::<Vec<_>>())?;
        let strip = Strip::fit(&street, &lots, |n, plot| {
            assert!(lots[n].along.0 <= plot.along.0 && plot.along.1 <= lots[n].along.1);
            if clear(plot.along.0, plot.along.1) {
                Judged::Clear
            } else {
                Judged::Blocked
            }
        })?;
        check_ring(&strip.ring).unwrap();
        let area: i128 = strip.plots.iter().map(|p| twice_area(&p.ring)).sum();
        assert_eq!(area, twice_area(&strip.ring));
        Ok((strip.first, strip.plots.iter().map(|p| p.along).collect()))
    }

    /// A street of one width.
    const EVEN: &[(u32, u32)] = &[(1000, 60)];

    #[test]
    fn a_strip_keeps_its_longest_clear_part() {
        // Lots that lie between `from` and `to` along the street.
        let within =
            |from: u32, to: u32| fitted(EVEN, 0, &[100; 10], move |a, b| from <= a && b <= to);
        let expected = vec![(130, 200), (200, 300), (300, 400), (400, 440)];
        assert_eq!(within(130, 440), Ok((1, expected)));
        // A lot that would be left less than 3 m wide is left out.
        assert_eq!(within(180, 420), Ok((2, vec![(200, 300), (300, 400)])));
        assert_eq!(within(180, 210).unwrap_err().fault, Fault::NoRoom);
        // Nothing is left out of a strip that is clear.
        assert_eq!(within(0, 1000).unwrap().1.len(), 10);
        // Something crosses the strip.
        let crossed = |from: u32, to: u32| {
            fitted(EVEN, 0, &[100; 10], move |a, b| b <= from || to <= a).unwrap()
        };
        let (first, lots) = crossed(640, 680);
        assert_eq!((first, lots.len(), lots[6]), (0, 7, (600, 640)));
        let (first, lots) = crossed(320, 360);
        assert_eq!((first, lots.len(), lots[0]), (3, 7, (360, 400)));
    }

    #[test]
    fn lots_are_narrowed_where_none_is_clear_as_described() {
        let within = |widths: &[u32], from: u32, to: u32| {
            fitted(EVEN, 0, widths, move |a, b| from <= a && b <= to)
        };
        // One lot keeps its middle.
        assert_eq!(within(&[600], 20, 580), Ok((0, vec![(20, 580)])));
        assert_eq!(within(&[601], 20, 580), Ok((0, vec![(20, 579)])));
        assert_eq!(within(&[600], 20, 600), Ok((0, vec![(20, 600)])));
        // Two lots each lose their outer side.
        let expected = vec![(30, 200), (200, 370)];
        assert_eq!(within(&[200, 200], 30, 370), Ok((0, expected)));
        // The middle of the second lot is wider than the first.
        let clear = |a, b| b <= 80 || (100 <= a && b <= 500);
        let middle = fitted(EVEN, 0, &[80, 500], clear);
        assert_eq!(middle, Ok((1, vec![(100, 500)])));
    }

    #[test]
    fn a_part_too_small_for_what_is_on_it_is_made_wider() {
        let line = straight(&[(0, 0), (1000, 0)]);
        let street = Frontage {
            line: &line,
            side: Side::Left,
            widths: EVEN,
        };
        let size = Size {
            width: 200,
            depth: 150,
        };
        let lots = Strip::lots(&street, 0, &[size]).unwrap();
        let fitted = |least: u32| {
            Strip::fit(&street, &lots, |_, plot| {
                if plot.along.0 < 20 || 180 < plot.along.1 {
                    Judged::Blocked
                } else if plot.width() < least {
                    Judged::TooSmall
                } else {
                    Judged::Clear
                }
            })
        };
        assert_eq!(fitted(70).unwrap().plots[0].along, (20, 180));
        assert_eq!(fitted(160).unwrap().plots[0].along, (20, 180));
        assert_eq!(fitted(161).unwrap_err().fault, Fault::NoRoom);
    }

    #[test]
    fn a_narrowed_lot_that_would_part_from_its_neighbour_is_left_out() {
        // The second lot fronts the narrow stretch and the wide one after it. Without its far end
        // its front would be 180 dm nearer the street than the first's, which is 150 dm deep.
        let stretches = &[(300, 400), (350, 40), (1000, 400)];
        let clear = |to: u32| fitted(stretches, 200, &[100, 100], move |_, b| b <= to);
        assert_eq!(clear(350), Ok((0, vec![(200, 300)])));
        assert_eq!(clear(390), Ok((0, vec![(200, 300), (300, 390)])));
    }
}
