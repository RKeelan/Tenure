//! Points along lines, for positions, spans and labels.
//!
//! Distances along a line are Euclidean, measured from its first vertex. The arithmetic is in
//! `f64` with only addition, multiplication, division and square roots, which IEEE 754 rounds
//! correctly, and each result is rounded to the nearest millimetre on the ground, so it is the
//! same on every platform.

use crate::svg::P;

/// A point to the nearest millimetre.
#[allow(clippy::cast_possible_truncation)]
fn round(x: f64, y: f64) -> P {
    P::new(x.round() as i64, y.round() as i64)
}

#[allow(clippy::cast_precision_loss)]
fn xy(p: P) -> (f64, f64) {
    (p.x.0 as f64, p.y.0 as f64)
}

/// The segments of a line with their lengths, skipping segments of no length.
fn segments(line: &[P]) -> impl Iterator<Item = (P, P, f64)> + '_ {
    line.windows(2).filter_map(|pair| {
        let ((ax, ay), (bx, by)) = (xy(pair[0]), xy(pair[1]));
        let length = ((bx - ax) * (bx - ax) + (by - ay) * (by - ay)).sqrt();
        (length > 0.0).then_some((pair[0], pair[1], length))
    })
}

/// The point `distance` along a segment from `a` to `b` of length `length`, moved `lateral` to
/// its left, looking from `a` to `b`, or to its right if `lateral` is negative.
fn on_segment(a: P, b: P, length: f64, distance: f64, lateral: f64) -> P {
    let ((ax, ay), (bx, by)) = (xy(a), xy(b));
    let (ux, uy) = ((bx - ax) / length, (by - ay) / length);
    round(
        ax + ux * distance - uy * lateral,
        ay + uy * distance + ux * lateral,
    )
}

/// The length of a line.
#[must_use]
pub fn length(line: &[P]) -> f64 {
    segments(line).map(|(_, _, length)| length).sum()
}

/// The point `distance` along `line`, moved `lateral` to its left, or to its right if `lateral` is
/// negative. A distance beyond the line's end is taken at its end. A line of no length gives its
/// first vertex.
#[must_use]
pub fn point_along(line: &[P], distance: f64, lateral: f64) -> Option<P> {
    let mut last = None;
    let mut start = 0.0;
    for (a, b, length) in segments(line) {
        if distance <= start + length {
            return Some(on_segment(
                a,
                b,
                length,
                (distance - start).max(0.0),
                lateral,
            ));
        }
        start += length;
        last = Some((a, b, length));
    }
    match last {
        Some((a, b, length)) => Some(on_segment(a, b, length, length, lateral)),
        None => line.first().copied(),
    }
}

/// The stretch of `line` from distance `from` to `to` along it, moved `lateral` to its left, as
/// one piece for each segment of the line it crosses.
#[must_use]
pub fn stretch(line: &[P], from: f64, to: f64, lateral: f64) -> Vec<[P; 2]> {
    let mut pieces = Vec::new();
    let mut start = 0.0;
    for (a, b, length) in segments(line) {
        let (lo, hi) = (from.max(start), to.min(start + length));
        if lo < hi {
            pieces.push([
                on_segment(a, b, length, lo - start, lateral),
                on_segment(a, b, length, hi - start, lateral),
            ]);
        }
        start += length;
    }
    pieces
}

/// The centre of the box that bounds `points`.
#[must_use]
pub fn box_centre(points: &[P]) -> Option<P> {
    let first = points.first()?;
    let (mut min, mut max) = (*first, *first);
    for p in points {
        min = P::new(min.x.0.min(p.x.0), min.y.0.min(p.y.0));
        max = P::new(max.x.0.max(p.x.0), max.y.0.max(p.y.0));
    }
    Some(P::new(
        (min.x.0 + max.x.0).div_euclid(2),
        (min.y.0 + max.y.0).div_euclid(2),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const L: [P; 3] = [P::new(0, 0), P::new(300, 0), P::new(300, 400)];

    #[test]
    fn points_along_a_line_follow_its_segments() {
        assert_eq!(length(&L), 700.0);
        assert_eq!(point_along(&L, 0.0, 0.0), Some(P::new(0, 0)));
        assert_eq!(point_along(&L, 100.0, 0.0), Some(P::new(100, 0)));
        assert_eq!(point_along(&L, 500.0, 0.0), Some(P::new(300, 200)));
        assert_eq!(point_along(&L, 900.0, 0.0), Some(P::new(300, 400)));
        // Left of a line running east is north, and left of one running north is west.
        assert_eq!(point_along(&L, 100.0, 10.0), Some(P::new(100, 10)));
        assert_eq!(point_along(&L, 500.0, -10.0), Some(P::new(310, 200)));
        assert_eq!(point_along(&[P::new(5, 5)], 10.0, 0.0), Some(P::new(5, 5)));
        assert_eq!(point_along(&[], 10.0, 0.0), None);
    }

    #[test]
    fn a_stretch_is_cut_at_the_vertices() {
        assert_eq!(
            stretch(&L, 200.0, 400.0, 0.0),
            vec![
                [P::new(200, 0), P::new(300, 0)],
                [P::new(300, 0), P::new(300, 100)]
            ]
        );
        assert_eq!(stretch(&L, 800.0, 900.0, 0.0), Vec::<[P; 2]>::new());
    }

    #[test]
    fn the_box_centre_rounds_down() {
        assert_eq!(box_centre(&L), Some(P::new(150, 200)));
        assert_eq!(
            box_centre(&[P::new(-1, -1), P::new(0, 0)]),
            Some(P::new(-1, -1))
        );
        assert_eq!(box_centre(&[]), None);
    }
}
