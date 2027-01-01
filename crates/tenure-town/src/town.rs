//! A town that is ready to be drawn, as `tenure prepare` writes it in `city.json`.
//!
//! Coordinates and distances are in metres, and positions are east, north and up.

use serde::{Deserialize, Serialize};
use tenure_buildings::catalogue::Vector;
use tenure_buildings::finishes::Factors;
use tenure_buildings::geometry::Point;
use tenure_buildings::names::{Names, Swap};
use tenure_buildings::site::{Site, StreetSide};

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Town {
    pub city: String,
    /// The id of the ruleset, which is also that of the tileset
    pub ruleset: String,
    /// For each view, what the camera looks at (east, up, north), then how far the camera is from
    /// it (east, up, south)
    #[serde(default, skip_serializing_if = "Names::is_empty")]
    pub views: Names<[f64; 6]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markets: Vec<Market>,
    /// The town's own preferences among the finishes of a plan. A factor above 1,000 is refused.
    #[serde(default, skip_serializing_if = "Names::is_empty")]
    pub finishes: Factors,
    /// The kinds of structure that can be plain blocks where no plan suits them
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plain: Vec<String>,
    /// The surfaces of the kinds of work that the tileset has no drawing for
    #[serde(default, skip_serializing_if = "Names::is_empty")]
    pub surfaces: Swap,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terrain: Vec<Terrain>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parcels: Vec<Parcel>,
    pub sites: Vec<Site>,
    pub works: Vec<Work>,
    pub reservations: Vec<Reservation>,
}

/// A day on which some of the works are out
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Market {
    pub label: String,
    /// The groups in the `market` of those works
    pub groups: Vec<String>,
}

/// A strip of ground or water between two lines, which have as many points as each other
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Terrain {
    pub surface: String,
    pub a: Vec<Vector>,
    pub b: Vec<Vector>,
}

/// A lot, which isn't drawn
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Parcel {
    pub id: String,
    pub ring: Vec<Point>,
    #[serde(rename = "use")]
    pub purpose: String,
    pub structures: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub access: Vec<Point>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub routes: Vec<Route>,
    pub establishments: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Route {
    pub structure: String,
    /// From the door onto the court. It has no other point if the door is beside its well.
    pub path: Vec<Point>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gate: Option<Point>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub well: Option<String>,
}

/// Anything in a town other than a building or a strip of terrain
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(
    untagged,
    expecting = "expected a work with a ring and a height, or one with a position and an axis"
)]
pub enum Work {
    Area(Area),
    Object(Object),
}

/// A work that covers the ground, such as paving or a pond
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Area {
    pub id: String,
    pub kind: String,
    pub ring: Vec<Point>,
    pub height: f64,
    /// Whether it is a stretch of river, whose first and third sides are the tops of its banks
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub banks: bool,
}

/// A work that is drawn as one or more meshes
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Object {
    pub id: String,
    pub kind: String,
    pub position: Vector,
    /// The direction that its right is in
    pub axis: Point,
    /// The part to draw in place of what the tileset has for its kind. An empty name is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// The group whose market days it is out on. An empty name is every day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    /// How many times its own size the part is, for a work that is one part
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<Vector>,
    /// The size of a work that repeats a part
    #[serde(default, skip_serializing_if = "zero")]
    pub length: f64,
    #[serde(default, skip_serializing_if = "zero")]
    pub width: f64,
}

fn zero(n: &f64) -> bool {
    *n == 0.0
}

/// A place kept for a landmark. It can have other fields, which are the city's.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reservation {
    /// The landmark's model, and the revision of it that the place was measured from
    pub key: String,
    pub revision: String,
    /// The structure to report if the model can't be used
    pub owner: String,
    /// The lot reserved for the landmark in the city's record, if known
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parcel: Option<String>,
    pub position: Vector,
    /// The structures that the model stands for
    pub members: Names<Member>,
    pub threshold: Threshold,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    pub id: String,
    pub storeys: u32,
    pub floor: f64,
    pub area: f64,
}

/// The entrance of a landmark
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Threshold {
    pub id: String,
    pub at: Vector,
    pub out: Point,
    /// The structures that it leads to
    pub serves: Vec<String>,
    pub stop: Stop,
}

/// A place on a street
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stop {
    pub along: String,
    pub side: StreetSide,
    pub offset: f64,
}
