//! The constrained Delaunay triangulation that terrain baking interpolates over.
//!
//! The triangulation starts as the two triangles of a rectangle and every other vertex lies in
//! that rectangle, so it always covers the rectangle and needs no triangle at infinity. Vertices
//! are inserted one at a time with Lawson's flips, constraints are inserted with Sloan's flips,
//! and a final pass flips every edge that is neither constrained nor locally Delaunay. Every
//! predicate is exact, and cocircular points are resolved by the symbolic perturbation in
//! [`in_circle`], so the result is the unique constrained Delaunay triangulation of its vertices
//! and constraints, whatever the order of insertion.

use std::collections::VecDeque;

use super::work::{TooMuchWork, Work};
use crate::geom::{Point, cross};

/// The absence of a neighbour, across an edge of the rectangle.
const NONE: u32 = u32::MAX;

/// A counter-clockwise triangle. Edge `i` is the one opposite vertex `i`, from `v[i + 1]` to
/// `v[i + 2]`, indices modulo 3; `n[i]` is the triangle across it and `c[i]` whether it is
/// constrained.
#[derive(Clone, Copy, Debug)]
struct Tri {
    v: [u32; 3],
    n: [u32; 3],
    c: [bool; 3],
}

const fn next(i: usize) -> usize {
    (i + 1) % 3
}

const fn prev(i: usize) -> usize {
    (i + 2) % 3
}

/// A constrained Delaunay triangulation of points in a rectangle.
#[derive(Debug)]
pub(super) struct Triangulation<'a> {
    points: Vec<Point>,
    tris: Vec<Tri>,
    /// A triangle that has each vertex as a corner.
    vertex_tri: Vec<u32>,
    /// Where the next point location starts.
    last: u32,
    /// The steps that may still be taken.
    work: &'a Work,
}

/// Where a point lies in the triangulation.
enum Position {
    /// Strictly inside triangle `t`.
    Inside(u32),
    /// On edge `i` of triangle `t`, strictly between its ends.
    OnEdge(u32, usize),
}

impl<'a> Triangulation<'a> {
    /// The triangulation of the rectangle with corners `min` and `max`, which must differ in both
    /// coordinates. Its vertices 0 to 3 are the south-west, south-east, north-east and north-west
    /// corners.
    pub fn new(min: Point, max: Point, work: &'a Work) -> Result<Self, TooMuchWork> {
        debug_assert!(min.x < max.x && min.y < max.y);
        let corners = [min, Point::new(max.x, min.y), max, Point::new(min.x, max.y)];
        let mut t = Triangulation {
            points: corners.to_vec(),
            tris: vec![
                Tri {
                    v: [0, 1, 2],
                    n: [NONE, 1, NONE],
                    c: [false; 3],
                },
                Tri {
                    v: [0, 2, 3],
                    n: [NONE, NONE, 0],
                    c: [false; 3],
                },
            ],
            vertex_tri: vec![0, 0, 0, 1],
            last: 0,
            work,
        };
        t.legalize(vec![(0, 1)])?;
        Ok(t)
    }

    /// The vertices, by index.
    pub fn points(&self) -> &[Point] {
        &self.points
    }

    /// The triangles, each as three vertex indices in counter-clockwise order.
    pub fn triangles(&self) -> impl Iterator<Item = [u32; 3]> + '_ {
        self.tris.iter().map(|t| t.v)
    }

    /// Inserts `p` and returns its index. `p` must lie in the rectangle and must not be a vertex.
    pub fn insert(&mut self, p: Point) -> Result<u32, TooMuchWork> {
        let id = self.points.len() as u32;
        self.points.push(p);
        self.vertex_tri.push(NONE);
        let stack = match self.locate(p)? {
            Position::Inside(t) => self.split_triangle(t, id),
            Position::OnEdge(t, i) => self.split_edge(t, i, id),
        };
        self.legalize(stack)?;
        Ok(id)
    }

    /// Makes the segment between vertices `a` and `b` an edge of the triangulation and marks it
    /// constrained. Where the segment passes through other vertices, each piece between them
    /// becomes a constrained edge. The segment must not cross a constrained edge.
    pub fn insert_constraint(&mut self, a: u32, b: u32) -> Result<(), TooMuchWork> {
        let mut a = a;
        while a != b {
            if let Some((t, i)) = self.find_edge(a, b)? {
                self.constrain(t, i);
                return Ok(());
            }
            let (end, crossed) = self.crossed_edges(a, b)?;
            if crossed.is_empty() {
                // `end` is a neighbour of `a` on the segment.
                let (t, i) = self
                    .find_edge(a, end)?
                    .expect("the walk ends at a neighbour");
                self.constrain(t, i);
            } else {
                self.flip_out(a, end, crossed)?;
                let (t, i) = self.find_edge(a, end)?.expect("flipping makes the edge");
                self.constrain(t, i);
            }
            a = end;
        }
        Ok(())
    }

    /// Flips every edge that is neither constrained nor locally Delaunay, until there are none.
    pub fn make_delaunay(&mut self) -> Result<(), TooMuchWork> {
        let stack = (0..self.tris.len() as u32)
            .flat_map(|t| (0..3).map(move |i| (t, i)))
            .collect();
        self.legalize(stack)
    }

    /// The triangle holding `p`, by a visibility walk from the last triangle made, which ends in
    /// any Delaunay triangulation. A walk longer than the number of triangles falls back to a scan.
    fn locate(&self, p: Point) -> Result<Position, TooMuchWork> {
        let mut t = self.last;
        let mut steps = 0;
        'walk: while steps <= self.tris.len() {
            steps += 1;
            self.work.take(1)?;
            let tri = &self.tris[t as usize];
            for i in 0..3 {
                let a = self.points[tri.v[next(i)] as usize];
                let b = self.points[tri.v[prev(i)] as usize];
                if cross(a, b, p) < 0 && tri.n[i] != NONE {
                    t = tri.n[i];
                    continue 'walk;
                }
            }
            if let Some(pos) = self.position_in(t, p) {
                return Ok(pos);
            }
            break;
        }
        self.work.take(self.tris.len() as u64)?;
        Ok((0..self.tris.len() as u32)
            .find_map(|t| self.position_in(t, p))
            .expect("the point lies in the rectangle"))
    }

    /// Where `p` lies in triangle `t`, if it lies in it at all.
    fn position_in(&self, t: u32, p: Point) -> Option<Position> {
        let tri = &self.tris[t as usize];
        let mut on = None;
        for i in 0..3 {
            let a = self.points[tri.v[next(i)] as usize];
            let b = self.points[tri.v[prev(i)] as usize];
            match cross(a, b, p) {
                c if c < 0 => return None,
                0 => on = Some(i),
                _ => {}
            }
        }
        Some(match on {
            Some(i) => Position::OnEdge(t, i),
            None => Position::Inside(t),
        })
    }

    /// Replaces triangle `t` by three that meet at the new vertex `p`, and returns their outer
    /// edges.
    fn split_triangle(&mut self, t: u32, p: u32) -> Vec<(u32, usize)> {
        let Tri {
            v: [a, b, c],
            n: [na, nb, nc],
            c: [ca, cb, cc],
        } = self.tris[t as usize];
        let (tb, tc) = (self.tris.len() as u32, self.tris.len() as u32 + 1);
        self.tris[t as usize] = Tri {
            v: [p, b, c],
            n: [na, tb, tc],
            c: [ca, false, false],
        };
        self.tris.push(Tri {
            v: [a, p, c],
            n: [t, nb, tc],
            c: [false, cb, false],
        });
        self.tris.push(Tri {
            v: [a, b, p],
            n: [t, tb, nc],
            c: [false, false, cc],
        });
        self.replace_neighbour(nb, t, tb);
        self.replace_neighbour(nc, t, tc);
        self.vertex_tri[p as usize] = t;
        self.vertex_tri[a as usize] = tb;
        self.vertex_tri[b as usize] = t;
        self.vertex_tri[c as usize] = t;
        self.last = t;
        vec![(t, 0), (tb, 1), (tc, 2)]
    }

    /// Splits edge `i` of triangle `t`, and the triangle across it if there is one, at the new
    /// vertex `p`, and returns the outer edges of the triangles made.
    fn split_edge(&mut self, t: u32, i: usize, p: u32) -> Vec<(u32, usize)> {
        // Triangle t is (a, u, w) with the edge from u to w; the triangle across is (d, w, u).
        let tri = self.tris[t as usize];
        let (a, u, w) = (tri.v[i], tri.v[next(i)], tri.v[prev(i)]);
        let (n_wa, n_au) = (tri.n[next(i)], tri.n[prev(i)]);
        let (c_wa, c_au, c_uw) = (tri.c[next(i)], tri.c[prev(i)], tri.c[i]);
        let other = tri.n[i];

        // t becomes (a, u, p); t1 is (a, p, w).
        let t1 = self.tris.len() as u32;
        self.tris[t as usize] = Tri {
            v: [a, u, p],
            n: [NONE, t1, n_au],
            c: [c_uw, false, c_au],
        };
        self.tris.push(Tri {
            v: [a, p, w],
            n: [NONE, n_wa, t],
            c: [c_uw, c_wa, false],
        });
        self.replace_neighbour(n_wa, t, t1);
        self.vertex_tri[a as usize] = t;
        self.vertex_tri[u as usize] = t;
        self.vertex_tri[p as usize] = t;
        self.vertex_tri[w as usize] = t1;
        self.last = t;
        let mut stack = vec![(t, 2), (t1, 1)];

        if other != NONE {
            let o = self.tris[other as usize];
            let j = (0..3)
                .find(|&j| o.n[j] == t)
                .expect("neighbours are mutual");
            let d = o.v[j];
            debug_assert!(o.v[next(j)] == w && o.v[prev(j)] == u);
            let (n_ud, n_dw) = (o.n[next(j)], o.n[prev(j)]);
            let (c_ud, c_dw) = (o.c[next(j)], o.c[prev(j)]);
            // other becomes (d, w, p); t2 is (d, p, u).
            let t2 = self.tris.len() as u32;
            self.tris[other as usize] = Tri {
                v: [d, w, p],
                n: [t1, t2, n_dw],
                c: [c_uw, false, c_dw],
            };
            self.tris.push(Tri {
                v: [d, p, u],
                n: [t, n_ud, other],
                c: [c_uw, c_ud, false],
            });
            self.replace_neighbour(n_ud, other, t2);
            self.tris[t as usize].n[0] = t2;
            self.tris[t1 as usize].n[0] = other;
            self.vertex_tri[d as usize] = other;
            stack.push((other, 2));
            stack.push((t2, 1));
        }
        stack
    }

    /// Points `t`'s side of the edge it shares with `old` at `new` instead.
    fn replace_neighbour(&mut self, t: u32, old: u32, new: u32) {
        if t == NONE {
            return;
        }
        let tri = &mut self.tris[t as usize];
        let i = (0..3)
            .find(|&i| tri.n[i] == old)
            .expect("neighbours are mutual");
        tri.n[i] = new;
    }

    /// Flips edges from the stack while any is illegal, pushing the outer edges of each flip.
    fn legalize(&mut self, mut stack: Vec<(u32, usize)>) -> Result<(), TooMuchWork> {
        while let Some((t, i)) = stack.pop() {
            self.work.take(1)?;
            let tri = self.tris[t as usize];
            let o = tri.n[i];
            if o == NONE || tri.c[i] {
                continue;
            }
            let other = &self.tris[o as usize];
            let j = (0..3)
                .find(|&j| other.n[j] == t)
                .expect("neighbours are mutual");
            let [a, b, c] = tri.v.map(|v| self.points[v as usize]);
            let d = self.points[other.v[j] as usize];
            if in_circle(a, b, c, d) {
                let (t1, t2) = self.flip(t, i);
                stack.extend([(t1, 0), (t1, 2), (t2, 0), (t2, 1)]);
            }
        }
        Ok(())
    }

    /// Flips edge `i` of triangle `t`, which must have a triangle across it and form a strictly
    /// convex quadrilateral with it. Triangle `t` becomes (a, u, d) and the one across (a, d, w),
    /// where t was (a, u, w) and the one across (d, w, u). Returns the two triangles.
    fn flip(&mut self, t: u32, i: usize) -> (u32, u32) {
        let tri = self.tris[t as usize];
        let o = tri.n[i];
        let other = self.tris[o as usize];
        let j = (0..3)
            .find(|&j| other.n[j] == t)
            .expect("neighbours are mutual");
        let (a, u, w) = (tri.v[i], tri.v[next(i)], tri.v[prev(i)]);
        let d = other.v[j];
        let (n_wa, n_au) = (tri.n[next(i)], tri.n[prev(i)]);
        let (c_wa, c_au) = (tri.c[next(i)], tri.c[prev(i)]);
        let (n_ud, n_dw) = (other.n[next(j)], other.n[prev(j)]);
        let (c_ud, c_dw) = (other.c[next(j)], other.c[prev(j)]);
        self.tris[t as usize] = Tri {
            v: [a, u, d],
            n: [n_ud, o, n_au],
            c: [c_ud, false, c_au],
        };
        self.tris[o as usize] = Tri {
            v: [a, d, w],
            n: [n_dw, n_wa, t],
            c: [c_dw, c_wa, false],
        };
        self.replace_neighbour(n_ud, o, t);
        self.replace_neighbour(n_wa, t, o);
        self.vertex_tri[a as usize] = t;
        self.vertex_tri[u as usize] = t;
        self.vertex_tri[d as usize] = t;
        self.vertex_tri[w as usize] = o;
        self.last = t;
        (t, o)
    }

    /// The triangles with vertex `v` as a corner, each with `v`'s index in it.
    fn around(&self, v: u32) -> Result<Vec<(u32, usize)>, TooMuchWork> {
        let start = self.vertex_tri[v as usize];
        let index = |t: u32| -> usize {
            let tri = &self.tris[t as usize];
            (0..3)
                .find(|&k| tri.v[k] == v)
                .expect("the triangle has the vertex")
        };
        let mut out = Vec::new();
        // Turn one way round v.
        let mut t = start;
        loop {
            let k = index(t);
            self.work.take(1)?;
            out.push((t, k));
            t = self.tris[t as usize].n[prev(k)];
            if t == start {
                return Ok(out);
            }
            if t == NONE {
                break;
            }
        }
        // v is on the rectangle's edge: turn the other way from the start as well.
        let mut t = start;
        loop {
            let k = index(t);
            t = self.tris[t as usize].n[next(k)];
            if t == NONE {
                return Ok(out);
            }
            self.work.take(1)?;
            out.push((t, index(t)));
        }
    }

    /// The triangle and edge index of the edge from `a` to `b`, in either direction, if it exists.
    fn find_edge(&self, a: u32, b: u32) -> Result<Option<(u32, usize)>, TooMuchWork> {
        Ok(self.around(a)?.into_iter().find_map(|(t, k)| {
            let tri = &self.tris[t as usize];
            if tri.v[next(k)] == b {
                Some((t, prev(k)))
            } else if tri.v[prev(k)] == b {
                Some((t, next(k)))
            } else {
                None
            }
        }))
    }

    /// Marks edge `i` of `t` constrained, on both sides.
    fn constrain(&mut self, t: u32, i: usize) {
        self.tris[t as usize].c[i] = true;
        let o = self.tris[t as usize].n[i];
        if o != NONE {
            let other = &mut self.tris[o as usize];
            let j = (0..3)
                .find(|&j| other.n[j] == t)
                .expect("neighbours are mutual");
            other.c[j] = true;
        }
    }

    /// Walks the segment from `a` towards `b` and returns where it stops, which is `b` or the first
    /// vertex on the segment, with the edges the segment crosses on the way, as vertex pairs.
    fn crossed_edges(&self, a: u32, b: u32) -> Result<(u32, Vec<(u32, u32)>), TooMuchWork> {
        let pa = self.points[a as usize];
        let pb = self.points[b as usize];
        let ahead = |q: Point| {
            let (dx, dy) = (
                i64::from(pb.x) - i64::from(pa.x),
                i64::from(pb.y) - i64::from(pa.y),
            );
            dx * (i64::from(q.x) - i64::from(pa.x)) + dy * (i64::from(q.y) - i64::from(pa.y)) > 0
        };

        // The triangle at a whose far edge the segment leaves through, or a neighbour on it.
        let mut start = None;
        for (t, k) in self.around(a)? {
            let tri = &self.tris[t as usize];
            let (v1, v2) = (tri.v[next(k)], tri.v[prev(k)]);
            let (p1, p2) = (self.points[v1 as usize], self.points[v2 as usize]);
            let s1 = cross(pa, p1, pb);
            let s2 = cross(pa, p2, pb);
            if s1 == 0 && ahead(p1) {
                return Ok((v1, Vec::new()));
            }
            if s2 == 0 && ahead(p2) {
                return Ok((v2, Vec::new()));
            }
            if s1 > 0 && s2 < 0 {
                start = Some((t, k));
                break;
            }
        }
        let (mut t, k) = start.expect("the segment leaves a through one of its triangles");
        let tri = &self.tris[t as usize];
        // v[k + 1] is right of the segment and v[k + 2] left.
        let (mut r, mut l) = (tri.v[next(k)], tri.v[prev(k)]);
        let mut crossed = Vec::new();
        loop {
            self.work.take(1)?;
            crossed.push((r, l));
            let tri = &self.tris[t as usize];
            let i = (0..3)
                .find(|&i| tri.v[i] != r && tri.v[i] != l)
                .expect("a triangle");
            t = tri.n[i];
            let next_tri = &self.tris[t as usize];
            let w = (0..3)
                .map(|j| next_tri.v[j])
                .find(|&v| v != r && v != l)
                .expect("a triangle");
            if w == b {
                return Ok((b, crossed));
            }
            match cross(pa, pb, self.points[w as usize]) {
                0 => return Ok((w, crossed)),
                s if s > 0 => l = w,
                _ => r = w,
            }
        }
    }

    /// Flips the crossed edges out of the way of the segment from `a` to `b` by Sloan's method:
    /// each is flipped when its quadrilateral is strictly convex, and queued again while it still
    /// crosses the segment or could not be flipped.
    fn flip_out(&mut self, a: u32, b: u32, crossed: Vec<(u32, u32)>) -> Result<(), TooMuchWork> {
        let pa = self.points[a as usize];
        let pb = self.points[b as usize];
        let mut queue: VecDeque<(u32, u32)> = crossed.into();
        while let Some((u, v)) = queue.pop_front() {
            let (t, i) = self
                .find_edge(u, v)?
                .expect("a crossed edge stays until flipped");
            let tri = self.tris[t as usize];
            let o = tri.n[i];
            let other = &self.tris[o as usize];
            let j = (0..3)
                .find(|&j| other.n[j] == t)
                .expect("neighbours are mutual");
            let p = tri.v[i];
            let q = other.v[j];
            let (pp, pq) = (self.points[p as usize], self.points[q as usize]);
            let su = cross(pp, pq, self.points[u as usize]).signum();
            let sv = cross(pp, pq, self.points[v as usize]).signum();
            if su * sv < 0 {
                self.flip(t, i);
                let sp = cross(pa, pb, pp).signum();
                let sq = cross(pa, pb, pq).signum();
                if sp * sq < 0 {
                    queue.push_back((p, q));
                }
            } else {
                queue.push_back((u, v));
            }
        }
        Ok(())
    }

    /// Checks the structure: counter-clockwise triangles, mutual neighbours, matching constraint
    /// flags, and vertex triangles that hold their vertices.
    #[cfg(test)]
    pub fn check(&self) {
        for (t, tri) in self.tris.iter().enumerate() {
            let [a, b, c] = tri.v.map(|v| self.points[v as usize]);
            assert!(cross(a, b, c) > 0, "triangle {t} is not counter-clockwise");
            for i in 0..3 {
                let o = tri.n[i];
                if o == NONE {
                    continue;
                }
                let other = &self.tris[o as usize];
                let j = (0..3).find(|&j| other.n[j] == t as u32).expect("mutual");
                assert_eq!(other.v[next(j)], tri.v[prev(i)]);
                assert_eq!(other.v[prev(j)], tri.v[next(i)]);
                assert_eq!(other.c[j], tri.c[i]);
            }
        }
        for (v, &t) in self.vertex_tri.iter().enumerate() {
            assert!(self.tris[t as usize].v.contains(&(v as u32)));
        }
    }

    /// Whether every edge is constrained or locally Delaunay.
    #[cfg(test)]
    pub fn is_delaunay(&self) -> bool {
        self.tris.iter().enumerate().all(|(t, tri)| {
            (0..3).all(|i| {
                let o = tri.n[i];
                if o == NONE || tri.c[i] {
                    return true;
                }
                let other = &self.tris[o as usize];
                let j = (0..3).find(|&j| other.n[j] == t as u32).expect("mutual");
                let [a, b, c] = tri.v.map(|v| self.points[v as usize]);
                !in_circle(a, b, c, self.points[other.v[j] as usize])
            })
        })
    }

    /// Whether the edge between `a` and `b` exists and is constrained.
    #[cfg(test)]
    pub fn is_constrained(&self, a: u32, b: u32) -> bool {
        let found = self.find_edge(a, b).unwrap();
        found.is_some_and(|(t, i)| self.tris[t as usize].c[i])
    }
}

/// Whether `d` lies inside the circle through the counter-clockwise triangle `a`, `b`, `c`, with
/// cocircular points resolved by symbolic perturbation.
///
/// Lift each point `p` to the paraboloid at height `p.x² + p.y²`, then raise it by a symbolic
/// amount that is larger for points earlier in (x, y) order, each infinitely larger than the next.
/// `d` is inside when its lifted point lies below the plane through the other three. When the four
/// points are exactly cocircular the earliest of them decides: if it is `d`, raising it puts it
/// above the plane, so `d` is outside; if it is a corner of the triangle, raising that corner
/// raises the plane at `d` exactly when `d` is on the same side of the opposite edge as the corner.
/// No three distinct cocircular points are collinear, so this always decides.
pub(super) fn in_circle(a: Point, b: Point, c: Point, d: Point) -> bool {
    let det = in_circle_det(a, b, c, d);
    if det != 0 {
        return det > 0;
    }
    let first = a.min(b).min(c).min(d);
    if first == d {
        false
    } else if first == a {
        cross(b, c, d) > 0
    } else if first == b {
        cross(c, a, d) > 0
    } else {
        cross(a, b, d) > 0
    }
}

/// The incircle determinant: positive when `d` is strictly inside the circle through the
/// counter-clockwise `a`, `b`, `c`, zero when the four are cocircular. Inside the coordinate limit
/// each term is below 2<sup>103</sup>, so the sum fits in `i128`.
fn in_circle_det(a: Point, b: Point, c: Point, d: Point) -> i128 {
    let diff = |p: Point| {
        let x = i64::from(p.x) - i64::from(d.x);
        let y = i64::from(p.y) - i64::from(d.y);
        (x, y, i128::from(x * x + y * y))
    };
    let (ax, ay, al) = diff(a);
    let (bx, by, bl) = diff(b);
    let (cx, cy, cl) = diff(c);
    al * i128::from(bx * cy - cx * by)
        + bl * i128::from(cx * ay - ax * cy)
        + cl * i128::from(ax * by - bx * ay)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SplitMix64, for repeatable random points.
    struct Sequence(u64);

    impl Sequence {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        fn range(&mut self, lo: i32, hi: i32) -> i32 {
            lo + (self.next() % (hi - lo + 1) as u64) as i32
        }
    }

    fn edges(t: &Triangulation) -> Vec<(u32, u32)> {
        let mut e: Vec<(u32, u32)> = t
            .triangles()
            .flat_map(|[a, b, c]| [(a, b), (b, c), (c, a)])
            .map(|(a, b)| (a.min(b), a.max(b)))
            .collect();
        e.sort_unstable();
        e.dedup();
        e
    }

    /// The edges as point pairs, so triangulations built in different orders compare.
    fn point_edges(t: &Triangulation) -> Vec<(Point, Point)> {
        let p = t.points();
        let mut e: Vec<(Point, Point)> = edges(t)
            .into_iter()
            .map(|(a, b)| {
                let (pa, pb) = (p[a as usize], p[b as usize]);
                (pa.min(pb), pa.max(pb))
            })
            .collect();
        e.sort_unstable();
        e
    }

    #[test]
    fn in_circle_is_exact() {
        let (a, b, c) = (Point::new(0, 0), Point::new(10, 0), Point::new(0, 10));
        assert!(in_circle(a, b, c, Point::new(5, 5)));
        assert!(!in_circle(a, b, c, Point::new(11, 11)));
        assert!(in_circle(a, b, c, Point::new(9, 9)));
        // Cocircular: the square's fourth corner.
        assert_eq!(in_circle_det(a, b, c, Point::new(10, 10)), 0);
    }

    #[test]
    fn cocircular_quadrilaterals_choose_the_diagonal_away_from_the_first_point() {
        // For any four cocircular points in convex position, exactly one diagonal is legal, and it
        // does not touch the earliest point.
        let quads = [
            [
                Point::new(0, 0),
                Point::new(10, 0),
                Point::new(10, 10),
                Point::new(0, 10),
            ],
            [
                Point::new(5, 0),
                Point::new(10, 5),
                Point::new(5, 10),
                Point::new(0, 5),
            ],
            [
                Point::new(3, -4),
                Point::new(5, 0),
                Point::new(-3, 4),
                Point::new(-5, 0),
            ],
            [
                Point::new(0, -5),
                Point::new(4, 3),
                Point::new(-3, 4),
                Point::new(-4, -3),
            ],
        ];
        for q in quads {
            for rot in 0..4 {
                let [p0, p1, p2, p3] = [0, 1, 2, 3].map(|k| q[(k + rot) % 4]);
                // Diagonal p0-p2: triangles (p0, p1, p2) and (p0, p2, p3).
                let keep_02 = !in_circle(p0, p1, p2, p3) && !in_circle(p2, p3, p0, p1);
                // Diagonal p1-p3: triangles (p1, p2, p3) and (p1, p3, p0).
                let keep_13 = !in_circle(p1, p2, p3, p0) && !in_circle(p3, p0, p1, p2);
                assert!(keep_02 != keep_13, "{q:?} {rot}");
                let first = q.iter().min().copied().unwrap();
                let diag = if keep_02 { [p0, p2] } else { [p1, p3] };
                assert!(!diag.contains(&first), "{q:?} {rot}");
            }
        }
    }

    #[test]
    fn random_points_give_a_delaunay_triangulation() {
        let mut seq = Sequence(7);
        let work = Work::new(u64::MAX);
        let mut t = Triangulation::new(Point::new(0, 0), Point::new(1000, 800), &work).unwrap();
        let mut seen = vec![
            Point::new(0, 0),
            Point::new(1000, 0),
            Point::new(1000, 800),
            Point::new(0, 800),
        ];
        for _ in 0..400 {
            // A coarse lattice gives many collinear and cocircular points, and points on the edges.
            let p = Point::new(seq.range(0, 20) * 50, seq.range(0, 16) * 50);
            if !seen.contains(&p) {
                seen.push(p);
                t.insert(p).unwrap();
            }
        }
        t.check();
        assert!(t.is_delaunay());
        // Euler: a triangulation of n points with h on the hull has 2n - 2 - h triangles.
        let n = t.points().len();
        let hull = t
            .points()
            .iter()
            .filter(|p| p.x == 0 || p.x == 1000 || p.y == 0 || p.y == 800)
            .count();
        assert_eq!(t.triangles().count(), 2 * n - 2 - hull);
    }

    #[test]
    fn the_triangulation_does_not_depend_on_insertion_order() {
        let mut seq = Sequence(11);
        let mut pts = Vec::new();
        for _ in 0..200 {
            let p = Point::new(seq.range(1, 29) * 30, seq.range(1, 29) * 30);
            if !pts.contains(&p) {
                pts.push(p);
            }
        }
        let build = |pts: &[Point]| {
            let work = Work::new(u64::MAX);
            let mut t = Triangulation::new(Point::new(0, 0), Point::new(900, 900), &work).unwrap();
            for &p in pts {
                t.insert(p).unwrap();
            }
            t.check();
            point_edges(&t)
        };
        let forward = build(&pts);
        pts.reverse();
        assert_eq!(build(&pts), forward);
        pts.sort();
        assert_eq!(build(&pts), forward);
    }

    #[test]
    fn constraints_become_edges_and_the_rest_stays_delaunay() {
        let mut seq = Sequence(3);
        let work = Work::new(u64::MAX);
        let mut t = Triangulation::new(Point::new(0, 0), Point::new(2000, 2000), &work).unwrap();
        let (c, d) = (Point::new(150, 1500), Point::new(1850, 1700));
        let mut pts = Vec::new();
        for _ in 0..300 {
            let p = Point::new(seq.range(1, 1999), seq.range(1, 1999));
            if !pts.contains(&p) && p.y != 1000 && cross(c, d, p) != 0 {
                pts.push(p);
            }
        }
        for &p in &pts {
            t.insert(p).unwrap();
        }
        // A long horizontal constraint across the middle, through two vertices on it, and a
        // diagonal one between existing vertices.
        let a = t.insert(Point::new(100, 1000)).unwrap();
        let m = t.insert(Point::new(700, 1000)).unwrap();
        let b = t.insert(Point::new(1900, 1000)).unwrap();
        let (c, d) = (t.insert(c).unwrap(), t.insert(d).unwrap());
        t.insert_constraint(a, b).unwrap();
        t.insert_constraint(c, d).unwrap();
        t.make_delaunay().unwrap();
        t.check();
        assert!(t.is_delaunay());
        assert!(t.is_constrained(a, m));
        assert!(t.is_constrained(m, b));
        assert!(t.is_constrained(c, d));
        // Inserting it again changes nothing.
        let before = point_edges(&t);
        t.insert_constraint(b, a).unwrap();
        assert_eq!(point_edges(&t), before);
    }

    #[test]
    fn a_constraint_along_the_rectangle_edge() {
        let work = Work::new(u64::MAX);
        let mut t = Triangulation::new(Point::new(0, 0), Point::new(100, 100), &work).unwrap();
        let p = t.insert(Point::new(50, 0)).unwrap();
        let q = t.insert(Point::new(50, 50)).unwrap();
        t.insert_constraint(0, p).unwrap();
        t.insert_constraint(q, 2).unwrap();
        t.make_delaunay().unwrap();
        t.check();
        assert!(t.is_constrained(0, p));
        assert!(t.is_constrained(q, 2));
    }
}
