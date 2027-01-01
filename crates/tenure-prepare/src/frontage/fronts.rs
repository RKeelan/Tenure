//! The straight pieces of street that a lot claims.

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{
    Point, cross, dot, edge, greatest, least, length, right, shift, sub, unit,
};
use tenure_buildings::site::StopSide;

use super::lines::{Line, Piece};
use crate::effort::Effort;
use crate::faulty;
use crate::layers::Span;

/// How far rounding a lot and a street to decimetres can move them apart, in metres
const ROUNDING: f64 = 0.142;
/// The furthest that a lot can stand from its street
const REACH: f64 = 1.0;

fn slanted([x, y]: Point) -> bool {
    least(x.abs(), y.abs()) > 1e-9
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Front {
    pub run: Piece,
    /// The index of the run in the street
    pub piece: u32,
    /// The part of the run that the lot claims, in metres
    pub lo: f64,
    pub hi: f64,
    /// Offsets in decimetres of the stops that a door here can serve
    pub stops: Point,
    /// Distance from the lot to the edge of the street, in metres
    pub gap: f64,
}

/// The nearest point of the street to a corner of a lot
#[derive(Clone, Copy)]
struct Near {
    piece: usize,
    apart: f64,
    left: bool,
    offset: f64,
    /// How far the corner is beyond the end of the street
    beyond: f64,
}

impl Line<'_> {
    fn locate(&self, point: Point) -> Near {
        let places = self.pieces.iter().enumerate().map(|(piece, r)| {
            let d = sub(point, r.a);
            let along = dot(d, r.axis);
            let t = least(r.size, greatest(0.0, along));
            Near {
                piece,
                apart: length(sub(d, shift([0.0; 2], r.axis, t))),
                left: cross(r.axis, d) > 0.0,
                offset: r.from + (t * (r.to - r.from)) / r.size,
                beyond: greatest(
                    if piece == 0 { -along } else { 0.0 },
                    if piece + 1 == self.pieces.len() {
                        along - r.size
                    } else {
                        0.0
                    },
                ),
            }
        });
        places
            .reduce(|a, b| if b.apart < a.apart { b } else { a })
            .expect("street has a run")
    }

    /// On a slanted or curved street the side of a lot can fall short of the street or overlap
    /// it a little. Clip the side to its claim and move the street to meet it.
    fn front(&self, span: &Span, p: Point, d: Point, size: f64, exact: &mut bool) -> Option<Front> {
        let width = self.road.width / 10.0;
        let axis = unit(d);
        let ends = [0.0, size].map(|t| self.locate(shift(p, axis, t)));
        let slack = if slanted(axis) || ends.iter().any(|e| slanted(self.pieces[e.piece].axis)) {
            ROUNDING
        } else {
            0.0
        };
        let [a, b] = ends.map(|e| e.offset);
        let from = greatest(span.from, least(a, b) - 20.0 * slack);
        let to = least(span.to, greatest(a, b) + 20.0 * slack);
        if to <= from {
            return None;
        }
        let stop = |offset: f64, last: bool| {
            // A corner covered by the claim is the end of the front. On a tie take the first.
            let corner = usize::from(if last { b > a } else { b < a });
            let end = ends[corner];
            let (limit, past) = if last {
                (span.to, end.offset - span.to)
            } else {
                (span.from, span.from - end.offset)
            };
            let most = 2.0 * slack + self.outside(limit, width);
            if past <= 10.0 * most && end.beyond <= most {
                return corner as f64 * size;
            }
            let r = self
                .pieces
                .iter()
                .find(|r| offset <= r.to)
                .unwrap_or_else(|| self.pieces.last().expect("street has a run"));
            let t = ((offset - r.from) * r.size) / (r.to - r.from);
            let along = dot(sub(shift(r.a, r.axis, t), p), axis);
            least(size, greatest(0.0, along))
        };
        let start = stop(from, false);
        let end = stop(to, true);
        let run = (end - start).abs();
        let sign = (end - start).signum();
        if run < 1e-6 || !matches_side(span.side, sign > 0.0) {
            return None;
        }
        let [ga, gb] = [start, end].map(|t| {
            let near = self.locate(shift(p, axis, t));
            let beside = near.left == (sign > 0.0);
            (if beside { near.apart } else { -near.apart }) - width / 2.0
        });
        let near = self.locate(shift(p, axis, (start + end) / 2.0));
        if sign * dot(axis, self.pieces[near.piece].axis) < 0.9
            || greatest(ga, gb) > REACH + slack + 1e-6
            || least(ga, gb) < -width / 2.0 - slack
        {
            return None;
        }
        if ga.abs() < 1e-6 && gb.abs() < 1e-6 {
            *exact = true;
            return None;
        }
        let mut stops = [f64::INFINITY, f64::NEG_INFINITY];
        for e in [near, ends[0], ends[1]] {
            let r = &self.pieces[e.piece];
            if sign * dot(axis, r.axis) >= 0.9 {
                stops[0] = least(stops[0], r.from);
                stops[1] = greatest(stops[1], r.to);
            }
        }
        let mean = (ga + gb) / 2.0;
        let edge_of = |t| shift(shift(p, axis, t), right(axis), width / 2.0);
        Some(Front {
            run: Piece {
                a: edge_of(start),
                b: edge_of(end),
                axis: shift([0.0; 2], axis, sign),
                size: run,
                from,
                to,
            },
            piece: near.piece as u32,
            lo: 0.0,
            hi: run,
            stops,
            gap: if mean.abs() <= slack { 0.0 } else { mean },
        })
    }

    pub(super) fn fronts(
        &self,
        plot: &[Point],
        span: &Span,
        effort: &mut Effort,
    ) -> Result<Vec<Front>, Failure> {
        let runs = self.pieces.len() as u64;
        // Each side can need five searches of the street and two searches for nearby bends.
        effort.spend(350 * (runs + 1), plot.len() as u64)?;
        effort.spend(40, runs)?;
        let mut fronts = Vec::new();
        let mut exact = false;
        for (i, &p) in plot.iter().enumerate() {
            let d = edge(plot, i);
            let size = length(d);
            if size == 0.0 || size.is_nan() {
                continue;
            }
            if self.pieces.is_empty() {
                return Err(faulty("Reduce of empty array with no initial value"));
            }
            if let Some(front) = self.front(span, p, d, size, &mut exact) {
                fronts.push(front);
            }
        }
        if !exact && !fronts.is_empty() {
            return Ok(fronts);
        }
        // Where the survey already meets the street, keep the actual street before any moved fronts.
        let mut whole = Vec::with_capacity(self.pieces.len() + fronts.len());
        for (piece, &run) in self.pieces.iter().enumerate() {
            let scale = run.size / (run.to - run.from);
            let lo = greatest(0.0, (span.from - run.from) * scale);
            let hi = least(run.size, (span.to - run.from) * scale);
            if hi > lo {
                whole.push(Front {
                    run,
                    piece: piece as u32,
                    lo,
                    hi,
                    stops: [run.from, run.to],
                    gap: 0.0,
                });
            }
        }
        whole.extend(fronts);
        Ok(whole)
    }
}

pub(super) fn matches_side(side: StopSide, left: bool) -> bool {
    match side {
        StopSide::Centre => true,
        StopSide::Left => left,
        StopSide::Right => !left,
    }
}
