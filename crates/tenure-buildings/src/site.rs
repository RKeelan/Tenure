//! The structure that a building is drawn for.
//!
//! Coordinates and distances are in metres. An interval runs along an edge of the footprint, from
//! one distance to another from the edge's first corner.
//!
//! The whole numbers in the JSON of a site need to be written without a point or an exponent, as
//! `JSON.stringify` and serde write them. A catalogue can be written by hand, so its whole numbers
//! can take any form.

use serde::{Deserialize, Serialize};

use crate::geometry::Point;

/// An ordinary structure, after the site and entrance calculations of `docs/specs/presentation.md`
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Site {
    pub id: String,
    pub kind: String,
    pub seed: u32,
    /// The footprint
    pub ring: Vec<Point>,
    /// The elevation of the ground floor
    pub floor: f64,
    pub height: f64,
    /// The elevation of the ground at each corner, or that of the floor if this is absent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terrain: Option<Vec<f64>>,
    pub roof: String,
    pub wall: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storeys: Option<u32>,
    /// The least and the most storeys allowed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permitted: Option<[u32; 2]>,
    /// The band of wealth it was built for, which weights its grades and finishes. It never
    /// changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wealth_band: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub streets: Vec<Street>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entrances: Vec<Entrance>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared: Vec<Shared>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub courts: Vec<Vec<Point>>,
    /// A door that is required on the ground floor of a court face
    #[serde(skip_serializing_if = "Option::is_none")]
    pub court_door: Option<Point>,
    /// Whether a plan that `court_door` doesn't fit can have ordinary doors onto the court. The
    /// plan is then marked as leaving the door out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub court_door_optional: bool,
    /// The walls that face a court
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub court_faces: Vec<CourtFace>,
    /// How far the building can project
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub projections: Vec<Projection>,
    /// A standing structure if this is absent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<Stage>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vacant: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub derelict: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fire: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub establishments: Vec<Establishment>,
}

/// A stretch of an edge along a street
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Street {
    pub edge: usize,
    pub start: f64,
    pub end: f64,
    pub segment: String,
    pub side: StreetSide,
    pub piece: u32,
    pub margins: [f64; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paving: Option<[f64; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StreetSide {
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Entrance {
    pub stop: Stop,
    /// The door, or `None` if no street interval matches the stop
    #[serde(rename = "match")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub door: Option<Door>,
}

/// A place on a street
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Stop {
    pub segment: String,
    pub side: StopSide,
    pub offset: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StopSide {
    Left,
    Right,
    Centre,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Door {
    /// Its place in the site's streets
    pub street: usize,
    /// How far it is from the first corner of the street's edge
    pub distance: f64,
}

/// A stretch of an edge that touches another building
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Shared {
    pub edge: usize,
    pub start: f64,
    pub end: f64,
    /// The elevation that the other building reaches
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CourtFace {
    pub edge: usize,
    pub start: f64,
    pub end: f64,
    /// Whether it has doors and windows but no other parts
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub door_only: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Projection {
    pub edge: usize,
    pub start: f64,
    pub end: f64,
    /// The distance allowed at each end, and in proportion between them
    pub distance: [f64; 2],
    /// The elevation from which it is allowed
    pub above: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ground: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
    Unstarted,
    Construction,
    Standing,
    Ruin,
    Removed,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Establishment {
    pub id: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frontage: Option<Frontage>,
}

/// The bay of an edge that an establishment has
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Frontage {
    pub edge: usize,
    pub bay: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::read;

    #[test]
    fn a_site_is_read_from_the_client_s_format() {
        let text = r#"{
            "id": "house-17", "kind": "house", "seed": 517742415,
            "ring": [[0, 0], [10, 0], [10, 6.5], [0, 6.5]],
            "floor": 0.25, "height": 7.7, "terrain": [0, 0, 0.1, 0.1],
            "wall": "stone", "roof": "tile", "storeys": 2, "permitted": [1, 3],
            "wealthBand": "rich",
            "streets": [{
                "edge": 0, "start": 0, "end": 10, "segment": "road", "side": "left", "piece": 0,
                "margins": [0, 5], "paving": [0, 4]
            }],
            "entrances": [
                {
                    "stop": { "segment": "road", "side": "left", "offset": 9 },
                    "match": { "street": 0, "distance": 8.5 }
                },
                { "stop": { "segment": "lane", "side": "centre", "offset": 2 } }
            ],
            "shared": [{ "edge": 1, "start": 0, "end": 6.5, "top": 8 }],
            "courts": [[[4, 2], [6, 2], [6, 4], [4, 4]]],
            "courtDoor": [5, 2], "courtDoorOptional": true,
            "courtFaces": [{ "edge": 2, "start": 1, "end": 9, "doorOnly": true }],
            "projections": [
                { "edge": 0, "start": 0, "end": 10, "distance": [1, 2], "above": 3, "ground": 0.5 }
            ],
            "stage": "standing", "vacant": true, "derelict": true, "fire": true,
            "establishments": [
                { "id": "a", "kind": "baker", "frontage": { "edge": 0, "bay": 1 } }
            ]
        }"#;
        let site: Site = read(text).unwrap();
        let door = Door {
            street: 0,
            distance: 8.5,
        };
        let doors: Vec<_> = site.entrances.iter().map(|e| e.door).collect();
        assert_eq!(doors, [Some(door), None]);
        assert_eq!(site.entrances[1].stop.side, StopSide::Centre);
        assert_eq!(
            (site.seed, site.storeys, site.permitted),
            (517742415, Some(2), Some([1, 3]))
        );
        assert_eq!(site.shared[0].top, Some(8.0));
        assert_eq!(site.stage, Some(Stage::Standing));
        assert!(site.court_faces[0].door_only && site.court_door_optional && site.vacant);
        assert_eq!(
            site.establishments[0].frontage,
            Some(Frontage { edge: 0, bay: 1 })
        );
    }

    #[test]
    fn what_a_site_leaves_out_is_empty() {
        let text = r#"{
            "id": "barn", "kind": "barn", "seed": 1, "ring": [[0, 0], [4, 0], [4, 3], [0, 3]],
            "floor": 0, "height": 3, "wall": "timber", "roof": "thatch"
        }"#;
        let site: Site = read(text).unwrap();
        assert!(site.streets.is_empty() && site.wealth_band.is_none() && !site.vacant);
        let misspelt = text.replace("\"height\": 3", "\"height\": 3, \"storey\": 1");
        let error = read::<Site>(&misspelt).unwrap_err();
        assert!(
            error.to_string().starts_with("unknown field `storey`"),
            "{error}"
        );
    }
}
