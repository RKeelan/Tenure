//! The height grid of a city, with 4 m cells, baked from the authored terrain in integer arithmetic
//! by a specified interpolation, so the same terrain always bakes to the same grid, or read from a
//! 16-bit greyscale PNG height image that a scenario map supplies in place of authored terrain.
//!
//! `docs/specs/terrain.md` specifies both exactly. In short:
//!
//! - Heights are whole centimetres in `i32`, within [`HEIGHT_LIMIT`] of zero.
//! - The grid covers the plane from its south-west corner in cells of [`CELL_SIZE`] decimetres,
//!   rounding the plane up to whole cells, and each cell's height is taken at its centre.
//! - Baking triangulates the terrain's vertices by the constrained Delaunay triangulation, with
//!   breaklines and terrace edges as constraints, and interpolates linearly in each triangle,
//!   rounding to the nearest centimetre. Beyond the convex hull of the terrain the ground levels
//!   out towards the edge of the grid.

mod image;
mod triangulation;
mod work;

use std::collections::BTreeMap;
use std::fmt;

use crate::geom::{
    Location, Point, Rect, RingError, SegmentIntersection, SpatialIndex, check_ring,
    check_ring_pairs, cross, locate, on_segment, segment_intersection, squared_distance,
    squared_distance_to_segment,
};
use crate::layers::terrain::Terrain;

pub use image::{HeightImageError, HeightScale};
use triangulation::Triangulation;
use work::{MOST_STEPS, TooMuchWork, Work};

/// The side of a cell, in decimetres: 4 m.
pub const CELL_SIZE: i32 = 40;

/// The most cells on either side of a grid: 4,096 cells is 16.4 km.
pub const MAX_CELLS_PER_SIDE: u32 = 4096;

/// The largest height magnitude, in centimetres: 10 km.
pub const HEIGHT_LIMIT: i32 = 1_000_000;

/// The spacing, in decimetres, of the points on the edge of the grid that the ground beyond the
/// terrain levels out towards: 256 m, or 64 cells.
pub const EDGE_SPACING: i32 = 2560;

/// A grid of ground heights in whole centimetres, one for each 4 m cell of the plane.
///
/// Cell `(column, row)` covers the half-open square from `origin + 40 × (column, row)` to
/// `origin + 40 × (column + 1, row + 1)` decimetres, so row 0 is the southernmost and column 0 the
/// westernmost. Heights are stored by row from the south, west to east within a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeightGrid {
    origin: Point,
    columns: u32,
    rows: u32,
    heights: Vec<i32>,
}

/// Why a plane cannot have a height grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaneError {
    /// The plane has no width or no height.
    Empty,
    /// The plane needs more than [`MAX_CELLS_PER_SIDE`] cells on a side.
    TooLarge {
        /// The columns it needs.
        columns: u64,
        /// The rows it needs.
        rows: u64,
    },
    /// The grid would reach beyond [`crate::geom::COORD_LIMIT`].
    OutOfRange,
}

/// One authored terrain feature, by its kind and index in [`Terrain`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TerrainFeature {
    /// `Terrain::terraces[i]`.
    Terrace(usize),
    /// `Terrain::spot_heights[i]`.
    SpotHeight(usize),
    /// `Terrain::breaklines[i]`.
    Breakline(usize),
}

/// Why terrain cannot be baked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeError {
    /// The plane cannot have a grid.
    Plane(PlaneError),
    /// There are no terraces, spot heights or breaklines.
    NoTerrain,
    /// A vertex lies outside the plane.
    OutsidePlane {
        /// The feature.
        feature: TerrainFeature,
        /// The vertex.
        point: Point,
    },
    /// A height is beyond [`HEIGHT_LIMIT`].
    HeightOutOfRange {
        /// The feature.
        feature: TerrainFeature,
        /// The height, in centimetres.
        height: i32,
    },
    /// A terrace's ring is not a simple polygon.
    InvalidTerrace {
        /// The terrace.
        feature: TerrainFeature,
        /// What is wrong with the ring. It is never [`RingError::Clockwise`].
        error: RingError,
    },
    /// A breakline has fewer than two vertices.
    TooFewVertices {
        /// The breakline.
        feature: TerrainFeature,
    },
    /// Two consecutive vertices of a breakline coincide.
    ZeroLengthSegment {
        /// The breakline.
        feature: TerrainFeature,
        /// Where the vertices are.
        point: Point,
    },
    /// Two vertices at the same point have different heights. `first` is the lesser feature.
    ConflictingHeights {
        /// Where the vertices are.
        point: Point,
        /// One feature with its height there.
        first: (TerrainFeature, i32),
        /// Another feature with a different height there.
        second: (TerrainFeature, i32),
    },
    /// A vertex lies on a breakline or terrace edge between that edge's ends.
    VertexOnSegment {
        /// The least feature with the vertex.
        vertex: TerrainFeature,
        /// The vertex.
        point: Point,
        /// The feature with the edge.
        segment: TerrainFeature,
    },
    /// Two breakline or terrace edges cross.
    CrossingSegments {
        /// The feature with one edge.
        first: TerrainFeature,
        /// The feature with the other.
        second: TerrainFeature,
    },
    /// A vertex lies strictly inside a terrace.
    VertexInsideTerrace {
        /// The least feature with the vertex.
        vertex: TerrainFeature,
        /// The vertex.
        point: Point,
        /// The terrace.
        terrace: TerrainFeature,
    },
    /// Baking would take too long.
    TooComplex,
}

impl From<TooMuchWork> for BakeError {
    fn from(_: TooMuchWork) -> Self {
        Self::TooComplex
    }
}

impl HeightGrid {
    /// A grid for `plane` with every cell at `height` centimetres.
    pub fn flat(plane: Rect, height: i32) -> Result<HeightGrid, PlaneError> {
        let (origin, columns, rows) = layout(plane)?;
        Ok(HeightGrid {
            origin,
            columns,
            rows,
            heights: vec![height; columns as usize * rows as usize],
        })
    }

    /// Bakes `terrain` into a grid for `plane`, as `docs/specs/terrain.md` specifies.
    pub fn bake(plane: Rect, terrain: &Terrain) -> Result<HeightGrid, BakeError> {
        HeightGrid::bake_within(plane, terrain, &Work::new(MOST_STEPS))
    }

    /// Bakes `terrain` into a grid for `plane` in the steps that `work` has.
    fn bake_within(plane: Rect, terrain: &Terrain, work: &Work) -> Result<HeightGrid, BakeError> {
        let (origin, columns, rows) = layout(plane).map_err(BakeError::Plane)?;
        let inputs = Inputs::gather(plane, terrain, work)?;
        inputs.validate(terrain, work)?;
        let mesh = Mesh::build(&inputs, origin, columns, rows, work)?;
        let mut grid = HeightGrid {
            origin,
            columns,
            rows,
            heights: vec![i32::MIN; columns as usize * rows as usize],
        };
        mesh.rasterize(&mut grid, work)?;
        debug_assert!(grid.heights.iter().all(|&h| h != i32::MIN));
        Ok(grid)
    }

    /// The south-west corner of cell `(0, 0)`.
    pub fn origin(&self) -> Point {
        self.origin
    }

    /// The number of columns, west to east.
    pub fn columns(&self) -> u32 {
        self.columns
    }

    /// The number of rows, south to north.
    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// The heights in centimetres, by row from the south, west to east within a row.
    pub fn heights(&self) -> &[i32] {
        &self.heights
    }

    /// The height of a cell in centimetres, or `None` if the cell is beyond the grid.
    pub fn height(&self, column: u32, row: u32) -> Option<i32> {
        (column < self.columns && row < self.rows)
            .then(|| self.heights[row as usize * self.columns as usize + column as usize])
    }

    /// The centre of a cell, where its height is taken.
    pub fn cell_centre(&self, column: u32, row: u32) -> Point {
        Point::new(
            self.origin.x + CELL_SIZE * column as i32 + CELL_SIZE / 2,
            self.origin.y + CELL_SIZE * row as i32 + CELL_SIZE / 2,
        )
    }

    /// The cell holding `p`, or `None` if `p` is beyond the grid.
    pub fn cell_at(&self, p: Point) -> Option<(u32, u32)> {
        let column = (i64::from(p.x) - i64::from(self.origin.x)).div_euclid(CELL_SIZE.into());
        let row = (i64::from(p.y) - i64::from(self.origin.y)).div_euclid(CELL_SIZE.into());
        let inside = (0..i64::from(self.columns)).contains(&column)
            && (0..i64::from(self.rows)).contains(&row);
        inside.then_some((column as u32, row as u32))
    }
}

/// The origin, columns and rows of the grid for `plane`.
fn layout(plane: Rect) -> Result<(Point, u32, u32), PlaneError> {
    if plane.width() == 0 || plane.height() == 0 {
        return Err(PlaneError::Empty);
    }
    let size = i64::from(CELL_SIZE);
    let columns = (plane.width() + size - 1) / size;
    let rows = (plane.height() + size - 1) / size;
    if columns > i64::from(MAX_CELLS_PER_SIDE) || rows > i64::from(MAX_CELLS_PER_SIDE) {
        return Err(PlaneError::TooLarge {
            columns: columns as u64,
            rows: rows as u64,
        });
    }
    let origin = plane.min();
    let limit = i64::from(crate::geom::COORD_LIMIT);
    let far_x = i64::from(origin.x) + columns * size;
    let far_y = i64::from(origin.y) + rows * size;
    if !origin.is_within_limit() || far_x > limit || far_y > limit {
        return Err(PlaneError::OutOfRange);
    }
    Ok((origin, columns as u32, rows as u32))
}

/// `n / d` rounded to the nearest integer, halves upwards: `floor((2n + d) / 2d)`. `d` is
/// positive.
fn round_div(n: i128, d: i128) -> i128 {
    debug_assert!(d > 0);
    const SMALL: i128 = 1 << 61;
    if -SMALL < n && n < SMALL && d < SMALL {
        // The same value, by the faster 64-bit division.
        let (n, d) = (n as i64, d as i64);
        return i128::from((2 * n + d).div_euclid(2 * d));
    }
    (2 * n + d).div_euclid(2 * d)
}

/// The terrain's vertices and constraint segments, merged and checked.
struct Inputs {
    /// Each distinct vertex with its height and the least feature that has it, sorted by point.
    vertices: Vec<(Point, i32, TerrainFeature)>,
    /// Each distinct segment, with its lesser end first, and the least feature that has it,
    /// sorted.
    segments: Vec<(Point, Point, TerrainFeature)>,
}

impl Inputs {
    fn gather(plane: Rect, terrain: &Terrain, work: &Work) -> Result<Inputs, BakeError> {
        if terrain.is_empty() {
            return Err(BakeError::NoTerrain);
        }
        let mut vertices = Vec::new();
        let mut segments = Vec::new();
        let mut vertex = |feature, point: Point, height: i32| {
            if !plane.contains_point(point) {
                return Err(BakeError::OutsidePlane { feature, point });
            }
            if height.unsigned_abs() > HEIGHT_LIMIT as u32 {
                return Err(BakeError::HeightOutOfRange { feature, height });
            }
            vertices.push((point, height, feature));
            Ok(())
        };

        for (k, terrace) in terrain.terraces.iter().enumerate() {
            let feature = TerrainFeature::Terrace(k);
            for &p in &terrace.ring {
                vertex(feature, p, terrace.height)?;
            }
            work.take(check_ring_pairs(&terrace.ring))?;
            match check_ring(&terrace.ring) {
                Ok(()) | Err(RingError::Clockwise) => {}
                Err(error) => return Err(BakeError::InvalidTerrace { feature, error }),
            }
            let n = terrace.ring.len();
            for i in 0..n {
                segments.push((terrace.ring[i], terrace.ring[(i + 1) % n], feature));
            }
        }
        for (k, spot) in terrain.spot_heights.iter().enumerate() {
            vertex(TerrainFeature::SpotHeight(k), spot.at, spot.height)?;
        }
        for (k, line) in terrain.breaklines.iter().enumerate() {
            let feature = TerrainFeature::Breakline(k);
            for &(p, h) in &line.vertices {
                vertex(feature, p, h)?;
            }
            if line.vertices.len() < 2 {
                return Err(BakeError::TooFewVertices { feature });
            }
            for pair in line.vertices.windows(2) {
                let (a, b) = (pair[0].0, pair[1].0);
                if a == b {
                    return Err(BakeError::ZeroLengthSegment { feature, point: a });
                }
                segments.push((a, b, feature));
            }
        }

        vertices.sort_unstable_by_key(|&(p, h, f)| (p, f, h));
        let mut merged: Vec<(Point, i32, TerrainFeature)> = Vec::with_capacity(vertices.len());
        for (p, h, f) in vertices {
            match merged.last() {
                Some(&(q, g, first)) if q == p => {
                    if g != h {
                        return Err(BakeError::ConflictingHeights {
                            point: p,
                            first: (first, g),
                            second: (f, h),
                        });
                    }
                }
                _ => merged.push((p, h, f)),
            }
        }

        let mut segments: Vec<(Point, Point, TerrainFeature)> = segments
            .into_iter()
            .map(|(a, b, f)| (a.min(b), a.max(b), f))
            .collect();
        segments.sort_unstable();
        segments.dedup_by(|later, earlier| (later.0, later.1) == (earlier.0, earlier.1));

        Ok(Inputs {
            vertices: merged,
            segments,
        })
    }

    /// Checks that no vertex lies inside a segment or a terrace and that no two segments cross.
    fn validate(&self, terrain: &Terrain, work: &Work) -> Result<(), BakeError> {
        let mut index = SpatialIndex::new();
        for (k, &(a, b, _)) in self.segments.iter().enumerate() {
            index.insert(k, Rect::new(a, b));
        }
        for &(p, _, vertex) in &self.vertices {
            let (found, steps) = index.query_counted(Rect::of_point(p));
            work.take(steps)?;
            for k in found {
                let (a, b, segment) = self.segments[k];
                if p != a && p != b && on_segment(p, a, b) {
                    return Err(BakeError::VertexOnSegment {
                        vertex,
                        point: p,
                        segment,
                    });
                }
            }
        }
        for (k, &(a, b, first)) in self.segments.iter().enumerate() {
            let (found, steps) = index.query_counted(Rect::new(a, b));
            work.take(steps)?;
            for j in found {
                let (c, d, second) = self.segments[j];
                if j > k && segment_intersection(a, b, c, d) == SegmentIntersection::Crossing {
                    return Err(BakeError::CrossingSegments { first, second });
                }
            }
        }

        let mut terraces = SpatialIndex::new();
        for (k, terrace) in terrain.terraces.iter().enumerate() {
            if let Some(r) = Rect::of_points(&terrace.ring) {
                terraces.insert(k, r);
            }
        }
        for &(p, _, vertex) in &self.vertices {
            let (found, steps) = terraces.query_counted(Rect::of_point(p));
            work.take(steps)?;
            for k in found {
                work.take(terrain.terraces[k].ring.len() as u64)?;
                if locate(p, &terrain.terraces[k].ring) == Location::Inside {
                    return Err(BakeError::VertexInsideTerrace {
                        vertex,
                        point: p,
                        terrace: TerrainFeature::Terrace(k),
                    });
                }
            }
        }
        Ok(())
    }

    /// The height of the vertex at `p`, which must be a vertex.
    fn height_at(&self, p: Point) -> i32 {
        let k = self
            .vertices
            .binary_search_by_key(&p, |v| v.0)
            .expect("a vertex");
        self.vertices[k].1
    }
}

/// The convex hull of distinct points sorted by (x, y), counter-clockwise from the least point,
/// without collinear vertices: one point if there is one, the two ends if all are collinear.
fn convex_hull(points: &[Point]) -> Vec<Point> {
    if points.len() < 2 {
        return points.to_vec();
    }
    // Andrew's monotone chain: the lower chain west to east, then the upper chain back, each
    // dropping its last point, which starts the other.
    fn extend(hull: &mut Vec<Point>, floor: usize, p: Point) {
        while hull.len() >= floor + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0 {
            hull.pop();
        }
        hull.push(p);
    }
    let mut hull = Vec::with_capacity(points.len() + 1);
    for &p in points {
        extend(&mut hull, 0, p);
    }
    hull.pop();
    let floor = hull.len();
    for &p in points.iter().rev() {
        extend(&mut hull, floor, p);
    }
    hull.pop();
    hull
}

/// A piece of the hull's boundary: its two ends, each with its height.
type HullPiece = ((Point, i32), (Point, i32));

/// The boundary of the convex hull of the vertices as segments between consecutive vertices on
/// it, with collinear vertices included.
fn hull_pieces(inputs: &Inputs, work: &Work) -> Result<Vec<HullPiece>, TooMuchWork> {
    let points: Vec<Point> = inputs.vertices.iter().map(|v| v.0).collect();
    let hull = convex_hull(&points);
    let edges: Vec<(Point, Point)> = match hull.len() {
        0 | 1 => Vec::new(),
        2 => vec![(hull[0], hull[1])],
        n => (0..n).map(|i| (hull[i], hull[(i + 1) % n])).collect(),
    };
    let mut pieces = Vec::new();
    work.take(edges.len() as u64 * points.len() as u64)?;
    for (a, b) in edges {
        let mut on: Vec<Point> = points
            .iter()
            .copied()
            .filter(|&p| p != a && p != b && on_segment(p, a, b))
            .collect();
        on.sort_unstable_by_key(|&p| squared_distance(a, p));
        let mut from = a;
        for p in on.into_iter().chain([b]) {
            pieces.push(((from, inputs.height_at(from)), (p, inputs.height_at(p))));
            from = p;
        }
    }
    Ok(pieces)
}

/// The height, rounded as in the triangles, of the nearest point to `p` on the hull's boundary.
fn hull_height(p: Point, inputs: &Inputs, pieces: &[HullPiece]) -> i32 {
    let Some(&((a, ha), (b, hb))) = pieces
        .iter()
        .min_by_key(|((a, _), (b, _))| squared_distance_to_segment(p, *a, *b))
    else {
        // A hull of one point.
        return inputs.vertices[0].1;
    };
    let (dx, dy) = (
        i64::from(b.x) - i64::from(a.x),
        i64::from(b.y) - i64::from(a.y),
    );
    let along = dx * (i64::from(p.x) - i64::from(a.x)) + dy * (i64::from(p.y) - i64::from(a.y));
    let length2 = dx * dx + dy * dy;
    if along <= 0 {
        ha
    } else if along >= length2 {
        hb
    } else {
        let n = i128::from(ha) * i128::from(length2)
            + i128::from(along) * (i128::from(hb) - i128::from(ha));
        round_div(n, length2.into()) as i32
    }
}

/// The key of `p` on the Z-order curve from `origin`, which keeps consecutive insertions close.
fn z_order(p: Point, origin: Point) -> u64 {
    let x = (p.x - origin.x) as u32;
    let y = (p.y - origin.y) as u32;
    (0..32).fold(0u64, |key, bit| {
        key | (u64::from((x >> bit) & 1) << (2 * bit))
            | (u64::from((y >> bit) & 1) << (2 * bit + 1))
    })
}

/// The triangulated terrain with a height at every vertex.
struct Mesh<'a> {
    triangulation: Triangulation<'a>,
    heights: Vec<i32>,
}

impl<'a> Mesh<'a> {
    fn build(
        inputs: &Inputs,
        origin: Point,
        columns: u32,
        rows: u32,
        work: &'a Work,
    ) -> Result<Mesh<'a>, TooMuchWork> {
        let far = Point::new(
            origin.x + CELL_SIZE * columns as i32,
            origin.y + CELL_SIZE * rows as i32,
        );
        let mut triangulation = Triangulation::new(origin, far, work)?;
        let mut ids: BTreeMap<Point, u32> = triangulation
            .points()
            .iter()
            .enumerate()
            .map(|(k, &p)| (p, k as u32))
            .collect();
        let mut heights: Vec<Option<i32>> = vec![None; 4];

        let mut order: Vec<usize> = (0..inputs.vertices.len()).collect();
        order.sort_unstable_by_key(|&k| (z_order(inputs.vertices[k].0, origin), k));
        for k in order {
            let (p, h, _) = inputs.vertices[k];
            match ids.get(&p) {
                Some(&corner) => heights[corner as usize] = Some(h),
                None => {
                    ids.insert(p, triangulation.insert(p)?);
                    heights.push(Some(h));
                }
            }
        }

        let pieces = hull_pieces(inputs, work)?;
        let edge_points = edge_points(origin, far);
        work.take(edge_points.len() as u64 * pieces.len() as u64)?;
        for p in edge_points {
            let on_hull = pieces.iter().any(|((a, _), (b, _))| on_segment(p, *a, *b));
            if !ids.contains_key(&p) && !on_hull {
                ids.insert(p, triangulation.insert(p)?);
                heights.push(None);
            }
        }

        let constraints = inputs
            .segments
            .iter()
            .map(|&(a, b, _)| (a, b))
            .chain(pieces.iter().map(|&((a, _), (b, _))| (a, b)));
        for (a, b) in constraints {
            triangulation.insert_constraint(ids[&a], ids[&b])?;
        }
        triangulation.make_delaunay()?;

        let heights = heights
            .iter()
            .zip(triangulation.points())
            .map(|(h, &p)| h.unwrap_or_else(|| hull_height(p, inputs, &pieces)))
            .collect();
        Ok(Mesh {
            triangulation,
            heights,
        })
    }

    /// Sets each cell of `grid` whose centre lies in a triangle, edges included, to the height
    /// interpolated there. A centre on an edge shared by two triangles gets the same height from
    /// each, since the exact value is the same.
    fn rasterize(&self, grid: &mut HeightGrid, work: &Work) -> Result<(), TooMuchWork> {
        let points = self.triangulation.points();
        let size = i64::from(CELL_SIZE);
        let (x0, y0) = (
            i64::from(grid.origin.x) + size / 2,
            i64::from(grid.origin.y) + size / 2,
        );
        let last_column = i64::from(grid.columns) - 1;
        let last_row = i64::from(grid.rows) - 1;
        for [a, b, c] in self.triangulation.triangles() {
            let corners = [a, b, c].map(|v| points[v as usize]);
            let hs = [a, b, c].map(|v| i128::from(self.heights[v as usize]));
            let [pa, pb, pc] = corners;
            let area = i128::from(cross(pa, pb, pc));
            let ys = corners.map(|p| i64::from(p.y));
            let lowest = ys.into_iter().min().expect("three");
            let highest = ys.into_iter().max().expect("three");
            let first_row = (lowest - y0 + size - 1).div_euclid(size).max(0);
            let end_row = (highest - y0).div_euclid(size).min(last_row);
            // The weight of each corner is the doubled area of the triangle that the point makes
            // with the opposite edge; along a row it changes by `step` for each cell.
            let edges = [(pb, pc), (pc, pa), (pa, pb)];
            let steps = edges.map(|(p, q)| size * (i64::from(p.y) - i64::from(q.y)));
            work.take((end_row - first_row + 1).max(0) as u64)?;
            for row in first_row..=end_row {
                let start = Point::new(x0 as i32, (y0 + size * row) as i32);
                let weights = edges.map(|(p, q)| cross(p, q, start));
                let (mut lo, mut hi) = (0, last_column);
                for (w, step) in weights.into_iter().zip(steps) {
                    // Keep the columns where w + step × column >= 0.
                    match step.cmp(&0) {
                        std::cmp::Ordering::Greater => {
                            lo = lo.max((-w + step - 1).div_euclid(step))
                        }
                        std::cmp::Ordering::Less => hi = hi.min(w.div_euclid(-step)),
                        std::cmp::Ordering::Equal if w < 0 => hi = -1,
                        std::cmp::Ordering::Equal => {}
                    }
                }
                if lo > hi {
                    continue;
                }
                let at = |column: i64| -> i128 {
                    (0..3)
                        .map(|k| hs[k] * i128::from(weights[k] + steps[k] * column))
                        .sum()
                };
                let mut numerator = at(lo);
                let delta = at(lo + 1) - numerator;
                let base = row as usize * grid.columns as usize;
                for column in lo..=hi {
                    grid.heights[base + column as usize] = round_div(numerator, area) as i32;
                    numerator += delta;
                }
            }
        }
        Ok(())
    }
}

/// The points on the edge of the rectangle from `min` to `max` that the ground beyond the terrain
/// levels out towards: the corners, and every multiple of [`EDGE_SPACING`] from `min` along each
/// side.
fn edge_points(min: Point, max: Point) -> Vec<Point> {
    let mut points = vec![min, Point::new(max.x, min.y), max, Point::new(min.x, max.y)];
    let mut x = min.x + EDGE_SPACING;
    while x < max.x {
        points.push(Point::new(x, min.y));
        points.push(Point::new(x, max.y));
        x += EDGE_SPACING;
    }
    let mut y = min.y + EDGE_SPACING;
    while y < max.y {
        points.push(Point::new(min.x, y));
        points.push(Point::new(max.x, y));
        y += EDGE_SPACING;
    }
    points
}

impl fmt::Display for TerrainFeature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Terrace(k) => write!(f, "terrace {k}"),
            Self::SpotHeight(k) => write!(f, "spot height {k}"),
            Self::Breakline(k) => write!(f, "breakline {k}"),
        }
    }
}

impl fmt::Display for PlaneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "the plane has no area"),
            Self::TooLarge { columns, rows } => write!(
                f,
                "the plane needs {columns} by {rows} cells, more than {MAX_CELLS_PER_SIDE} on a side"
            ),
            Self::OutOfRange => write!(f, "the plane is beyond the coordinate limit"),
        }
    }
}

impl std::error::Error for PlaneError {}

/// A point as `(x, y)` in decimetres.
struct Dm(Point);

impl fmt::Display for Dm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.0.x, self.0.y)
    }
}

impl BakeError {
    /// The error as text, with each feature named by `name` rather than by its kind and index, as
    /// the city document's terrain layers name features by their identifiers.
    pub fn display_with<'a>(
        &'a self,
        name: &'a dyn Fn(TerrainFeature) -> String,
    ) -> impl fmt::Display + 'a {
        Named { error: self, name }
    }
}

/// A [`BakeError`] with its features named by a function.
struct Named<'a> {
    error: &'a BakeError,
    name: &'a dyn Fn(TerrainFeature) -> String,
}

impl fmt::Display for BakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.display_with(&|feature| feature.to_string()).fmt(f)
    }
}

impl fmt::Display for Named<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = self.name;
        match *self.error {
            BakeError::Plane(e) => e.fmt(f),
            BakeError::NoTerrain => write!(f, "there is no terrain"),
            BakeError::TooComplex => write!(f, "the terrain is too complex to bake"),
            BakeError::OutsidePlane { feature, point } => write!(
                f,
                "{} has a vertex outside the plane at {}",
                name(feature),
                Dm(point)
            ),
            BakeError::HeightOutOfRange { feature, height } => write!(
                f,
                "{} has a height of {height} cm, beyond the limit",
                name(feature)
            ),
            BakeError::InvalidTerrace { feature, error } => {
                write!(f, "{} is not a simple polygon: {error:?}", name(feature))
            }
            BakeError::TooFewVertices { feature } => {
                write!(f, "{} has fewer than two vertices", name(feature))
            }
            BakeError::ZeroLengthSegment { feature, point } => {
                write!(f, "{} repeats the vertex at {}", name(feature), Dm(point))
            }
            BakeError::ConflictingHeights {
                point,
                first,
                second,
            } => write!(
                f,
                "{} gives {} cm and {} gives {} cm at {}",
                name(first.0),
                first.1,
                name(second.0),
                second.1,
                Dm(point)
            ),
            BakeError::VertexOnSegment {
                vertex,
                point,
                segment,
            } => write!(
                f,
                "the vertex of {} at {} lies on an edge of {}",
                name(vertex),
                Dm(point),
                name(segment)
            ),
            BakeError::CrossingSegments { first, second } => write!(
                f,
                "an edge of {} crosses an edge of {}",
                name(first),
                name(second)
            ),
            BakeError::VertexInsideTerrace {
                vertex,
                point,
                terrace,
            } => write!(
                f,
                "the vertex of {} at {} lies inside {}",
                name(vertex),
                Dm(point),
                name(terrace)
            ),
        }
    }
}

impl std::error::Error for BakeError {}

#[cfg(test)]
mod tests;
