//! Lays out what a town needs before it can be drawn.
//!
//! The record of a town has its lots, its buildings and its wells, with few of the paths between
//! them. These are the first steps from there to the [`Town`](tenure_town::town::Town) that
//! `tenure-town` draws:
//!
//! - [`align`] puts the walls of buildings back on the sides of their lots, which are recorded to a
//!   decimetre. [`layers`] is what it reads.
//! - [`access`] fits a path from a door to a well or a gate, and says why one doesn't fit.
//! - [`infer`] proposes paths for a house whose lot has none on record.
//! - [`outdoors`] adds objects and patches of ground to a town's works.
//!
//! ```
//! use tenure_buildings::site::Site;
//! use tenure_prepare::access::fit_route;
//! use tenure_town::town::Route;
//!
//! let lot = [[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [0.0, 20.0]];
//! let house = Site {
//!     id: "house".to_owned(),
//!     ring: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 8.0], [0.0, 8.0]],
//!     ..Site::default()
//! };
//! let mut route = Route {
//!     structure: "house".to_owned(),
//!     path: vec![[5.0, 8.0], [5.0, 20.0]],
//!     gate: None,
//!     well: None,
//! };
//! assert!(fit_route(&lot, &[&house], &route, &[], None).is_ok());
//! route.path[1] = [5.0, 4.0];
//! let reason = fit_route(&lot, &[&house], &route, &[], None).unwrap_err();
//! assert_eq!(reason, "Path crosses building");
//! ```
//!
//! # The client's preparation
//!
//! This is a port of `align.ts`, `access.ts`, `infer.ts` and `outdoors.ts` in `client/src/`, and gives
//! the same results as they do in Node 22.22, to the last bit. A browser can differ from both in the
//! last bits of a coordinate.
//!
//! A town past a limit is refused, where the client tries to prepare it and can run for a very long
//! time or out of memory. It can have at most:
//!
//! - 400,000 lots and 240,000 buildings
//! - 1,000 corners in the outline of a lot, a building, a pond or a patch of ground, and in all the
//!   ponds that one patch meets
//! - 10,000 points in the surveyed paths and fences of one lot
//! - 500,000,000 comparisons to align its buildings, of a wall with the side of a lot, another wall or a
//!   surveyed point
//! - 10,000 pieces of one patch of ground that has ponds in it
//!
//! [`fit_route`](access::fit_route) has no limit of its own. It compares each point of a path with every
//! corner of the buildings that it is given, so its caller has to limit the two together.
//!
//! `bun run record:prepare`, in `client/`, records what the client's functions return, and the tests
//! compare the crate with it.

pub mod access;
pub mod align;
pub mod infer;
pub mod layers;
pub mod outdoors;
#[cfg(test)]
mod recordings;
#[cfg(test)]
mod tests;
mod tree;

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::Point;

/// The most corners in an outline
const MOST_CORNERS: usize = 1_000;

fn faulty(fault: impl Into<String>) -> Failure {
    Failure::Faulty(fault.into())
}

fn check_outline(ring: &[Point]) -> Result<(), Failure> {
    if ring.len() > MOST_CORNERS {
        return Err(faulty("Too many corners in an outline"));
    }
    Ok(())
}
