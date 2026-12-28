//! How long it takes to go from one place in the city to another, specified in
//! `docs/specs/travel.md`.
//!
//! Travel is measured in level distance: the length of flat, unpaved, uncrowded street that takes
//! as long to go along. A [`Network`] is the part of the street graph that a kind of traveller can
//! use, with the level distance of each segment, which depends on the ground and on the segment's
//! [`SegmentState`]. A [`Place`] is where on a network a building or a parcel is.
//!
//! No system searches for the way of a trip. [`TravelTables`] group the nodes of a network into
//! zones and hold the distances between the centres of the zones, from which the distance between
//! any two places is estimated. [`CityTravel`] has the tables of each network of a city, and reads
//! the trips of goods that go by cart or by boat, with the [`LevyPoints`] that they pass.
//!
//! Wells and the other facilities that households visit are near their homes, where an estimate from
//! zones is too coarse. A [`FacilityKind`] has those of a kind, and is given out to the households
//! that seek what it provides. Its [`FacilityAccess`] has their places on the foot network, and the
//! [`NearestFew`] of them, with the exact distances.
//!
//! A [`Run`](crate::step::Run) holds the tables of its city, and its step has them made again when
//! the streets change. It gives the work to its [`TravelHost`] as a [`TravelJob`]. The searches may
//! be divided among threads, which the host lends as a [`Runner`].
//!
//! Distances are in decimetres unless their description says otherwise, and factors in
//! thousandths. Everything is worked out in integers, and every choice between equals is made by
//! identifier.

mod access;
mod buckets;
mod carriage;
mod compass;
mod facilities;
mod giving;
mod job;
mod kinds;
mod level;
mod levy;
mod network;
mod place;
mod rebuild;
mod residents;
mod runner;
mod search;
mod state;
mod tables;
#[cfg(test)]
mod tests;
mod trip;
mod uses;
mod zones;

pub use access::FacilityAccess;
pub use carriage::{BoatLevies, BoatTrip, ByLand, CityNetworks, CityTravel, Groupings};
pub use facilities::{Nearby, NearestFew};
pub use giving::{FacilityUse, GivenOut, Home, OWN_WELL, Seeker};
pub use job::{TravelHost, TravelJob, TravelMade};
pub(crate) use kinds::middle_of;
pub use kinds::{FacilitiesError, Facility, FacilityFeature, FacilityKind, OwnWell};
pub use level::{Band, SegmentState, Way, Work};
pub use levy::{LevyPoint, LevyPoints};
pub use network::{Arm, Network, Node, Segment};
pub use place::{End, Place, Site};
pub use runner::{Alone, Runner};
pub use state::StartError;
pub(crate) use state::TravelState;
pub use trip::{Route, TravelTables, Trip};
pub(crate) use uses::FacilityUses;
pub use zones::Grouping;
