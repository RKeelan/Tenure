//! The centrelines of streets: smooth curves drawn as straight pieces between whole decimetres,
//! and points measured along a line and beside it.
//!
//! Everything is computed in whole numbers, so the same points always give the same line.

use tenure_core::geom::{
    Point, Rect, SegmentIntersection, segment_intersection, squared_distance,
    squared_distance_to_segment,
};
use tenure_core::layers::position::Side;
use tenure_core::query::piece_length;

/// How a line runs from one of its points to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Straight.
    Straight,
    /// Along a smooth curve.
    Curved,
}

/// Why a line cannot be drawn. Each step is given by its place in the line, counting from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineError {
    /// The step starts and ends at one point.
    NoLength(usize),
    /// The step is curved, and its ends are more than [`LONGEST_CURVE`] apart.
    LongCurve(usize),
    /// The step is curved, and turns by more than a right angle from a straight step beside it.
    TurnsBack(usize),
    /// The step leaves the coordinate limit.
    BeyondLimit(usize),
}

/// The furthest apart that the ends of a curved step may be, in decimetres.
pub const LONGEST_CURVE: u32 = 10_000;

/// The parts of a decimetre in which a curve's control points are held. It is a multiple of 3,
/// since a control point lies a third of a tangent from its end of the curve.
const CONTROL: i128 = 96;

/// The parts of a decimetre in which a point along a line is held until it is rounded.
pub(crate) const FINE: i128 = 1024;

/// The distance to either side of a point over which a line's direction there is measured, in
/// decimetres. The pieces of a curve are short enough for the rounding of their ends to turn them
/// by a degree or two, which this evens out.
const HEADING_REACH: u32 = 20;

/// A point or a vector in parts of a decimetre.
pub(crate) type Vector = (i128, i128);

/// `n / d` rounded to the nearest whole number, halves up, for `d` above 0.
pub(crate) fn round_div(n: i128, d: i128) -> i128 {
    (2 * n + d).div_euclid(2 * d)
}

/// Whether the straight line from `a` to `b` comes within `reach` decimetres of the one from `c` to `d`.
pub(crate) fn are_near((a, b): (Point, Point), (c, d): (Point, Point), reach: u32) -> bool {
    let is_within = |p: Point, a, b| squared_distance_to_segment(p, a, b).is_within(reach);
    // Two lines that do not cross are nearest at an end of one of them.
    let around = Rect::new(a, b).expanded(reach);
    around.intersects(&Rect::new(c, d))
        && (segment_intersection(a, b, c, d) != SegmentIntersection::Disjoint
            || is_within(a, c, d)
            || is_within(b, c, d)
            || is_within(c, a, b)
            || is_within(d, a, b))
}

/// The vector from `a` to `b`, in decimetres.
pub(crate) fn between(a: Point, b: Point) -> Vector {
    (
        i128::from(b.x) - i128::from(a.x),
        i128::from(b.y) - i128::from(a.y),
    )
}

/// The integer root of a square that is not negative.
fn root(square: i128) -> i128 {
    square.max(0).isqrt()
}

/// The point at `x` and `y`, if it is within the coordinate limit.
pub(crate) fn checked(x: i128, y: i128) -> Option<Point> {
    let point = Point::new(i32::try_from(x).ok()?, i32::try_from(y).ok()?);
    point.is_within_limit().then_some(point)
}

/// Draws the line through `points`, where `steps` says how it runs from each to the next. It gives
/// the vertices of each step, both of its ends included.
///
/// A curved step is a cubic. At a point between two curved steps, the curve's direction is midway
/// between those of the steps. Beside a straight step it is that step's direction, so the line has
/// no corner there. The tangent on each side of a point is no longer than the step on that side.
/// Through evenly spaced points, the curve is a uniform Catmull-Rom spline. However they are
/// spaced, it never turns back along a step. A curve is divided into equal parts, as few as leave no piece more than 1 dm from it, and each vertex is
/// rounded once.
///
/// # Errors
///
/// A [`LineError`] naming the first step that cannot be drawn.
///
/// # Panics
///
/// If there is not one step fewer than there are points.
pub fn trace(points: &[Point], steps: &[Step]) -> Result<Vec<Vec<Point>>, LineError> {
    assert_eq!(points.len(), steps.len() + 1, "a step joins two points");
    for (i, pair) in points.windows(2).enumerate() {
        if !pair.iter().all(|p| p.is_within_limit()) {
            return Err(LineError::BeyondLimit(i));
        }
        if pair[0] == pair[1] {
            return Err(LineError::NoLength(i));
        }
        let longest = u64::from(LONGEST_CURVE) * u64::from(LONGEST_CURVE);
        if steps[i] == Step::Curved && squared_distance(pair[0], pair[1]) > longest {
            return Err(LineError::LongCurve(i));
        }
    }
    let mut lines = Vec::with_capacity(steps.len());
    for (i, step) in steps.iter().enumerate() {
        let (a, b) = (points[i], points[i + 1]);
        lines.push(match step {
            Step::Straight => vec![a, b],
            Step::Curved => {
                let before = i.checked_sub(1).map(|j| (points[j], steps[j]));
                let after = steps.get(i + 1).map(|&step| (points[i + 2], step));
                let chord = between(a, b);
                let leaving = tangent(chord, before.map(|(p, step)| (between(p, a), step)));
                let arriving = tangent(chord, after.map(|(p, step)| (between(b, p), step)));
                let (Some(leaving), Some(arriving)) = (leaving, arriving) else {
                    return Err(LineError::TurnsBack(i));
                };
                curve(a, chord, leaving, arriving).ok_or(LineError::BeyondLimit(i))?
            }
        });
    }
    Ok(lines)
}

/// A third of the tangent, in parts of [`CONTROL`], at one end of a curved step from one end of
/// `chord` to the other. `beside` is the step that meets it there, as a vector along the line. It is
/// no longer than a third of the chord. It is `None` if it points back along the chord, which only
/// a straight step can make it do.
fn tangent(chord: Vector, beside: Option<(Vector, Step)>) -> Option<Vector> {
    const PARTS: u32 = 30;
    let third = CONTROL / 3;
    let Some((step, kind)) = beside else {
        return Some((chord.0 * third, chord.1 * third));
    };
    if kind == Step::Straight && chord.0 * step.0 + chord.1 * step.1 < 0 {
        return None;
    }
    // The step that meets it, with the length of the chord.
    let squared = |v: Vector| v.0 * v.0 + v.1 * v.1;
    let ratio = root((squared(chord) << (2 * PARTS)) / squared(step));
    let scaled = |v: i128, times: i128| round_div(v * ratio * times, 1 << PARTS);
    Some(match kind {
        Step::Straight => (scaled(step.0, third), scaled(step.1, third)),
        Step::Curved => {
            let half = third / 2;
            (
                chord.0 * half + scaled(step.0, half),
                chord.1 * half + scaled(step.1, half),
            )
        }
    })
}

/// The vertices of the curve from `start` along `chord`, with a third of its tangent at each end.
/// It is `None` if the curve leaves the coordinate limit.
fn curve(start: Point, chord: Vector, leaving: Vector, arriving: Vector) -> Option<Vec<Point>> {
    let end = (chord.0 * CONTROL, chord.1 * CONTROL);
    let xs = [0, leaving.0, end.0 - arriving.0, end.0];
    let ys = [0, leaving.1, end.1 - arriving.1, end.1];
    let mut n = 1;
    let vertices = loop {
        if let Some(vertices) = divided(&xs, &ys, n) {
            break vertices;
        }
        n += 1 + n / 8;
    };
    let mut line = vertices
        .into_iter()
        .map(|(x, y)| checked(i128::from(start.x) + x, i128::from(start.y) + y))
        .collect::<Option<Vec<_>>>()?;
    line.dedup();
    Some(line)
}

/// The vertices, from the start of the curve with the control points `xs` and `ys`, that divide it
/// into `n` equal parts, or `None` if a piece between them might stray more than 1 dm from it.
fn divided(xs: &[i128; 4], ys: &[i128; 4], n: i128) -> Option<Vec<Vector>> {
    let scale = CONTROL * n * n * n;
    let at = |k: [i128; 3]| (blossom(xs, n, k), blossom(ys, n, k));
    let vertices: Vec<Vector> = (0..=n)
        .map(|j| at([j, j, j]))
        .map(|(x, y)| (round_div(x, scale), round_div(y, scale)))
        .collect();
    let close = (0..n).zip(vertices.windows(2)).all(|(j, pair)| {
        let (a, b) = (pair[0], pair[1]);
        let edge = (b.0 - a.0, b.1 - a.1);
        let reach = root(scale * scale * (edge.0 * edge.0 + edge.1 * edge.1));
        // A part of the curve lies within the hull of its own four control points.
        let controls = [[j, j, j], [j, j, j + 1], [j, j + 1, j + 1], [j + 1; 3]];
        controls.into_iter().all(|k| {
            let (x, y) = at(k);
            let cross = edge.0 * (y - a.1 * scale) - edge.1 * (x - a.0 * scale);
            cross.abs() <= reach
        })
    });
    close.then_some(vertices)
}

/// The blossom of a cubic with the control values `c` at the three parameters `k`, each in `n`ths,
/// times `n³`. At one parameter three times over it is the cubic's value there, and at the ends of
/// a part in turn it gives that part's control values.
fn blossom(c: &[i128; 4], n: i128, k: [i128; 3]) -> i128 {
    let mix = |a: i128, b: i128, k: i128| (n - k) * a + k * b;
    let [a, b, c] = [0, 1, 2].map(|i| mix(c[i], c[i + 1], k[0]));
    mix(mix(a, b, k[1]), mix(b, c, k[1]), k[2])
}

/// A line of straight pieces, with distances along it measured as the city document measures them:
/// the length of each piece is rounded to the decimetre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Each vertex, and its distance along the line.
    vertices: Vec<(u32, Point)>,
}

impl Line {
    /// The line through `points`, leaving out repeats of the point before. It is `None` if the line
    /// has no length, leaves the coordinate limit or is too long to measure.
    #[must_use]
    pub fn new(points: &[Point]) -> Option<Self> {
        if !points.iter().all(|p| p.is_within_limit()) {
            return None;
        }
        let mut vertices: Vec<(u32, Point)> = Vec::with_capacity(points.len());
        for &point in points {
            let offset = match vertices.last() {
                None => 0,
                Some(&(_, last)) if last == point => continue,
                Some(&(offset, last)) => {
                    let length = u32::try_from(piece_length(last, point)).ok()?;
                    offset.checked_add(length)?
                }
            };
            vertices.push((offset, point));
        }
        (vertices.len() > 1).then_some(Self { vertices })
    }

    /// The line's length, in decimetres.
    #[must_use]
    pub fn length(&self) -> u32 {
        self.vertices[self.vertices.len() - 1].0
    }

    /// Its vertices, each after its distance along the line.
    pub(crate) fn vertices(&self) -> &[(u32, Point)] {
        &self.vertices
    }

    /// The distances along the line of its vertices between the distances `from` and `to`.
    pub fn bends(&self, from: u32, to: u32) -> impl Iterator<Item = u32> + '_ {
        let offsets = self.vertices.iter().map(|&(offset, _)| offset);
        offsets.filter(move |&offset| from < offset && offset < to)
    }

    /// The piece that holds the distance `offset`: where it starts along the line, and its ends.
    /// A vertex is on the piece after it.
    fn piece(&self, offset: u32) -> (u32, Point, u32, Point) {
        let after = self.vertices.partition_point(|&(at, _)| at <= offset);
        let end = after.clamp(1, self.vertices.len() - 1);
        let ((from, a), (to, b)) = (self.vertices[end - 1], self.vertices[end]);
        (from, a, to, b)
    }

    /// The point `offset` along the line, or its end if it is shorter, in parts of [`FINE`].
    fn at(&self, offset: u32) -> Vector {
        let offset = offset.min(self.length());
        let (from, a, to, b) = self.piece(offset);
        let (along, length) = (i128::from(offset - from), i128::from(to - from));
        let way = between(a, b);
        let part = |start: i32, way: i128| {
            i128::from(start) * FINE + round_div(way * FINE * along, length)
        };
        (part(a.x, way.0), part(a.y, way.1))
    }

    /// The direction of the line at the distance `offset`: the vector between the points a short
    /// way before and after, so that at a bend it lies between the directions that meet there.
    #[must_use]
    pub fn heading(&self, offset: u32) -> (i64, i64) {
        let (a, b) = (
            self.at(offset.saturating_sub(HEADING_REACH)),
            self.at(offset.saturating_add(HEADING_REACH)),
        );
        let heading = (b.0 - a.0, b.1 - a.1);
        let (x, y) = if heading == (0, 0) {
            // The line turns straight back on itself here.
            let (_, a, _, b) = self.piece(offset);
            between(a, b)
        } else {
            heading
        };
        (x as i64, y as i64)
    }

    /// The point `distance` to the side `side` of the line, square to its [heading](Self::heading)
    /// at the distance `offset` along it. It is `None` beyond the coordinate limit.
    #[must_use]
    pub fn beside(&self, offset: u32, side: Side, distance: u32) -> Option<Point> {
        let (x, y) = self.at(offset);
        let (hx, hy) = self.heading(offset);
        let (hx, hy) = (i128::from(hx), i128::from(hy));
        let distance = match side {
            Side::Left => i128::from(distance),
            Side::Right => -i128::from(distance),
            Side::Centre => 0,
        } * FINE;
        let length = root(hx * hx + hy * hy);
        let x = x + round_div(-hy * distance, length);
        let y = y + round_div(hx * distance, length);
        checked(round_div(x, FINE), round_div(y, FINE))
    }
}

#[cfg(test)]
mod tests {
    use tenure_core::geom::{Orientation, orient, squared_distance_to_segment};
    use tenure_core::random::{Purpose, Seed, Stream};

    use super::*;

    /// A quarter turn through three points, with a straight step at each end.
    fn turn() -> (Vec<Point>, [Step; 4]) {
        let points = [(0, 0), (500, 0), (854, 146), (1000, 500), (1000, 900)];
        let steps = [Step::Straight, Step::Curved, Step::Curved, Step::Straight];
        (points.map(|(x, y)| Point::new(x, y)).to_vec(), steps)
    }

    #[test]
    fn a_curve_passes_through_its_points_and_leaves_no_corner() {
        let (points, steps) = turn();
        let lines = trace(&points, &steps).unwrap();
        assert_eq!(lines, trace(&points, &steps).unwrap());
        for (line, ends) in lines.iter().zip(points.windows(2)) {
            assert_eq!([line[0], line[line.len() - 1]], [ends[0], ends[1]]);
        }
        assert_eq!((lines[0].len(), lines[3].len()), (2, 2));
        let whole: Vec<Point> = lines.concat();
        let whole = Line::new(&whole).unwrap();
        // No two pieces that meet turn by more than about 11 degrees, whose tangent is a fifth.
        for w in whole.vertices.windows(3) {
            let (u, v) = (between(w[0].1, w[1].1), between(w[1].1, w[2].1));
            let (dot, cross) = (u.0 * v.0 + u.1 * v.1, u.0 * v.1 - u.1 * v.0);
            assert!(5 * cross.abs() <= dot, "{w:?}");
        }
    }

    #[test]
    fn no_piece_of_a_curve_strays_more_than_a_decimetre_from_it() {
        // The tangents of the first curved step: east from the straight step, and half the vector
        // between the points on either side, which are evenly spaced.
        let (points, steps) = turn();
        let line = &trace(&points, &steps).unwrap()[1];
        let chord = (354.0_f64, 146.0_f64);
        let (m0, m1) = ((chord.0.hypot(chord.1), 0.0), (250.0, 250.0));
        for i in 0..=1000 {
            let t = f64::from(i) / 1000.0;
            let hermite = |chord: f64, m0: f64, m1: f64| {
                t * (1.0 - t).powi(2) * m0
                    + t * t * (3.0 - 2.0 * t) * chord
                    + t * t * (t - 1.0) * m1
            };
            let (x, y) = (
                500.0 + hermite(chord.0, m0.0, m1.0),
                hermite(chord.1, m0.1, m1.1),
            );
            let nearest = line
                .windows(2)
                .map(|w| {
                    let (ax, ay) = (f64::from(w[0].x), f64::from(w[0].y));
                    let (dx, dy) = (f64::from(w[1].x) - ax, f64::from(w[1].y) - ay);
                    let along = ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy);
                    let along = along.clamp(0.0, 1.0);
                    (x - ax - along * dx).hypot(y - ay - along * dy)
                })
                .fold(f64::INFINITY, f64::min);
            assert!(nearest <= 1.01, "{nearest} dm at {t}");
        }
    }

    #[test]
    fn a_curve_never_turns_back_along_a_step() {
        for i in 0..2000 {
            let mut stream = Stream::new(Seed(1), i, 0, Purpose(0));
            let mut points = vec![Point::new(0, 0)];
            while points.len() < 6 {
                // Steps from a metre to a hundred times as long.
                let reach = [10, 100, 1000][stream.below(3) as usize];
                let mut to = |from: i32| from + stream.below(2 * reach + 1) as i32 - reach as i32;
                let last = points[points.len() - 1];
                let next = Point::new(to(last.x), to(last.y));
                if next != last {
                    points.push(next);
                }
            }
            let lines = trace(&points, &[Step::Curved; 5]).unwrap();
            for (line, ends) in lines.iter().zip(points.windows(2)) {
                let chord = between(ends[0], ends[1]);
                let length = root(chord.0 * chord.0 + chord.1 * chord.1);
                let mut furthest = 0;
                for &p in line {
                    let from = between(ends[0], p);
                    let along = from.0 * chord.0 + from.1 * chord.1;
                    // Rounding moves two points apart or together by under 1.5 dm.
                    assert!(2 * (furthest - along) <= 3 * (length + 1), "{points:?}");
                    furthest = furthest.max(along);
                }
            }
        }
    }

    #[test]
    fn a_curve_without_neighbours_between_two_points_is_straight() {
        let ends = [Point::new(0, 0), Point::new(300, 100)];
        assert_eq!(trace(&ends, &[Step::Curved]).unwrap(), [ends.to_vec()]);
    }

    #[test]
    fn lines_that_cannot_be_drawn_are_refused() {
        let line = |to: Point, step| trace(&[Point::new(0, 0), to], &[step]).unwrap_err();
        let nowhere = line(Point::new(0, 0), Step::Straight);
        assert_eq!(nowhere, LineError::NoLength(0));
        let long = line(Point::new(10_001, 0), Step::Curved);
        assert_eq!(long, LineError::LongCurve(0));
        let far = line(Point::new(i32::MAX, 0), Step::Straight);
        assert_eq!(far, LineError::BeyondLimit(0));
        let back = [(0, 0), (300, 0), (200, 100)].map(|(x, y)| Point::new(x, y));
        let back = trace(&back, &[Step::Straight, Step::Curved]).unwrap_err();
        assert_eq!(back, LineError::TurnsBack(1));
        assert_eq!(Line::new(&[Point::new(5, 5); 3]), None);
        assert_eq!(
            Line::new(&[Point::new(0, 0), Point::new(i32::MAX, 0)]),
            None
        );
    }

    #[test]
    fn points_beside_a_line_are_square_to_it() {
        let line = Line::new(&[Point::new(0, 0), Point::new(300, 400)]).unwrap();
        assert_eq!(line.length(), 500);
        let beside = |offset, side| line.beside(offset, side, 50).unwrap();
        assert_eq!(beside(0, Side::Left), Point::new(-40, 30));
        assert_eq!(beside(250, Side::Right), Point::new(190, 170));
        assert_eq!(beside(500, Side::Centre), Point::new(300, 400));
        assert_eq!(beside(900, Side::Centre), Point::new(300, 400));
    }

    #[test]
    fn at_a_bend_a_line_heads_between_its_two_directions() {
        let corner = Point::new(100, 0);
        let line = Line::new(&[Point::new(0, 0), corner, corner, Point::new(100, 100)]).unwrap();
        assert_eq!(line.bends(0, 200).collect::<Vec<_>>(), [100]);
        assert_eq!(line.bends(100, 200).count(), 0);
        let (x, y) = line.heading(100);
        assert_eq!(x, y);
        let inside = line.beside(100, Side::Left, 30).unwrap();
        assert_eq!(inside, Point::new(79, 21));
        let edge = squared_distance_to_segment(inside, Point::new(0, 0), corner);
        assert_eq!(edge.floor(), 441);
        let turn = orient(Point::new(0, 0), corner, inside);
        assert_eq!(turn, Orientation::CounterClockwise);
        // A line that turns straight back heads along the piece after the turn.
        let back = Line::new(&[Point::new(0, 0), corner, Point::new(0, 0)]).unwrap();
        assert_eq!(back.heading(100), (-100, 0));
    }
}
