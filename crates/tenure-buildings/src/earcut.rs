//! Cuts a polygon into triangles.
//!
//! This follows [earcut](https://github.com/mapbox/earcut) 3.0.2, the version in the client's
//! three.js, step by step, because a building has to have the same triangles in the same order as
//! one that the client cuts up. Another version of earcut can find other triangles. This leaves out
//! holes, which the generator never has.
//!
//! Earcut has this licence:
//!
//! ISC License
//!
//! Copyright (c) 2024, Mapbox
//!
//! Permission to use, copy, modify, and/or distribute this software for any purpose with or
//! without fee is hereby granted, provided that the above copyright notice and this permission
//! notice appear in all copies.
//!
//! THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH REGARD TO THIS
//! SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE
//! AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
//! WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT,
//! NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
//! PERFORMANCE OF THIS SOFTWARE.

use crate::geometry::{Point, sub};

/// Polygons with more corners than this look for the corners near an ear in Z-order.
const MANY: usize = 80;

/// The triangles of a polygon, as the places of their corners in `points`
pub(crate) fn triangles(points: &[Point]) -> Vec<[usize; 3]> {
    let mut cutter = Cutter::default();
    let Some(ring) = cutter.ring(points) else {
        return Vec::new();
    };
    if cutter.nodes[ring].next == cutter.nodes[ring].prev {
        return Vec::new();
    }
    if points.len() > MANY {
        let ends = (points[0], points[0]);
        let (low, high) = points
            .iter()
            .fold(ends, |(low, high), &p| (least(low, p), greatest(high, p)));
        let [width, height] = sub(high, low);
        let size = width.max(height);
        cutter.low = low;
        cutter.scale = if size == 0.0 { 0.0 } else { 32767.0 / size };
    }
    cutter.cut(Some(ring), 0);
    cutter.out
}

/// A corner in a ring. Removing one from its ring leaves its own links as they were.
struct Node {
    /// Its place in the list of points
    i: usize,
    p: Point,
    prev: usize,
    next: usize,
    /// Its place along the Z-order curve, or 0 if that isn't worked out yet
    z: i32,
    prev_z: Option<usize>,
    next_z: Option<usize>,
}

#[derive(Default)]
struct Cutter {
    nodes: Vec<Node>,
    out: Vec<[usize; 3]>,
    /// The lower left of the outline
    low: Point,
    /// Scales the outline to 15 bits. Zero if the corners aren't put in Z-order.
    scale: f64,
}

/// Twice the area of a triangle, negative if it is anticlockwise
fn area(p: Point, q: Point, r: Point) -> f64 {
    (q[1] - p[1]) * (r[0] - q[0]) - (q[0] - p[0]) * (r[1] - q[1])
}

fn sign(v: f64) -> i32 {
    i32::from(v > 0.0) - i32::from(v < 0.0)
}

fn in_triangle([a, b, c]: [Point; 3], p: Point) -> bool {
    (c[0] - p[0]) * (a[1] - p[1]) >= (a[0] - p[0]) * (c[1] - p[1])
        && (a[0] - p[0]) * (b[1] - p[1]) >= (b[0] - p[0]) * (a[1] - p[1])
        && (b[0] - p[0]) * (c[1] - p[1]) >= (c[0] - p[0]) * (b[1] - p[1])
}

/// Whether `q` is on the segment from `p` to `r`, given that the three are in a line
fn on_segment(p: Point, q: Point, r: Point) -> bool {
    within(q, [least(p, r), greatest(p, r)])
}

fn intersects(p1: Point, q1: Point, p2: Point, q2: Point) -> bool {
    let o1 = sign(area(p1, q1, p2));
    let o2 = sign(area(p1, q1, q2));
    let o3 = sign(area(p2, q2, p1));
    let o4 = sign(area(p2, q2, q1));
    (o1 != o2 && o3 != o4)
        || (o1 == 0 && on_segment(p1, p2, q1))
        || (o2 == 0 && on_segment(p1, q2, q1))
        || (o3 == 0 && on_segment(p2, p1, q2))
        || (o4 == 0 && on_segment(p2, q1, q2))
}

impl Cutter {
    /// Links points into a ring that turns one way, and returns the last of them.
    fn ring(&mut self, points: &[Point]) -> Option<usize> {
        let mut sum = 0.0;
        let mut before = *points.last()?;
        for &p in points {
            sum += (before[0] - p[0]) * (p[1] + before[1]);
            before = p;
        }
        let mut last = None;
        let mut add = |i: usize| last = Some(self.insert(i, points[i], last));
        if sum > 0.0 {
            (0..points.len()).for_each(&mut add);
        } else {
            (0..points.len()).rev().for_each(&mut add);
        }
        let last = last?;
        let next = self.nodes[last].next;
        if self.equal(last, next) {
            self.remove(last);
            return Some(next);
        }
        Some(last)
    }

    fn insert(&mut self, i: usize, p: Point, last: Option<usize>) -> usize {
        let at = self.nodes.len();
        let (prev, next) = last.map_or((at, at), |last| (last, self.nodes[last].next));
        self.nodes.push(Node {
            i,
            p,
            prev,
            next,
            z: 0,
            prev_z: None,
            next_z: None,
        });
        self.nodes[prev].next = at;
        self.nodes[next].prev = at;
        at
    }

    fn remove(&mut self, at: usize) {
        let Node {
            prev,
            next,
            prev_z,
            next_z,
            ..
        } = self.nodes[at];
        self.nodes[next].prev = prev;
        self.nodes[prev].next = next;
        if let Some(p) = prev_z {
            self.nodes[p].next_z = next_z;
        }
        if let Some(n) = next_z {
            self.nodes[n].prev_z = prev_z;
        }
    }

    fn next(&self, at: usize) -> usize {
        self.nodes[at].next
    }

    fn prev(&self, at: usize) -> usize {
        self.nodes[at].prev
    }

    fn p(&self, at: usize) -> Point {
        self.nodes[at].p
    }

    fn equal(&self, a: usize, b: usize) -> bool {
        self.p(a) == self.p(b)
    }

    fn area(&self, a: usize, b: usize, c: usize) -> f64 {
        area(self.p(a), self.p(b), self.p(c))
    }

    /// The area at a corner, which is 0 or more where the ring turns inwards
    fn corner(&self, at: usize) -> f64 {
        self.area(self.prev(at), at, self.next(at))
    }

    /// Drops corners that are in a line with those beside them or in the same place, and returns
    /// one that is left.
    fn filter(&mut self, start: usize, end: usize) -> usize {
        let (mut p, mut end) = (start, end);
        loop {
            let next = self.next(p);
            if self.equal(p, next) || self.corner(p) == 0.0 {
                self.remove(p);
                p = self.prev(p);
                end = p;
                if p == self.next(p) {
                    return end;
                }
            } else {
                p = next;
                if p == end {
                    return end;
                }
            }
        }
    }

    /// Cuts off one ear after another. When none is left, each later pass tries harder.
    fn cut(&mut self, ring: Option<usize>, pass: u8) {
        let Some(mut ear) = ring else { return };
        if pass == 0 && self.scale != 0.0 {
            self.sort_by_z(ear);
        }
        let mut stop = ear;
        while self.prev(ear) != self.next(ear) {
            let (prev, next) = (self.prev(ear), self.next(ear));
            let whole = if self.scale == 0.0 {
                self.is_ear(ear)
            } else {
                self.is_ear_by_z(ear)
            };
            if whole {
                let corners = [prev, ear, next].map(|at| self.nodes[at].i);
                self.out.push(corners);
                self.remove(ear);
                // Skipping a corner leaves fewer slivers.
                ear = self.next(next);
                stop = ear;
                continue;
            }
            ear = next;
            if ear == stop {
                match pass {
                    0 => {
                        let ear = self.filter(ear, ear);
                        self.cut(Some(ear), 1);
                    }
                    1 => {
                        let ear = self.filter(ear, ear);
                        let ear = self.uncross(ear);
                        self.cut(Some(ear), 2);
                    }
                    _ => self.split(ear),
                }
                return;
            }
        }
    }

    /// Whether corner `p` is inside an ear, and so in the way of cutting it off
    fn blocks(&self, ear: [Point; 3], bounds: [Point; 2], p: usize) -> bool {
        let at = self.p(p);
        within(at, bounds) && at != ear[0] && in_triangle(ear, at) && self.corner(p) >= 0.0
    }

    fn is_ear(&self, ear: usize) -> bool {
        let (a, c) = (self.prev(ear), self.next(ear));
        if self.area(a, ear, c) >= 0.0 {
            return false;
        }
        let corners = [a, ear, c].map(|at| self.p(at));
        let bounds = bounds(corners);
        let mut p = self.next(c);
        while p != a {
            if self.blocks(corners, bounds, p) {
                return false;
            }
            p = self.next(p);
        }
        true
    }

    /// As `is_ear`, looking only at the corners whose Z-order can put them inside the ear
    fn is_ear_by_z(&self, ear: usize) -> bool {
        let (a, c) = (self.prev(ear), self.next(ear));
        if self.area(a, ear, c) >= 0.0 {
            return false;
        }
        let corners = [a, ear, c].map(|at| self.p(at));
        let bounds = bounds(corners);
        let [low, high] = bounds.map(|p| self.z_order(p));
        let blocks = |p: usize| p != a && p != c && self.blocks(corners, bounds, p);
        let node = |at: usize| &self.nodes[at];
        let mut before = node(ear).prev_z.filter(|&p| node(p).z >= low);
        while let Some(p) = before {
            if blocks(p) {
                return false;
            }
            before = node(p).prev_z.filter(|&p| node(p).z >= low);
        }
        let mut after = node(ear).next_z.filter(|&n| node(n).z <= high);
        while let Some(n) = after {
            if blocks(n) {
                return false;
            }
            after = node(n).next_z.filter(|&n| node(n).z <= high);
        }
        true
    }

    /// Cuts off the corners where two edges that are one apart cross.
    fn uncross(&mut self, start: usize) -> usize {
        let (mut p, mut start) = (start, start);
        loop {
            let (a, next) = (self.prev(p), self.next(p));
            let b = self.next(next);
            if !self.equal(a, b)
                && intersects(self.p(a), self.p(p), self.p(next), self.p(b))
                && self.locally_inside(a, b)
                && self.locally_inside(b, a)
            {
                let corners = [a, p, b].map(|at| self.nodes[at].i);
                self.out.push(corners);
                self.remove(p);
                self.remove(next);
                p = b;
                start = b;
            }
            p = self.next(p);
            if p == start {
                return self.filter(p, p);
            }
        }
    }

    /// Splits a ring in two along a diagonal, and cuts up each half.
    fn split(&mut self, start: usize) {
        let mut a = start;
        loop {
            let mut b = self.next(self.next(a));
            while b != self.prev(a) {
                if self.nodes[a].i != self.nodes[b].i && self.is_diagonal(a, b) {
                    let c = self.bridge(a, b);
                    let a = self.filter(a, self.next(a));
                    let c = self.filter(c, self.next(c));
                    self.cut(Some(a), 0);
                    self.cut(Some(c), 0);
                    return;
                }
                b = self.next(b);
            }
            a = self.next(a);
            if a == start {
                return;
            }
        }
    }

    /// Links the corners of a ring in the order of their places along the Z-order curve.
    fn sort_by_z(&mut self, start: usize) {
        let mut order = Vec::new();
        let mut p = start;
        loop {
            if self.nodes[p].z == 0 {
                self.nodes[p].z = self.z_order(self.p(p));
            }
            order.push(p);
            p = self.next(p);
            if p == start {
                break;
            }
        }
        order.sort_by_key(|&at| self.nodes[at].z);
        for (k, &at) in order.iter().enumerate() {
            self.nodes[at].prev_z = k.checked_sub(1).map(|k| order[k]);
            self.nodes[at].next_z = order.get(k + 1).copied();
        }
    }

    fn z_order(&self, p: Point) -> i32 {
        let spread = |v: f64| {
            let v = v as i32;
            let v = (v | (v << 8)) & 0x00FF00FF;
            let v = (v | (v << 4)) & 0x0F0F0F0F;
            let v = (v | (v << 2)) & 0x33333333;
            (v | (v << 1)) & 0x55555555
        };
        let [x, y] = sub(p, self.low);
        spread(x * self.scale) | (spread(y * self.scale) << 1)
    }

    fn is_diagonal(&self, a: usize, b: usize) -> bool {
        let i = |at: usize| self.nodes[at].i;
        let apart = i(self.next(a)) != i(b) && i(self.prev(a)) != i(b);
        let faces = || {
            self.area(self.prev(a), a, self.prev(b)) != 0.0 || self.area(a, self.prev(b), b) != 0.0
        };
        let seen = || {
            self.locally_inside(a, b)
                && self.locally_inside(b, a)
                && self.middle_inside(a, b)
                && faces()
        };
        let same = || self.equal(a, b) && self.corner(a) > 0.0 && self.corner(b) > 0.0;
        apart && !self.crosses_ring(a, b) && (seen() || same())
    }

    /// Whether the line between two corners crosses an edge of their ring
    fn crosses_ring(&self, a: usize, b: usize) -> bool {
        let i = |at: usize| self.nodes[at].i;
        let mut p = a;
        loop {
            let next = self.next(p);
            let apart = [i(p), i(next)].iter().all(|&at| at != i(a) && at != i(b));
            if apart && intersects(self.p(p), self.p(next), self.p(a), self.p(b)) {
                return true;
            }
            p = next;
            if p == a {
                return false;
            }
        }
    }

    /// Whether the line from `a` to `b` starts out inside the ring
    fn locally_inside(&self, a: usize, b: usize) -> bool {
        let (prev, next) = (self.prev(a), self.next(a));
        if self.corner(a) < 0.0 {
            self.area(a, b, next) >= 0.0 && self.area(a, prev, b) >= 0.0
        } else {
            self.area(a, b, prev) < 0.0 || self.area(a, next, b) < 0.0
        }
    }

    fn middle_inside(&self, a: usize, b: usize) -> bool {
        let (one, other) = (self.p(a), self.p(b));
        let middle = [(one[0] + other[0]) / 2.0, (one[1] + other[1]) / 2.0];
        let (mut p, mut inside) = (a, false);
        loop {
            let next = self.next(p);
            let (from, to) = (self.p(p), self.p(next));
            if (from[1] > middle[1]) != (to[1] > middle[1])
                && to[1] != from[1]
                && middle[0]
                    < (to[0] - from[0]) * (middle[1] - from[1]) / (to[1] - from[1]) + from[0]
            {
                inside = !inside;
            }
            p = next;
            if p == a {
                return inside;
            }
        }
    }

    /// Links two corners there and back. That splits their ring in two. Returns the copy of `b` on the way back.
    fn bridge(&mut self, a: usize, b: usize) -> usize {
        let (next, prev) = (self.next(a), self.prev(b));
        let a2 = self.insert(self.nodes[a].i, self.p(a), None);
        let b2 = self.insert(self.nodes[b].i, self.p(b), None);
        for (from, to) in [(a, b), (a2, next), (b2, a2), (prev, b2)] {
            self.nodes[from].next = to;
            self.nodes[to].prev = from;
        }
        b2
    }
}

fn bounds([a, b, c]: [Point; 3]) -> [Point; 2] {
    [least(least(a, b), c), greatest(greatest(a, b), c)]
}

fn least(a: Point, b: Point) -> Point {
    [a[0].min(b[0]), a[1].min(b[1])]
}

fn greatest(a: Point, b: Point) -> Point {
    [a[0].max(b[0]), a[1].max(b[1])]
}

/// Whether a point is in a box, or on its edge
fn within(p: Point, [low, high]: [Point; 2]) -> bool {
    p[0] >= low[0] && p[0] <= high[0] && p[1] >= low[1] && p[1] <= high[1]
}
