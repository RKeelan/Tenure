use std::collections::BTreeMap;
use std::path::Path;

use proptest::prelude::*;
use serde_json::json;

use super::*;
use crate::document::{DocumentWriter, ParsedDocument, Status};
use crate::finding::Severity;
use crate::layers::LAYERS;
use crate::layers::gazetteer::{NameRow, Named};
use crate::layers::region::TractWork;
use crate::ruleset::mechanisms::Declarations;
use crate::validate::geometry::LINE_ZERO_LENGTH;
use crate::validate::topology::{
    DANGLING_REFERENCE, DUPLICATE_IDENTIFIER, EXTERNAL_EMPTY, FRONTAGE_OFF_PARCEL_EDGE,
    NODE_WITHOUT_STREET, SPAN_BEYOND_END, STREET_GRAPH_DISCONNECTED, TRACT_WORK_WITHOUT_FLOODING,
    UNKNOWN_RULESET_KEY, WORK_KIND_TWICE,
};
use crate::validate::{STREET_CHECKS, Validation, added_errors, is_of_graph, validate};

/// The path of a directory of `tests/fixtures`.
fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// The fixture city, which has no findings. Its high street runs north from `high-street-s`
/// through `market-cross` to the gate at `high-street-n`, with frontages along the first half, and
/// its back lane runs from `back-lane-w` to `market-cross`.
fn city() -> Layers {
    let mut document = ParsedDocument::read_dir(Path::new(&fixture("city")), &LAYERS).unwrap();
    Layers::load(&mut document).unwrap()
}

/// The fixture ruleset.
fn ruleset() -> Ruleset {
    Ruleset::read_dir(Path::new(&fixture("ruleset"))).unwrap()
}

/// The errors of a whole city.
fn whole(layers: &Layers, ruleset: Option<&Ruleset>) -> Vec<Finding> {
    Validation::with_checks(layers, ruleset, STREET_CHECKS).findings()
}

/// The edits of a JSON list.
fn edits(list: serde_json::Value) -> Vec<StreetEdit> {
    serde_json::from_value(list).unwrap()
}

/// The layer files of a city.
fn files(layers: &Layers) -> BTreeMap<String, Vec<u8>> {
    let mut writer = DocumentWriter::new();
    layers.save(&mut writer).unwrap();
    writer.finish().unwrap()
}

/// Applies edits that are accepted.
fn accept(layers: &mut Layers, list: serde_json::Value) {
    edit_streets(layers, None, &edits(list)).unwrap_or_else(|refusal| panic!("{refusal}"));
}

/// The refusal of edits, which leave the city as it was.
fn refuse(layers: &mut Layers, list: serde_json::Value) -> Refusal {
    let before = files(layers);
    let refusal = edit_streets(layers, None, &edits(list)).unwrap_err();
    assert_eq!(files(layers), before);
    refusal
}

/// The code and the features of each error that edits are refused for.
fn errors(refusal: &Refusal) -> Vec<(&'static str, Vec<&str>)> {
    let Refusal::Invalid { findings } = refusal else {
        panic!("{refusal}");
    };
    assert!(findings.iter().all(|f| f.severity == Severity::Error));
    findings
        .iter()
        .map(|f| (f.code, f.features.iter().map(Id::as_str).collect()))
        .collect()
}

#[test]
fn a_street_is_added_changed_and_removed() {
    let original = city();
    let mut layers = original.clone();
    accept(
        &mut layers,
        json!([
            { "edit": "add-street-node", "id": "mill-end", "status": "canon",
              "record": { "at": [1700, 1100] } },
            { "edit": "add-street-segment", "id": "mill-lane", "status": "placeholder",
              "external": "plans/mill.pdf",
              "record": { "from": "market-cross", "to": "mill-end", "kind": "road", "width": 30 } },
        ]),
    );
    let saved = files(&layers);
    let segments = String::from_utf8(saved["authored/street-segments.jsonl"].clone()).unwrap();
    assert!(segments.contains(
        "{\"id\":\"mill-lane\",\"status\":\"placeholder\",\"external\":\"plans/mill.pdf\",\
         \"from\":\"market-cross\",\"to\":\"mill-end\",\"kind\":\"road\",\"width\":30}\n"
    ));

    accept(
        &mut layers,
        json!([
            { "edit": "change-street-node", "id": "mill-end", "status": "canon",
              "record": { "at": [1700, 1300] } },
            { "edit": "change-street-segment", "id": "mill-lane", "status": "canon",
              "record": { "from": "market-cross", "to": "mill-end", "kind": "footpath",
                          "width": 20, "via": [[1400, 1150]] } },
        ]),
    );
    let streets = &layers.physical.streets;
    let end = streets.nodes.handle("mill-end").unwrap();
    assert_eq!(streets.nodes.get(end).unwrap().1.0, Point::new(1700, 1300));
    let lane = streets.segments.handle("mill-lane").unwrap();
    let (frame, row) = streets.segments.get(lane).unwrap();
    assert_eq!((frame.status, frame.external), (Status::Canon, None));
    assert_eq!((row.to, row.width), (end, 20));
    assert_eq!(validate(&layers, None), []);

    accept(
        &mut layers,
        json!([
            { "edit": "remove-street-node", "id": "mill-end" },
            { "edit": "remove-street-segment", "id": "mill-lane" },
        ]),
    );
    assert_eq!(files(&layers), files(&original));
}

#[test]
fn only_the_city_that_the_last_edit_leaves_is_checked() {
    // Between the second edit and the third no street reaches the north gate.
    let mut layers = city();
    accept(
        &mut layers,
        json!([
            { "edit": "add-street-node", "id": "north-cross", "status": "canon",
              "record": { "at": [1000, 1500] } },
            { "edit": "change-street-segment", "id": "high-street-2", "status": "canon",
              "record": { "from": "market-cross", "to": "north-cross", "kind": "road",
                          "rank": "main", "width": 80 } },
            { "edit": "add-street-segment", "id": "high-street-3", "status": "canon",
              "record": { "from": "north-cross", "to": "high-street-n", "kind": "road",
                          "rank": "main", "width": 80 } },
        ]),
    );
    assert_eq!(validate(&layers, None), []);
}

/// An edit that adds or changes a feature.
fn feature(edit: &str, id: &str, record: serde_json::Value) -> serde_json::Value {
    json!({ "edit": edit, "id": id, "status": "canon", "record": record })
}

#[test]
fn an_edit_that_cannot_be_made_is_refused() {
    let mut layers = city();
    let lane = json!({ "from": "market-cross", "to": "nowhere", "kind": "road", "width": 30 });
    let first = feature("add-street-node", "spur", json!({ "at": [1700, 1100] }));
    let cases = [
        (
            feature("add-street-node", "market-cross", json!({ "at": [0, 0] })),
            "already-exists",
            "street-nodes",
            "market-cross",
        ),
        (
            feature("change-street-node", "nowhere", json!({ "at": [0, 0] })),
            "not-found",
            "street-nodes",
            "nowhere",
        ),
        (
            json!({ "edit": "remove-street-segment", "id": "nowhere" }),
            "not-found",
            "street-segments",
            "nowhere",
        ),
        (
            feature("add-street-segment", "mill-lane", lane),
            "not-found",
            "street-nodes",
            "nowhere",
        ),
        (
            feature(
                "change-street-node",
                "market-cross",
                json!({ "gate": "nowhere", "at": [0, 0] }),
            ),
            "not-found",
            "fortifications",
            "nowhere",
        ),
    ];
    for (edit, reason, layer, id) in cases {
        let refusal = refuse(&mut layers, json!([first, edit]));
        assert_eq!(
            serde_json::to_value(&refusal).unwrap(),
            json!({ "reason": reason, "edit": 1, "layer": layer, "id": id })
        );
        let message = refusal.to_string();
        assert!(message.starts_with("the edit at index 1 "), "{message}");
        assert!(message.contains(&format!("`{id}`")), "{message}");
    }
}

#[test]
fn removing_a_street_that_other_features_name_is_refused() {
    let refusal = refuse(
        &mut city(),
        json!([{ "edit": "remove-street-segment", "id": "high-street-1" }]),
    );
    assert_eq!(
        errors(&refusal),
        [
            (DANGLING_REFERENCE, vec!["guildhall"]),
            (DANGLING_REFERENCE, vec!["market-1-g2-0"]),
            (DANGLING_REFERENCE, vec!["guildhall-hall"]),
            (DANGLING_REFERENCE, vec!["high-street"]),
            (NODE_WITHOUT_STREET, vec!["high-street-s", "south-quay"]),
        ]
    );
    let value = serde_json::to_value(&refusal).unwrap();
    assert_eq!(value["reason"], "invalid");
    assert_eq!(value["findings"][0]["code"], DANGLING_REFERENCE);
    assert!(refusal.to_string().contains("\nerror dangling-reference "));
}

#[test]
fn an_edit_that_adds_an_error_is_refused_with_its_code() {
    let mut layers = city();
    let cases = [
        // The frontages along the street no longer lie along their parcels' edges.
        (
            json!({ "edit": "change-street-node", "id": "market-cross", "status": "canon",
                    "record": { "at": [700, 1100] } }),
            FRONTAGE_OFF_PARCEL_EDGE,
        ),
        (
            json!({ "edit": "add-street-segment", "id": "loop", "status": "canon",
                    "record": { "from": "market-cross", "to": "market-cross", "kind": "road",
                                "width": 30 } }),
            LINE_ZERO_LENGTH,
        ),
        (
            json!({ "edit": "add-street-node", "id": "guildhall", "status": "canon",
                    "record": { "at": [1700, 1100] } }),
            DUPLICATE_IDENTIFIER,
        ),
        (
            json!({ "edit": "add-street-node", "id": "spur", "status": "canon", "external": "",
                    "record": { "at": [1700, 1100] } }),
            EXTERNAL_EMPTY,
        ),
        (
            json!({ "edit": "change-street-segment", "id": "high-street-2", "status": "canon",
                    "record": { "from": "market-cross", "to": "high-street-n", "kind": "road",
                                "works": ["paving", "paving"], "width": 80 } }),
            WORK_KIND_TWICE,
        ),
    ];
    for (edit, code) in cases {
        let refusal = refuse(&mut layers, json!([edit]));
        let codes: Vec<&str> = errors(&refusal).iter().map(|&(code, _)| code).collect();
        assert!(codes.contains(&code), "{code}: {refusal}");
    }
}

#[test]
fn ruleset_keys_are_checked_against_the_ruleset_given() {
    let ruleset = ruleset();
    let mut layers = city();
    let segment = |kind: &str| {
        edits(json!([
            { "edit": "add-street-segment", "id": "cut", "status": "canon",
              "record": { "from": "back-lane-w", "to": "high-street-n", "kind": kind,
                          "width": 30 } }
        ]))
    };
    let refusal = edit_streets(&mut layers, Some(&ruleset), &segment("skyway")).unwrap_err();
    assert_eq!(errors(&refusal), [(UNKNOWN_RULESET_KEY, vec!["cut"])]);
    edit_streets(&mut layers.clone(), None, &segment("skyway")).unwrap();
    edit_streets(&mut layers, Some(&ruleset), &segment("road")).unwrap();
}

#[test]
fn an_unknown_key_does_not_hide_another() {
    let ruleset = ruleset();
    let cut = |edit: &str, kind: &str, rank: &str| {
        edits(json!([
            { "edit": edit, "id": "cut", "status": "canon",
              "record": { "from": "back-lane-w", "to": "high-street-n", "kind": kind,
                          "rank": rank, "width": 30 } }
        ]))
    };
    let mut layers = city();
    edit_streets(
        &mut layers,
        None,
        &cut("add-street-segment", "road", "avenue"),
    )
    .unwrap();
    let change = "change-street-segment";
    // The unknown rank stays while the kind changes.
    edit_streets(
        &mut layers,
        Some(&ruleset),
        &cut(change, "footpath", "avenue"),
    )
    .unwrap();
    let edits = cut(change, "skyway", "lane");
    let refusal = edit_streets(&mut layers, Some(&ruleset), &edits).unwrap_err();
    assert_eq!(errors(&refusal), [(UNKNOWN_RULESET_KEY, vec!["cut"])]);
    assert!(refusal.to_string().contains("`skyway`"), "{refusal}");
}

#[test]
fn the_error_that_a_refusal_gives_is_the_new_one() {
    let fault = |message: &str| {
        let features = vec![Id::new("house").unwrap()];
        Finding::new(Severity::Error, DANGLING_REFERENCE, features, message)
    };
    let (old, new) = (fault("the old one"), fault("the new one"));
    assert_eq!(
        added_errors(std::slice::from_ref(&old), vec![new.clone(), old.clone()]),
        [new]
    );
}

#[test]
fn lengthening_a_street_does_not_add_the_error_that_its_length_hid() {
    // The high street is made narrow, and too short for the second parcel's frontage.
    let narrow = json!({ "edit": "change-street-segment", "id": "high-street-1",
        "status": "canon", "record": { "from": "high-street-s", "to": "market-cross",
        "kind": "road", "rank": "main", "width": 10 } });
    let start = |y: i32| {
        json!({ "edit": "change-street-node", "id": "high-street-s", "status": "canon",
                "record": { "at": [1000, y] } })
    };
    let codes = |layers: &Layers| -> Vec<(&str, String)> {
        whole(layers, None)
            .iter()
            .map(|f| (f.code, f.features[0].to_string()))
            .collect()
    };
    let broken = edits(json!([narrow, start(700)]));
    let mut layers = edited(&city(), &broken).unwrap_or_else(|refusal| panic!("{refusal}"));
    assert!(codes(&layers).contains(&(SPAN_BEYOND_END, "market-1-g2-0".to_owned())));

    accept(&mut layers, json!([start(500)]));
    assert!(codes(&layers).contains(&(FRONTAGE_OFF_PARCEL_EDGE, "market-1-g2-0".to_owned())));
    // In a city where the frontages lie along their parcels, the same width is an error.
    let refusal = refuse(&mut city(), json!([narrow]));
    assert!(
        errors(&refusal)
            .iter()
            .all(|&(code, _)| code == FRONTAGE_OFF_PARCEL_EDGE)
    );
}

#[test]
fn a_street_removed_and_added_again_is_not_the_street_that_others_name() {
    let mut layers = city();
    let mut again = south_street("market-cross");
    again["edit"] = json!("add-street-segment");
    let refusal = refuse(
        &mut layers,
        json!([{ "edit": "remove-street-segment", "id": "high-street-1" }, again]),
    );
    assert_eq!(
        errors(&refusal),
        [
            (DANGLING_REFERENCE, vec!["guildhall"]),
            (DANGLING_REFERENCE, vec!["market-1-g2-0"]),
            (DANGLING_REFERENCE, vec!["guildhall-hall"]),
            (DANGLING_REFERENCE, vec!["high-street"]),
        ]
    );
    // Nothing names this one.
    let cut = json!({ "edit": "add-street-segment", "id": "cut", "status": "canon",
        "record": { "from": "back-lane-w", "to": "high-street-n", "kind": "road", "width": 30 } });
    accept(&mut layers, json!([cut]));
    accept(
        &mut layers,
        json!([{ "edit": "remove-street-segment", "id": "cut" }, cut]),
    );
}

/// A town with a gateway in the west, one in the east, and one at a gate in the north, a square
/// between them, and no streets.
fn town_without_streets() -> Layers {
    let files = [
        (
            "authored/fortifications.jsonl",
            concat!(
                "{\"id\":\"north-gate\",\"status\":\"canon\",\"kind\":\"gate\",\"on\":{\"along\":\"wall\",\"side\":\"centre\",\"offset\":1000}}\n",
                "{\"id\":\"wall\",\"status\":\"canon\",\"kind\":\"wall\",\"line\":[[0,1000],[2000,1000]],\"width\":25}\n",
            ),
        ),
        (
            "authored/street-nodes.jsonl",
            concat!(
                "{\"id\":\"east\",\"status\":\"canon\",\"at\":[2000,0]}\n",
                "{\"id\":\"north\",\"status\":\"canon\",\"gate\":\"north-gate\",\"at\":[1000,1000]}\n",
                "{\"id\":\"square\",\"status\":\"canon\",\"at\":[1000,0]}\n",
                "{\"id\":\"west\",\"status\":\"canon\",\"at\":[0,0]}\n",
            ),
        ),
        (
            "authored/gateways.jsonl",
            concat!(
                "{\"id\":\"east-road\",\"status\":\"canon\",\"node\":\"east\",\"kind\":\"road-gate\"}\n",
                "{\"id\":\"north-road\",\"status\":\"canon\",\"node\":\"north\",\"kind\":\"road-gate\"}\n",
                "{\"id\":\"west-road\",\"status\":\"canon\",\"node\":\"west\",\"kind\":\"road-gate\"}\n",
            ),
        ),
    ]
    .map(|(file, text)| (file.to_owned(), text.as_bytes().to_vec()));
    let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
    Layers::load(&mut document).unwrap()
}

/// An edit that adds a street from one node to another.
fn street(id: &str, from: &str, to: &str) -> serde_json::Value {
    feature(
        "add-street-segment",
        id,
        json!({ "from": from, "to": to, "kind": "road", "width": 30 }),
    )
}

#[test]
fn the_streets_of_a_town_can_be_drawn_one_at_a_time() {
    let mut layers = town_without_streets();
    assert_eq!(whole(&layers, None), []);
    accept(
        &mut layers,
        json!([street("west-street", "west", "square")]),
    );
    assert_eq!(whole(&layers, None).len(), 2);

    // A stub from the gate, which no other street reaches yet.
    let end = feature("add-street-node", "stub-end", json!({ "at": [1000, 500] }));
    accept(
        &mut layers,
        json!([end, street("stub", "north", "stub-end")]),
    );
    let codes: Vec<&str> = whole(&layers, None).iter().map(|f| f.code).collect();
    assert_eq!(codes, [NODE_WITHOUT_STREET, STREET_GRAPH_DISCONNECTED]);

    accept(
        &mut layers,
        json!([street("north-street", "stub-end", "square")]),
    );
    accept(
        &mut layers,
        json!([street("east-street", "east", "square")]),
    );
    assert_eq!(whole(&layers, None), []);
}

#[test]
fn a_gate_can_be_dropped_from_a_node_that_no_street_reaches() {
    let mut layers = town_without_streets();
    accept(&mut layers, json!([street("long-street", "west", "east")]));
    let ungated = feature("change-street-node", "north", json!({ "at": [1000, 1000] }));
    accept(&mut layers, json!([ungated]));
    let found = whole(&layers, None);
    let features: Vec<&str> = found[0].features.iter().map(Id::as_str).collect();
    assert_eq!((found.len(), features), (1, vec!["north", "north-road"]));
}

#[test]
fn a_cut_that_parts_the_streets_is_refused_for_the_nodes_it_cuts_off() {
    let mut layers = town_without_streets();
    accept(
        &mut layers,
        json!([
            street("west-street", "west", "square"),
            street("east-street", "east", "square"),
        ]),
    );
    // The north gate is without a street before the cut, so it is not an error of the cut.
    let cut = json!([{ "edit": "remove-street-segment", "id": "east-street" }]);
    assert_eq!(
        errors(&refuse(&mut layers, cut)),
        [(NODE_WITHOUT_STREET, vec!["east", "east-road"])]
    );
    let end = feature("add-street-node", "end", json!({ "at": [1500, 0] }));
    let short = json!({ "edit": "change-street-segment", "id": "east-street", "status": "canon",
        "record": { "from": "east", "to": "end", "kind": "road", "width": 30 } });
    assert_eq!(
        errors(&refuse(&mut layers, json!([end, short])))[0].0,
        STREET_GRAPH_DISCONNECTED
    );
}

/// The number of parts of the street graph that must be joined.
fn parts(layers: &Layers) -> i64 {
    validate(layers, None)
        .iter()
        .find(|f| f.code == STREET_GRAPH_DISCONNECTED)
        .map_or(1, |f| f.numbers["parts"])
}

/// The high street from its south end to `to`, in the words of an edit.
fn south_street(to: &str) -> serde_json::Value {
    json!({ "edit": "change-street-segment", "id": "high-street-1", "status": "canon",
            "record": { "from": "high-street-s", "to": to, "kind": "road", "rank": "main",
                        "width": 80 } })
}

/// The back lane from its west end to `to`, in the words of an edit.
fn back_lane(to: &str) -> serde_json::Value {
    json!({ "edit": "change-street-segment", "id": "back-lane", "status": "canon",
            "record": { "from": "back-lane-w", "to": to, "kind": "road", "rank": "street",
                        "width": 40, "via": [[700, 1150]] } })
}

#[test]
fn a_city_with_errors_can_be_edited_if_no_error_is_added() {
    // The high street and the back lane stop short of the market cross.
    let ends = json!([
        { "edit": "add-street-node", "id": "south-end", "status": "canon",
          "record": { "at": [1000, 1090] } },
        { "edit": "add-street-node", "id": "lane-end", "status": "canon",
          "record": { "at": [990, 1100] } },
        south_street("south-end"),
        back_lane("lane-end"),
    ]);
    let mut layers = edited(&city(), &edits(ends)).unwrap_or_else(|refusal| panic!("{refusal}"));
    assert_eq!(parts(&layers), 3);

    // An edit elsewhere, and one that joins two of the three parts.
    accept(
        &mut layers,
        json!([{ "edit": "add-street-node", "id": "spur", "status": "canon",
                 "record": { "at": [1700, 1100] } }]),
    );
    accept(&mut layers, json!([south_street("market-cross")]));
    assert_eq!(parts(&layers), 2);
    // An edit that parts them again.
    let refusal = refuse(&mut layers, json!([south_street("south-end")]));
    assert_eq!(errors(&refusal).len(), 1);
    assert_eq!(errors(&refusal)[0].0, STREET_GRAPH_DISCONNECTED);
    accept(&mut layers, json!([back_lane("market-cross")]));
    assert_eq!(validate(&layers, None), []);
}

#[test]
fn an_edit_is_an_object_of_the_keys_of_its_feature() {
    let list = json!([
        { "edit": "change-street-node", "id": "high-street-n", "status": "canon",
          "record": { "gate": "north-gate", "at": [1000, 1800] } },
        { "edit": "add-street-segment", "id": "mill-lane", "status": "generated",
          "external": "plans/mill.pdf",
          "record": { "from": "a", "to": "b", "kind": "road", "works": ["paving"],
                      "rank": "lane", "width": 30, "via": [[1, 2]] } },
        { "edit": "remove-street-node", "id": "high-street-n" },
    ]);
    assert_eq!(serde_json::to_value(edits(list.clone())).unwrap(), list);

    for wrong in [
        json!({ "edit": "remove-street-node", "id": "a", "status": "canon" }),
        json!({ "edit": "add-street-node", "id": "a", "status": "canon", "at": [0, 0] }),
        json!({ "edit": "add-street-node", "id": "a", "status": "canon",
                "record": { "at": [0, 0], "width": 30 } }),
        json!({ "edit": "add-street-node", "id": "a", "status": "draft",
                "record": { "at": [0, 0] } }),
        json!({ "edit": "add-street-node", "id": "A", "status": "canon",
                "record": { "at": [0, 0] } }),
        json!({ "edit": "add-street-node", "id": "a", "status": "canon", "external": null,
                "record": { "at": [0, 0] } }),
        json!({ "edit": "add-gateway", "id": "a" }),
    ] {
        assert!(
            serde_json::from_value::<StreetEdit>(wrong.clone()).is_err(),
            "{wrong}"
        );
    }
}

const NODES: [&str; 6] = [
    "back-lane-w",
    "high-street-n",
    "high-street-s",
    "market-cross",
    "spur",
    "guildhall",
];
const SEGMENTS: [&str; 5] = [
    "back-lane",
    "high-street-1",
    "high-street-2",
    "spur-lane",
    "market-yard",
];

fn any_node() -> impl Strategy<Value = Feature<StreetNodeRecord>> {
    let points = [
        [400, 1100],
        [1000, 500],
        [1000, 1100],
        [1005, 1100],
        [1000, 1800],
        [1700, 1100],
    ];
    let gate = prop_oneof![
        3 => Just(None),
        1 => Just(Some("north-gate")),
        1 => Just(Some("round-tower")),
    ];
    (
        prop::sample::select(NODES.to_vec()),
        prop::sample::select(points.to_vec()),
        gate,
    )
        .prop_map(|(id, [x, y], gate)| Feature {
            id: Id::new(id).unwrap(),
            status: Status::Canon,
            external: None,
            record: StreetNodeRecord {
                gate: gate.map(|gate| Id::new(gate).unwrap()),
                at: Point::new(x, y),
            },
        })
}

fn any_segment() -> impl Strategy<Value = Feature<StreetSegmentRecord>> {
    let node = || prop::sample::select(NODES.to_vec()).prop_map(|id| Id::new(id).unwrap());
    let key =
        |keys: Vec<&'static str>| prop::sample::select(keys).prop_map(|key| Id::new(key).unwrap());
    (
        prop::sample::select(SEGMENTS.to_vec()),
        node(),
        node(),
        any::<bool>(),
        key(vec!["road", "road", "skyway"]),
        prop::option::of(key(vec!["main", "main", "avenue"])),
        prop::collection::vec(key(vec!["paving", "bridge", "causeway", "moat-walk"]), 0..3),
    )
        .prop_map(|(id, from, to, bent, kind, rank, works)| Feature {
            id: Id::new(id).unwrap(),
            status: Status::Canon,
            external: None,
            record: StreetSegmentRecord {
                from,
                to,
                kind,
                works,
                rank,
                width: 40,
                via: if bent {
                    vec![Point::new(700, 1150)]
                } else {
                    Vec::new()
                },
            },
        })
}

fn any_edit() -> impl Strategy<Value = StreetEdit> {
    prop_oneof![
        any_node().prop_map(StreetEdit::AddStreetNode),
        any_node().prop_map(StreetEdit::ChangeStreetNode),
        any_node().prop_map(|node| StreetEdit::RemoveStreetNode { id: node.id }),
        any_segment().prop_map(StreetEdit::AddStreetSegment),
        any_segment().prop_map(StreetEdit::ChangeStreetSegment),
        any_segment().prop_map(|segment| StreetEdit::RemoveStreetSegment { id: segment.id }),
    ]
}

/// The parts of the street graph with a node that must be reached, counted by spreading each
/// node's label along the segments, and the nodes of gates and gateways that no street reaches.
fn count_parts(layers: &Layers) -> (usize, BTreeSet<Id>) {
    let physical = &layers.physical;
    let segments: Vec<_> = physical
        .streets
        .segments
        .iter()
        .map(|segment| (segment, physical.streets.segments.get(segment).unwrap().1))
        .collect();
    let mut labels: BTreeMap<_, _> = physical.streets.nodes.iter().map(|n| (n, n)).collect();
    for _ in 0..labels.len() {
        for (_, row) in &segments {
            if let (Some(&from), Some(&to)) = (labels.get(&row.from), labels.get(&row.to)) {
                labels.insert(row.from, from.min(to));
                labels.insert(row.to, from.min(to));
            }
        }
    }
    let gates = physical.streets.nodes.iter().filter(|&node| {
        let (_, (_, gate)) = physical.streets.nodes.get(node).unwrap();
        gate.is_some()
    });
    let gateways = &layers.region.gateways;
    let ways: BTreeSet<_> = gates
        .chain(gateways.iter().map(|g| gateways.get(g).unwrap().1.node))
        .collect();
    let mut served = BTreeSet::new();
    let parcels = &physical.cadastre.parcels;
    for parcel in parcels.iter() {
        let (_, row) = parcels.get(parcel).unwrap();
        served.extend(row.frontage.iter().map(|span| span.along));
    }
    for structure in physical.structures.iter() {
        let (_, row) = physical.structures.get(structure).unwrap();
        served.extend(row.entrances.iter().map(|entrance| entrance.along));
    }
    let mut needed = ways.clone();
    for (segment, row) in &segments {
        if served.contains(segment)
            && labels.contains_key(&row.from)
            && labels.contains_key(&row.to)
        {
            needed.extend([row.from, row.to]);
        }
    }
    let parts: BTreeSet<_> = needed.iter().filter_map(|node| labels.get(node)).collect();
    let unreached = ways
        .iter()
        .filter(|&&way| {
            segments
                .iter()
                .all(|(_, row)| row.from != way && row.to != way)
        })
        .filter_map(|&way| physical.streets.nodes.id(way).cloned())
        .collect();
    (parts.len(), unreached)
}

/// The errors that `after` has and `before` does not, from validating each as a whole.
fn expected(before: &Layers, after: &Layers, ruleset: &Ruleset) -> Vec<Finding> {
    let [(mut graph, now), (_, was)] = [after, before].map(|layers| {
        let found = whole(layers, Some(ruleset));
        found.into_iter().partition::<Vec<_>, _>(is_of_graph)
    });
    let ((parts, _), (parts_before, unreached)) = (count_parts(after), count_parts(before));
    graph.retain(|finding| {
        let old = finding.code == NODE_WITHOUT_STREET && unreached.contains(&finding.features[0]);
        parts > parts_before && !old
    });
    let mut errors = added_errors(&was, now);
    errors.extend(graph);
    errors
}

/// The fixture city with a flood tract that the back lane floods, and a name of a street node.
fn city_with_every_reference() -> Layers {
    let mut layers = city();
    let streets = &layers.physical.streets;
    let lane = streets.segments.handle("back-lane").unwrap();
    let cross = streets.nodes.handle("market-cross").unwrap();
    let tracts = &mut layers.region.tracts;
    let tract = tracts.handle("eastfield-bottom").unwrap();
    let (frame, mut row) = tracts.get(tract).unwrap();
    row.flooded_by.push(TractWork::StreetSegment(lane));
    tracts.set(tract, (frame.clone(), row));
    let name = NameRow {
        name: "Market Cross".to_owned(),
        of: vec![Named::StreetNode(cross)],
    };
    let id = Id::new("cross-name").unwrap();
    layers.gazetteer.insert(id, (frame, name)).unwrap();
    layers
}

/// The fixture ruleset, in which a bridge has the effects of a causeway, one of which is to flood.
fn ruleset_of_flooding_streets() -> Ruleset {
    let mut ruleset = ruleset();
    let works = &mut ruleset.mechanisms.settlements.works;
    let effects = works.get("causeway").unwrap().effects.clone();
    let mut items: Vec<_> = works.iter().cloned().collect();
    let bridge = items.iter_mut().find(|work| work.id.as_str() == "bridge");
    bridge.unwrap().effects = effects;
    *works = Declarations::new(items).unwrap();
    ruleset
}

#[test]
fn a_street_that_loses_the_work_that_floods_a_tract_is_refused() {
    let ruleset = ruleset_of_flooding_streets();
    let mut layers = city_with_every_reference();
    let lane = |works: serde_json::Value| {
        let mut lane = back_lane("market-cross");
        lane["record"]["works"] = works;
        edits(json!([lane]))
    };
    edit_streets(&mut layers, Some(&ruleset), &lane(json!(["bridge"]))).unwrap();
    let refusal = edit_streets(&mut layers, Some(&ruleset), &lane(json!([]))).unwrap_err();
    assert_eq!(
        errors(&refusal),
        [(
            TRACT_WORK_WITHOUT_FLOODING,
            vec!["eastfield-bottom", "back-lane"]
        )]
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// The errors found by checking what a list can affect are those that validating the whole
    /// city before and after it gives, whatever errors the city has.
    #[test]
    fn a_list_adds_the_errors_that_validating_the_whole_city_finds(
        lists in prop::collection::vec(prop::collection::vec(any_edit(), 1..=4), 1..12),
    ) {
        let ruleset = ruleset_of_flooding_streets();
        let mut layers = city_with_every_reference();
        for list in lists {
            // The edits of the list that can be made.
            let mut edits = Vec::new();
            let mut after = layers.clone();
            for edit in list {
                if let Ok(next) = edited(&after, std::slice::from_ref(&edit)) {
                    after = next;
                    edits.push(edit);
                }
            }
            let ids: BTreeSet<Id> = edits.iter().map(|edit| edit.id().clone()).collect();
            prop_assert_eq!(
                street_edit_errors(&layers, &after, Some(&ruleset), &ids),
                expected(&layers, &after, &ruleset)
            );
            layers = after;
        }
    }
}
