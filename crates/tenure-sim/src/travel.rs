//! How long it takes to go from one place in the city to another, specified in
//! `docs/specs/travel.md`.
//!
//! Travel is measured in level distance: the length of flat, unpaved, uncrowded street that takes
//! as long to go along. A [`Network`] is the part of the street graph that a kind of traveller can
//! use, with the level distance of each segment, which depends on the ground and on the segment's
//! [`SegmentState`].
//!
//! Distances are in decimetres unless their description says otherwise, and factors in
//! thousandths. Everything is worked out in integers, and every choice between equals is made by
//! identifier.

mod level;
mod network;
#[cfg(test)]
mod tests;

pub use level::{Band, SegmentState, Way, Work};
pub use network::{Arm, Network, Node, Segment};
