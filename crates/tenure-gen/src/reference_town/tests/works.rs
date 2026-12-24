//! Tests of walls, gates, water, works and the region.

use tenure_core::geom::Point;
use tenure_core::layers::holdings::HoldingRecord;
use tenure_core::layers::position::Side;
use tenure_core::layers::region::{
    ChannelRecord, LandArea, RouteLegRecord, RouteRecord, RuralUnitRecord, TractRecord,
};

use super::*;

/// The sample town with a wall, gates, towers, water, works and a region.
fn walled() -> Town {
    let mut town = sample();
    let middle = &mut town.north_south[1];
    *middle = middle.clone().work("paving").work_on("bridge", 2);
    town.wall = Some(
        Wall::new("wall", "town-wall", 50, 20)
            .name("The Town Wall")
            .external("survey/wall.pdf")
            .towers("tower", 700)
            .gate(Gate::new("middle-street", Face::South, "gate").name("South Bar"))
            .gate(
                Gate::new("market-street", Face::East, "gate")
                    .id("river-gate")
                    .mark(Mark::Placeholder)
                    .external("survey/gate.pdf"),
            ),
    );
    let street = |street: &str, offset, side| WaterSite::Street {
        street: street.into(),
        offset,
        side,
    };
    town.water = vec![
        Water::new(
            "aqueduct",
            WaterSite::Line {
                line: vec![Point::new(-900, 500), Point::new(300, 540)],
                width: 10,
            },
        )
        .id("conduit")
        .conduit(),
        Water::new("fountain", street("market-street", 300, Side::Left))
            .fed_by("conduit")
            .name("The Conduit Head")
            .external("survey/fountain.pdf"),
        Water::new("fountain", street("middle-street", 100, Side::Right)).fed_by("conduit"),
        Water::new("well", street("west-street", 1000, Side::Centre)).mark(Mark::Placeholder),
        Water::new("well", WaterSite::Point(Point::new(-400, 200))).work("well"),
    ];
    let Layout::Row { lots, .. } = &mut town.blocks[2].layout else {
        unreachable!()
    };
    let spot = Spot {
        along: 100,
        back: 50,
    };
    lots[0] = lots[0]
        .clone()
        .water(Water::new("well", spot).work("well"))
        .point("cesspit", Spot { along: 10, back: 0 });
    town.region = region();
    town
}

fn region() -> Region {
    let leg = |kind: &str, works: &[&str], length| RouteLegRecord {
        kind: key(kind),
        works: works.iter().map(|work| key(work)).collect(),
        length,
        flow: None,
    };
    let channel = |kind: &str, fed_by: &[&str], feeds: &[&str]| ChannelRecord {
        kind: key(kind),
        fed_by: fed_by.iter().map(|id| key(id)).collect(),
        fed_by_water: Vec::new(),
        waters: Vec::new(),
        feeds: feeds.iter().map(|id| key(id)).collect(),
    };
    Region {
        rural_units: vec![
            Authored::new(
                "eastfield",
                RuralUnitRecord {
                    households: 40,
                    people: Vec::new(),
                    land: vec![LandArea {
                        kind: key("arable"),
                        area: 1_200_000,
                    }],
                },
            )
            .name("Eastfield"),
        ],
        gateways: vec![
            Gateway::new("market-street", Face::East, "road-gate").name("The East Road"),
            Gateway::new("west-street", Face::North, "road-gate")
                .id("north-road")
                .mark(Mark::Placeholder),
        ],
        route_legs: vec![
            Authored::new("east-causeway", leg("road", &["causeway"], 500)),
            Authored::new("east-road", leg("road", &[], 6500)),
        ],
        routes: vec![Authored::new(
            "eastfield-by-road",
            RouteRecord {
                rural_unit: key("eastfield"),
                gateway: key("market-street-east-gateway"),
                legs: vec![key("east-causeway"), key("east-road")],
            },
        )],
        channels: vec![
            Authored::new("hill-springs", channel("spring", &[], &[])),
            Authored::new(
                "hill-conduit",
                channel("aqueduct", &["hill-springs"], &["conduit"]),
            ),
        ],
        tracts: vec![Authored::new(
            "eastfield-bottom",
            TractRecord {
                rural_units: vec![key("eastfield")],
                districts: vec![key("town")],
                parcels: vec![key("market-place")],
                route_legs: vec![key("east-causeway")],
                protected_by: vec![key("east-causeway")],
                flooded_by: Vec::new(),
            },
        )],
        holdings: vec![Authored::new(
            "eastfield-demesne",
            HoldingRecord {
                parcel: None,
                dwelling: None,
                rural_unit: Some(key("eastfield")),
                land: Some(key("arable")),
                area: Some(300_000),
                number: None,
                tenure: key("lease"),
                held_of: None,
                holder: Some(key("town-commune")),
                owner_kind: None,
                class: None,
            },
        )],
    }
}

/// The line of the feature `id` in the layer file of `layer`, without its identifier, or `None`
/// if the layer has no such feature.
fn feature(files: &BTreeMap<String, Vec<u8>>, layer: &str, id: &str) -> Option<String> {
    let start = format!("{{\"id\":\"{id}\",");
    text(files, &format!("authored/{layer}.jsonl"))
        .lines()
        .find_map(|line| Some(format!("{{{}", line.strip_prefix(&start)?)))
}

/// Asserts that each feature of `layer` in `expected` is written as given.
fn assert_features(town: &Town, layer: &str, expected: &[(&str, &str)]) {
    let files = town.build().unwrap();
    for (id, line) in expected {
        assert_eq!(feature(&files, layer, id).as_deref(), Some(*line), "{id}");
    }
}

#[test]
fn the_walled_town_loads_and_validates_with_no_findings() {
    let findings = validate(&town_layers(&walled()), Some(&ruleset()));
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn the_walled_town_saves_back_to_the_bytes_it_was_built_as() {
    let town = walled();
    let mut writer = DocumentWriter::new();
    town_layers(&town).save(&mut writer).unwrap();
    assert_eq!(writer.finish().unwrap(), town.build().unwrap());
    assert_eq!(town.build().unwrap(), walled().build().unwrap());
}

#[test]
fn a_wall_stands_outside_the_outer_streets_with_its_gates_where_streets_meet_it() {
    // The outer streets are 60 dm wide, so the wall's centreline lies 30 + 50 + 10 dm outside
    // their centrelines.
    assert_features(
        &walled(),
        "fortifications",
        &[
            (
                "wall-south",
                r#"{"status":"canon","external":"survey/wall.pdf","kind":"town-wall","line":[[-90,-90],[1290,-90]],"width":20}"#,
            ),
            (
                "wall-east",
                r#"{"status":"canon","external":"survey/wall.pdf","kind":"town-wall","line":[[1290,-90],[1290,1090]],"width":20}"#,
            ),
            (
                "wall-north",
                r#"{"status":"canon","external":"survey/wall.pdf","kind":"town-wall","line":[[1290,1090],[-90,1090]],"width":20}"#,
            ),
            (
                "wall-west",
                r#"{"status":"canon","external":"survey/wall.pdf","kind":"town-wall","line":[[-90,1090],[-90,-90]],"width":20}"#,
            ),
            (
                "middle-street-south-gate",
                r#"{"status":"canon","kind":"gate","on":{"along":"wall-south","side":"centre","offset":690}}"#,
            ),
            (
                "river-gate",
                r#"{"status":"placeholder","external":"survey/gate.pdf","kind":"gate","on":{"along":"wall-east","side":"centre","offset":590}}"#,
            ),
        ],
    );
    assert_features(
        &walled(),
        "names",
        &[
            (
                "wall",
                r#"{"status":"canon","name":"The Town Wall","of":["wall-south","wall-east","wall-north","wall-west"]}"#,
            ),
            (
                "middle-street-south-gate-name",
                r#"{"status":"canon","name":"South Bar","of":["middle-street-south-gate"]}"#,
            ),
        ],
    );
}

#[test]
fn gates_on_the_north_and_west_are_measured_from_their_sides_starts() {
    let mut town = walled();
    let wall = town.wall.take().unwrap();
    town.wall = Some(
        wall.gate(Gate::new("east-street", Face::North, "gate"))
            .gate(Gate::new("south-street", Face::West, "gate")),
    );
    assert_features(
        &town,
        "fortifications",
        &[
            (
                "east-street-north-gate",
                r#"{"status":"canon","kind":"gate","on":{"along":"wall-north","side":"centre","offset":90}}"#,
            ),
            (
                "south-street-west-gate",
                r#"{"status":"canon","kind":"gate","on":{"along":"wall-west","side":"centre","offset":1090}}"#,
            ),
        ],
    );
    assert_features(
        &town,
        "street-segments",
        &[
            (
                "east-street-north",
                r#"{"status":"placeholder","from":"east-street-x-north-street","to":"east-street-north-gate-node","kind":"road","width":60}"#,
            ),
            (
                "south-street-west",
                r#"{"status":"canon","from":"south-street-west-gate-node","to":"west-street-x-south-street","kind":"road","width":60}"#,
            ),
        ],
    );
    // The node of a canon gate on a placeholder street is a placeholder.
    assert_features(
        &town,
        "street-nodes",
        &[(
            "east-street-north-gate-node",
            r#"{"status":"placeholder","gate":"east-street-north-gate","at":[1200,1090]}"#,
        )],
    );
    let findings = validate(&town_layers(&town), Some(&ruleset()));
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn a_street_runs_out_to_its_gate_with_its_works_and_name() {
    assert_features(
        &walled(),
        "street-segments",
        &[
            (
                "middle-street-south",
                r#"{"status":"canon","from":"middle-street-south-gate-node","to":"middle-street-x-south-street","kind":"road","works":["paving"],"rank":"main","width":80}"#,
            ),
            (
                "middle-street-1",
                r#"{"status":"canon","from":"middle-street-x-south-street","to":"middle-street-x-market-street","kind":"road","works":["paving"],"rank":"main","width":80}"#,
            ),
            (
                "middle-street-2",
                r#"{"status":"canon","from":"middle-street-x-market-street","to":"middle-street-x-north-street","kind":"road","works":["paving","bridge"],"rank":"main","width":80}"#,
            ),
            (
                "market-street-east",
                r#"{"status":"canon","from":"east-street-x-market-street","to":"river-gate-node","kind":"road","width":80}"#,
            ),
        ],
    );
    assert_features(
        &walled(),
        "street-nodes",
        &[
            (
                "middle-street-south-gate-node",
                r#"{"status":"canon","gate":"middle-street-south-gate","at":[600,-90]}"#,
            ),
            (
                "river-gate-node",
                r#"{"status":"placeholder","gate":"river-gate","at":[1290,500]}"#,
            ),
        ],
    );
    assert_features(
        &walled(),
        "names",
        &[(
            "middle-street",
            r#"{"status":"canon","name":"Middle Street","of":["middle-street-south","middle-street-1","middle-street-2"]}"#,
        )],
    );
}

#[test]
fn towers_stand_at_corners_and_evenly_between_but_not_in_a_gates_street() {
    let files = walled().build().unwrap();
    let tower = |id: &str| feature(&files, "fortifications", id);
    for (id, at) in [
        ("wall-south-tower-1", "[-90,-90]"),
        ("wall-east-tower-1", "[1290,-90]"),
        ("wall-north-tower-1", "[1290,1090]"),
        ("wall-north-tower-2", "[600,1090]"),
        ("wall-west-tower-1", "[-90,1090]"),
        ("wall-west-tower-2", "[-90,500]"),
    ] {
        let line = format!(r#"{{"status":"canon","kind":"tower","at":{at}}}"#);
        assert_eq!(tower(id), Some(line), "{id}");
    }
    // The second towers of these sides would stand in the gates' streets.
    assert_eq!(tower("wall-south-tower-2"), None);
    assert_eq!(tower("wall-east-tower-2"), None);
    assert_eq!(tower("wall-north-tower-3"), None);

    let mut plain = walled();
    plain.wall.as_mut().unwrap().towers = None;
    assert!(!text(&plain.build().unwrap(), "authored/fortifications.jsonl").contains("tower"));
}

#[test]
fn water_lies_in_streets_on_the_plane_and_on_lots() {
    assert_features(
        &walled(),
        "water",
        &[
            (
                "conduit",
                r#"{"status":"canon","kind":"aqueduct","line":[[-900,500],[300,540]],"width":10}"#,
            ),
            (
                "water-2",
                r#"{"status":"canon","external":"survey/fountain.pdf","kind":"fountain","fed_by":["conduit"],"at":[300,540]}"#,
            ),
            (
                "water-3",
                r#"{"status":"canon","kind":"fountain","fed_by":["conduit"],"at":[640,100]}"#,
            ),
            (
                "water-4",
                r#"{"status":"placeholder","kind":"well","at":[0,1000]}"#,
            ),
            (
                "water-5",
                r#"{"status":"canon","kind":"well","works":["well"],"at":[-400,200]}"#,
            ),
            (
                "market-place-water-1",
                r#"{"status":"canon","kind":"well","works":["well"],"at":[130,590]}"#,
            ),
        ],
    );
    assert_features(
        &walled(),
        "names",
        &[(
            "water-2-name",
            r#"{"status":"canon","name":"The Conduit Head","of":["water-2"]}"#,
        )],
    );
}

#[test]
fn a_point_on_a_lot_is_measured_from_the_street_the_lot_faces() {
    let mut town = sample();
    let spot = Spot { along: 5, back: 7 };
    for block in &mut town.blocks {
        let (Layout::Row { lots, .. } | Layout::BackToBack { lots, .. }) = &mut block.layout;
        lots[0] = lots[0].clone().point("cesspit", spot);
    }
    let files = town.build().unwrap();
    for (parcel, at) in [
        ("south-west-1", "[35,453]"),
        ("south-east-1", "[647,35]"),
        ("market-place", "[35,547]"),
        ("north-east-1", "[1163,545]"),
    ] {
        let line = feature(&files, "parcels", parcel).unwrap();
        let points = format!(r#""points":[{{"kind":"cesspit","at":{at}}}]"#);
        assert!(line.contains(&points), "{line}");
    }
    let findings = validate(&town_layers(&town), Some(&ruleset()));
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn open_ground_covers_its_lot_beside_or_beneath_a_building() {
    let mut town = walled();
    for block in &mut town.blocks[2..] {
        let Layout::Row { lots, .. } = &mut block.layout else {
            unreachable!()
        };
        lots[0] = lots[0].clone().ground("market-place");
    }
    assert_features(
        &town,
        "structures",
        &[(
            "market-place-ground",
            r#"{"status":"canon","parcel":"market-place","kind":"market-place","height":0,"entrances":[{"along":"market-street-1","side":"left","offset":295}],"footprint":[[30,540],[560,540],[560,970],[30,970]]}"#,
        )],
    );
    let files = town.build().unwrap();
    for structure in ["north-east-1-ground", "north-east-1-building"] {
        assert!(feature(&files, "structures", structure).is_some());
    }
    let findings = validate(&town_layers(&town), Some(&ruleset()));
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn a_rural_units_land_is_held_as_given() {
    assert_features(
        &walled(),
        "holdings",
        &[(
            "eastfield-demesne",
            r#"{"status":"canon","rural_unit":"eastfield","land":"arable","area":300000,"tenure":"lease","holder":"town-commune"}"#,
        )],
    );
}

#[test]
fn a_gateway_is_at_its_streets_gate_or_last_crossing() {
    assert_features(
        &walled(),
        "gateways",
        &[
            (
                "market-street-east-gateway",
                r#"{"status":"canon","node":"river-gate-node","kind":"road-gate"}"#,
            ),
            (
                "north-road",
                r#"{"status":"placeholder","node":"west-street-x-north-street","kind":"road-gate"}"#,
            ),
        ],
    );
    assert_features(
        &walled(),
        "names",
        &[
            (
                "market-street-east-gateway-name",
                r#"{"status":"canon","name":"The East Road","of":["market-street-east-gateway"]}"#,
            ),
            (
                "eastfield-name",
                r#"{"status":"canon","name":"Eastfield","of":["eastfield"]}"#,
            ),
        ],
    );
}

#[test]
fn a_buildings_storeys_are_left_to_validation_against_the_ruleset() {
    let codes = |building: Building, share: &str, dwellings: usize| {
        let dwelling = Dwelling::new(share, FloorArea::Storey);
        let building = (0..dwellings).fold(building, |b, _| b.dwelling(dwelling.clone()));
        let mut town = sample();
        set_building(&mut town, building);
        let findings = validate(&town_layers(&town), Some(&ruleset()));
        findings.iter().map(|f| f.code).collect::<Vec<_>>()
    };
    // A great house has at least two storeys, whatever its height, and a house at most four.
    assert!(codes(Building::new("great-house", 300), "house", 2).is_empty());
    assert!(codes(Building::new("house", 1000), "floor", 4).is_empty());
    assert_eq!(
        codes(Building::new("house", 1000), "floor", 5),
        ["dwellings-exceed-structure"]
    );
}

fn wall(town: &mut Town) -> &mut Wall {
    town.wall.as_mut().unwrap()
}

#[test]
fn walls_water_works_and_gateways_that_cannot_be_laid_out_are_refused() {
    let line = |line: Vec<Point>, width| Water::new("aqueduct", WaterSite::Line { line, width });
    let (a, b) = (Point::new(0, 0), Point::new(9, 0));
    let (short, thin) = (line(vec![a, a], 10), line(vec![a, b], 0));
    let far = Water::new("well", WaterSite::Point(Point::new(0, i32::MAX)));
    let far_line = line(vec![a, Point::new(i32::MIN, 0)], 10);
    let cases: Vec<(&str, Change)> = vec![
        (
            "the wall `wall` has no width",
            Box::new(|t| wall(t).width = 0),
        ),
        (
            "`wall` lies beyond the coordinate limit",
            Box::new(|t| wall(t).course = WallCourse::AroundGrid { distance: u32::MAX }),
        ),
        (
            "is not a ruleset key",
            Box::new(|t| wall(t).kind = "Wall".into()),
        ),
        ("is empty", Box::new(|t| wall(t).name = Some(String::new()))),
        (
            "have no spacing",
            Box::new(|t| wall(t).towers.as_mut().unwrap().spacing = 0),
        ),
        (
            "the town has no street `high-street`",
            Box::new(|t| wall(t).gates[0].street = "high-street".into()),
        ),
        (
            "the street `middle-street` has no east end",
            Box::new(|t| wall(t).gates[0].at = Face::East.into()),
        ),
        (
            "two gates at its crossing 1 of the wall `wall`",
            Box::new(|t| {
                let gate = wall(t).gates[0].clone().id("second-gate");
                wall(t).gates.push(gate);
            }),
        ),
        (
            "two gateways at its end",
            Box::new(|t| {
                let gateway = t.region.gateways[0].clone().id("second-gateway");
                t.region.gateways.push(gateway);
            }),
        ),
        (
            "the street `market-street` has no north end",
            Box::new(|t| t.region.gateways[0].at = Face::North.into()),
        ),
        (
            "`middle-street-south` has the work `paving` twice",
            Box::new(|t| t.north_south[1] = t.north_south[1].clone().work("paving")),
        ),
        (
            "its parts are 1 to 2",
            Box::new(|t| t.north_south[1] = t.north_south[1].clone().work_on("bridge", 3)),
        ),
        (
            "its parts are 1 to 2",
            Box::new(|t| t.north_south[1] = t.north_south[1].clone().work_on("bridge", 0)),
        ),
        (
            "which is 1200 dm long",
            Box::new(|t| {
                t.water[1].site = WaterSite::Street {
                    street: "market-street".into(),
                    offset: 1201,
                    side: Side::Centre,
                };
            }),
        ),
        (
            "`water-5` has the work `well` twice",
            Box::new(|t| t.water[4] = t.water[4].clone().work("well")),
        ),
        (
            "has no length",
            Box::new(move |t| t.water.push(short.clone())),
        ),
        (
            "the water `water-6` has no width",
            Box::new(move |t| t.water.push(thin.clone())),
        ),
        (
            "`water-6` lies beyond the coordinate limit",
            Box::new(move |t| t.water.push(far.clone())),
        ),
        (
            "`water-6` lies beyond the coordinate limit",
            Box::new(move |t| t.water.push(far_line.clone())),
        ),
        (
            "is off the lot `south-west-1`",
            Box::new(|t| {
                let spot = Spot {
                    along: 531,
                    back: 0,
                };
                set_lots(t, vec![Lot::new().point("cesspit", spot)]);
            }),
        ),
        (
            "is off the lot `south-west-1`",
            Box::new(|t| {
                let spot = Spot {
                    along: 0,
                    back: 431,
                };
                set_lots(t, vec![Lot::new().water(Water::new("well", spot))]);
            }),
        ),
    ];
    assert_refused(&walled(), cases);
}
