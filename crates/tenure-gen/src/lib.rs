//! Generates filler: parcels, buildings and establishments for the parts of a city nobody
//! authored.

pub mod block;
pub mod line;
#[cfg(feature = "test-support")]
pub mod reference_town;
pub mod strip;
#[cfg(feature = "synthetic")]
pub mod synthetic;
