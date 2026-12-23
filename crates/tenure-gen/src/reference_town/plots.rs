//! The part of the description that names blocks between streets of any shape, which are cut into lots
//! from a mix.

use tenure_core::geom::Point;

use super::{Lot, Mark};
use crate::block::{Kind, What};

/// A city block between streets of any shape. It is the block that streets go all the way round, cut
/// into lots as [`crate::block`] describes.
#[derive(Clone, Debug)]
pub struct Plots {
    /// The block's identifier, from which its lots' identifiers are made.
    pub id: String,
    /// A point in the block.
    pub inside: Point,
    /// The kinds of lot it is cut into.
    pub mix: Vec<PlotKind>,
    /// What is on each piece of open ground, such as the middle of a deep block.
    pub open: Lot,
    /// The seed of the draws from the mix. Two blocks with one seed have different draws.
    pub seed: u64,
    /// Its mark, if not its town's.
    pub mark: Option<Mark>,
    /// Its external reference, if it has one.
    pub external: Option<String>,
}

impl Plots {
    /// The block `id` around the point `inside`, cut into lots of the kinds in `mix`, with nothing on
    /// its open ground.
    pub fn new(id: impl Into<String>, inside: Point, mix: Vec<PlotKind>) -> Self {
        Self {
            id: id.into(),
            inside,
            mix,
            open: Lot::new(),
            seed: 0,
            mark: None,
            external: None,
        }
    }

    /// The block with `open` on each piece of its open ground.
    #[must_use]
    pub fn open(mut self, open: Lot) -> Self {
        self.open = open;
        self
    }

    /// The block with the seed `seed`.
    #[must_use]
    pub fn seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }
}

/// A kind of lot in the mix of a [`Plots`].
#[derive(Clone, Debug)]
pub struct PlotKind {
    /// Its widths and depths, and how often it is drawn.
    pub size: Kind,
    /// What is on each lot of the kind. It gives no identifier, width or depth. A building on it is as
    /// deep as it says, or less if the lot has no room for that, and a point on it is at the edge of
    /// the lot if it would be past it.
    pub lot: Lot,
}

/// Something done to a [`Plots`] where it could not be cut as the rules would have it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CutReport {
    /// The block.
    pub block: String,
    /// What was done.
    pub what: What,
    /// A corner of the piece that it was done to.
    pub at: Point,
}
