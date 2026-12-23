//! Whole-number geometry that the cutting of blocks needs: lines set off to one side, and the first
//! edge of a ring that a line meets.

use tenure_core::geom::{Point, squared_distance_to_segment};

use crate::line::{Vector, between, checked, round_div};

/// The parts in which the length of a unit vector is held.
pub(super) const UNIT: i128 = 1 << 20;

/// The vector of the length 1, in parts of [`UNIT`], with the direction of `v`, which is not zero.
pub(super) fn unit(v: Vector) -> Vector {
    let length = ((v.0 * v.0 + v.1 * v.1) << 40).isqrt().max(1);
    (round_div(v.0 << 40, length), round_div(v.1 << 40, length))
}

/// `v` turned a quarter turn to the left.
pub(super) fn left(v: Vector) -> Vector {
    (-v.1, v.0)
}

pub(super) fn dot(u: Vector, v: Vector) -> i128 {
    u.0 * v.0 + u.1 * v.1
}

pub(super) fn cross(u: Vector, v: Vector) -> i128 {
    u.0 * v.1 - u.1 * v.0
}

/// The length of `v`, rounded down.
pub(super) fn length(v: Vector) -> u32 {
    u32::try_from(dot(v, v).isqrt()).unwrap_or(u32::MAX)
}

/// The point `by` decimetres from `p` in the direction `along`, a vector that [`unit`] gives. It is
/// `None` beyond the coordinate limit.
pub(super) fn moved(p: Point, along: Vector, by: i128) -> Option<Point> {
    let part = |from: i32, along: i128| i128::from(from) + round_div(along * by, UNIT);
    checked(part(p.x, along.0), part(p.y, along.1))
}

/// Whether a line that runs along `u` and then along `v` turns by no more than 30°.
pub(super) fn is_gentle(u: Vector, v: Vector) -> bool {
    dot(u, v) > 0 && 3 * cross(u, v) * cross(u, v) <= dot(u, v) * dot(u, v)
}

/// The edges of `ring`, the last of which runs from its last point to its first.
pub(super) fn edges(ring: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    ring.iter()
        .copied()
        .zip(ring.iter().copied().cycle().skip(1))
}

/// Where a line first meets a ring.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hit {
    /// The place of the edge that it meets.
    pub(super) edge: usize,
    /// The nearest whole point to where it meets it.
    pub(super) at: Point,
    /// How many times its direction the line runs to get there, as a fraction whose denominator is
    /// above 0.
    pub(super) times: (i128, i128),
}

/// Where the line from `from` in the direction `along` first meets `ring`. Edges within a decimetre
/// of `from` do not count, so it can start on the ring.
pub(super) fn shoot(ring: &[Point], from: Point, along: Vector) -> Option<Hit> {
    let mut first: Option<Hit> = None;
    for (edge, (a, b)) in edges(ring).enumerate() {
        let (to, way) = (between(from, a), between(a, b));
        let (mut over, mut times, mut part) = (cross(along, way), cross(to, way), cross(to, along));
        if over < 0 {
            (over, times, part) = (-over, -times, -part);
        }
        if over == 0 || times <= 0 || part < 0 || part > over {
            continue;
        }
        if first.is_some_and(|hit| hit.times.0 * over <= times * hit.times.1)
            || squared_distance_to_segment(from, a, b).is_within(1)
        {
            continue;
        }
        let reach = |from: i32, along: i128| i128::from(from) + round_div(along * times, over);
        let at = checked(reach(from.x, along.0), reach(from.y, along.1))?;
        first = Some(Hit {
            edge,
            at,
            times: (times, over),
        });
    }
    first
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_stops_at_the_first_edge_it_meets() {
        let ring = [(0, 0), (100, 0), (100, 100), (0, 101)].map(|(x, y)| Point::new(x, y));
        let hit = shoot(&ring, Point::new(50, 0), (0, 7)).unwrap();
        assert_eq!((hit.edge, hit.at), (2, Point::new(50, 101)));
        assert_eq!(hit.times.0 / hit.times.1, 14);
        assert!(shoot(&ring, Point::new(50, 0), (0, -1)).is_none());
        // A line can leave from a corner.
        let hit = shoot(&ring, Point::new(0, 0), (1, 1)).unwrap();
        assert_eq!(hit.at, Point::new(100, 100));
    }

    #[test]
    fn vectors_are_turned_and_measured() {
        assert_eq!(unit((-30, 40)), (-629_146, 838_861));
        let p = moved(Point::new(1, 1), left(unit((3, 4))), 50);
        assert_eq!(p, Some(Point::new(-39, 31)));
        assert!(is_gentle((100, 0), (100, 57)) && !is_gentle((100, 0), (100, 58)));
        assert!(!is_gentle((100, 0), (-100, 0)));
    }
}
