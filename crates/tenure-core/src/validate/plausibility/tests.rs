//! Tests of tier 3, plausibility.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use serde_json::{Value, json};

use super::priors::{Fit, Site};
use super::*;
use crate::document::{Frame, ParsedDocument, Status};
use crate::geom::Point;
use crate::layers::actors::{ActorRow, HouseholdRow};
use crate::layers::dwellings::DwellingRow;
use crate::layers::fortifications::FortificationShape;
use crate::layers::holdings::{Holder, HoldingObject, OpenHolder, Party};
use crate::layers::position::Side;
use crate::layers::region::{RuralPeople, RuralStanding};
use crate::layers::{LAYERS, Layers};
use crate::ruleset::Ruleset;
use crate::ruleset::generation::Location;
use crate::validate::tests::{Sequence, edit, fixture_ruleset, id, revalidate_with, summary};
use crate::validate::{Change, Check, Validation, validate};

const CHECKS: &[Check] = &[check];

/// A town plausible by the fixture ruleset, along a main street that runs north from the origin
/// to a gate in its wall. Each of `pairs` pairs of city blocks, one either side of the street, is
/// divided into twelve plots of 8 m by 40 m, `plot-000` to `plot-005` east of the street and
/// `plot-006` to `plot-011` west of it in the first pair, from south to north. A building stands
/// on each, a row house where the number is even, with a dwelling and a holding of each. The
/// materials, dwelling shares, tenures and classes are in shares the ruleset's priors admit.
fn town(pairs: usize) -> Layers {
    let north = 100 + 520 * pairs;
    let mut files: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    let mut add = |file: &'static str, record: Value| files.entry(file).or_default().push(record);
    add(
        "authored/fortifications.jsonl",
        json!({"id": "gate", "status": "canon", "kind": "gate",
            "on": {"along": "wall", "side": "centre", "offset": 1000}}),
    );
    add(
        "authored/fortifications.jsonl",
        json!({"id": "wall", "status": "canon", "kind": "wall",
            "line": [[-1000, north], [1000, north]], "width": 20}),
    );
    add(
        "authored/street-nodes.jsonl",
        json!({"id": "north", "status": "canon", "gate": "gate", "at": [0, north]}),
    );
    add(
        "authored/street-nodes.jsonl",
        json!({"id": "south", "status": "canon", "at": [0, 0]}),
    );
    add(
        "authored/street-segments.jsonl",
        json!({"id": "high", "status": "canon", "from": "south", "to": "north",
            "kind": "road", "rank": "main", "width": 60}),
    );
    add(
        "authored/rural-units.jsonl",
        json!({"id": "vale", "status": "canon", "households": 40,
            "land": [{"kind": "arable", "area": 1_200_000}]}),
    );
    // The box from `near` to `far` decimetres from the centreline, on one side of it.
    let ring = |east: bool, near: i32, far: i32, south: usize, north: usize| {
        let (west, east) = if east { (near, far) } else { (-far, -near) };
        json!([[west, south], [east, south], [east, north], [west, north]])
    };
    for block in 0..2 * pairs {
        let east = block % 2 == 0;
        let south = 100 + 520 * (block / 2);
        add(
            "authored/city-blocks.jsonl",
            json!({"id": format!("block-{block:02}"), "status": "canon",
                "ring": ring(east, 30, 430, south, south + 480)}),
        );
        for i in 0..6 {
            let k = 6 * block + i;
            let (from, to) = (south + 80 * i, south + 80 * (i + 1));
            let side = if east { "right" } else { "left" };
            add(
                "authored/parcels.jsonl",
                json!({"id": format!("plot-{k:03}"), "status": "canon",
                    "city_block": format!("block-{block:02}"),
                    "frontage": [{"along": "high", "side": side, "from": from, "to": to}],
                    "ring": ring(east, 30, 430, from, to)}),
            );
            let row_house = k % 2 == 0;
            let j = k / 2;
            add(
                "authored/structures.jsonl",
                json!({"id": format!("house-{k:03}"), "status": "canon",
                    "parcel": format!("plot-{k:03}"),
                    "kind": if row_house { "row-house" } else { "house" },
                    "roof": if j % 2 == 0 { "thatch" } else { "tile" },
                    "wall": if j % 3 == 0 { "wattle-and-daub" } else { "timber" },
                    "height": 600,
                    "entrances": [{"along": "high", "side": side, "offset": from + 40}],
                    "footprint": ring(east, 32, 130, from + 2, to - 2)}),
            );
            add(
                "authored/dwellings.jsonl",
                json!({"id": format!("home-{k:03}"), "status": "canon",
                    "structure": format!("house-{k:03}"),
                    "share": if j % 5 < 3 { "floor" } else { "room" }, "floor_area": 40}),
            );
            add(
                "authored/holdings.jsonl",
                json!({"id": format!("home-holding-{k:03}"), "status": "canon",
                    "dwelling": format!("home-{k:03}"),
                    "tenure": if k % 5 == 0 { "lodging" } else { "at-will" },
                    "owner_kind": "owner-occupied",
                    "class": if k % 3 == 0 { "artisan" } else { "labourer" }}),
            );
            add(
                "authored/holdings.jsonl",
                json!({"id": format!("plot-holding-{k:03}"), "status": "canon",
                    "parcel": format!("plot-{k:03}"),
                    "tenure": if row_house { "burgage" } else { "freehold" },
                    "owner_kind": "private-landlord"}),
            );
        }
    }
    // A layer file lists its features in identifier order.
    let files = files.into_iter().map(|(file, mut records)| {
        records.sort_by_key(|record| record["id"].as_str().unwrap().to_owned());
        let lines: Vec<_> = records.iter().map(|record| format!("{record}\n")).collect();
        (file.to_owned(), lines.concat().into_bytes())
    });
    let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
    Layers::load(&mut document).unwrap()
}

/// The number of pairs of city blocks that gives every share enough features to be measured.
const LARGE: usize = 9;

/// The findings of plausibility alone, with the fixture ruleset.
fn found(layers: &Layers) -> Vec<Finding> {
    found_with(layers, &fixture_ruleset())
}

/// The findings of plausibility alone, with `ruleset`.
fn found_with(layers: &Layers, ruleset: &Ruleset) -> Vec<Finding> {
    Validation::with_checks(layers, Some(ruleset), CHECKS).findings()
}

/// The single finding of plausibility, with the fixture ruleset.
fn only(layers: &Layers) -> Finding {
    let found = found(layers);
    assert_eq!(found.len(), 1, "{found:#?}");
    found.into_iter().next().unwrap()
}

/// The fixture ruleset with its rows of priors changed by `f`, as JSON.
fn with_priors(f: impl FnOnce(&mut Vec<Value>)) -> Ruleset {
    let mut ruleset = fixture_ruleset();
    let priors = &mut ruleset.mechanisms.generation.priors;
    let mut rows = priors
        .iter()
        .map(|row| serde_json::to_value(row).unwrap())
        .collect();
    f(&mut rows);
    *priors = serde_json::from_value(Value::Array(rows)).unwrap();
    ruleset
}

fn ring(points: &[(i32, i32)]) -> Vec<Point> {
    points.iter().map(|&(x, y)| Point::new(x, y)).collect()
}

fn numbers<const N: usize>(numbers: [(&'static str, i64); N]) -> BTreeMap<&'static str, i64> {
    BTreeMap::from(numbers)
}

fn set_width(layers: &mut Layers, width: u32) {
    edit(&mut layers.physical.streets.segments, "high", |_, row| {
        row.width = width;
    });
}

fn set_plot(layers: &mut Layers, points: &[(i32, i32)]) {
    edit(
        &mut layers.physical.cadastre.parcels,
        "plot-000",
        |_, row| {
            row.ring = ring(points);
        },
    );
}

fn set_span(layers: &mut Layers, plot: &str, from: u32, to: u32) {
    edit(&mut layers.physical.cadastre.parcels, plot, |_, row| {
        row.frontage[0].from = from;
        row.frontage[0].to = to;
    });
}

fn move_gate(layers: &mut Layers, offset: u32) {
    edit(&mut layers.physical.fortifications, "gate", |_, row| {
        if let FortificationShape::On(on) = &mut row.shape {
            on.offset = offset;
        }
    });
}

fn canon() -> Frame {
    Frame {
        status: Status::Canon,
        external: None,
    }
}

/// Gives `house-000` another dwelling.
fn add_dwelling(layers: &mut Layers, text: &str) {
    let structure = layers.physical.structures.handle("house-000").unwrap();
    let row = DwellingRow {
        structure,
        share: id("room"),
        floor_area: 10,
    };
    layers.dwellings.insert(id(text), (canon(), row)).unwrap();
}

#[test]
fn a_plausible_town_has_no_findings_of_any_tier() {
    let ruleset = fixture_ruleset();
    for pairs in [1, LARGE] {
        let layers = town(pairs);
        assert_eq!(validate(&layers, None), Vec::new());
        assert_eq!(validate(&layers, Some(&ruleset)), Vec::new());
    }
}

#[test]
fn a_ruleset_without_priors_gives_no_findings_of_them() {
    let mut layers = town(LARGE);
    set_width(&mut layers, 20);
    set_span(&mut layers, "plot-000", 100, 110);
    assert!(!found(&layers).is_empty());
    assert_eq!(found_with(&layers, &with_priors(Vec::clear)), Vec::new());
}

#[test]
fn a_gates_node_stands_at_the_gate() {
    let mut layers = town(1);
    // Half the wall's width and 1 m.
    move_gate(&mut layers, 1020);
    assert_eq!(found(&layers), Vec::new());
    move_gate(&mut layers, 1021);
    let finding = only(&layers);
    assert_eq!(finding.severity, Severity::Warning);
    assert_eq!(finding.code, GATE_NODE_OFF_GATE);
    assert_eq!(finding.features, [id("north"), id("gate")]);
    assert_eq!(
        finding.numbers,
        numbers([("x", 21), ("y", 620), ("distance", 21)])
    );
}

#[test]
fn blocks_and_parcels_keep_out_of_the_carriageway() {
    let mut layers = town(1);
    // The blocks may reach 1 m into the street.
    set_width(&mut layers, 80);
    assert_eq!(found(&layers), Vec::new());
    set_width(&mut layers, 82);
    assert_eq!(
        summary(&found(&layers)),
        [
            (BLOCK_ON_STREET, vec!["block-00", "high"]),
            (BLOCK_ON_STREET, vec!["block-01", "high"]),
        ]
    );

    // A parcel is reported where its block is not.
    let mut layers = town(1);
    set_plot(&mut layers, &[(15, 100), (430, 100), (430, 180), (15, 180)]);
    assert_eq!(
        summary(&found(&layers)),
        [(PARCEL_ON_STREET, vec!["plot-000", "high"])]
    );
    assert_eq!(only(&layers).severity, Severity::Warning);
}

#[test]
fn a_street_that_ends_at_a_block_does_not_reach_into_it() {
    // The street's south node lies on the edge of a block across its end.
    let mut layers = town(1);
    edit(
        &mut layers.physical.cadastre.city_blocks,
        "block-00",
        |_, row| row.ring = ring(&[(-200, -300), (200, -300), (200, 0), (-200, 0)]),
    );
    let codes: BTreeSet<_> = found(&layers).iter().map(|f| f.code).collect();
    assert!(!codes.contains(BLOCK_ON_STREET), "{codes:?}");
}

#[test]
fn a_street_shorter_than_its_width_stays_within_its_ends() {
    // The street is 5 m long and 10 m wide, from (0, 0) to (0, 50).
    let mut layers = town(1);
    set_width(&mut layers, 100);
    edit(&mut layers.physical.streets.nodes, "north", |_, row| {
        *row = (Point::new(0, 50), None);
    });
    let mut reached = |points: &[(i32, i32)]| {
        let blocks = &mut layers.physical.cadastre.city_blocks;
        edit(blocks, "block-00", |_, row| row.ring = ring(points));
        found(&layers)
            .iter()
            .any(|f| f.code == BLOCK_ON_STREET && f.features[0] == id("block-00"))
    };
    // Blocks across either end, on the lines through the ends.
    assert!(!reached(&[(-200, -200), (200, -200), (200, 0), (-200, 0)]));
    assert!(!reached(&[(-200, 50), (200, 50), (200, 200), (-200, 200)]));
    // Blocks that cover the street, and that reach its middle from one side.
    assert!(reached(&[
        (-200, -200),
        (200, -200),
        (200, 200),
        (-200, 200)
    ]));
    assert!(reached(&[(10, -200), (200, -200), (200, 200), (10, 200)]));
}

#[test]
fn parcels_of_different_blocks_do_not_overlap() {
    let mut layers = town(1);
    set_plot(
        &mut layers,
        &[(-100, 100), (430, 100), (430, 180), (-100, 180)],
    );
    let found = found(&layers);
    assert_eq!(
        summary(&found),
        [
            (PARCEL_ON_STREET, vec!["plot-000", "high"]),
            (PARCELS_OVERLAP_ACROSS_BLOCKS, vec!["plot-000", "plot-006"]),
        ]
    );
    assert_eq!(found[1].severity, Severity::Error);
}

#[test]
fn a_frontage_follows_the_edge_of_its_parcel() {
    // A plot of 16 m whose middle stands well back from the street.
    let mut layers = town(1);
    let notched = [
        (30, 100),
        (430, 100),
        (430, 260),
        (30, 260),
        (30, 245),
        (200, 245),
        (200, 115),
        (30, 115),
    ];
    set_plot(&mut layers, &notched);
    set_span(&mut layers, "plot-000", 100, 260);
    let found = found(&layers);
    let finding = found.iter().find(|f| f.code == FRONTAGE_GAP).unwrap();
    assert_eq!(finding.features, [id("plot-000"), id("high")]);
    assert_eq!(finding.numbers, numbers([("index", 0), ("offset", 150)]));
}

#[test]
fn an_entrance_is_on_its_structures_side_and_near_it() {
    let mut layers = town(LARGE);
    let structures = &mut layers.physical.structures;
    edit(structures, "house-000", |_, row| {
        row.entrances[0].side = Side::Left;
    });
    let finding = only(&layers);
    assert_eq!(finding.code, ENTRANCE_ON_WRONG_SIDE);
    assert_eq!(finding.features, [id("house-000"), id("high")]);
    assert_eq!(finding.numbers, numbers([("index", 0)]));

    let structures = &mut layers.physical.structures;
    edit(structures, "house-000", |_, row| {
        row.entrances[0].side = Side::Centre;
        row.entrances[0].offset = 1200;
    });
    assert_eq!(found(&layers), Vec::new());
    let structures = &mut layers.physical.structures;
    edit(structures, "house-000", |_, row| {
        row.entrances[0].offset = 1240;
    });
    let finding = only(&layers);
    assert_eq!(finding.code, ENTRANCE_FAR_FROM_STRUCTURE);
    assert_eq!(finding.numbers, numbers([("index", 0), ("distance", 1062)]));
}

#[test]
fn buildings_do_not_overlap_but_may_stand_on_open_ground() {
    let mut layers = town(1);
    let structures = &mut layers.physical.structures;
    edit(structures, "house-000", |_, row| {
        row.footprint = ring(&[(32, 102), (130, 102), (130, 200), (32, 200)]);
    });
    let finding = only(&layers);
    assert_eq!(finding.code, STRUCTURES_OVERLAP);
    assert_eq!(finding.features, [id("house-000"), id("house-001")]);

    // Ground is known by its kind if there is a ruleset, and by its height.
    let structures = &mut layers.physical.structures;
    edit(structures, "house-001", |_, row| {
        row.kind = id("market-place");
    });
    assert_eq!(found(&layers), Vec::new());
    assert_eq!(validate_alone(&layers).len(), 1);
    let structures = &mut layers.physical.structures;
    edit(structures, "house-001", |_, row| row.height = 0);
    assert_eq!(validate_alone(&layers), Vec::new());
}

/// The findings of plausibility alone, without a ruleset.
fn validate_alone(layers: &Layers) -> Vec<Finding> {
    Validation::with_checks(layers, None, CHECKS).findings()
}

#[test]
fn a_street_is_as_wide_as_its_rank() {
    let mut layers = town(1);
    set_width(&mut layers, 50);
    let finding = only(&layers);
    assert_eq!(finding.severity, Severity::Warning);
    assert_eq!(finding.code, STREET_WIDTH_UNUSUAL);
    assert_eq!(finding.features, [id("high")]);
    assert_eq!(
        finding.numbers,
        numbers([("width", 50), ("least", 55), ("most", 90)])
    );
    assert!(
        finding
            .message
            .contains("5.5 m to 9 m is usual in a `town`")
    );

    for rank in [Some(id("street")), None] {
        edit(&mut layers.physical.streets.segments, "high", |_, row| {
            row.rank = rank;
        });
        assert_eq!(found(&layers), Vec::new());
    }
}

#[test]
fn a_block_of_plots_has_a_usual_area() {
    let mut layers = town(1);
    let blocks = &mut layers.physical.cadastre.city_blocks;
    edit(blocks, "block-00", |_, row| {
        row.ring = ring(&[(30, 100), (430, 100), (430, 400), (30, 400)]);
    });
    let finding = only(&layers);
    assert_eq!(finding.code, BLOCK_AREA_UNUSUAL);
    assert_eq!(
        finding.numbers,
        numbers([("area", 1200), ("least", 1800), ("most", 7500)])
    );

    // A block of one parcel is not a block of plots.
    let other = layers.physical.cadastre.city_blocks.handle("block-01");
    for i in 1..6 {
        let parcels = &mut layers.physical.cadastre.parcels;
        edit(parcels, &format!("plot-{i:03}"), |_, row| {
            row.city_block = other.unwrap();
        });
    }
    assert_eq!(found(&layers), Vec::new());
}

#[test]
fn an_ordinary_plot_has_a_usual_frontage() {
    let mut layers = town(1);
    for (from, to, frontage) in [(100, 140, 40), (100, 196, 96)] {
        set_span(&mut layers, "plot-000", from, to);
        let finding = only(&layers);
        assert_eq!(finding.code, PLOT_FRONTAGE_UNUSUAL);
        assert_eq!(finding.features, [id("plot-000")]);
        assert_eq!(
            finding.numbers,
            numbers([("frontage", frontage), ("least", 45), ("most", 95)])
        );
    }

    // A plot with two spans may be measured along either or both.
    set_span(&mut layers, "plot-000", 100, 140);
    edit(
        &mut layers.physical.cadastre.parcels,
        "plot-000",
        |_, row| {
            let mut second = row.frontage[0];
            (second.from, second.to) = (140, 200);
            row.frontage.push(second);
        },
    );
    assert_eq!(found(&layers), Vec::new());

    // The priors name no `house` among their buildings, so its plot is not an ordinary one.
    let mut layers = town(1);
    set_span(&mut layers, "plot-001", 180, 200);
    assert_eq!(found(&layers), Vec::new());
}

#[test]
fn an_ordinary_plot_has_a_usual_depth() {
    let mut layers = town(1);
    for (back, depth) in [(150, 120), (480, 450)] {
        set_plot(
            &mut layers,
            &[(30, 100), (back, 100), (back, 180), (30, 180)],
        );
        let finding = only(&layers);
        assert_eq!(finding.code, PLOT_DEPTH_UNUSUAL);
        assert_eq!(
            finding.numbers,
            numbers([("depth", depth), ("least", 160), ("most", 410)])
        );
    }
}

/// Runs a side street along the south edge of `plot-000`, which fronts it for 400 dm as well as
/// the main street for 80 dm.
fn corner_plot() -> Layers {
    let mut layers = town(1);
    let streets = &mut layers.physical.streets;
    let mut node = |name: &str, x: i32| {
        let row = (canon(), (Point::new(x, 70), None));
        streets.nodes.insert(id(name), row).unwrap()
    };
    let (from, to) = (node("corner", 0), node("side-end", 500));
    let main = streets.segments.handle("high").unwrap();
    let (_, mut row) = streets.segments.get(main).unwrap();
    (row.from, row.to, row.rank) = (from, to, None);
    let along = streets.segments.insert(id("side"), (canon(), row)).unwrap();
    edit(
        &mut layers.physical.cadastre.parcels,
        "plot-000",
        |_, row| {
            let mut span = row.frontage[0];
            (span.along, span.side, span.from, span.to) = (along, Side::Left, 30, 430);
            row.frontage.push(span);
        },
    );
    layers
}

#[test]
fn a_corner_plot_is_measured_from_either_street() {
    // It is 8 m wide on the main street, and 40 m deep from it.
    let mut layers = corner_plot();
    assert_eq!(found(&layers), Vec::new());

    // Each case gives the spans along the main and side streets, and the frontage reported.
    for ((main, side), frontage) in [
        ((100, 400), 100), // All above the range: the shortest span.
        ((20, 20), 40),    // All below it: the total.
        ((40, 400), 40),   // Either side of it: the nearest.
        ((20, 100), 100),
    ] {
        edit(
            &mut layers.physical.cadastre.parcels,
            "plot-000",
            |_, row| {
                row.frontage[0].to = 100 + main;
                row.frontage[1].to = 30 + side;
            },
        );
        let finding = only(&layers);
        assert_eq!(finding.code, PLOT_FRONTAGE_UNUSUAL);
        assert_eq!(finding.numbers["frontage"], frontage, "{main}, {side}");
    }

    // It is 45 m deep from the main street and 8 m from the side street, and the first is nearer
    // the range.
    let mut layers = corner_plot();
    set_plot(&mut layers, &[(30, 100), (480, 100), (480, 180), (30, 180)]);
    let finding = only(&layers);
    assert_eq!(finding.code, PLOT_DEPTH_UNUSUAL);
    assert_eq!(finding.numbers["depth"], 450);
}

#[test]
fn a_building_is_high_enough_for_its_storeys() {
    let ruleset = with_priors(|rows| {
        rows[0]["plan"]["buildings"][0]["storeys"] = json!({"least": 2, "most": 3});
    });
    let mut layers = town(1);
    for (height, low) in [(400, false), (399, true)] {
        let structures = &mut layers.physical.structures;
        edit(structures, "house-000", |_, row| row.height = height);
        // `house-001` is of a type the priors do not name.
        edit(structures, "house-001", |_, row| row.height = 100);
        let found = found_with(&layers, &ruleset);
        assert_eq!(found.len(), usize::from(low), "{found:#?}");
        if let Some(finding) = found.first() {
            assert_eq!(finding.code, BUILDING_LOW_FOR_STOREYS);
            assert_eq!(finding.features, [id("house-000")]);
            assert_eq!(
                finding.numbers,
                numbers([("storeys", 1), ("least", 2), ("most", 3)])
            );
        }
    }
}

#[test]
fn a_building_is_divided_among_a_usual_number_of_households() {
    let mut layers = town(1);
    add_dwelling(&mut layers, "loft");
    add_dwelling(&mut layers, "back-room");
    assert_eq!(found(&layers), Vec::new());
    add_dwelling(&mut layers, "cellar");
    let finding = only(&layers);
    assert_eq!(finding.code, BUILDING_DWELLINGS_UNUSUAL);
    assert_eq!(finding.features, [id("house-000")]);
    assert_eq!(
        finding.numbers,
        numbers([("dwellings", 4), ("least", 1), ("most", 3)])
    );
}

#[test]
fn a_dwelling_holds_the_people_of_a_usual_household() {
    let mut layers = town(1);
    let set = |layers: &mut Layers, share: &str, floor_area: u32| {
        edit(&mut layers.dwellings, "home-000", |_, row| {
            row.share = id(share);
            row.floor_area = floor_area;
        });
    };
    // A room has 3 m² for each person, and the smallest usual household is of three.
    set(&mut layers, "room", 9);
    assert_eq!(found(&layers), Vec::new());
    set(&mut layers, "room", 8);
    let finding = only(&layers);
    assert_eq!(finding.code, DWELLING_SMALL_FOR_HOUSEHOLD);
    assert_eq!(finding.features, [id("home-000")]);
    assert_eq!(
        finding.numbers,
        numbers([("people", 2), ("least", 3), ("most", 6)])
    );
    // A bed, which is let by the night, has no floor area for each person, so it holds any number.
    set(&mut layers, "bed", 1);
    assert_eq!(found(&layers), Vec::new());
}

#[test]
fn people_apart_from_a_rural_units_households_are_counted_in_households_of_the_usual_sizes() {
    let mut layers = town(1);
    let mut set = |households, slaves| {
        edit(&mut layers.region.rural_units, "vale", |_, row| {
            row.households = households;
            row.people = vec![RuralPeople {
                standing: RuralStanding::Bond(id("slavery")),
                number: NonZeroU32::new(slaves).unwrap(),
            }];
        });
        found(&layers)
    };
    // At three to six in a household, 120 people make 20 to 40 households.
    assert_eq!(set(10, 120), []);

    let few = set(10, 15);
    assert_eq!(
        summary(&few),
        [
            (VILLAGE_HOUSEHOLDS_UNUSUAL, vec!["vale"]),
            (LAND_PER_HOUSEHOLD_UNUSUAL, vec!["vale"]),
        ]
    );
    assert_eq!(few[0].numbers["households"], 15);
    assert!(
        few[0]
            .message
            .contains("has 15 households, with those its `people` would make, where")
    );
    // The 13 households they are at the fewest have the most land each.
    assert_eq!(few[1].numbers["area"], 80_000);

    // An estate with no households of its own is not a village, but its people work its land.
    let estate = set(0, 30);
    assert_eq!(
        summary(&estate),
        [(LAND_PER_HOUSEHOLD_UNUSUAL, vec!["vale"])]
    );
    assert_eq!(estate[0].numbers["area"], 120_000);
}

#[test]
fn a_rural_unit_has_the_households_and_land_of_villages() {
    let mut layers = town(1);
    let mut set = |households| {
        edit(&mut layers.region.rural_units, "vale", |_, row| {
            row.households = households;
        });
        found(&layers)
    };
    let few = set(10);
    assert_eq!(
        summary(&few),
        [
            (VILLAGE_HOUSEHOLDS_UNUSUAL, vec!["vale"]),
            (LAND_PER_HOUSEHOLD_UNUSUAL, vec!["vale"]),
        ]
    );
    assert_eq!(
        few[0].numbers,
        numbers([("households", 10), ("least", 18), ("most", 85)])
    );
    assert_eq!(
        few[1].numbers,
        numbers([
            ("index", 0),
            ("area", 120_000),
            ("least", 18_000),
            ("most", 65_000)
        ])
    );
    // A rural unit may be several villages, but each household has its land.
    assert_eq!(
        summary(&set(100)),
        [(LAND_PER_HOUSEHOLD_UNUSUAL, vec!["vale"])]
    );
    assert_eq!(set(0), Vec::new());
}

#[test]
fn a_measure_is_unusual_only_if_no_kind_of_settlement_admits_it() {
    let mut layers = town(1);
    set_width(&mut layers, 50);
    let city = |location: Value, least: u32, most: u32| {
        with_priors(|rows| {
            rows.push(json!({
                "settlement_kind": "city",
                "location": location,
                "plan": {"street_widths": [
                    {"id": "main", "range": {"least": least, "most": most}}
                ]},
            }));
        })
    };
    let count = |ruleset: &Ruleset| found_with(&layers, ruleset).len();
    // A row that applies admits the width, as does one that turns on the distance to a market.
    assert_eq!(count(&city(json!({}), 45, 50)), 0);
    let near_market = json!({"market_distance": {"least": 0, "most": 60}});
    assert_eq!(count(&city(near_market.clone(), 45, 50)), 0);
    // A row for another place does not.
    assert_eq!(count(&city(json!({"street_rank": "lane"}), 45, 50)), 1);
    assert_eq!(count(&city(json!({"frontage": false}), 45, 50)), 1);

    // The nearest range that applies is the one reported.
    let nearest = |ruleset: &Ruleset| found_with(&layers, ruleset)[0].numbers["most"];
    assert_eq!(nearest(&city(json!({}), 40, 48)), 48);
    assert_eq!(nearest(&city(near_market, 40, 48)), 90);
}

#[test]
fn a_row_of_priors_applies_where_the_document_says_its_location_is() {
    let layers = town(1);
    let subject = crate::validate::Subject::City;
    let validation = Validation::with_checks(&layers, None, CHECKS);
    let mut context = Context::new(
        &subject,
        &layers,
        None,
        &validation.neighbourhood,
        &validation.references,
    );
    let parcels = &layers.physical.cadastre.parcels;
    let (_, mut row) = parcels.get(parcels.handle("plot-000").unwrap()).unwrap();
    let on_main = Site::of_parcel(&mut context, &row);
    row.frontage.clear();
    let behind = Site::of_parcel(&mut context, &row);
    let unknown = Site::unknown();
    for (location, expected) in [
        (json!({}), [Fit::Here; 3]),
        (
            json!({"street_rank": "main"}),
            [Fit::Here, Fit::Elsewhere, Fit::Perhaps],
        ),
        (
            json!({"street_rank": "lane"}),
            [Fit::Elsewhere, Fit::Elsewhere, Fit::Perhaps],
        ),
        (
            json!({"frontage": false}),
            [Fit::Elsewhere, Fit::Here, Fit::Perhaps],
        ),
        (
            json!({"frontage": true, "quarter": "burgesses-quarter"}),
            [Fit::Perhaps, Fit::Elsewhere, Fit::Perhaps],
        ),
        (
            json!({"enclosure": {"work": "town-wall", "inside": true}}),
            [Fit::Perhaps; 3],
        ),
    ] {
        let place: Location = serde_json::from_value(location.clone()).unwrap();
        let fits = [&on_main, &behind, &unknown].map(|site| site.fit(Some(&place)));
        assert_eq!(fits, expected, "{location}");
    }
    assert_eq!(unknown.fit(None), Fit::Here);
}

#[test]
fn the_shares_of_the_city_are_usual() {
    // More than half of the row houses become houses, which leaves too few to measure their materials.
    let mut layers = town(LARGE);
    for i in 0..28 {
        let structures = &mut layers.physical.structures;
        edit(structures, &format!("house-{:03}", 2 * i), |_, row| {
            row.kind = id("house");
        });
    }
    let finding = only(&layers);
    assert_eq!(finding.severity, Severity::Warning);
    assert_eq!(finding.code, BUILDING_SHARE_UNUSUAL);
    assert!(finding.features.is_empty());
    assert_eq!(
        finding.numbers,
        numbers([
            ("share", 241),
            ("least", 350),
            ("most", 650),
            ("count", 26),
            ("of", 108)
        ])
    );

    // A building with no material given has its type's default, which is thatch.
    let mut layers = town(LARGE);
    for i in 0..108 {
        let structures = &mut layers.physical.structures;
        edit(structures, &format!("house-{i:03}"), |_, row| {
            row.roof = None;
        });
    }
    let shares = |layers: &Layers| -> Vec<_> {
        found(layers)
            .iter()
            .map(|f| (f.code, f.numbers["share"]))
            .collect()
    };
    assert_eq!(
        shares(&layers),
        [(MATERIAL_SHARE_UNUSUAL, 1000), (MATERIAL_SHARE_UNUSUAL, 0)]
    );

    let mut layers = town(LARGE);
    for i in 0..108 {
        edit(&mut layers.dwellings, &format!("home-{i:03}"), |_, row| {
            row.share = id("room");
        });
    }
    assert_eq!(shares(&layers), [(DWELLING_SHARE_UNUSUAL, 0)]);

    let mut layers = town(LARGE);
    set_classes(&mut layers, 108);
    assert_eq!(shares(&layers), [(CLASS_SHARE_UNUSUAL, 1000)]);

    let mut layers = town(LARGE);
    set_tenures(&mut layers, 108, "freehold");
    assert_eq!(shares(&layers), [(TENURE_SHARE_UNUSUAL, 0)]);

    // A dozen holdings are too few to measure.
    let mut layers = town(1);
    set_classes(&mut layers, 12);
    set_tenures(&mut layers, 12, "freehold");
    assert_eq!(found(&layers), Vec::new());
}

/// Gives the open holding of dwelling `i` a class.
fn set_class(layers: &mut Layers, i: usize, class: &str) {
    let holding = format!("home-holding-{i:03}");
    edit(&mut layers.holdings, &holding, |_, row| {
        if let Holder::Open(open) = &mut row.holder {
            open.class = Some(id(class));
        }
    });
}

/// Gives the open holdings of the first `n` dwellings one class.
fn set_classes(layers: &mut Layers, n: usize) {
    for i in 0..n {
        set_class(layers, i, "artisan");
    }
}

/// Puts the first `n` parcels under one tenure.
fn set_tenures(layers: &mut Layers, n: usize, tenure: &str) {
    for i in 0..n {
        let holding = format!("plot-holding-{i:03}");
        edit(&mut layers.holdings, &holding, |_, row| {
            assert!(matches!(row.object, HoldingObject::Parcel(_)));
            row.tenure = id(tenure);
        });
    }
}

/// The dwellings of artisans, all the dwellings and those whose class is not known, in a town
/// whose holdings `f` changes.
fn artisans(f: impl FnOnce(&mut Layers)) -> [i64; 3] {
    let ruleset = with_priors(|rows| {
        rows[0]["people"] = json!({
            "classes": [{"id": "artisan", "range": {"least": 1000, "most": 1000}}]
        });
    });
    let mut layers = town(LARGE);
    f(&mut layers);
    let found = found_with(&layers, &ruleset);
    let [finding] = &found[..] else {
        panic!("{found:#?}");
    };
    assert_eq!(finding.code, CLASS_SHARE_UNUSUAL);
    ["count", "of", "unknown"].map(|name| finding.numbers[name])
}

/// Has the household that holds the plot of each dwelling live in it, as an artisan's where
/// `artisan` of the dwelling's number says so and otherwise as a labourer's, with no holding of
/// the dwelling.
fn owner_occupy(layers: &mut Layers, artisan: impl Fn(usize) -> bool) {
    for i in 0..108 {
        let holding = format!("home-holding-{i:03}");
        layers.holdings.remove_id(holding.as_str()).unwrap();
        let class = if artisan(i) { "artisan" } else { "labourer" };
        set_owner(layers, i, "owner-occupied", class);
    }
}

/// Gives the open holding of plot `i` a kind of owner and a class.
fn set_owner(layers: &mut Layers, i: usize, owner_kind: &str, class: &str) {
    let holding = format!("plot-holding-{i:03}");
    edit(&mut layers.holdings, &holding, |_, row| {
        row.holder = Holder::Open(OpenHolder {
            owner_kind: id(owner_kind),
            class: Some(id(class)),
        });
    });
}

/// Adds a corporate actor.
fn add_commune(layers: &mut Layers) -> Party {
    let row = ActorRow {
        kind: id("commune"),
        overlord: None,
        outside: false,
        authorised: false,
        jurisdiction: Vec::new(),
    };
    let actors = &mut layers.actors.actors;
    Party::Actor(actors.insert(id("commune"), (canon(), row)).unwrap())
}

#[test]
fn a_town_of_owner_occupiers_is_measured_by_its_owners() {
    let mut layers = town(LARGE);
    owner_occupy(&mut layers, |i| i % 3 == 0);
    assert_eq!(found(&layers), Vec::new());

    let mut layers = town(LARGE);
    owner_occupy(&mut layers, |_| true);
    let finding = only(&layers);
    assert_eq!(finding.code, CLASS_SHARE_UNUSUAL);
    assert_eq!(
        (finding.numbers["count"], finding.numbers["of"]),
        (108, 108)
    );
}

#[test]
fn a_dwelling_that_is_let_counts_for_its_tenant_and_not_its_landlord() {
    // The tenants are artisans in every third dwelling.
    let let_out = |owner_kind: &'static str| {
        artisans(|layers| {
            for i in 0..108 {
                set_owner(layers, i, owner_kind, "artisan");
            }
        })
    };
    assert_eq!(let_out("private-landlord"), [36, 108, 0]);
    assert_eq!(let_out("owner-occupied"), [36, 108, 0]);

    // Without its tenant's holding, the document does not say who lives in a landlord's house.
    let counted = artisans(|layers| {
        for i in 0..30 {
            let holding = format!("home-holding-{i:03}");
            layers.holdings.remove_id(holding.as_str()).unwrap();
            set_owner(layers, i, "private-landlord", "artisan");
        }
    });
    assert_eq!(counted, [26, 108, 30]);

    // A dwelling held in a chain counts for the holder at its bottom, though the one above comes
    // first in identifier order.
    let counted = artisans(|layers| {
        let tenancy = layers.holdings.handle("home-holding-001").unwrap();
        let (_, mut owner) = layers.holdings.get(tenancy).unwrap();
        owner.holder = Holder::Open(OpenHolder {
            owner_kind: id("owner-occupied"),
            class: Some(id("artisan")),
        });
        let above = layers.holdings.insert(id("home-above"), (canon(), owner));
        let above = above.unwrap();
        edit(&mut layers.holdings, "home-holding-001", |_, row| {
            row.held_of = Some(above);
        });
    });
    assert_eq!(counted, [36, 108, 0]);

    // Where neither holding of a dwelling is held of the other, the household lives there and not
    // the actor, whose holding comes first.
    let counted = artisans(|layers| {
        let commune = add_commune(layers);
        let tenancy = layers.holdings.handle("home-holding-000").unwrap();
        let (_, mut row) = layers.holdings.get(tenancy).unwrap();
        row.holder = Holder::Party(commune);
        let holding = id("home-commune");
        layers.holdings.insert(holding, (canon(), row)).unwrap();
    });
    assert_eq!(counted, [36, 108, 0]);
}

#[test]
fn a_class_is_unusual_only_if_it_is_whoever_lives_where_the_document_does_not_say() {
    // Of 120 houses, 60 are their owners' and 60 are let to tenants the document does not give.
    // From 200 to 450 thousandths are usual, so at most 54 artisans, and 11 more by chance.
    let half_let = |artisans: usize, owners: usize| {
        let mut layers = town(10);
        for i in 0..120 {
            let holding = format!("home-holding-{i:03}");
            layers.holdings.remove_id(holding.as_str()).unwrap();
            let class = if i < artisans { "artisan" } else { "labourer" };
            let owner_kind = if i < owners {
                "owner-occupied"
            } else {
                "private-landlord"
            };
            set_owner(&mut layers, i, owner_kind, class);
        }
        found(&layers)
    };
    assert_eq!(half_let(60, 60), Vec::new());
    assert_eq!(half_let(65, 70), Vec::new());
    let too_many = half_let(66, 70);
    assert_eq!(too_many.len(), 1, "{too_many:#?}");
    assert_eq!(too_many[0].code, CLASS_SHARE_UNUSUAL);
    assert_eq!(too_many[0].numbers["unknown"], 50);

    // At least 24 are usual, or 15 by chance, which 15 tenants could be and 14 could not.
    assert_eq!(half_let(0, 105), Vec::new());
    let too_few = half_let(0, 106);
    assert_eq!(too_few.len(), 1, "{too_few:#?}");
    assert_eq!(too_few[0].numbers["unknown"], 14);
}

#[test]
fn a_household_is_counted_once_and_an_authored_one_by_its_own_class() {
    // The owner of a plot with two dwellings lives in one of them.
    let counted = artisans(|layers| {
        owner_occupy(layers, |i| i % 3 == 0);
        add_dwelling(layers, "home-000-attic");
    });
    assert_eq!(counted, [36, 109, 1]);

    // One artisan's household holds plots 0 to 2, a household of no class holds plot 3, and a
    // corporate actor plot 4.
    let counted = artisans(|layers| {
        owner_occupy(layers, |i| i % 3 == 0);
        let commune = add_commune(layers);
        let mut household = |name: &str, class: Option<&str>| {
            let row = HouseholdRow {
                kind: None,
                keeper: None,
                family_of: None,
                class: class.map(id),
                size: None,
            };
            let households = &mut layers.actors.households;
            Party::Household(households.insert(id(name), (canon(), row)).unwrap())
        };
        let weaver = household("weaver-household", Some("artisan"));
        let other = household("other-household", None);
        for (i, holder) in [weaver, weaver, weaver, other, commune]
            .into_iter()
            .enumerate()
        {
            let holding = format!("plot-holding-{i:03}");
            edit(&mut layers.holdings, &holding, |_, row| {
                row.holder = Holder::Party(holder);
            });
        }
    });
    // Of plots 0 to 4, two were artisans', and now one household of artisans is left. Who
    // lives on the other four is not known.
    assert_eq!(counted, [35, 108, 4]);
}

#[test]
fn a_share_may_differ_from_its_range_by_chance() {
    // A quarter of the classes are artisans. Two standard deviations of a quarter of 100 are
    // 8.66, so from 16 to 34 may be.
    let ruleset = with_priors(|rows| {
        rows[0]["people"]["classes"] =
            json!([{"id": "artisan", "range": {"least": 250, "most": 250}}]);
    });
    let mut layers = town(LARGE);
    for i in 100..108 {
        let holding = format!("home-holding-{i:03}");
        layers.holdings.remove_id(holding.as_str()).unwrap();
        let dwelling = format!("home-{i:03}");
        layers.dwellings.remove_id(dwelling.as_str()).unwrap();
    }
    for (artisans, unusual) in [
        (15, true),
        (16, false),
        (26, false),
        (34, false),
        (35, true),
    ] {
        for i in 0..100 {
            let class = if i < artisans { "artisan" } else { "labourer" };
            set_class(&mut layers, i, class);
        }
        let found = found_with(&layers, &ruleset);
        assert_eq!(found.len(), usize::from(unusual), "{artisans}: {found:#?}");
        if let Some(finding) = found.first() {
            assert_eq!(finding.code, CLASS_SHARE_UNUSUAL);
            let share = 10 * i64::try_from(artisans).unwrap();
            assert_eq!(finding.numbers["share"], share);
            assert_eq!(finding.numbers["least"], 250);
            assert_eq!(finding.numbers["most"], 250);
        }
    }
}

#[test]
fn the_city_is_measured_as_the_kind_of_settlement_it_comes_nearest_to() {
    let ruleset = with_priors(|rows| {
        rows.push(json!({
            "settlement_kind": "city",
            "people": {"tenures": [
                {"tenure": "burgage", "object": "parcel", "share": {"least": 900, "most": 1000}}
            ]},
        }));
    });
    // Half the parcels in burgage is usual in a town, and all of them in a city.
    let mut layers = town(LARGE);
    assert_eq!(found_with(&layers, &ruleset), Vec::new());
    set_tenures(&mut layers, 108, "burgage");
    assert_eq!(found_with(&layers, &ruleset), Vec::new());
    // None is usual in neither, and the first kind the ruleset gives is reported.
    set_tenures(&mut layers, 108, "freehold");
    let found = found_with(&layers, &ruleset);
    assert_eq!(summary(&found), [(TENURE_SHARE_UNUSUAL, vec![])]);
    assert!(found[0].message.contains("is usual in a `city`"));
}

#[test]
fn a_city_with_nothing_to_measure_reads_no_ruleset() {
    let mut layers = town(1);
    let reads = |layers: &Layers| Validation::with_checks(layers, None, CHECKS).reads_ruleset();
    assert!(reads(&layers));
    edit(&mut layers.region.rural_units, "vale", |_, row| {
        row.households = 0;
    });
    edit(&mut layers.physical.streets.segments, "high", |_, row| {
        row.rank = None;
    });
    for i in 0..12 {
        for prefix in ["plot-holding", "home-holding"] {
            let holding = format!("{prefix}-{i:03}");
            layers.holdings.remove_id(holding.as_str()).unwrap();
        }
        let home = format!("home-{i:03}");
        layers.dwellings.remove_id(home.as_str()).unwrap();
        let structures = &mut layers.physical.structures;
        structures
            .remove_id(format!("house-{i:03}").as_str())
            .unwrap();
        if i % 6 != 0 {
            let parcels = &mut layers.physical.cadastre.parcels;
            parcels.remove_id(format!("plot-{i:03}").as_str()).unwrap();
        }
    }
    assert!(!reads(&layers));
}

#[test]
fn incremental_validation_matches_a_full_validation_after_edits_that_change_plausibility() {
    let ruleset = fixture_ruleset();
    let mut layers = town(1);
    let mut validation = Validation::new(&layers, Some(&ruleset));
    assert!(validation.findings().is_empty());
    let mut sequence = Sequence(11);
    let mut seen = BTreeSet::new();
    let mut lodgers = 0;
    for _ in 0..400 {
        let mut pick = |values: &[u32]| values[sequence.below(values.len() as u64) as usize];
        let changed = match pick(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) {
            0 => {
                move_gate(&mut layers, pick(&[1000, 1040]));
                "gate".to_owned()
            }
            1 => {
                let y = i32::try_from(pick(&[600, 620])).unwrap();
                edit(&mut layers.physical.streets.nodes, "north", |_, row| {
                    row.0 = Point::new(0, y);
                });
                "north".to_owned()
            }
            2 => {
                set_width(&mut layers, pick(&[40, 60, 60, 100]));
                "high".to_owned()
            }
            3 => {
                let near = i32::try_from(pick(&[0, 30, 130])).unwrap() - 100;
                let far = i32::try_from(pick(&[150, 430])).unwrap();
                set_plot(
                    &mut layers,
                    &[(near, 100), (far, 100), (far, 180), (near, 180)],
                );
                "plot-000".to_owned()
            }
            4 => {
                set_span(&mut layers, "plot-000", 100, pick(&[120, 180, 210]));
                "plot-000".to_owned()
            }
            5 => {
                let north = i32::try_from(pick(&[178, 200])).unwrap();
                let kind = ["row-house", "house", "market-place"][pick(&[0, 1, 2]) as usize];
                let side = [Side::Left, Side::Right][pick(&[0, 1]) as usize];
                edit(&mut layers.physical.structures, "house-000", |_, row| {
                    row.kind = id(kind);
                    row.footprint = ring(&[(32, 102), (130, 102), (130, north), (32, north)]);
                    row.entrances[0].side = side;
                });
                "house-000".to_owned()
            }
            6 if lodgers < 4 => {
                lodgers += 1;
                let name = format!("lodger-{lodgers}");
                add_dwelling(&mut layers, &name);
                // Every second lodger's room is too small for a usual household.
                edit(&mut layers.dwellings, &name, |_, row| {
                    row.floor_area = if lodgers % 2 == 0 { 8 } else { 10 };
                });
                name
            }
            6 | 7 if lodgers > 0 => {
                let name = format!("lodger-{lodgers}");
                lodgers -= 1;
                layers.dwellings.remove_id(name.as_str()).unwrap();
                name
            }
            8 => {
                let households = pick(&[0, 10, 40]);
                edit(&mut layers.region.rural_units, "vale", |_, row| {
                    row.households = households;
                });
                "vale".to_owned()
            }
            _ => {
                let north = i32::try_from(pick(&[300, 580])).unwrap();
                let blocks = &mut layers.physical.cadastre.city_blocks;
                edit(blocks, "block-00", |_, row| {
                    row.ring = ring(&[(30, 100), (430, 100), (430, north), (30, north)]);
                });
                "block-00".to_owned()
            }
        };
        let change = Change::features([id(&changed)]);
        revalidate_with(&mut validation, &layers, Some(&ruleset), &change);
        seen.extend(validation.findings().iter().map(|f| f.code));
    }
    // The edits reach every check of a feature but those of a distant entrance, a notched parcel
    // and a low building, which read what others do.
    for code in [
        GATE_NODE_OFF_GATE,
        BLOCK_ON_STREET,
        PARCEL_ON_STREET,
        PARCELS_OVERLAP_ACROSS_BLOCKS,
        ENTRANCE_ON_WRONG_SIDE,
        STRUCTURES_OVERLAP,
        STREET_WIDTH_UNUSUAL,
        BLOCK_AREA_UNUSUAL,
        PLOT_FRONTAGE_UNUSUAL,
        PLOT_DEPTH_UNUSUAL,
        BUILDING_DWELLINGS_UNUSUAL,
        DWELLING_SMALL_FOR_HOUSEHOLD,
        VILLAGE_HOUSEHOLDS_UNUSUAL,
        LAND_PER_HOUSEHOLD_UNUSUAL,
    ] {
        assert!(seen.contains(code), "{code} was never found");
    }
}

#[test]
fn incremental_validation_matches_a_full_validation_after_edits_that_change_shares() {
    let ruleset = fixture_ruleset();
    let mut layers = town(LARGE);
    let mut validation = Validation::new(&layers, Some(&ruleset));
    let holdings = |prefix: &str| {
        (0..108)
            .map(|i| id(&format!("{prefix}-{i:03}")))
            .collect::<Vec<_>>()
    };

    set_classes(&mut layers, 108);
    let change = Change::features(holdings("home-holding"));
    revalidate_with(&mut validation, &layers, Some(&ruleset), &change);
    set_tenures(&mut layers, 108, "freehold");
    let change = Change::features(holdings("plot-holding"));
    revalidate_with(&mut validation, &layers, Some(&ruleset), &change);
    assert_eq!(
        summary(&validation.findings()),
        [
            (CLASS_SHARE_UNUSUAL, vec![]),
            (TENURE_SHARE_UNUSUAL, vec![])
        ]
    );

    // Another ruleset is another set of priors.
    let bare = with_priors(Vec::clear);
    let change = Change {
        ruleset: true,
        ..Change::default()
    };
    revalidate_with(&mut validation, &layers, Some(&bare), &change);
    assert_eq!(validation.findings(), Vec::new());
}
