//! City blocks cut into lots: the blocks that a network of streets encloses, the rows of lots along
//! their streets, and the changes that a town makes to its lots as it grows.
//!
//! [`enclosed`] finds the blocks. [`cut`] divides one into rows of lots, each lot with a front on a
//! street, and leaves the middle of a deep block as open ground. It never fails: a block that no lot
//! fits is one open lot. [`cut_listed`] divides one into lots that are listed, and fails if it cannot
//! have them all. [`Partition`] holds a block that is divided already, and divides and joins
//! its lots, answering for the ground and not for who holds it. [`beside_street`] lays lots along a
//! street with no block behind it.
//!
//! Everything is computed in whole numbers, and the only chance is in the draws of the caller's
//! [`Stream`], so the same input always gives the same lots.
//!
//! # From a block to rows
//!
//! The edge of a block is divided into sides at its corners, where it turns by more than 30°, and
//! where a curve has turned by 60°. A side can run past several streets, and only those parts of it that
//! are beside one have rows. The sides along streets are taken in order: that on the widest
//! street first, and of those on streets as wide, the longest first. Each has a row cut off the ground
//! that is left, as deep as the deepest of three lots drawn from the mix. Where a street is on the far
//! side of the ground, and the ground is not deep enough for two rows and 10 m between them, the row
//! takes half of it. Where it is less than 12 m deep, the row runs from street to street. A row takes
//! all the ground behind it up to another row if less than 10 m would be left.
//!
//! A corner belongs to the row that is cut first, since the rear of a row runs straight on to the edge
//! of the ground there. The row along the other street starts behind it.
//!
//! The middle of a deep block is a parcel of open ground, which has a passage 3 m wide to a street,
//! along the side of a lot. It is joined to a lot if none can spare a passage, or to other open
//! ground if no lot is beside it. So every lot has frontage, and there is no ground that can only be
//! reached over another's.
//!
//! # From a row to lots
//!
//! Widths are drawn from the mix until they fill the row, and are stretched or squeezed to fit it. The
//! side between two lots runs back from the street in whole-number steps, as in a
//! [`strip`](crate::strip). A lot drawn shallower than its row gives the ground behind it to the
//! middle of the block, if there is any there and that ground is not along a street.
//!
//! # What is done where that does not work
//!
//! In this order, each reported as a [`What`]:
//!
//! - a row is made shallower, and then shorter;
//! - a lot with no frontage or no room for a building 3 m wide and deep, or ground too narrow to be of
//!   use, is joined to its neighbour;
//! - it is left as open ground;
//! - the whole block is left as one open lot.
//!
//! A side along a street that ends with no row is reported too. The rows along the streets at either end
//! of a short side often have all of its ground.

mod faces;
mod listed;
mod lot;
mod partition;
mod rows;
mod shape;
#[cfg(test)]
mod tests;

use tenure_core::geom::{Point, RingError, rings_overlap};
use tenure_core::layers::position::Side;
use tenure_core::random::{Purpose, Stream};

use crate::line::Line;
use crate::strip::{Fault, Frontage as StreetSide, Judged, Refusal, Size, Strip};

pub use faces::{Enclosed, enclosed};
pub use listed::{ListFault, Wanted, cut_listed};
pub use lot::{Entrance, Frontage, Lot};
pub use partition::Partition;

/// The purpose of the draws that choose the lots of a block.
pub const LOTS: Purpose = Purpose(1);

/// A street, from one node to another: a street segment of a city.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Street {
    /// Its centreline, with its nodes at the ends.
    pub line: Vec<Point>,
    /// Its width, in decimetres.
    pub width: u32,
}

/// A block between streets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// Its ring, counter-clockwise.
    pub ring: Vec<Point>,
    /// The streets round the ground it is on, by their places in the network, in order.
    pub streets: Vec<usize>,
}

/// A kind of lot in the mix that a block is cut into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    /// The least and the greatest width that is drawn for it, in decimetres. A lot can be made wider
    /// or narrower than that to fill its row.
    pub width: (u32, u32),
    /// The least and the greatest depth that is drawn for it, in decimetres.
    pub depth: (u32, u32),
    /// How often it is drawn, against the weights of the other kinds.
    pub weight: u32,
}

/// What was done where a block could not be cut as the rules would have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum What {
    /// A row is shallower than it was drawn.
    Shallower,
    /// A row does not reach the ends of its side of the block.
    Shortened,
    /// A lot, or ground too narrow to be of use, was joined to its neighbour.
    Joined,
    /// Ground beside a street, or a piece that could be joined to nothing, was left open.
    Open,
    /// A side of the block along a street has no row. The lots of other rows have the ground there, or
    /// it is open.
    NoRow,
    /// The whole block is one open lot.
    Whole,
}

/// A report of something done where a block could not be cut as the rules would have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    /// What was done.
    pub what: What,
    /// A corner of the piece that it was done to, or the start of the side.
    pub at: Point,
}

/// A block, cut into lots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    /// The block's ring, counter-clockwise. Rounding the corners of the lots can have moved it by a
    /// decimetre from where it was given.
    pub ring: Vec<Point>,
    /// The lots, which tile the block.
    pub lots: Vec<Lot>,
    /// What was done where the rules could not be followed.
    pub reports: Vec<Report>,
}

/// Cuts the block with the ring `ring` into lots of the kinds in `mix`, along the streets `streets`. The
/// streets are those round the block, or more; the places in a lot's [`Frontage`] are among them. Lots
/// are drawn from `stream`.
///
/// Every block is cut. One that no lot fits, or that is given no kinds, is one open lot.
///
/// # Errors
///
/// What is wrong with the ring, if it is not simple and counter-clockwise, or
/// [`RingError::TooFewVertices`] if it leaves the coordinate limit.
pub fn cut(
    ring: &[Point],
    streets: &[Street],
    mix: &[Kind],
    stream: &mut Stream,
) -> Result<Cut, RingError> {
    tenure_core::geom::check_ring(ring)?;
    let partition = Partition::whole(ring, streets).ok_or(RingError::TooFewVertices)?;
    let mix = if mix.iter().any(|kind| kind.weight > 0) {
        mix
    } else {
        &[]
    };
    let mut cutter = rows::Cutter::new(partition, mix, stream);
    let lots = cutter.cut();
    Ok(Cut {
        ring: cutter.partition.ring(),
        lots,
        reports: cutter.reports,
    })
}

/// Lays lots of the sizes `sizes` along the side `side` of the street `n` of `streets`, starting at the
/// distance `from` along it, on ground that no block has. The longest part of the row that is clear of
/// the other streets and of the land `taken`, such as other blocks, is kept, as
/// [`Strip::fit`] keeps it. Its lots tile its ring, which is a block of its own.
///
/// # Errors
///
/// A [`Refusal`] naming the first lot that cannot be laid out, or of the fault [`Fault::NoRoom`] if
/// none is clear.
pub fn beside_street(
    streets: &[Street],
    n: usize,
    side: Side,
    from: u32,
    sizes: &[Size],
    taken: &[Vec<Point>],
) -> Result<Strip, Refusal> {
    let street = &streets[n];
    let line = Line::new(&street.line).ok_or(Refusal {
        lot: 0,
        fault: Fault::NoRoom,
    })?;
    let widths = [(line.length(), street.width)];
    let frontage = StreetSide {
        line: &line,
        side,
        widths: &widths,
    };
    let lots = Strip::lots(&frontage, from, sizes)?;
    Strip::fit(&frontage, &lots, |_, plot| {
        let in_street = |(other, street): (usize, &Street)| {
            street.is_reached(&plot.ring)
                || (other != n
                    && street.is_nearer(&plot.ring, (street.width / 2).saturating_sub(2)))
        };
        let is_clear = !streets.iter().enumerate().any(in_street)
            && !taken.iter().any(|ring| rings_overlap(ring, &plot.ring))
            && !lot::frontage(&plot.ring, streets).is_empty();
        if is_clear {
            Judged::Clear
        } else {
            Judged::Blocked
        }
    })
}
