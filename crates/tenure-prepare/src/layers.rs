//! The layers of a city's record that preparation reads.
//!
//! Coordinates are in decimetres, east and north. The layers have other fields, which are ignored.

use serde::Deserialize;
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, length, sub};

use crate::access::Segment;
use crate::{check_outline, faulty};

/// The most lots, which is as many as the largest city that Tenure supports has
pub(crate) const MOST_LOTS: usize = 400_000;
/// The most buildings, in the same way
pub(crate) const MOST_BUILDINGS: usize = 240_000;
/// The most points in the surveyed paths and fences of a lot
const MOST_SURVEYED: usize = 10_000;
/// The most in all the lots together
pub(crate) const MOST_SURVEYED_IN_ALL: usize = 4_000_000;

/// A point in metres from one in decimetres
pub(crate) fn metres(p: Point) -> Point {
    p.map(|n| n / 10.0)
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Layers {
    pub parcels: Vec<Parcel>,
    pub structures: Vec<Structure>,
    #[serde(default)]
    pub establishments: Vec<Establishment>,
    /// The rivers and the wells
    #[serde(default)]
    pub water: Vec<Water>,
}

/// A lot
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Parcel {
    pub id: String,
    pub ring: Vec<Point>,
    /// What the lot is for, if that is on record
    #[serde(rename = "use")]
    pub purpose: Option<String>,
    #[serde(default)]
    pub routes: Vec<Route>,
    #[serde(default)]
    pub fences: Vec<[Point; 2]>,
    /// Trees, tools and other things in the yard
    #[serde(default)]
    pub points: Vec<Fixture>,
}

/// Something that the survey found on a lot
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Fixture {
    /// The part that is drawn for it
    pub kind: String,
    pub at: Point,
}

/// A surveyed path, from a door onto the court to a boundary or the apron of a well
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Route {
    /// The building that the door is in
    pub structure: String,
    pub path: Vec<Point>,
    /// Whether there is a gate where it ends
    #[serde(default)]
    pub gate: bool,
    /// The well that it leads to
    pub well: Option<String>,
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

/// A business or an institution
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Establishment {
    pub id: String,
    /// The lot that it is on, if it has one
    pub parcel: Option<String>,
}

/// A river or a well
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Water {
    pub id: String,
}

impl Parcel {
    /// The points of the surveyed paths, then those of the fences
    pub(crate) fn surveyed(&self) -> impl Iterator<Item = Point> {
        let paths = self.routes.iter().flat_map(|route| &route.path);
        paths.chain(self.fences.iter().flatten()).copied()
    }
}

/// Refuses lots past a limit.
pub(crate) fn check_parcels(parcels: &[Parcel]) -> Result<(), Failure> {
    if parcels.len() > MOST_LOTS {
        return Err(faulty("Too many lots"));
    }
    let mut surveyed = 0;
    for parcel in parcels {
        check_outline(&parcel.ring)?;
        let points = parcel.surveyed().count();
        if points > MOST_SURVEYED {
            return Err(faulty("Too many surveyed points in a lot"));
        }
        surveyed += points as u64;
    }
    if surveyed > MOST_SURVEYED_IN_ALL as u64 {
        return Err(faulty("Too many surveyed points"));
    }
    Ok(())
}

impl Layers {
    /// The surveyed fences of all the lots, in metres and without any that have no length
    pub fn surveyed_fences(&self) -> Vec<Segment> {
        let fences = self.parcels.iter().flat_map(|parcel| &parcel.fences);
        let fences = fences.map(|line| line.map(metres));
        fences.filter(|&[a, b]| length(sub(b, a)) > 1e-6).collect()
    }

    /// Refuses layers past a limit.
    pub(crate) fn check(&self) -> Result<(), Failure> {
        check_parcels(&self.parcels)?;
        if self.structures.len() > MOST_BUILDINGS {
            return Err(faulty("Too many buildings"));
        }
        let mut structures = self.structures.iter();
        structures.try_for_each(|structure| check_outline(&structure.footprint))
    }
}
