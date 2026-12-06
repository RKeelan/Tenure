//! Authored terrain: terraces, spot heights and breaklines. [`crate::height_grid`] bakes them into
//! the height grid, as `docs/specs/terrain.md` specifies.
//!
//! Positions are whole decimetres and heights whole centimetres, within
//! [`HEIGHT_LIMIT`](crate::height_grid::HEIGHT_LIMIT) of zero.

use crate::geom::Point;

/// A level platform: the ground inside `ring` is flat at `height`, and the ring is a breakline at
/// that height. The ring is a simple polygon in either winding, closed implicitly from its last
/// vertex to its first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terrace {
    /// The platform's edge.
    pub ring: Vec<Point>,
    /// The platform's height, in centimetres.
    pub height: i32,
}

/// The height of the ground at one point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpotHeight {
    /// Where the height is given.
    pub at: Point,
    /// The height, in centimetres.
    pub height: i32,
}

/// A line along which the ground's slope may change abruptly, such as a ridge, the top or foot of
/// a bank, or a riverbank. The ground follows the line, varying linearly between its vertices, and
/// interpolation never reaches across it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breakline {
    /// The vertices in order, each with the height of the ground there in centimetres. A breakline
    /// whose last vertex is its first is closed.
    pub vertices: Vec<(Point, i32)>,
}

/// The authored terrain of a city.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Terrain {
    /// The terraces.
    pub terraces: Vec<Terrace>,
    /// The spot heights.
    pub spot_heights: Vec<SpotHeight>,
    /// The breaklines.
    pub breaklines: Vec<Breakline>,
}

impl Terrain {
    /// Whether there is no terrain at all.
    pub fn is_empty(&self) -> bool {
        self.terraces.is_empty() && self.spot_heights.is_empty() && self.breaklines.is_empty()
    }
}
