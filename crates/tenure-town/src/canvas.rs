//! Collects the faces of a town in a buffer for each surface.

use std::collections::BTreeMap;

use tenure_buildings::catalogue::Vector;
use tenure_buildings::drawing::{Batch, Detail};
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::Point;

use crate::{MOST_CORNERS, MOST_STRIPS, faulty};

/// The faces in one surface, in the axes of three.js: east, up and south.
///
/// Each list has an item for each corner, except `index` and `spans`. Those of points and vectors
/// have nothing between one number and the next, so `as_flattened` gives all of a list's numbers as
/// one slice, which a program in WebAssembly can show to JavaScript without a copy.
///
/// The numbers are in 64 bits. The client adds the vertices of the meshes to them in 64 bits too,
/// and only then stores each list in 32, in `geometry` in `client/src/render.ts`. `as f32` rounds a
/// number in the same way.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Buffer<'a> {
    pub surface: &'a str,
    pub position: Vec<Vector>,
    pub normal: Vec<Vector>,
    pub uv: Vec<Point>,
    pub colour: Vec<Vector>,
    /// The numbers that the shader draws a wall's timbers or a roof's courses from. This, `opening`
    /// and `lining` are empty if no corner has one, and zeros stand for the corners without.
    pub band: Vec<Vector>,
    /// The place of a corner across an opening that is set back, then how far back it is
    pub opening: Vec<[f64; 4]>,
    /// The colour of the sides of the opening
    pub lining: Vec<Vector>,
    /// Three for each triangle
    pub index: Vec<u32>,
    /// The faces that are drawn at one level of detail. The others are drawn at both. This is empty
    /// if the town is drawn at only one.
    pub spans: Vec<Span>,
}

/// A range of a buffer's `index` to draw while a subject is at a level of detail
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub selection: Selection,
}

/// When to draw something
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    /// The place of its subject among the town's
    pub subject: usize,
    pub detail: Detail,
}

pub struct Corner {
    pub position: Vector,
    pub normal: Vector,
    pub uv: Point,
    pub colour: Vector,
}

/// A corner of flat water. `k` is how far across the image of the water it is, short of the foam
/// at the edge of the image.
pub fn ripple([x, y]: Point, level: f64, k: f64) -> Corner {
    let across = if k == 0.0 || k.is_nan() {
        0.12
    } else {
        0.12 + 0.47 * k
    };
    Corner {
        position: [x, level, -y],
        normal: [0.0, 1.0, 0.0],
        uv: [x / 4.0 + y / 12.0, across],
        colour: [0.75, 0.92, 1.0],
    }
}

/// The buffers, in the order in which their surfaces are first used
#[derive(Default)]
pub struct Canvas<'a> {
    pub buffers: Vec<Buffer<'a>>,
    /// The places of the surfaces in `buffers`
    places: BTreeMap<&'a str, usize>,
    corners: usize,
    strips: usize,
}

impl<'a> Canvas<'a> {
    /// The place of a surface's buffer, which is made if there is none
    pub fn buffer(&mut self, surface: &'a str) -> usize {
        *self.places.entry(surface).or_insert_with(|| {
            self.buffers.push(Buffer {
                surface,
                ..Buffer::default()
            });
            self.buffers.len() - 1
        })
    }

    fn count(&mut self, corners: usize) -> Result<(), Failure> {
        self.corners = self.corners.saturating_add(corners);
        if self.corners > MOST_CORNERS {
            return Err(faulty("Too many corners"));
        }
        Ok(())
    }

    /// Counts strips of water before they are drawn.
    pub fn count_strips(&mut self, strips: usize) -> Result<(), Failure> {
        self.strips = self.strips.saturating_add(strips);
        if self.strips > MOST_STRIPS {
            return Err(faulty("Too many strips of water"));
        }
        Ok(())
    }

    /// Adds the corners of a face without its triangles. Gives the index of the first.
    pub fn corners(
        &mut self,
        place: usize,
        corners: impl ExactSizeIterator<Item = Corner>,
    ) -> Result<u32, Failure> {
        self.count(corners.len())?;
        let out = &mut self.buffers[place];
        let base = out.position.len() as u32;
        for corner in corners {
            out.position.push(corner.position);
            out.normal.push(corner.normal);
            out.uv.push(corner.uv);
            out.colour.push(corner.colour);
        }
        Ok(base)
    }

    /// Adds a convex face, cut into triangles that all have its first corner.
    pub fn face(
        &mut self,
        place: usize,
        corners: impl ExactSizeIterator<Item = Corner>,
    ) -> Result<(), Failure> {
        let count = corners.len() as u32;
        let base = self.corners(place, corners)?;
        let triangles = (2..count).flat_map(|i| [base, base + i - 1, base + i]);
        self.buffers[place].index.extend(triangles);
        Ok(())
    }

    /// Adds some of the faces of a building, which are about `origin`.
    pub fn batch(
        &mut self,
        batch: &Batch<'a>,
        [x, y, z]: Vector,
        selection: Option<Selection>,
    ) -> Result<(), Failure> {
        self.count(batch.position.len())?;
        let place = self.buffer(batch.surface);
        let out = &mut self.buffers[place];
        if let Some(selection) = selection {
            let start = out.index.len();
            out.spans.push(Span {
                start,
                end: start + batch.indices.len(),
                selection,
            });
        }
        let base = out.position.len();
        let count = batch.position.len();
        pad(&mut out.band, &batch.band, base, count);
        pad(&mut out.opening, &batch.opening, base, count);
        pad(&mut out.lining, &batch.lining, base, count);
        let positions = batch.position.iter();
        out.position
            .extend(positions.map(|&[u, v, w]| [x + u, z + w, -y - v]));
        let normals = batch.normal.iter();
        out.normal.extend(normals.map(|&[u, v, w]| [u, w, -v]));
        out.uv.extend_from_slice(&batch.uv);
        out.colour.extend_from_slice(&batch.tint);
        let base = base as u32;
        out.index.extend(batch.indices.iter().map(|i| base + i));
        Ok(())
    }
}

/// Adds what the corners of a batch have, or zeros if they have nothing but the list isn't empty.
/// Zeros stand for the `before` corners that came first.
fn pad<const N: usize>(list: &mut Vec<[f64; N]>, added: &[[f64; N]], before: usize, count: usize) {
    if added.is_empty() && list.is_empty() {
        return;
    }
    list.resize(before, [0.0; N]);
    list.extend_from_slice(added);
    list.resize(before + count, [0.0; N]);
}

#[cfg(test)]
mod tests {
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    use super::*;

    #[test]
    fn water_without_a_width_has_one_colour() {
        for k in [0.0, f64::NAN] {
            assert_eq!(ripple([4.0, 0.0], -2.0, k).uv, [1.0, 0.12]);
        }
    }

    #[test]
    fn strips_of_water_add_up() {
        let mut canvas = Canvas::default();
        assert_eq!(canvas.count_strips(MOST_STRIPS - 1), Ok(()));
        assert_eq!(canvas.count_strips(1), Ok(()));
        let refused = Err(faulty("Too many strips of water"));
        assert_eq!(canvas.count_strips(1), refused);
        assert_eq!(canvas.count_strips(usize::MAX), refused);
    }

    #[test]
    fn a_town_with_too_many_corners_is_refused() {
        let canvas = || Canvas {
            corners: MOST_CORNERS - 3,
            ..Canvas::default()
        };
        let corners = |count| {
            vec![[0.0; 2]; count]
                .into_iter()
                .map(|p| ripple(p, 0.0, 0.0))
        };
        let batch = |count| Batch {
            surface: "stone",
            position: vec![[0.0; 3]; count],
            ..Batch::default()
        };
        let refused = Err(faulty("Too many corners"));
        let mut water = canvas();
        let place = water.buffer("water");
        assert_eq!(water.face(place, corners(3)), Ok(()));
        assert_eq!(water.face(place, corners(1)), refused);
        assert_eq!(canvas().batch(&batch(3), [0.0; 3], None), Ok(()));
        assert_eq!(canvas().batch(&batch(4), [0.0; 3], None), refused);
    }
}
