//! The part of the description that names quarters: groups of blocks that have one list of lots
//! between them.

use tenure_core::geom::Point;

use super::{Lot, Mark};

/// A group of blocks between streets of any shape, with a list of the lots that they have between them.
/// Every lot of the list is in one of the blocks, once, and the lots of each kind are spread over the
/// blocks that can have them.
#[derive(Clone, Debug)]
pub struct Quarter {
    /// The quarter's identifier, from which those of its blocks and lots are made. No feature has it.
    pub id: String,
    /// Its blocks.
    pub blocks: Vec<QuarterBlock>,
    /// The lots that it has.
    pub lots: Vec<QuarterLots>,
    /// What fills the frontage that those leave, if anything does.
    pub filler: Option<Filler>,
    /// What is on each piece of open ground.
    pub open: Lot,
    /// The seed of the draws that share out the lots.
    pub seed: u64,
    /// Its mark, if not its town's.
    pub mark: Option<Mark>,
}

impl Quarter {
    /// The quarter `id` with no blocks or lots, and nothing on its open ground.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            blocks: Vec::new(),
            lots: Vec::new(),
            filler: None,
            open: Lot::new(),
            seed: 0,
            mark: None,
        }
    }

    /// The quarter with the block `id` around the point `inside`.
    #[must_use]
    pub fn block(mut self, id: impl Into<String>, inside: Point) -> Self {
        let id = id.into();
        self.blocks.push(QuarterBlock { id, inside });
        self
    }

    /// The quarter with `blocks`, such as those of a [`SlopedGrid`](super::SlopedGrid).
    #[must_use]
    pub fn blocks(mut self, blocks: impl IntoIterator<Item = QuarterBlock>) -> Self {
        self.blocks.extend(blocks);
        self
    }

    /// The quarter with `count` lots like `lot`, of the kind `kind`, in any of its blocks.
    #[must_use]
    pub fn lots(self, kind: impl Into<String>, count: usize, lot: Lot) -> Self {
        self.lots_in(kind, count, lot, In::Any)
    }

    /// The quarter with `count` lots like `lot`, of the kind `kind`, where `place` says.
    #[must_use]
    pub fn lots_in(mut self, kind: impl Into<String>, count: usize, lot: Lot, place: In) -> Self {
        self.lots.push(QuarterLots {
            kind: kind.into(),
            count,
            lot,
            place,
        });
        self
    }

    /// The quarter with as many lots like `lot`, of the kind `kind`, as fit along the streets beside
    /// those of its list.
    #[must_use]
    pub fn filler(mut self, kind: impl Into<String>, lot: Lot) -> Self {
        let kind = kind.into();
        self.filler = Some(Filler { kind, lot });
        self
    }

    /// The quarter with `open` on each piece of its open ground.
    #[must_use]
    pub fn open(mut self, open: Lot) -> Self {
        self.open = open;
        self
    }

    /// The quarter with the seed `seed`.
    #[must_use]
    pub fn seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }
}

/// A block of a [`Quarter`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuarterBlock {
    /// Its name in the quarter. Its identifier is `<quarter>-<name>`.
    pub id: String,
    /// A point in the block.
    pub inside: Point,
}

/// Lots of one kind that a [`Quarter`] has.
#[derive(Clone, Debug)]
pub struct QuarterLots {
    /// The kind, from which the identifiers of the lots are made. Lots of one kind can be given in several
    /// parts, such as those of one street and the rest.
    pub kind: String,
    /// How many there are.
    pub count: usize,
    /// The lot, which has a width, and is as for a [`PlotLot`](super::PlotLot). It can give an identifier
    /// if there is one of it.
    pub lot: Lot,
    /// Where they are.
    pub place: In,
}

/// Where the lots of a [`QuarterLots`] are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum In {
    /// In any block of the quarter.
    Any,
    /// In the block of this name.
    Block(String),
    /// Along the street with this identifier, in any block beside it.
    Street(String),
    /// At this point, which one lot holds. It fronts the street nearest to there.
    Place(Point),
}

/// The lots that fill the frontage that the list of a [`Quarter`] leaves.
#[derive(Clone, Debug)]
pub struct Filler {
    /// The kind, from which the identifiers of the lots are made.
    pub kind: String,
    /// The lot, which has a width and no identifier.
    pub lot: Lot,
}

/// What a block of a [`Quarter`] was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuarterReport {
    /// The quarter.
    pub quarter: String,
    /// The identifier of the block.
    pub block: String,
    /// The kinds of lot that it has from the quarter's list, in the order of the list, and how many of
    /// each.
    pub lots: Vec<(String, usize)>,
    /// How many lots of filler it has.
    pub filler: usize,
    /// How many pieces of open ground it has.
    pub open: usize,
    /// The length of street that its lots and its open ground front, in decimetres. A corner lot fronts
    /// both its streets.
    pub frontage: u32,
    /// The part of that which open ground fronts. The passages to the ground in the middle of a block
    /// are left out.
    pub gaps: u32,
}
