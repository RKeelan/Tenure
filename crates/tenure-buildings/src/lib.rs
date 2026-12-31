//! Reads a tileset's catalogues, makes the choices that a building is drawn from, and draws it.
//!
//! This is a port of the client's building generator, `client/src/buildings/`, and gives the same
//! results to the last bit. Only numbers that no real site has, such as coordinates past 1e10 m, can
//! give other results, and they can't make it panic. It refuses a building of more than 1,000
//! storeys, 100,000 openings or 100,000 parts, a hall of more than 10,000 bays, more than 1,000
//! openings or parts along one line, and faces with more than 1,000,000 corners in all. It also
//! refuses a roof if the grid of courses laid over one of its faces has more than 100,000 cells,
//! counting those that miss the face. The client tries to plan or to draw all of these.
//!
//! `bun run record`, in `client/`, records what the client's functions return, and the tests compare
//! these with it.
//!
//! - [`catalogue`] and [`site`] hold what the generator is given, and [`catalogue::read`] reads it.
//!   [`names`] and [`whole`] are the maps and the whole numbers in it.
//! - [`finishes`] finds faults in a package's finishes.
//!
//! The steps of drawing a building are private: the choice of a finish, `footprint`, `ranges`,
//! `roofs`, `openings`, `parts`, then `shell` and `draw_parts`, which draw them with the builder in
//! `drawing`, and what they share in `rows`, `draws`, `geometry` and `numbers`.

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only the tests take all the steps of drawing a building"
    )
)]

pub mod catalogue;
mod draw_parts;
mod drawing;
mod draws;
mod earcut;
pub mod failure;
pub mod finishes;
mod footprint;
mod geometry;
pub mod names;
mod numbers;
mod openings;
mod parts;
mod ranges;
#[cfg(test)]
mod recordings;
mod roofs;
mod rows;
mod shell;
pub mod site;
pub mod whole;
