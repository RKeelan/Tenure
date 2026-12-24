//! Directions on the plane, by the 16 points of the compass.

use tenure_core::geom::Point;

/// The points of the compass.
pub(super) const POINTS: usize = 16;

/// The lines through opposite points of the compass.
pub(super) const LINES: usize = POINTS / 2;

/// The slope from an axis of the point next to it, in millionths: √2 − 1.
const NEXT: u64 = 414_214;

/// A direction between two neighbouring points of the compass, which are counted from east by
/// north. The opposite direction is between the opposite points, and as far from each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Direction {
    /// The points, the one nearer to an axis first.
    pub points: [usize; 2],
    /// How far it is from the first point, of `whole`, by its slope from the axis.
    pub part: u64,
    /// How far the second point is from the first.
    pub whole: u64,
}

impl Direction {
    /// The direction from `a` to `b`, or east if they are one point.
    pub fn new(a: Point, b: Point) -> Self {
        let x = i64::from(b.x) - i64::from(a.x);
        let y = i64::from(b.y) - i64::from(a.y);
        let (across, up) = (x.unsigned_abs(), y.unsigned_abs());
        // The nearest axis, and whether the direction is on the side of it that is counted next.
        let (axis, next) = if across >= up {
            if x >= 0 { (0, y >= 0) } else { (8, y <= 0) }
        } else if y >= 0 {
            (4, x <= 0)
        } else {
            (12, x >= 0)
        };
        let point = |steps: usize| {
            let steps = if next { steps } else { POINTS - steps };
            (axis + steps) % POINTS
        };
        let (large, small) = (across.max(up).max(1), 1_000_000 * across.min(up));
        if small <= NEXT * large {
            Self {
                points: [point(0), point(1)],
                part: small,
                whole: NEXT * large,
            }
        } else {
            Self {
                points: [point(1), point(2)],
                part: small - NEXT * large,
                whole: (1_000_000 - NEXT) * large,
            }
        }
    }

    /// The nearer of its two points.
    pub fn nearest(self) -> usize {
        self.points[usize::from(2 * self.part > self.whole)]
    }

    /// A value in between those of its two points, in proportion, rounded to the nearest with halves
    /// up.
    pub fn blend(self, [first, second]: [i128; 2]) -> i128 {
        let (part, whole) = (i128::from(self.part), i128::from(self.whole));
        let sum = first * (whole - part) + second * part;
        (2 * sum + whole).div_euclid(2 * whole)
    }

    /// The lines that its two points are on.
    pub fn lines(self) -> [usize; 2] {
        self.points.map(|point| point % LINES)
    }
}
