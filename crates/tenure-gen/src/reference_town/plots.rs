//! The part of the description that names blocks between streets of any shape, which are cut into lots
//! from a mix, or into those of a list.

use tenure_core::geom::Point;

use super::{Lot, Mark};
use crate::block::{Kind, What};

/// A city block between streets of any shape. It is the block that streets go all the way round, cut
/// into lots as [`crate::block`] describes: lots drawn from a mix, or else each lot of a list once.
#[derive(Clone, Debug)]
pub struct Plots {
    /// The block's identifier, from which its lots' identifiers are made.
    pub id: String,
    /// A point in the block.
    pub inside: Point,
    /// The kinds of lot it is cut into.
    pub mix: Vec<PlotKind>,
    /// The lots it is cut into, if it has no mix.
    pub lots: Vec<PlotLot>,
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
            lots: Vec::new(),
            open: Lot::new(),
            seed: 0,
            mark: None,
            external: None,
        }
    }

    /// The block `id` around the point `inside`, cut into the lots of a list that has none yet, with
    /// nothing on its open ground.
    pub fn listed(id: impl Into<String>, inside: Point) -> Self {
        Self::new(id, inside, Vec::new())
    }

    /// The block with `lots` after the others of its list.
    #[must_use]
    pub fn lots(mut self, lots: impl IntoIterator<Item = Lot>) -> Self {
        let lots = lots.into_iter().map(|lot| PlotLot { lot, at: None });
        self.lots.extend(lots);
        self
    }

    /// The block with `lot` in its list, at the place `at`.
    #[must_use]
    pub fn lot_at(mut self, lot: Lot, at: Point) -> Self {
        self.lots.push(PlotLot { lot, at: Some(at) });
        self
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
    /// deep as it says, or less if the lot has no room for that, and any but the first is left out if
    /// there is no room for it. A point on the lot is moved inside if it would be past the edge.
    pub lot: Lot,
}

/// A lot in the list of a [`Plots`].
#[derive(Clone, Debug)]
pub struct PlotLot {
    /// The lot, which has a width. It is made up to a fifth narrower or up to half wider to fit its row.
    /// It is at least as deep as its depth if there is room for that, and as deep as its row if it has
    /// none. The buildings and points on it are as for a [`PlotKind`].
    pub lot: Lot,
    /// A point that it holds, if it has a given place. It fronts the street nearest to there. The other
    /// lots fill the rows in the order of the list, along the widest street first and then the
    /// longest side.
    pub at: Option<Point>,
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
