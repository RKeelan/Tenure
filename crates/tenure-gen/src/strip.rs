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
const LONGEST_STEP: i32 = 15;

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
    fn new(line: &Line, side: Side, half: u32, offset: u32) -> Option<Self> {
        let front = line.beside(offset, side, half)?;
        let (x, y) = line.heading(offset);
        let back = if side == Side::Left { (-y, x) } else { (y, -x) };
        let step = nearest_step(back);
        Some(Self { front, step })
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
        let steps = i64::try_from(self.steps(depth)).ok()?;
        let along = |from: i32, step: i32| i32::try_from(i64::from(from) + i64::from(step) * steps);
        let point = Point::new(
            along(self.front.x, self.step.0).ok()?,
            along(self.front.y, self.step.1).ok()?,
        );
        point.is_within_limit().then_some(point)
    }
}

/// The whole-number vector no longer than [`LONGEST_STEP`] that lies nearest in direction to
/// `wanted`. It is the shortest of those that lie equally near on one side.
fn nearest_step(wanted: (i64, i64)) -> (i32, i32) {
    let (x, y) = (i128::from(wanted.0), i128::from(wanted.1));
    let mut best: Option<(i128, i128, (i32, i32))> = None;
    for a in -LONGEST_STEP..=LONGEST_STEP {
        for b in -LONGEST_STEP..=LONGEST_STEP {
            let (u, v) = (i128::from(a), i128::from(b));
            let (dot, cross) = (u * x + v * y, (u * y - v * x).abs());
            if a * a + b * b > LONGEST_STEP * LONGEST_STEP || dot <= 0 {
                continue;
            }
            // The tangents of the angles from `wanted` are `cross / dot`.
            let nearer = best.is_none_or(|(best_cross, best_dot, step)| {
                let (this, that) = (cross * best_dot, best_cross * dot);
                this < that || (this == that && a * a + b * b < step.0 * step.0 + step.1 * step.1)
            });
            if nearer {
                best = Some((cross, dot, (a, b)));
            }
        }
    }
    best.map_or((0, 1), |(_, _, step)| step)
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
        let quad = quad(start, end, depth, side)?;
        let whole: Vec<Point> = [vec![start.front], edge, vec![end.front]].concat();
        let mut front = vec![start.front];
        follow(&whole, &mut front);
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

    /// The footprint of a building the width of the lot, standing at the street and `depth`
    /// decimetres deep, which is no more than the lot's depth. It has four corners, the two at the
    /// street being the lot's own, and shares its sides with those of the neighbouring buildings.
    ///
    /// # Errors
    ///
    /// What is wrong with the building.
    pub fn footprint(&self, depth: u32) -> Result<Vec<Point>, Fault> {
        quad(self.start, self.end, depth.min(self.depth), self.side)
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

/// The four corners of the land between `start` and `end`, `depth` back from the street,
/// counter-clockwise, if it is wide and deep enough and no corner is too sharp.
fn quad(start: Cut, end: Cut, depth: u32, side: Side) -> Result<Vec<Point>, Fault> {
    if depth < LEAST_SIZE {
        return Err(Fault::Shallow);
    }
    let (Some(first), Some(last)) = (start.back(depth), end.back(depth)) else {
        return Err(Fault::BeyondLimit);
    };
    let mut ring = vec![start.front, end.front, last, first];
    wind(&mut ring, side);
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
    let least = u64::from(LEAST_SIZE) * u64::from(LEAST_SIZE);
    if squared_distance(start.front, end.front) < least || squared_distance(first, last) < least {
        return Err(Fault::Narrow);
    }
    // The tangent of 60° is the root of 3.
    let sharp = |&(cross, dot): &(i128, i128)| dot > 0 && cross * cross < 3 * dot * dot;
    if corners.iter().any(sharp) {
        return Err(Fault::Sharp);
    }
    Ok(ring)
}

/// Adds to `kept` those of the points between the first and last of `edge` that a line from the one
/// to the other needs to pass through to stay within [`FRONT_REACH`] of them
/// all.
fn follow(edge: &[Point], kept: &mut Vec<Point>) {
    let [first, between @ .., last] = edge else {
        return;
    };
    let furthest = between
        .iter()
        .enumerate()
        .map(|(i, &p)| (squared_distance_to_segment(p, *first, *last), i + 1))
        .max_by_key(|&(distance, _)| distance);
    if let Some((distance, i)) = furthest
        && !distance.is_within(FRONT_REACH)
    {
        follow(&edge[..=i], kept);
        kept.push(edge[i]);
        follow(&edge[i..], kept);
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

/// A row of lots along one side of a street, with no other row behind it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Strip {
    /// Its ring, counter-clockwise: the fronts of its lots, and their rears.
    pub ring: Vec<Point>,
    /// Its lots, in order along the street.
    pub plots: Vec<Plot>,
}

impl Strip {
    /// Cuts a strip along the side `side`, left or right, of a street `width` decimetres wide with
    /// the centreline `line`, starting at the distance `from` along it, into lots of the sizes
    /// `sizes`.
    ///
    /// Every lot is a convex shape whose front follows the street's edge. The lots tile the strip
    /// exactly.
    ///
    /// # Errors
    ///
    /// A [`Refusal`] naming the first lot that cannot be laid out.
    pub fn cut(
        line: &Line,
        side: Side,
        width: u32,
        from: u32,
        sizes: &[Size],
    ) -> Result<Self, Refusal> {
        let half = width.div_ceil(2);
        let mut plots: Vec<Plot> = Vec::with_capacity(sizes.len());
        let mut at = from;
        for (lot, size) in sizes.iter().enumerate() {
            let refuse = |fault| Refusal { lot, fault };
            if size.width < LEAST_SIZE {
                return Err(refuse(Fault::Narrow));
            }
            let end = at
                .checked_add(size.width)
                .filter(|&end| end <= line.length())
                .ok_or(refuse(Fault::BeyondEnd))?;
            let cut = |offset| Cut::new(line, side, half, offset).ok_or(refuse(Fault::BeyondLimit));
            let edge = line
                .bends(at, end)
                .map(|offset| line.beside(offset, side, half))
                .collect::<Option<Vec<_>>>()
                .ok_or(refuse(Fault::BeyondLimit))?;
            let street: Vec<Point> = std::iter::once(at)
                .chain(line.bends(at, end))
                .chain([end])
                .filter_map(|offset| line.beside(offset, Side::Centre, 0))
                .collect();
            let cuts = (cut(at)?, cut(end)?);
            let plot = Plot::new(cuts, (at, end), size.depth, side, edge, &street, width)
                .map_err(refuse)?;
            if plots.iter().any(|p| rings_overlap(&p.ring, &plot.ring)) {
                return Err(refuse(Fault::TooTight));
            }
            plots.push(plot);
            at = end;
        }
        let mut ring: Vec<Point> = plots.iter().flat_map(|p| p.front.clone()).collect();
        for plot in plots.iter().rev() {
            let rear = [plot.end.back(plot.depth), plot.start.back(plot.depth)];
            ring.extend(rear.into_iter().flatten());
        }
        ring.dedup();
        wind(&mut ring, side);
        if check_ring(&ring).is_err() {
            return Err(Refusal {
                lot: sizes.len().saturating_sub(1),
                fault: Fault::TooTight,
            });
        }
        Ok(Self { ring, plots })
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
        let refusal = Strip::cut(line, side, 60, from, &sizes).unwrap_err();
        (refusal.lot, refusal.fault)
    }

    #[test]
    fn lots_tile_their_strip_on_both_sides_of_a_curve() {
        for side in [Side::Left, Side::Right] {
            let strip = Strip::cut(&street(), side, 60, 40, &sizes()).unwrap();
            assert_eq!(
                strip,
                Strip::cut(&street(), side, 60, 40, &sizes()).unwrap()
            );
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
            let strip = Strip::cut(&street(), side, 60, 40, &sizes()).unwrap();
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
            let (x, y) = nearest_step((wanted.0 as i64, wanted.1 as i64));
            let (x, y) = (f64::from(x), f64::from(y));
            assert!(x.hypot(y) <= 15.0);
            let off = (x * wanted.1 - y * wanted.0).atan2(x * wanted.0 + y * wanted.1);
            assert!(off.abs().to_degrees() < 2.1, "{} at {i}", off.to_degrees());
        }
        assert_eq!(nearest_step((0, 700)), (0, 1));
        assert_eq!(nearest_step((-500, 0)), (-1, 0));
        assert_eq!(nearest_step((-600, 200)), (-3, 1));
    }

    #[test]
    fn lots_on_a_straight_street_along_an_axis_are_rectangles() {
        let line = straight(&[(0, 0), (500, 0)]);
        let sizes = [(100, 251), (80, 300)].map(|(width, depth)| Size { width, depth });
        let strip = Strip::cut(&line, Side::Right, 50, 20, &sizes).unwrap();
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
                let strip = Strip::cut(&line, side, 60, 100 + start, &[size]).unwrap();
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
                    Strip::cut(&line, side, width, from, &sizes).unwrap();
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
        let strip = Strip::cut(&line, Side::Left, 60, 400, &[size]).unwrap();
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
        Strip::cut(&line, Side::Right, 60, 300, &sizes).unwrap();
    }
}
