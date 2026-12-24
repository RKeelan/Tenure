//! What each of the simulation's random draws is for.
//!
//! Every purpose of the simulation's is listed here, so that no two have the same number. A number
//! is part of every draw made for its purpose, so it never changes and is never given to another.
//! Numbers 1 and 2 are those of `tenure-gen`, which draws the lots of a block and of a quarter.

use tenure_core::random::Purpose;

/// The turn in which a household whose class the document does not give takes one, when a run
/// starts. It is keyed by the home, or by the household if it has none.
pub(crate) const CLASS_TURN: Purpose = Purpose(3);
