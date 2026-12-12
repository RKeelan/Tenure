//! Static validation of a city document against its ruleset, in four tiers: geometry, topology,
//! plausibility and balance. It reports [findings](crate::finding) rather than refusing the
//! document, and validates an edit incrementally, through the spatial index, so that checking one
//! change does not recheck the city.

pub mod balance;
pub mod geometry;
pub mod plausibility;
pub mod topology;
