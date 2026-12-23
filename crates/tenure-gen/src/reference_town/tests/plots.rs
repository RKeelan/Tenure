//! Tests of blocks between streets of any shape.

use serde_json::{Value, json};
use tenure_core::geom::Point;

use super::ways::{feature, features};
use super::*;
use crate::block::{Kind, What};

/// Two streets round a block of houses with three sides. One of them is straight along the south of it
/// and curves round to the north.
fn triangle() -> Town {
    let p = Point::new;
    let around = Way::new("around", "south-west")
        .straight(p(1200, 0), 60, "road")
        .curve([Stop::from(p(1400, 500)), "north".into()], 40, "road");
    let back = Way::new("back", "north").straight("south-west", 40, "road");
    let dwelling = Dwelling::new("floor", FloorArea::Storey);
    let house = Lot::new()
        .building(Building::new("house", 600).depth(90).dwelling(dwelling))
        .water(Water::new(
            "well",
            Spot {
                along: 30,
                back: 150,
            },
        ));
    let size = Kind {
        width: (60, 100),
        depth: (200, 300),
        weight: 1,
    };
    let mix = vec![PlotKind { size, lot: house }];
    Town {
        junctions: vec![
            Junction::new("south-west", Place::Point(p(0, 0))),
            Junction::new("north", Place::Point(p(600, 1100))),
        ],
        ways: vec![around, back],
        plots: vec![Plots::new("green", p(700, 400), mix).open(Lot::new().name("The Green"))],
        ..Town::default()
    }
}

#[test]
fn a_block_between_streets_of_any_shape_is_cut_into_lots() {
    let town = triangle();
    let findings = validate(&town_layers(&town), None);
    assert!(findings.is_empty(), "{findings:#?}");
    assert_eq!(town.build().unwrap(), triangle().build().unwrap());
    let first = feature(&town, "parcels", "green-1");
    assert_eq!(first["city_block"], json!("green"));
    let house = feature(&town, "structures", "green-1-building");
    assert_eq!(house["footprint"].as_array().unwrap().len(), 4);
    // Another seed gives other lots.
    let mut other = triangle();
    other.plots[0] = other.plots[0].clone().seed(1);
    assert_ne!(town.build().unwrap(), other.build().unwrap());
}

#[test]
fn a_block_can_be_in_a_cell_of_the_grid() {
    let mut town = sample();
    let block = town.blocks.remove(0);
    let west = town.north_south[block.column].at;
    let south = town.east_west[block.row].at;
    let inside = Point::new(west + 100, south + 100);
    let mix = triangle().plots[0].mix.clone();
    town.plots = vec![Plots::new(block.id.clone(), inside, mix)];
    assert!(!feature(&town, "city-blocks", &block.id)["ring"].is_null());
    // A second one there is on its land.
    town.plots.push(town.plots[0].clone());
    town.plots[1].id = "second".into();
    assert!(
        description_error(&town)
            .contains("`second` is on the land of the wall, of water or of another")
    );
}

#[test]
fn a_block_that_could_not_be_cut_by_the_rules_is_reported() {
    let mut town = triangle();
    town.plots[0].mix.clear();
    let reports = town.cut_reports().unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(
        (&*reports[0].block, reports[0].what),
        ("green", What::Whole)
    );
    assert_eq!(feature(&town, "names", "green-1-name")["name"], "The Green");
}

#[test]
fn blocks_that_cannot_be_laid_out_are_refused() {
    let cases: Vec<(&str, Change)> = vec![
        (
            "is not around a point in a block between streets",
            Box::new(|t| t.plots[0].inside = Point::new(-500, 0)),
        ),
        (
            "has a kind of lot with an identifier, a width or a depth",
            Box::new(|t| t.plots[0].open.depth = Some(100)),
        ),
        (
            "has no room between its streets",
            Box::new(|t| {
                for stretch in t.ways.iter_mut().flat_map(|way| &mut way.stretches) {
                    stretch.width = 1200;
                }
            }),
        ),
    ];
    assert_refused(&triangle(), cases);
}

#[test]
fn a_gate_and_a_bridge_on_a_side_leave_its_lots_as_they_were() {
    let p = Point::new;
    // The wall and the river come from the south, and end in the street along the block.
    let mut town = triangle();
    let line = Centreline::new(p(400, -1000)).straight(p(400, 10));
    let gate = Gate::new("around", GatePlace::Crossing(1), "gate");
    town.wall = Some(Wall::along("wall", "town-wall", line, 20).gate(gate));
    town.water.push(Water::new(
        "river",
        WaterSite::Line {
            line: vec![p(800, -1000), p(800, 20)],
            width: 100,
        },
    ));
    let bridge = Bridge::new("water-1", "bridge");
    town.ways[0] = town.ways[0].clone().bridge(bridge);
    let findings = validate(&town_layers(&town), None);
    assert!(findings.is_empty(), "{findings:#?}");
    let parcels = |town: &Town| features(&town.build().unwrap(), "parcels");
    let rings = |parcels: &[Value]| -> Vec<Value> {
        parcels
            .iter()
            .map(|parcel| parcel["ring"].clone())
            .collect()
    };
    let cut = parcels(&town);
    assert_eq!(rings(&cut), rings(&parcels(&triangle())));
    // The street has a segment up to the gate, one on to the bridge, the bridge, one on to the curve,
    // and the curve.
    for n in 1..=5 {
        let segment = json!(format!("around-{n}"));
        let fronts = |parcel: &Value| {
            let frontage = parcel["frontage"].as_array().unwrap();
            frontage.iter().any(|span| span["along"] == segment)
        };
        assert!(cut.iter().any(fronts), "{segment}");
    }
}

#[test]
fn a_block_is_clear_of_walls_and_water() {
    let p = Point::new;
    let cases: Vec<(&str, Change)> = vec![
        (
            "`green` is on the land of the wall, of water",
            Box::new(move |t| {
                let line = Centreline::new(p(600, 300)).straight(p(800, 300));
                t.wall = Some(Wall::along("wall", "town-wall", line, 20));
            }),
        ),
        (
            "`green` is on the land of the wall, of water",
            Box::new(move |t| {
                let line = vec![p(600, 300), p(800, 300)];
                let river = WaterSite::Line { line, width: 50 };
                t.water.push(Water::new("river", river));
            }),
        ),
        (
            "`green` is on the land of the wall, of water",
            Box::new(move |t| {
                t.water
                    .push(Water::new("well", WaterSite::Point(p(700, 400))));
            }),
        ),
    ];
    assert_refused(&triangle(), cases);
}
