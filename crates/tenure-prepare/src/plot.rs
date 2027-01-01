//! Lots that are rectangles, or would be without the rounding of their corners.

use std::f64::consts::FRAC_PI_2;

use tenure_buildings::geometry::{
    Frame, Point, at, cross, dot, edge, frame, greatest, least, left, length, rectangle, shift,
    sub, unit,
};
use tenure_buildings::numbers::{asin, atan2, round};

use crate::access::{Bounds, bounds};

/// A lot seen from one side, with places measured along that side and away from it
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plot {
    /// The origin is the corner that the side starts at. The sizes are those of the lot when it is
    /// squared.
    pub frame: Frame,
    skew: Option<Skew>,
}

/// The projective map from a rectangle to a lot that is a little out of square, which keeps lines
/// straight
#[derive(Clone, Copy, Debug, PartialEq)]
struct Skew {
    right: Point,
    up: Point,
    g: f64,
    h: f64,
}

impl From<Frame> for Plot {
    fn from(frame: Frame) -> Self {
        Self { frame, skew: None }
    }
}

impl Plot {
    /// The point `u` along the lot and `v` away from the side
    pub fn point(&self, u: f64, v: f64) -> Point {
        let Some(Skew { right, up, g, h }) = self.skew else {
            return self.frame.point(u, v);
        };
        let (s, t) = (u / self.frame.along, v / self.frame.across);
        let p = shift(shift(self.frame.origin, right, s), up, t);
        let w = 1.0 + g * s + h * t;
        p.map(|n| n / w)
    }

    /// How far along the lot a point is
    pub fn u(&self, p: Point) -> f64 {
        self.skew
            .map_or_else(|| self.frame.u(p), |skew| skew.inverse(&self.frame, p)[0])
    }

    /// How far from the side a point is
    pub fn v(&self, p: Point) -> f64 {
        self.skew
            .map_or_else(|| self.frame.v(p), |skew| skew.inverse(&self.frame, p)[1])
    }
}

/// More than rounding can move a point
const SLACK: f64 = 0.1;

impl Plot {
    /// A box round the part of the plan between two distances along the lot and two away from the side.
    /// There is none if the lot is so far out of square that the part has no simple shape.
    pub(crate) fn region(&self, u: [f64; 2], v: [f64; 2]) -> Option<Bounds> {
        let corners = [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]];
        if let Some(Skew { g, h, .. }) = self.skew {
            let Frame { along, across, .. } = self.frame;
            let scales = corners.map(|[u, v]| 1.0 + g * (u / along) + h * (v / across));
            if !scales.iter().all(|&w| w > 0.5) {
                return None;
            }
        }
        let corners = corners.map(|[u, v]| self.point(u, v));
        let most = corners
            .iter()
            .flatten()
            .fold(0.0, |a, n| greatest(a, n.abs()));
        most.is_finite()
            .then(|| bounds(&corners, SLACK + 1e-9 * most))
    }

    /// Whether a part of a box can be between two distances along the lot and nearer the side than a
    /// third. It can say so of one that isn't.
    pub(crate) fn could_hold(&self, around: &Bounds, u: [f64; 2], v: f64) -> bool {
        if self.skew.is_some() {
            return true;
        }
        let Bounds {
            west,
            east,
            south,
            north,
        } = *around;
        let corners = [[west, south], [east, south], [east, north], [west, north]];
        let most = corners
            .iter()
            .flatten()
            .fold(0.0, |a: f64, n| a.max(n.abs()));
        let slack = SLACK + 1e-9 * most;
        let us = corners.map(|p| self.frame.u(p));
        let vs = corners.map(|p| self.frame.v(p));
        us.iter().any(|&n| n > u[0] - slack)
            && us.iter().any(|&n| n < u[1] + slack)
            && vs.iter().any(|&n| n < v + slack)
    }
}

impl Skew {
    fn inverse(&self, frame: &Frame, p: Point) -> Point {
        let e = sub(p, frame.origin);
        let (i, j) = (shift(self.right, p, -self.g), shift(self.up, p, -self.h));
        let den = cross(i, j);
        [
            (frame.along * cross(e, j)) / den,
            (frame.across * cross(i, e)) / den,
        ]
    }
}

/// Whether the corners are at whole decimetres. Any others are exact.
pub(crate) fn whole(ring: &[Point]) -> bool {
    let mut numbers = ring.iter().flatten();
    numbers.all(|n| (n * 10.0 - round(n * 10.0)).abs() < 1e-6)
}

/// How far an angle is from the nearest quarter turn
fn off(angle: f64) -> f64 {
    angle - FRAC_PI_2 * round(angle / FRAC_PI_2)
}

/// A rectangular lot, seen from the side in the direction `x`. On a slanted street rounding leaves a
/// lot a little out of square, and it then follows the recorded sides.
pub fn plot_of(ring: &[Point], x: Point) -> Option<Plot> {
    if rectangle(ring) {
        return Some(frame(ring, x).into());
    }
    if ring.len() != 4 || !whole(ring) {
        return None;
    }
    // The turns that make each side square, as far as rounding explains
    let axes = atan2(x[1], x[0]);
    let (mut low, mut high) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..4 {
        let d = edge(ring, i);
        let [c, s] = unit(d).map(f64::abs);
        let slack = asin(least(1.0, (0.1 * (c + s)) / length(d)));
        let turn = off(atan2(d[1], d[0]) - axes);
        low = greatest(low, turn - slack);
        high = least(high, turn + slack);
    }
    if low > high {
        return None;
    }
    // A lot that could be along the axes is recorded exactly.
    let lean = off(axes);
    if lean + low <= 0.0 && lean + high >= 0.0 {
        return None;
    }

    let facing = [0, 1, 2, 3].map(|i| dot(unit(edge(ring, i)), x));
    let most = facing.into_iter().fold(f64::NEG_INFINITY, greatest);
    let first = facing.iter().position(|&n| n == most).unwrap_or(3);
    let [a, b, c, d] = [0, 1, 2, 3].map(|k| *at(ring, first + k));
    let mean = |p, q| round((length(p) + length(q)) * 5.0) / 10.0;
    let along = mean(sub(b, a), sub(c, d));
    let across = mean(sub(d, a), sub(c, b));
    let (p, q) = (sub(b, c), sub(d, c));
    let rest = sub(sub(a, b), sub(d, c));
    let g = cross(rest, q) / cross(p, q);
    let h = cross(p, rest) / cross(p, q);
    let axis = unit(sub(b, a));
    Some(Plot {
        frame: Frame {
            x: axis,
            y: left(axis),
            origin: a,
            along,
            across,
        },
        skew: Some(Skew {
            right: sub(shift([0.0, 0.0], b, 1.0 + g), a),
            up: sub(shift([0.0, 0.0], d, 1.0 + h), a),
            g,
            h,
        }),
    })
}
