//! The layers of a city's record that preparation reads.
//!
//! Coordinates are in decimetres, east and north. The layers have other fields, which are ignored.

use serde::Deserialize;
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::Point;

use crate::{check_outline, faulty};

/// The most lots, which is as many as the largest city that Tenure supports has
const MOST_LOTS: usize = 400_000;
/// The most buildings, in the same way
const MOST_BUILDINGS: usize = 240_000;
/// The most points in the surveyed paths and fences of a lot
const MOST_SURVEYED: usize = 10_000;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Layers {
    pub parcels: Vec<Parcel>,
    pub structures: Vec<Structure>,
}

/// A lot
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Parcel {
    pub id: String,
    pub ring: Vec<Point>,
    #[serde(default)]
    pub routes: Vec<Route>,
    #[serde(default)]
    pub fences: Vec<[Point; 2]>,
}

/// A surveyed path, from a door onto the court to a boundary or the apron of a well
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Route {
    pub path: Vec<Point>,
}

/// A building
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Structure {
    pub id: String,
    /// The lot that it stands on
    pub parcel: String,
    pub footprint: Vec<Point>,
}

impl Parcel {
    /// The points of the surveyed paths, then those of the fences
    pub(crate) fn surveyed(&self) -> impl Iterator<Item = Point> {
        let paths = self.routes.iter().flat_map(|route| &route.path);
        paths.chain(self.fences.iter().flatten()).copied()
    }
}

impl Layers {
    /// Refuses layers past a limit.
    pub(crate) fn check(&self) -> Result<(), Failure> {
        if self.parcels.len() > MOST_LOTS {
            return Err(faulty("Too many lots"));
        }
        if self.structures.len() > MOST_BUILDINGS {
            return Err(faulty("Too many buildings"));
        }
        for parcel in &self.parcels {
            check_outline(&parcel.ring)?;
            if parcel.surveyed().count() > MOST_SURVEYED {
                return Err(faulty("Too many surveyed points in a lot"));
            }
        }
        let mut structures = self.structures.iter();
        structures.try_for_each(|structure| check_outline(&structure.footprint))
    }
}
