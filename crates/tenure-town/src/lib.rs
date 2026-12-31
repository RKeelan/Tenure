//! Draws a prepared town with a tileset.
//!
//! [`draw_town`](drawing::draw_town) gives everything in a town but its models: the faces of its
//! buildings, paving, water and ground, in a buffer for each surface, and where to put each mesh.
//! The caller loads the meshes and the images of the surfaces.
//!
//! ```
//! use tenure_buildings::catalogue::read;
//! use tenure_town::drawing::draw_town;
//! use tenure_town::package::Package;
//! use tenure_town::town::Town;
//!
//! let package: Package = read(
//!     r#"{
//!         "id": "village", "buildings": {}, "parts": {},
//!         "materials": { "roof": {}, "wall": {}, "surfaces": { "gravel": { "repeat": [2, 2] } } },
//!         "fallback": { "roof": "tile", "wall": "stone", "ground": "stone" },
//!         "limits": { "near": 1500, "middle": 650, "materials": 8 },
//!         "works": { "paving": { "draw": { "operation": "cover", "surface": "gravel" } } },
//!         "landmarks": {}
//!     }"#,
//! )?;
//! let town: Town = read(
//!     r#"{
//!         "city": "hamlet", "ruleset": "village", "sites": [], "reservations": [],
//!         "works": [{ "id": "lane", "kind": "paving", "height": 0.02,
//!             "ring": [[0, 0], [30, 0], [30, 5], [0, 5]] }]
//!     }"#,
//! )?;
//! let drawn = draw_town(&package, &town, None)?;
//! let lane = &drawn.buffers[0];
//! assert_eq!(lane.surface, "gravel");
//! assert_eq!(lane.position[2], [30.0, 0.02, -5.0]); // east, up and south
//! assert_eq!(lane.index, [0, 1, 2, 0, 2, 3]);
//! # Ok::<(), tenure_buildings::failure::Failure>(())
//! ```
//!
//! - [`drawing`] draws the town.
//! - [`package`] and [`town`] are what it is drawn from, which are the `package.json` and the
//!   `city.json` that the client's `prepare.ts` writes. Read them with
//!   [`catalogue::read`](tenure_buildings::catalogue::read).
//! - [`works`] places the landmarks and the works.
//! - [`ground`] says where the banks and the water of rivers are.
//!
//! # The client's drawing
//!
//! This is a port of what the client runs in `client/src/town-worker.ts`, and gives the same
//! results in the same order as it does in Node 22.22, to the last bit. A browser can differ from both
//! in the last bits of a coordinate. Three other things differ:
//!
//! - A town past a limit is refused, where the client tries to draw it and can run for ever or out
//!   of memory. The [limits of a building](tenure_buildings#the-clients-generator) apply, and a
//!   town can have at most:
//!     - 4,000,000 corners in its faces
//!     - 1,000,000 meshes, counting both levels of detail
//!     - 1,000,000 strips of water, which are about 3 m wide, counting a river's once more for
//!       each river that its water gives way to
//!     - 200 rivers with banks, each a straight stretch
//!     - 1,000 corners in the outline of a river or a pond, or of paving that isn't convex
//!     - 10,000 pieces of a bank, of a strip of a river's water, or of the walls at a river's ends,
//!       where rivers cut each other
//! - A file is checked when it is read. The rows that a package names have to be there, even if no
//!   building uses them. A field that a town isn't known to have is refused, and so is a factor
//!   above 1,000 among its finishes, although `prepare.ts` writes one.
//! - The client tells rivers apart by the identity of their rings in memory. Here each is its own.
//!
//! `bun run record:town`, in `client/`, records what the client draws, and the tests compare the
//! crate with it.

mod canvas;
pub mod drawing;
pub mod ground;
pub mod package;
#[cfg(test)]
mod recordings;
#[cfg(test)]
mod tests;
pub mod town;
mod water;
pub mod works;

use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::Point;

/// The most corners that the faces of a town can have
const MOST_CORNERS: usize = 4_000_000;
/// The most meshes that a town can have, counting both levels of detail
const MOST_MESHES: usize = 1_000_000;
/// The most rivers with banks that a town can have. Each is cut by all the others, so where they
/// cross, the time that they take grows with the cube of their number.
const MOST_RIVERS: usize = 200;
/// The most corners in the outline of a river, or in one that is cut into triangles
const MOST_OUTLINE: usize = 1_000;
/// The most strips that the water of a town's rivers and ponds can be in, counting a river's once
/// more for each river that its water gives way to
const MOST_STRIPS: usize = 1_000_000;

fn faulty(fault: impl Into<String>) -> Failure {
    Failure::Faulty(fault.into())
}

fn check_outline(ring: &[Point]) -> Result<(), Failure> {
    if ring.len() > MOST_OUTLINE {
        return Err(faulty("Too many corners in an outline"));
    }
    Ok(())
}

fn check_meshes(count: usize, most: usize) -> Result<(), Failure> {
    if count > most {
        return Err(faulty("Too many meshes"));
    }
    Ok(())
}
