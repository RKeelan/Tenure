//! The physical layers of the city document, from the bottom: districts, terrain, water,
//! fortifications, streets, the cadastre of blocks and parcels, and structures. Each layer is a
//! collection of features of one kind with a fixed schema, and a feature refers only to its own
//! layer and the layers beneath it.

pub mod cadastre;
pub mod districts;
pub mod fortifications;
pub mod position;
pub mod streets;
pub mod structures;
pub mod terrain;
pub mod water;

// The upper layers, from the bottom: the region, dwellings, actors, holdings, establishments and
// the gazetteer.
pub mod actors;
pub mod dwellings;
pub mod establishments;
pub mod gazetteer;
pub mod holdings;
pub mod region;
