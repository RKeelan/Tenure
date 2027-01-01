//! The layers of a city's record that preparation reads.
//!
//! Coordinates are in decimetres, east and north. The layers have other fields, which are ignored.
//! A caller using only an earlier step can omit the fields that it doesn't need. For example, alignment
//! needs the footprint and lot of a structure, but no height or entrances. In Rust, fill these in with
//! `..Structure::default()`. The whole survey is needed for [`project`](crate::project::project).

use serde::Deserialize;
use tenure_buildings::failure::Failure;
use tenure_buildings::geometry::{Point, length, sub};
use tenure_buildings::site::{Frontage, StopSide};
use tenure_buildings::whole::Whole;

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
    #[serde(default, rename = "street-nodes")]
    pub street_nodes: Vec<Node>,
    #[serde(default, rename = "street-segments")]
    pub street_segments: Vec<Road>,
    #[serde(default)]
    pub fortifications: Vec<Fortification>,
    #[serde(default)]
    pub finishes: Vec<Finish>,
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
    /// The stretches of street on the boundaries of the lot
    #[serde(default)]
    pub frontage: Vec<Span>,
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
    #[serde(default)]
    pub kind: String,
    /// Height in centimetres
    #[serde(default)]
    pub height: f64,
    /// Elevation in metres
    pub floor: Option<f64>,
    /// The lowest projection above the floor on a court face, in metres
    pub court_level: Option<f64>,
    #[serde(default)]
    pub entrances: Vec<Stop>,
    pub wall: Option<String>,
    pub roof: Option<String>,
}

/// A business or an institution
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Establishment {
    pub id: String,
    #[serde(default)]
    pub kind: String,
    pub structure: Option<String>,
    pub frontage: Option<Frontage>,
    /// The lot that it is on, if it has one
    pub parcel: Option<String>,
}

/// A river or a well
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Water {
    pub id: String,
    /// Dressing a town needs only the id. Projecting one needs the survey too.
    #[serde(flatten)]
    pub survey: Option<Survey>,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Survey {
    Well {
        at: Point,
    },
    River {
        line: Segment,
        width: f64,
        level: Option<f64>,
    },
}

/// Where a street starts or ends
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Node {
    pub id: String,
    pub at: Point,
}

/// A run of a street between nodes
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Road {
    pub id: String,
    pub from: String,
    pub to: String,
    pub width: f64,
    /// A surveyed street has its own paving.
    #[serde(default)]
    pub surveyed: bool,
    #[serde(default)]
    pub via: Vec<Point>,
    #[serde(default)]
    pub works: Vec<String>,
}

/// A run along a street
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Span {
    pub along: String,
    pub from: f64,
    pub to: f64,
    pub side: StopSide,
}

/// A place on a street or a wall
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Stop {
    pub along: String,
    pub offset: f64,
    pub side: StopSide,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Fortification {
    TownWall {
        id: String,
        line: Segment,
        width: f64,
    },
    Gate {
        id: String,
        on: Stop,
    },
    Tower {
        id: String,
        at: Point,
    },
}

/// The town's preference for a finish, as a percentage
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Finish {
    pub finish: String,
    pub factor: Whole<0, 1000>,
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
