//! Lays out what a town needs before it can be drawn.
//!
//! The record of a town has its lots, its buildings and its wells, with few of the paths between
//! them. These are the first steps from there to the [`Town`](tenure_town::town::Town) that
//! `tenure-town` draws:
//!
//! - [`city`] reads the authored layers of a city. [`towns`] builds the reference towns.
//! - [`align`] puts the walls of buildings back on the sides of their lots, which are recorded to a
//!   decimetre. [`layers`] is what it reads.
//! - [`access`] fits a path from a door to a well or a gate, and says why one doesn't fit.
//! - [`infer`] proposes paths for a house whose lot has none on record.
//! - [`lots`] works out what a lot is used for, which well its houses share and where it has to be
//!   fenced. [`plot`] is a lot that is a rectangle but for the rounding of its corners.
//! - [`lanes`] joins a row of yards that share a well by a lane behind the houses.
//! - [`routes`] lays the paths on record, then finds one for each house without one.
//! - [`fences`] lays the fences, with openings where the paths go through.
//! - [`outdoors`] adds objects and patches of ground to a town's works.
//! - [`land`] does all of that but the alignment for a whole town, then adds what stands and grows on its
//!   lots.
//! - [`project`] starts with a survey. It aligns the buildings, finds their street and court faces, adds
//!   roads, ground, water and fortifications, then lays out the lots.
//!
//! [`index`] finds what is near a place in the town. Every step from [`lots`] on uses it, and counts its
//! work and memory in one [`Effort`](effort::Effort).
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
//! This is a port of `align.ts`, `access.ts`, `infer.ts`, `outdoors.ts`, `lots.ts`, `routes.ts`,
//! `fences.ts`, `land.ts`, `project.ts`, `city.ts` and the examples in `client/src/towns/`.
//! The results agree with Node 22.22 to
//! the last bit. A browser can differ from both in the last bits of a coordinate.
//!
//! A town past a limit is refused, where the client tries to prepare it and can run for a very long
//! time or out of memory. It can have at most:
//!
//! - 400,000 lots, 240,000 buildings and 240,000 wells
//! - 1,000 corners in the outline of a lot, a building, a pond or a patch of ground, and in all the
//!   ponds that one patch meets
//! - 10,000 points in the surveyed paths and fences of one lot, and 4,000,000 in those of all its lots
//! - 500,000,000 comparisons to align its buildings, including the boxes tested to find nearby lots
//! - 60,000,000,000 steps to project the town and lay out and plant its lots, of up to about a nanosecond
//!   each. These include comparisons of walls, frontages, paths and the shapes of nearby objects.
//! - 2,800,000,000 bytes for the layout, estimated at 64-bit sizes. This allows at most about
//!   9,000,000 objects such as fence panels and plants.
//! - 200 bytes in the id of a lot, building, well, river, street, street node or fortification
//! - 200 rivers to cut out of the ground, and 10,000 pieces of the sheet of ground
//! - 10,000 pieces of one patch of ground that has ponds in it
//!
//! [`fit_route`](access::fit_route) has no limit of its own. It compares each point of a path with every
//! corner of the buildings that it is given, so its caller has to limit the two together, as [`routes`] does.
//!
//! `bun run record:prepare`, in `client/`, records what the client's functions return, and the tests
//! compare the crate with it.

pub mod access;
pub mod align;
pub mod city;
mod crowd;
pub mod effort;
pub mod fences;
mod frontage;
pub mod index;
pub mod infer;
pub mod land;
#[cfg(test)]
mod lands;
pub mod lanes;
pub mod layers;
#[cfg(test)]
mod layouts;
pub mod lots;
pub mod outdoors;
mod planting;
pub mod plot;
pub mod project;
#[cfg(test)]
mod projects;
#[cfg(test)]
mod recordings;
pub mod routes;
#[cfg(test)]
mod tests;
pub mod towns;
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
