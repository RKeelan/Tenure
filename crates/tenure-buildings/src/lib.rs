//! Reads a tileset's catalogues and makes the choices that a building is drawn from.
//!
//! This is a port of the client's building generator, `client/src/buildings/`, and gives the same
//! results to the last bit. `bun run record`, in `client/`, records what the client's functions
//! return, and the tests compare these with it.
//!
//! - [`catalogue`] and [`site`] hold what the generator is given, and [`catalogue::read`] reads it.
//!   [`names`] and [`whole`] are the maps and the whole numbers in it.
//! - [`finishes`] finds faults in a package's finishes.
//!
//! The steps of drawing a building are private: `rows`, `draws`, `geometry` and the choice of a
//! finish.

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only the tests take all the steps of drawing a building"
    )
)]

pub mod catalogue;
mod draws;
mod earcut;
pub mod failure;
pub mod finishes;
mod geometry;
pub mod names;
#[cfg(test)]
mod recordings;
mod rows;
pub mod site;
pub mod whole;
