//! The part of a tileset that a town is drawn from. `docs/specs/tileset.md` says what each field
//! means.
//!
//! The client joins the files of a tileset in one `package.json`. Reading it here keeps what the
//! drawing uses, and leaves out the rest, such as the images of the surfaces and the budgets of the
//! works.

use serde::Deserialize;
use tenure_buildings::catalogue::{
    Buildings, Catalogue, Fallback, Library, Limits, Materials, Mesh, Part, Row,
};
use tenure_buildings::drawing::Detail;
use tenure_buildings::failure::Failure;
use tenure_buildings::names::Names;

/// A tileset, whose rules have the rows of the lists that they name
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(try_from = "Written")]
pub struct Package {
    pub id: String,
    pub catalogue: Catalogue<Row>,
    /// How to draw each kind of work
    pub works: Names<Draw>,
    /// The landmarks' models, by their keys
    pub landmarks: Names<Landmark>,
}

/// What is drawn for a kind of work
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "operation", rename_all = "kebab-case")]
pub enum Draw {
    /// One part
    Place { part: String },
    /// A part along the length of the work, stretched to fit it a whole number of times
    Repeat {
        part: String,
        /// The length to aim for
        spacing: f64,
        /// The greatest length
        maximum: f64,
    },
    /// A surface over the area of the work
    Cover { surface: String },
}

/// The model of a landmark, which takes the place of the structures in it
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Landmark {
    /// A reservation made for another revision doesn't get the model.
    pub revision: String,
    pub near: Mesh,
    pub middle: Mesh,
}

impl Landmark {
    pub fn mesh(&self, detail: Detail) -> &Mesh {
        match detail {
            Detail::Near => &self.near,
            Detail::Middle => &self.middle,
        }
    }
}

/// A package as its file has it
#[derive(Deserialize)]
struct Written {
    id: String,
    buildings: Buildings,
    #[serde(default)]
    library: Library,
    parts: Names<Part>,
    materials: Materials,
    fallback: Fallback,
    limits: Limits,
    works: Names<Work>,
    landmarks: Landmarks,
}

#[derive(Deserialize)]
struct Work {
    draw: Draw,
}

#[derive(Deserialize)]
struct Landmarks {
    #[serde(default)]
    models: Names<Landmark>,
}

impl TryFrom<Written> for Package {
    type Error = Failure;

    fn try_from(written: Written) -> Result<Self, Failure> {
        let catalogue = Catalogue {
            buildings: written.buildings,
            library: written.library,
            parts: written.parts,
            materials: written.materials,
            fallback: written.fallback,
            limits: written.limits,
        };
        Ok(Self {
            id: written.id,
            catalogue: catalogue.resolve()?,
            works: written.works.map(|_, work| work.draw.clone()),
            landmarks: written.landmarks.models,
        })
    }
}
