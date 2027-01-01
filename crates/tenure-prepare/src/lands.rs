//! Compares how whole towns are dressed with what the client's `dressTown` does, as
//! `client/src/record-land.ts` records it.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Value, json};
use tenure_buildings::catalogue::Part;
use tenure_buildings::names::Names;
use tenure_buildings::site::Site;
use tenure_town::town::{Parcel, Town, Work};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

use crate::effort::Effort;
use crate::land::{Options, dress, written};
use crate::layers::{self, Layers};
use crate::layouts::{Hash, site};
use crate::planting::MOST_AROUND;
use crate::recordings::{chosen, difference, listed};

#[derive(Deserialize)]
struct Recorded {
    parts: Names<Part>,
    towns: Vec<Recording>,
}

#[derive(Deserialize)]
struct Recording {
    layers: Layers,
    town: Town,
    held: BTreeMap<String, Vec<bool>>,
    stairs: bool,
    /// Whether the client had the parts
    known: bool,
    /// What the town has after it is dressed, in full or as hashes
    works: Option<Value>,
    doors: Option<Value>,
    parcels: Option<Value>,
    notices: Option<Value>,
    error: Option<String>,
}

fn parcel(parcel: &Parcel) -> Value {
    let routes = parcel.routes.iter();
    let routes = routes.map(|r| json!([r.structure, r.path, r.gate, r.well]));
    json!([
        parcel.id,
        parcel.ring,
        parcel.purpose,
        parcel.structures,
        parcel.establishments,
        parcel.access,
        routes.collect::<Value>(),
    ])
}

/// Dresses a town, and finds the first difference from the recording.
fn compare(recording: &Recording, parts: &Names<Part>, most_around: usize) -> Option<String> {
    let mut town = recording.town.clone();
    let options = Options {
        parts: recording.known.then_some(parts),
        walk_stairs: recording.stairs,
    };
    let Recording { layers, held, .. } = recording;
    let effort = &mut Effort::default();
    let notices = match dress(&mut town, layers, held, options, most_around, effort) {
        Ok(notices) => notices,
        Err(failure) => {
            let (found, expected) = (Some(failure.to_string()), &recording.error);
            return (found != *expected).then(|| format!("found {found:?}, recorded {expected:?}"));
        }
    };
    if let Some(error) = &recording.error {
        return Some(format!("recorded {error:?}"));
    }
    let notices = notices.iter().map(|n| json!([n.owner, n.message]));
    let steps = [
        (
            "parcels",
            town.parcels.iter().map(parcel).collect(),
            &recording.parcels,
        ),
        ("notices", notices.collect(), &recording.notices),
        (
            "doors",
            town.sites.iter().map(site).collect(),
            &recording.doors,
        ),
        ("works", listed(&town.works), &recording.works),
    ];
    steps.into_iter().find_map(|(step, found, expected)| {
        let expected = expected.as_ref().expect("Missing result for recorded town");
        let found = if expected.is_string() {
            Hash::of(&found)
        } else {
            found
        };
        difference(&found, expected, step)
    })
}

/// The result has to be the same if what is around a lot is gathered for each plant.
#[test]
fn lands_match() {
    let recorded: Recorded = chosen("land", include_str!("../tests/recordings/land.json"));
    let mut wrong = Vec::new();
    for (i, town) in recorded.towns.iter().enumerate() {
        for most_around in [MOST_AROUND, 0] {
            let difference = compare(town, &recorded.parts, most_around);
            wrong.extend(difference.map(|found| format!("town {i}, {most_around}: {found}")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

fn empty() -> Town {
    let town = json!({"city": "", "ruleset": "", "sites": [], "works": [], "reservations": []});
    serde_json::from_value(town).unwrap()
}

/// Dresses a town with some lots, and gives how many works it has then or the fault.
fn lay_out(
    effort: &mut Effort,
    mut town: Town,
    parcels: Vec<layers::Parcel>,
) -> Result<usize, String> {
    let layers = Layers {
        parcels,
        ..Layers::default()
    };
    let options = Options::default();
    dress(
        &mut town,
        &layers,
        &BTreeMap::new(),
        options,
        MOST_AROUND,
        effort,
    )
    .map(|_| town.works.len())
    .map_err(|failure| failure.to_string())
}

#[test]
fn a_patch_counts_the_corners_of_both_outlines() {
    // Two triangles in opposite corners of a square. Their boxes meet but the pond doesn't cut the lot.
    let mut ring: Vec<_> = (0..=90).map(|x| [f64::from(x), 0.0]).collect();
    ring.push([0.0, 90.0]);
    let pond: Vec<_> = ring.iter().map(|p| p.map(|v| 10.0 - v / 10.0)).collect();
    let lane = layers::Parcel {
        ring,
        purpose: Some("lane".to_owned()),
        ..layers::Parcel::default()
    };
    let water = json!({"id": "pond", "kind": "water", "ring": pond, "height": 0});
    let mut town = empty();
    town.works.push(serde_json::from_value(water).unwrap());
    let run = |steps| lay_out(&mut Effort::left(steps), town.clone(), vec![lane.clone()]);
    assert_eq!(run(1_000_000), Ok(2));
    assert_eq!(
        run(200_000),
        Err("Too much in the town to lay out".to_owned())
    );
}

#[test]
fn a_garden_has_a_limit() {
    let garden = |size: f64| layers::Parcel {
        ring: vec![[0.0, 0.0], [size, 0.0], [size, size], [0.0, size]],
        purpose: Some("garden".to_owned()),
        ..layers::Parcel::default()
    };
    let too_much = Err("Too much in the town to lay out".to_owned());
    assert_eq!(
        lay_out(&mut Effort::left(10_000_000), empty(), vec![garden(1e13)]),
        too_much
    );
    let works = lay_out(&mut Effort::left(10_000_000), empty(), vec![garden(500.0)]).unwrap();
    assert!(works > 100, "{works}");
    // The shape of each plant takes room until its lot is done.
    let room = |bytes, lots| {
        lay_out(
            &mut Effort::room_for(bytes),
            empty(),
            vec![garden(500.0); lots],
        )
    };
    let [object, shape] = [300, 200].map(|bytes| bytes * works as u64);
    let too_large = Err("Too much memory needed to lay out the town".to_owned());
    assert_eq!(room(object, 1), too_large);
    assert_eq!(room(object + shape, 1), too_large);
    assert_eq!(room(object + shape + 2_000, 1), Ok(works));
    let apart = |x: f64| layers::Parcel {
        ring: garden(500.0)
            .ring
            .iter()
            .map(|p| [p[0] + x, p[1]])
            .collect(),
        ..garden(500.0)
    };
    let two = vec![apart(0.0), apart(500.0)];
    let effort = &mut Effort::room_for(2 * object + shape + 4_000);
    assert_eq!(lay_out(effort, empty(), two), Ok(2 * works));
}

/// The memory that is counted is at least what the lists in the result take.
#[test]
fn everything_in_a_town_takes_room() {
    let recorded: Recorded = chosen("land", include_str!("../tests/recordings/land.json"));
    let texts = |names: &[String]| -> usize {
        let names = names.iter().map(|name| size_of_val(name) + name.len());
        names.sum()
    };
    for Recording {
        layers, town, held, ..
    } in &recorded.towns
    {
        let mut town = town.clone();
        let effort = &mut Effort::default();
        let options = Options::default();
        let Ok(notices) = dress(&mut town, layers, held, options, MOST_AROUND, effort) else {
            continue;
        };
        let works = town.works.iter().map(|work| {
            size_of::<Work>()
                + match work {
                    Work::Area(area) => area.id.len() + size_of_val(area.ring.as_slice()),
                    Work::Object(object) => {
                        object.id.len() + object.part.as_ref().map_or(0, String::len)
                    }
                }
        });
        let lots = town.parcels.iter().map(|lot| {
            let names = texts(&lot.structures);
            let more = texts(&lot.establishments);
            size_of_val(lot) + lot.id.len() + size_of_val(lot.ring.as_slice()) + names + more
        });
        let notices = notices
            .iter()
            .map(|n| size_of_val(n) + n.owner.len() + n.message.len());
        let stored: usize = works.chain(lots).chain(notices).sum();
        assert!(effort.held() >= stored as u64, "{effort:?}, {stored}");
    }
}

#[test]
fn names_have_a_limit() {
    let lot = |id| layers::Parcel {
        id,
        ring: vec![[0.0, 0.0], [90.0, 0.0], [90.0, 90.0], [0.0, 90.0]],
        ..layers::Parcel::default()
    };
    let house = |id| Site {
        id,
        ..Site::default()
    };
    let object = |kind: &str, id: String| {
        let object = json!({"id": id, "kind": kind, "position": [0, 0, 0], "axis": [1, 0]});
        serde_json::from_value::<Work>(object).unwrap()
    };
    let with = |parcels, sites, works| {
        let town = Town {
            sites,
            works,
            ..empty()
        };
        lay_out(&mut Effort::default(), town, parcels)
    };
    let name = |length| "a".repeat(length);
    let too_long = Err("Name too long".to_owned());
    let all = with(
        vec![lot(name(200))],
        vec![],
        vec![object("well", name(200))],
    );
    assert_eq!(all, Ok(2));
    assert_eq!(with(vec![lot(name(201))], vec![], vec![]), too_long);
    assert_eq!(with(vec![], vec![house(name(201))], vec![]), too_long);
    assert_eq!(
        with(vec![], vec![], vec![object("well", name(201))]),
        too_long
    );
    assert_eq!(
        with(vec![], vec![], vec![object("stall", name(201))]),
        Ok(1)
    );
}

/// Notices have the numbers as JavaScript writes them.
#[test]
fn numbers_are_written_as_in_the_client() {
    let numbers = [
        (0.0, "0"),
        (-0.0, "0"),
        (-12.0, "-12"),
        (0.1 + 0.2, "0.30000000000000004"),
        (1e-6, "0.000001"),
        (-1.5e-7, "-1.5e-7"),
        (123_456_789_012_345_680_000.0, "123456789012345680000"),
        (1e21, "1e+21"),
        (-2.5e300, "-2.5e+300"),
    ];
    for (n, expected) in numbers {
        assert_eq!(written(n), expected);
    }
}
