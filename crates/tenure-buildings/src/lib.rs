//! Generates the buildings of a town from a tileset's catalogues.
//!
//! A [`Site`](site::Site) says where a building stands and what is known of it. From the first of
//! the catalogue's rules that suits the site, [`generate_building`](building::generate_building)
//! plans the building and draws it at two levels of detail. The same site always gives the same
//! building.
//!
//! ```
//! use tenure_buildings::building::{Form, generate_building};
//! use tenure_buildings::catalogue::{Catalogue, read};
//! use tenure_buildings::drawing::Detail;
//! use tenure_buildings::finishes::Factors;
//! use tenure_buildings::site::Site;
//!
//! let catalogue: Catalogue = read(
//!     r#"{
//!         "buildings": { "house": [{
//!             "layout": "single",
//!             "storeys": [{ "height": 3, "support": "wall", "surface": "stone", "repeat": true }],
//!             "roof": { "family": "flat", "surface": "tile" }
//!         }] },
//!         "parts": {},
//!         "materials": { "roof": {}, "wall": {}, "surfaces": {
//!             "stone": { "repeat": [2, 2] }, "tile": { "repeat": [1, 1] }
//!         } },
//!         "fallback": { "roof": "tile", "wall": "stone", "ground": "stone" },
//!         "limits": { "near": 1500, "middle": 650, "materials": 8 }
//!     }"#,
//! )?;
//! // Do this once for all the buildings of a town.
//! let catalogue = catalogue.resolve()?;
//!
//! let site: Site = read(
//!     r#"{
//!         "id": "house-17", "kind": "house", "seed": 517742415,
//!         "ring": [[0, 0], [10, 0], [10, 6], [0, 6]],
//!         "floor": 0, "height": 6, "storeys": 2, "wall": "stone", "roof": "tile"
//!     }"#,
//! )?;
//! let building = generate_building(&catalogue, &site, &Factors::default())?;
//! assert!(matches!(building.form, Form::Planned(_)));
//! let drawing = building.drawing(Detail::Near).expect("a structure");
//! assert_eq!(drawing.materials, ["stone", "tile"]);
//! # Ok::<(), tenure_buildings::failure::Failure>(())
//! ```
//!
//! A building is drawn about its [`origin`](drawing::Drawing::origin), and its meshes are placed in
//! the town's own coordinates. Only the names of surfaces and meshes are given: the caller loads
//! them.
//!
//! - [`building`] generates a building, and says why the plans that it tried first don't fit.
//!   [`drawing`] holds its faces and its meshes.
//! - [`catalogue`] and [`site`] hold what the generator is given, and [`catalogue::read`] reads it.
//!   [`names`] and [`whole`] are the maps and the whole numbers in it.
//! - [`finishes`] finds faults in a package's finishes and in its bands of wealth.
//! - [`failure`] is what goes wrong.
//! - [`geometry`] and [`numbers`] have the sums that whatever else draws a town needs, with the same
//!   results as the client's.
//!
//! The steps are private: the choice of a finish, `footprint`, `ranges`, `roofs`, `openings`,
//! `parts`, then `shell` and `draw_parts`, which draw them with the builder in `drawing`, and what
//! they share in `rows` and `draws`.
//!
//! # The client's generator
//!
//! This is a port of the client's building generator, `client/src/buildings/`, and gives the same
//! results as it does in Node 22.22, to the last bit. A browser can differ from both in the last bits
//! of a coordinate. Only numbers that no real site has, such as coordinates past 1e10 m, can
//! give other results, and they can't make it panic. It refuses a building of more than 1,000
//! storeys, 100,000 openings or 100,000 parts, a hall of more than 10,000 bays, more than 1,000
//! openings or parts along one line, and faces with more than 1,000,000 corners in all. It refuses a
//! catalogue whose rules have more than 100,000 rows with those of the lists that they name. It also
//! refuses a site and a rule that between them allow more than 1,000 storeys, and a roof if the grid
//! of courses laid over one of its faces has more than 100,000 cells, counting those that miss the
//! face. The client tries to plan or to draw all of these.
//!
//! `bun run record`, in `client/`, records what the client's functions return, and the tests compare
//! these with it.

pub mod building;
pub mod catalogue;
mod draw_parts;
pub mod drawing;
mod draws;
pub use draws::text_word;
mod earcut;
pub mod failure;
pub mod finishes;
mod footprint;
pub mod geometry;
pub mod names;
pub mod numbers;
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
