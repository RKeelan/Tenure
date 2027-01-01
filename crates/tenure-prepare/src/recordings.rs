//! Compares the crate with what the client's functions return, as `client/src/record-prepare.ts`
//! records it. Every number has to be the same to the last bit.
//!
//! Set `TENURE_PREPARED` to a folder to compare with the recordings there instead. It needs only
//! those of whole towns, `align`, `layouts`, `land` and `project`.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tenure_buildings::catalogue::{Part, Vector, read};
use tenure_buildings::geometry::{Point, frame, shift};
use tenure_buildings::names::Names;
use tenure_buildings::site::{CourtFace, Shared, Site, Street};
use tenure_town::town::{Route, Work};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

use crate::access::{
    self, Bounds, Contact, Fit, Gate, Segment, Strip, Well, approach, bounds, distance, exit,
    fit_gate, fit_route, fits, footprint, hit, hits, meeting, outline, overlaps_well,
};
use crate::align::{align, rounding_of};
use crate::infer::{
    Candidate, Surroundings, lane_depths, lane_routes, straight_routes, well_routes,
};
use crate::layers::Layers;
use crate::outdoors::{Outdoors, Stance, corridor};

/// The variable that names a folder of other recordings
const FOLDER: &str = "TENURE_PREPARED";

fn parse<T: DeserializeOwned>(text: &str) -> T {
    read(text).unwrap_or_else(|e| panic!("{e}"))
}

/// Reads a recording from the folder that is named, or the crate's own.
pub(crate) fn chosen<T: DeserializeOwned>(name: &str, own: &str) -> T {
    let other = std::env::var(FOLDER).map(|folder| {
        let path = format!("{folder}/{name}.json");
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
    });
    parse(other.as_deref().unwrap_or(own))
}

/// The first place where two values differ. Numbers have to be the same to the last bit.
pub(crate) fn difference(found: &Value, recorded: &Value, place: &str) -> Option<String> {
    match (found, recorded) {
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            let mut pairs = a.iter().zip(b).enumerate();
            pairs.find_map(|(i, (a, b))| difference(a, b, &format!("{place}/{i}")))
        }
        (Value::Number(a), Value::Number(b)) => {
            let bits = [a, b].map(|n| n.as_f64().map(f64::to_bits));
            (bits[0] != bits[1]).then(|| format!("{place}: found {a}, recorded {b}"))
        }
        _ => (found != recorded).then(|| format!("{place}: found {found}, recorded {recorded}")),
    }
}

#[track_caller]
pub(crate) fn same(found: Value, recorded: &Value, place: impl std::fmt::Display) {
    assert_eq!(difference(&found, recorded, ""), None, "{place}");
}

/// A number, or its name in JavaScript if it isn't finite
pub(crate) fn number(n: f64) -> Value {
    if n.is_nan() {
        "NaN".into()
    } else if n.is_infinite() {
        if n > 0.0 { "Infinity" } else { "-Infinity" }.into()
    } else {
        n.into()
    }
}

pub(crate) fn numbers(list: &[f64]) -> Value {
    list.iter().copied().map(number).collect()
}

pub(crate) fn strip(Strip { shape, line }: Strip) -> Value {
    json!([shape, line])
}

pub(crate) fn gate(Gate { at, axis }: &Gate) -> Value {
    json!([at, axis])
}

pub(crate) fn sides(b: Bounds) -> Value {
    numbers(&[b.west, b.east, b.south, b.north])
}

fn candidates(list: &[Candidate]) -> Value {
    let candidate = |Candidate { route, gates }: &Candidate| {
        let gates: Vec<_> = gates.iter().map(gate).collect();
        json!([route.structure, route.path, route.gate, route.well, gates])
    };
    list.iter().map(candidate).collect()
}

/// A well as it is recorded
#[derive(Deserialize)]
pub(crate) struct Spring {
    id: String,
    point: Point,
    axis: Point,
}

impl From<Spring> for Well {
    fn from(Spring { id, point, axis }: Spring) -> Self {
        Self { id, point, axis }
    }
}

/// What is recorded of a site
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct House {
    id: String,
    ring: Vec<Point>,
    #[serde(default)]
    shared: Vec<Shared>,
    #[serde(default)]
    streets: Vec<Street>,
    #[serde(default)]
    court_faces: Vec<CourtFace>,
    court_door: Option<Point>,
}

impl From<House> for Site {
    fn from(house: House) -> Self {
        Self {
            id: house.id,
            ring: house.ring,
            shared: house.shared,
            streets: house.streets,
            court_faces: house.court_faces,
            court_door: house.court_door,
            ..Self::default()
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Yard {
    lot: Vec<Point>,
    sites: Vec<House>,
    wells: Vec<Spring>,
    routes: Vec<Trial>,
    doors: Vec<Point>,
    out: Point,
    /// The direction along the boundary behind the house
    back: Point,
    fences: Vec<Segment>,
    /// With gates, and without
    straight: [Value; 2],
    well_routes: Value,
    /// The stretch of the lane, the depth of the yard and the distances found, then the end of the
    /// lane and the routes to its well
    lane: (f64, f64, f64, Value, Point, Value),
}

#[derive(Deserialize)]
struct Trial {
    route: Route,
    lane: Option<Vec<Point>>,
    fit: Value,
}

/// A route on a lot of its own
#[derive(Deserialize)]
struct Corner {
    lot: Vec<Point>,
    sites: Vec<House>,
    wells: Vec<Spring>,
    #[serde(flatten)]
    trial: Trial,
}

fn try_route(lot: &[Point], sites: &[&Site], wells: &[Well], trial: &Trial, place: String) {
    let found = fit_route(lot, sites, &trial.route, wells, trial.lane.as_deref());
    let found = match found {
        Ok(Fit { strips, face }) => {
            let strips: Vec<_> = strips.into_iter().map(strip).collect();
            json!([strips, [face.edge, face.start, face.end], face.known])
        }
        Err(reason) => reason.into(),
    };
    same(found, &trial.fit, place);
}

#[test]
fn paths_match() {
    #[derive(Deserialize)]
    struct Recorded {
        yards: Vec<Yard>,
        corners: Vec<Corner>,
    }
    let recorded: Recorded = parse(include_str!("../tests/recordings/paths.json"));
    for (i, corner) in recorded.corners.into_iter().enumerate() {
        let sites: Vec<Site> = corner.sites.into_iter().map(Site::from).collect();
        let sites: Vec<&Site> = sites.iter().collect();
        let wells: Vec<Well> = corner.wells.into_iter().map(Well::from).collect();
        let place = format!("corner {i}");
        try_route(&corner.lot, &sites, &wells, &corner.trial, place);
    }
    for (i, yard) in recorded.yards.into_iter().enumerate() {
        let sites: Vec<Site> = yard.sites.into_iter().map(Site::from).collect();
        let sites: Vec<&Site> = sites.iter().collect();
        let wells: Vec<Well> = yard.wells.into_iter().map(Well::from).collect();
        for (j, trial) in yard.routes.iter().enumerate() {
            try_route(
                &yard.lot,
                &sites,
                &wells,
                trial,
                format!("yard {i}, route {j}"),
            );
        }
        let around = Surroundings {
            lot: &yard.lot,
            sites: &sites,
            wells: &wells.iter().collect::<Vec<_>>(),
            fences: &yard.fences,
        };
        for (gated, expected) in [true, false].into_iter().zip(&yard.straight) {
            let found = straight_routes(&around, sites[1], &yard.doors, yard.out, gated);
            same(candidates(&found), expected, format!("yard {i}, straight"));
        }
        let found = well_routes(&yard.lot, "house", yard.doors[0], yard.out, &wells);
        same(
            candidates(&found),
            &yard.well_routes,
            format!("yard {i}, wells"),
        );
        let (from, to, depth, depths, end, routes) = yard.lane;
        let base = frame(&yard.lot, yard.back).into();
        let found = lane_depths(&base, from, to, depth, &wells);
        same(json!(found), &depths, format!("yard {i}, depths"));
        if let Some(well) = wells.first() {
            let join = |door| shift(door, yard.out, 15.0);
            let found = lane_routes("house", &yard.doors, join, end, well);
            same(candidates(&found), &routes, format!("yard {i}, lane"));
        }
    }
}

#[derive(Deserialize)]
struct Access {
    crossings: Vec<Crossing>,
    rings: Vec<Ring>,
    meetings: Vec<(Vec<Point>, Vec<Point>, bool, bool)>,
    rooms: Vec<Room>,
    parts: Names<Part>,
    footprints: Vec<(String, Option<Vector>, bool, Value)>,
    empty: Value,
}

/// A shape, the ring that it can be in, what it is kept clear of, and whether it fits
#[derive(Deserialize)]
struct Room(Vec<Point>, Vec<Point>, Vec<Vec<Point>>, bool);

#[derive(Deserialize)]
struct Crossing {
    /// The ends of its strip, and its middle line, which is a point for a bend
    path: [Segment; 2],
    fence: Segment,
    meeting: Option<Value>,
    hits: bool,
    gate: (Point, Point, Value),
    ray: [Point; 2],
    hit: Option<f64>,
}

#[derive(Deserialize)]
struct Ring {
    lot: Vec<Point>,
    axis: Point,
    outline: Value,
    bounds: Value,
    /// Each point, its distance from the lot, whether a well there is on the lot, where a line out of
    /// it leaves the lot, and the last step from it to a well
    points: Vec<(Point, Value, bool, Value, Value)>,
}

#[test]
fn access_matches() {
    let recorded: Access = parse(include_str!("../tests/recordings/access.json"));
    for (i, crossing) in recorded.crossings.iter().enumerate() {
        let [ends @ [a, b], line] = crossing.path;
        let path = Strip {
            line,
            ..access::strip(a, b)
        };
        let found = meeting(&path, crossing.fence).map(|found| {
            let how = match found.how {
                Contact::Crosses => "crosses",
                Contact::Touches => "touches",
                Contact::Beside => "beside",
            };
            json!([found.from, found.to, how])
        });
        let expected = crossing.meeting.clone();
        same(found.into(), &expected.into(), format!("crossing {i}"));
        assert_eq!(hits(&path, &[crossing.fence]), crossing.meeting.is_some());
        assert_eq!(hits(&path, &[crossing.fence, ends]), crossing.hits);
        let (at, out, expected) = &crossing.gate;
        let found = fit_gate(crossing.fence, *at, *out);
        let found = found.map_or_else(Value::from, |found| gate(&found));
        same(found, expected, format!("gate {i}"));
        let [from, out] = crossing.ray;
        let found = hit(from, out, crossing.fence);
        assert_eq!(found.map(f64::to_bits), crossing.hit.map(f64::to_bits));
    }
    for (i, ring) in recorded.rings.iter().enumerate() {
        same(json!(outline(&ring.lot)), &ring.outline, i);
        same(sides(bounds(&ring.lot, 0.5)), &ring.bounds, i);
        let axis = ring.axis;
        let well = Well {
            id: "well".to_owned(),
            point: ring.points[0].0,
            axis,
        };
        for (p, apart, stepped, out, step) in &ring.points {
            same(number(distance(*p, &ring.lot)), apart, i);
            assert_eq!(overlaps_well(&ring.lot, *p), *stepped);
            same(json!(exit(&ring.lot, *p, axis)), out, i);
            let found = approach(*p, &well).map(strip);
            same(found.into(), step, i);
        }
    }
    let room = [[0.0, 0.0], [5.0, 0.0], [5.0, 9.0], [0.0, 9.0]];
    for (a, b, meet, fit) in &recorded.meetings {
        assert_eq!(bounds(a, 0.0).meet(&bounds(b, 0.0)), *meet, "{a:?}, {b:?}");
        assert_eq!(fits(a, &room, &[b]), *fit, "{a:?}, {b:?}");
    }
    for Room(shape, ring, blocked, fit) in &recorded.rooms {
        assert_eq!(fits(shape, ring, blocked), *fit, "{shape:?}");
    }
    for (part, scale, known, expected) in &recorded.footprints {
        let parts = known.then_some(&recorded.parts);
        let found = footprint(parts, part, [3.0, 4.0], [0.6, 0.8], *scale);
        same(json!(found), expected, part);
    }
    let found = json!([
        corridor([1.0, 2.0], [1.0, 2.0], 3.0).map(|p| numbers(&p)),
        sides(bounds(&[], 0.0)),
        number(distance([0.0, 0.0], &[])),
    ]);
    same(found, &recorded.empty, "without corners");
}

#[derive(Deserialize)]
struct Alignments {
    towns: Vec<Alignment>,
    rounding: Vec<(Point, f64)>,
}

#[derive(Deserialize)]
struct Alignment {
    layers: Layers,
    /// The buildings that were aligned, by their places in the list
    moved: Vec<(usize, Vec<Point>)>,
    held: Vec<(String, Vec<bool>)>,
}

#[test]
fn alignments_match() {
    let recorded: Alignments = chosen("align", include_str!("../tests/recordings/align.json"));
    for (i, town) in recorded.towns.into_iter().enumerate() {
        let mut layers = town.layers.clone();
        let held = align(&mut layers).unwrap();
        let mut expected = town.layers;
        for (building, footprint) in town.moved {
            expected.structures[building].footprint = footprint;
        }
        for (found, expected) in layers.structures.iter().zip(&expected.structures) {
            let place = format!("town {i}, building {}", found.id);
            same(json!(found.footprint), &json!(expected.footprint), place);
        }
        assert_eq!(layers, expected);
        assert_eq!(held, BTreeMap::from_iter(town.held), "town {i}");
    }
    for (axis, expected) in recorded.rounding {
        let found = rounding_of(axis);
        assert_eq!(found.to_bits(), expected.to_bits(), "{axis:?}");
    }
}

#[test]
fn works_match() {
    #[derive(Deserialize)]
    struct Recorded {
        ponds: Vec<Vec<Point>>,
        patches: Vec<(String, Vec<Point>, f64)>,
        works: Vec<Vec<Work>>,
    }
    let recorded: Recorded = parse(include_str!("../tests/recordings/outdoors.json"));
    let cases = [(0, &[][..]), (7, &[]), (7, &recorded.ponds)];
    assert_eq!(recorded.works.len(), cases.len());
    for ((count, ponds), expected) in cases.into_iter().zip(&recorded.works) {
        let mut works = vec![expected[0].clone()];
        let mut outdoors = Outdoors::new(&mut works, count, ponds);
        for (kind, ring, height) in &recorded.patches {
            outdoors.patch(kind, ring, *height).unwrap();
        }
        outdoors.strip([0.0, 1.0], [12.0, 6.0], 1.5, 0.03).unwrap();
        outdoors.place("willow", [3.0, 4.0], Stance::default());
        let stall = Stance {
            axis: [0.0, 1.0],
            scale: Some([1.0, 2.0, 0.5]),
            height: 0.2,
            market: Some("fair".to_owned()),
        };
        outdoors.place("stall", [3.0, 4.0], stall);
        same(listed(&works), &listed(expected), count);
    }
}

pub(crate) fn listed(works: &[Work]) -> Value {
    let work = |work: &Work| match work {
        Work::Area(a) => json!([a.id, a.kind, a.ring, a.height, a.banks]),
        Work::Object(o) => json!([
            o.id, o.kind, o.position, o.axis, o.part, o.market, o.scale, o.length, o.width
        ]),
    };
    works.iter().map(work).collect()
}
