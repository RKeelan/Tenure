//! Tests of walls, gates, water and bridges.

use serde_json::json;
use tenure_core::geom::{Point, squared_distance_to_segment};
use tenure_core::layers::position::Side;
use tenure_core::random::{Purpose, Seed, Stream};

use super::ways::{
    assert_clear, feature, features, findings, house, point, points, without_refused_strips,
};
use super::*;

const fn p(x: i32, y: i32) -> Point {
    Point::new(x, y)
}

/// A closed wall with a curve in its east side, a street that runs east through it and over a river,
/// and a gateway at each end of the street.
fn walled() -> Town {
    let line = Centreline::new(p(0, 0))
        .straight(p(1000, 0))
        .curve([p(1300, 300), p(1200, 800)])
        .straight(p(0, 900))
        .straight(p(0, 0));
    let wall = Wall::along("wall", "town-wall", line, 20)
        .name("The Town Wall")
        .towers("tower", 250)
        .gate(Gate::new("high", GatePlace::Crossing(1), "gate").name("West Gate"))
        .gate(Gate::new("high", GatePlace::Crossing(2), "gate").id("east-gate"));
    let river = Centreline::new(p(1600, 2000)).straight(p(1600, -500));
    let river = WaterSite::Along {
        centreline: river,
        width: 100,
    };
    Town {
        mark: Mark::Canon,
        wall: Some(wall),
        ways: vec![
            Way::new("high", p(-500, 400))
                .straight(p(1800, 400), 60, "road")
                .work("paving")
                .bridge(Bridge::new("river", "bridge")),
        ],
        water: vec![Water::new("river", river).id("river")],
        region: Region {
            gateways: vec![
                Gateway::new("high", GatewayPlace::Start, "road-gate"),
                Gateway::new("high", GatewayPlace::End, "road-gate").name("The East Road"),
            ],
            ..Region::default()
        },
        ..Town::default()
    }
}

/// The wall of `town`.
fn wall(town: &mut Town) -> &mut Wall {
    town.wall.as_mut().unwrap()
}

/// A gate in `walled` where the street `street` crosses the wall for the `n`th time.
fn gate(street: &str, n: usize) -> Gate {
    Gate::new(street, GatePlace::Crossing(n), "gate")
}

#[test]
fn a_town_with_a_wall_gates_and_a_bridge_validates() {
    let found = validate(&town_layers(&walled()), Some(&ruleset()));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_wall_has_a_fortification_for_each_part() {
    let town = walled();
    let part = |n: usize| feature(&town, "fortifications", &format!("wall-{n}"));
    assert_eq!(part(1)["line"], json!([[0, 0], [1000, 0]]));
    assert_eq!(part(4)["line"], json!([[0, 900], [0, 0]]));
    let curve = points(&part(2)["line"]);
    assert!(curve.len() > 3 && curve.contains(&p(1300, 300)));
    assert_eq!(
        (curve[0], curve[curve.len() - 1]),
        (p(1000, 0), p(1200, 800))
    );
    let name = feature(&town, "names", "wall");
    assert_eq!(name["of"], json!(["wall-1", "wall-2", "wall-3", "wall-4"]));
}

#[test]
fn a_gate_and_its_node_are_where_the_street_crosses_the_wall() {
    let town = walled();
    let west = feature(&town, "fortifications", "high-1-gate");
    let on = json!({"along": "wall-4", "side": "centre", "offset": 500});
    assert_eq!(west["on"], on);
    let node = feature(&town, "street-nodes", "high-1-gate-node");
    assert_eq!(
        (&node["at"], &node["gate"], &node["status"]),
        (&json!([0, 400]), &json!("high-1-gate"), &json!("canon"))
    );
    let east = feature(&town, "fortifications", "east-gate");
    assert_eq!(east["on"]["along"], "wall-2");
    let node = point(&feature(&town, "street-nodes", "east-gate-node")["at"]);
    let curve = points(&feature(&town, "fortifications", "wall-2")["line"]);
    assert_eq!(node.y, 400);
    assert!(
        curve
            .windows(2)
            .any(|w| squared_distance_to_segment(node, w[0], w[1]).is_within(1))
    );
    let name = feature(&town, "names", "high-1-gate-name");
    assert_eq!(name["name"], "West Gate");
}

#[test]
fn a_bridge_is_a_segment_from_bank_to_bank() {
    let town = walled();
    let segment = |n: usize| feature(&town, "street-segments", &format!("high-{n}"));
    let ends = |n| [segment(n)["from"].clone(), segment(n)["to"].clone()];
    assert_eq!(ends(1), ["high-node-1", "high-1-gate-node"]);
    assert_eq!(ends(2), ["high-1-gate-node", "east-gate-node"]);
    assert_eq!(ends(3), ["east-gate-node", "high-node-4"]);
    assert_eq!(ends(4), ["high-node-4", "high-node-5"]);
    assert_eq!(ends(5), ["high-node-5", "high-node-6"]);
    assert_eq!(segment(4)["works"], json!(["paving", "bridge"]));
    assert_eq!(segment(5)["works"], json!(["paving"]));
    let at = |id| feature(&town, "street-nodes", id)["at"].clone();
    assert_eq!(at("high-node-4"), json!([1549, 400]));
    assert_eq!(at("high-node-5"), json!([1651, 400]));
}

#[test]
fn a_bridge_reaches_the_banks_across_the_whole_width_of_a_slanted_street() {
    // The street is 100 dm wide and crosses at 45°, so its edges reach the far bank 50 dm further
    // along than its centre does.
    let river = WaterSite::Line {
        line: vec![p(0, -1000), p(0, 1000)],
        width: 100,
    };
    let town = Town {
        ways: vec![
            Way::new("high", p(-500, -500))
                .straight(p(500, 500), 100, "road")
                .bridge(Bridge::new("water-1", "bridge")),
        ],
        water: vec![Water::new("river", river)],
        ..Town::default()
    };
    let at = |id| point(&feature(&town, "street-nodes", id)["at"]);
    let (first, last) = (at("high-node-2"), at("high-node-3"));
    assert!((84..=88).contains(&-first.x), "{first:?}");
    assert!((84..=88).contains(&last.x), "{last:?}");
    assert!(findings(&town, true).is_empty());
}

#[test]
fn one_bridge_covers_a_river_that_bends_under_it() {
    let mut town = walled();
    town.water[0].site = WaterSite::Line {
        line: vec![
            p(1600, 2000),
            p(1600, 390),
            p(1605, 410),
            p(1595, 405),
            p(1600, -500),
        ],
        width: 100,
    };
    let segments = features(&town.build().unwrap(), "street-segments");
    assert_eq!(segments.len(), 5);
}

#[test]
fn towers_are_at_the_ends_of_parts_and_between_but_not_in_a_street() {
    let mut town = walled();
    let towers = |town: &Town| -> Vec<Point> {
        let all = features(&town.build().unwrap(), "fortifications");
        let towers = all.iter().filter(|feature| feature["kind"] == "tower");
        towers.map(|tower| point(&tower["at"])).collect()
    };
    let found = towers(&town);
    for corner in [p(0, 0), p(1000, 0), p(1200, 800), p(0, 900), p(250, 0)] {
        assert!(found.contains(&corner), "{corner:?}: {found:?}");
    }
    // The west side is 900 dm long, in four parts of 225. The street is 60 dm wide.
    assert!(found.contains(&p(0, 450)));
    town.ways[0].stretches[0].width = 100;
    assert!(!towers(&town).contains(&p(0, 450)));
}

#[test]
fn an_open_wall_has_a_tower_at_its_end_and_no_side_between_its_ends() {
    let mut town = walled();
    let line = Centreline::new(p(1550, 900))
        .straight(p(0, 900))
        .straight(p(0, 0))
        .straight(p(1550, 0));
    let wall = wall(&mut town);
    wall.course = WallCourse::Along(line);
    wall.gates.pop();
    let found = findings(&town, true);
    assert!(found.is_empty(), "{found:#?}");
    let last = feature(&town, "fortifications", "wall-3-tower-8");
    assert_eq!(last["at"], json!([1550, 0]));
    let start = feature(&town, "fortifications", "wall-1-tower-1");
    assert_eq!(start["at"], json!([1550, 900]));
}

#[test]
fn a_strip_stops_short_of_the_wall_a_river_and_a_well() {
    let mut town = walled();
    let strip = Strip::new("row", "high", Side::Left, (100, 2300), 150);
    town.strips = vec![strip.lots(vec![house(); 22])];
    let reach = |town: &Town| {
        let ring = points(&feature(town, "city-blocks", "row")["ring"]);
        let xs = || ring.iter().map(|p| p.x);
        (xs().min().unwrap(), xs().max().unwrap())
    };
    // The longest part that is clear is inside the wall, whose inner face is 10 dm from its middle.
    let (start, end) = reach(&town);
    assert!((10..=12).contains(&start), "{start}");
    assert!((1250..=1310).contains(&end), "{end}");
    assert_clear(&town);
    town.water
        .push(Water::new("well", WaterSite::Point(p(550, 500))));
    let (start, end) = reach(&town);
    assert!((550..=552).contains(&start), "{start}");
    assert!((1250..=1310).contains(&end), "{end}");
    // Without a wall, it runs from the start of the street to the river.
    town.wall = None;
    town.water.pop();
    let (start, end) = reach(&town);
    assert_eq!(start, -400);
    assert!((1548..=1550).contains(&end), "{end}");
}

#[test]
fn a_street_just_past_the_end_of_a_wall_or_a_river_is_clear_of_it() {
    // Both end 5 dm short of the middle of the street, and are square there.
    let mut town = walled();
    let line = Centreline::new(p(700, 1000)).straight(p(700, 405));
    let wall = wall(&mut town);
    wall.course = WallCourse::Along(line);
    wall.gates.clear();
    let channel = |x, y| {
        let line = vec![p(x, y), p(x, -1000)];
        Water::new("river", WaterSite::Line { line, width: 100 }).id("channel")
    };
    town.water.push(channel(300, 395));
    let found = findings(&town, true);
    assert!(found.is_empty(), "{found:#?}");
    town.water[1] = channel(300, 400);
    assert!(description_error(&town).contains("crosses the water `channel`"));

    // The same is true of a street of the grid.
    let mut town = sample();
    let river = |x| {
        let line = vec![p(-300, 250), p(x, 250)];
        Water::new("river", WaterSite::Line { line, width: 100 })
    };
    town.water = vec![river(-5)];
    assert!(town.build().is_ok());
    town.water = vec![river(0)];
    assert!(description_error(&town).contains("crosses the water `water-1`"));
}

#[test]
fn a_gate_beside_a_bend_is_at_the_bend() {
    // The street crosses the wall at [49.7, 102.4], which is nearest to a point as far along the
    // street, to the decimetre, as its bend at [50, 103].
    let line = Centreline::new(p(-200, 102)).straight(p(425, 103));
    let mut town = Town {
        wall: Some(Wall::along("wall", "town-wall", line, 20).gate(gate("lane", 1))),
        ways: vec![
            Way::new("lane", p(0, 0))
                .straight(p(50, 103), 40, "road")
                .straight(p(40, 900), 40, "road"),
        ],
        ..Town::default()
    };
    let node = feature(&town, "street-nodes", "lane-1-gate-node");
    assert_eq!(node["at"], json!([50, 103]));
    let segments = features(&town.build().unwrap(), "street-segments");
    assert_eq!(segments.len(), 2);
    let via = |segment: &serde_json::Value| segment.get("via").is_some();
    assert!(!segments.iter().any(via));
    let found = findings(&town, true);
    assert!(found.is_empty(), "{found:#?}");

    town.junctions = vec![Junction::new("bend", Place::Point(p(50, 103)))];
    town.ways[0].stretches[0].course = Course::Straight("bend".into());
    let error = description_error(&town);
    assert!(error.contains("the gate `lane-1-gate` is at the junction `bend`"));
}

#[test]
fn a_gate_at_the_same_point_as_that_of_a_street_of_the_grid_is_refused() {
    let mut town = sample();
    town.wall = Some(
        Wall::new("wall", "town-wall", 50, 20)
            .gate(Gate::new("market-street", Face::East, "gate"))
            .gate(gate("lane", 1)),
    );
    // Both cross the east side of the wall at [1290, 500].
    town.ways = vec![
        Way::new("lane", "east-street-x-south-street")
            .straight(p(1250, 400), 40, "road")
            .straight(p(1330, 600), 40, "road"),
    ];
    let error = description_error(&town);
    let expected = "the streets `market-street` and `lane` have gates at one point of the wall";
    assert!(error.contains(expected), "{error}");
}

#[test]
fn a_street_passes_a_conduit_without_a_bridge() {
    let mut town = walled();
    let site = WaterSite::Line {
        line: vec![p(700, 1500), p(700, -500)],
        width: 6,
    };
    town.water
        .push(Water::new("aqueduct", site).id("pipe").conduit());
    let found = findings(&town, true);
    assert!(found.is_empty(), "{found:#?}");
    let bridge = Bridge::new("pipe", "bridge");
    town.ways[0].bridges.push(bridge);
    let error = description_error(&town);
    assert!(error.contains("over `pipe`, which is not a line of open water"));
}

#[test]
fn a_wall_is_unbroken_where_a_river_runs_under_it() {
    let mut town = walled();
    let parts =
        |town: &Town| [1, 2, 3, 4].map(|n| feature(town, "fortifications", &format!("wall-{n}")));
    let before = parts(&town);
    town.water[0].site = WaterSite::Line {
        line: vec![p(500, 2000), p(600, -500)],
        width: 100,
    };
    assert_eq!(parts(&town), before);
    let found = validate(&town_layers(&town), Some(&ruleset()));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn open_water_across_a_street_of_the_grid_is_refused() {
    let river = |from, to| {
        let line = vec![from, to];
        Water::new("river", WaterSite::Line { line, width: 20 }).id("river")
    };
    let mut town = sample();
    town.water = vec![river(p(-300, 250), p(300, 250))];
    let expected = "the street `west-street` crosses the water `river`";
    assert!(description_error(&town).contains(expected));
    town.water[0].conduit = true;
    assert!(town.build().is_ok());
    // The river runs between the grid and where the west side of a wall would be.
    town.water = vec![river(p(-60, -300), p(-60, 1300))];
    assert!(town.build().is_ok());
    let west = Gate::new("market-street", Face::West, "gate");
    town.wall = Some(Wall::new("wall", "town-wall", 50, 20).gate(west));
    let expected = "the street `market-street` crosses the water `river`";
    assert!(description_error(&town).contains(expected));
}

#[test]
fn water_on_a_street_off_the_grid_is_in_it() {
    let mut town = walled();
    let on = |offset, side| {
        let street = "high".into();
        let site = WaterSite::Street {
            street,
            offset,
            side,
        };
        Water::new("fountain", site)
    };
    let sides = [Side::Left, Side::Right, Side::Centre];
    town.water.extend(sides.map(|side| on(700, side)));
    let at = |n| feature(&town, "water", &format!("water-{n}"))["at"].clone();
    let expected = [json!([200, 430]), json!([200, 370]), json!([200, 400])];
    assert_eq!([at(2), at(3), at(4)], expected);
}

#[test]
fn gateways_are_at_the_ends_of_streets_off_the_grid() {
    let town = walled();
    let node = |id| feature(&town, "gateways", id)["node"].clone();
    assert_eq!(node("high-start-gateway"), "high-node-1");
    assert_eq!(node("high-end-gateway"), "high-node-6");
}

#[test]
fn a_street_off_the_grid_has_a_gate_in_the_wall_around_it() {
    let mut town = sample();
    town.wall = Some(
        Wall::new("wall", "town-wall", 50, 20)
            .towers("tower", 300)
            .gate(Gate::new("market-street", Face::West, "gate"))
            .gate(gate("east-road", 1)),
    );
    let road = Way::new("east-road", "east-street-x-market-street");
    town.ways = vec![road.straight(p(2500, 700), 40, "road")];
    let found = findings(&town, true);
    assert!(found.is_empty(), "{found:#?}");
    let on = json!({"along": "wall-east", "side": "centre", "offset": 604});
    assert_eq!(
        feature(&town, "fortifications", "east-road-1-gate")["on"],
        on
    );
    let node = feature(&town, "street-nodes", "east-road-1-gate-node");
    assert_eq!(node["at"], json!([1290, 514]));
}

/// A grid of two streets each way.
fn grid() -> Town {
    let street = |id, at| Street::new(id, at, 40, "road");
    Town {
        north_south: vec![street("west", 0), street("east", 600)],
        east_west: vec![street("south", 0), street("north", 500)],
        ..Town::default()
    }
}

#[test]
fn a_wall_can_run_across_the_streets_of_a_grid() {
    let line = Centreline::new(p(300, -300)).straight(p(300, 800));
    let mut town = grid();
    let wall = Wall::along("wall", "town-wall", line, 20);
    town.wall = Some(wall.gate(gate("south", 1)).gate(gate("north", 1)));
    let end = Gateway::new("south", GatewayPlace::End, "road-gate");
    town.region.gateways.push(end);
    let found = findings(&town, false);
    assert!(found.is_empty(), "{found:#?}");
    let node = feature(&town, "street-nodes", "south-1-gate-node");
    assert_eq!(node["at"], json!([300, 0]));
    let gateway = feature(&town, "gateways", "south-end-gateway");
    assert_eq!(gateway["node"], "east-x-south");
}

#[test]
fn a_street_can_end_at_its_gate() {
    let mut town = walled();
    town.junctions.push(Junction::along("corner", "high", 1100));
    let low = Way::new("low", "corner").straight(p(600, 850), 40, "road");
    town.ways.push(low);
    wall(&mut town).gates.push(gate("low", 1));
    let found = findings(&town, false);
    assert!(found.is_empty(), "{found:#?}");
    let segment = feature(&town, "street-segments", "low-1");
    assert_eq!(segment["to"], "low-1-gate-node");
    let node = feature(&town, "street-nodes", "low-1-gate-node");
    assert_eq!(node["at"], json!([600, 850]));
}

#[test]
fn streets_inside_a_wall_around_the_grid_can_cross_the_roads_to_its_gates() {
    let mut town = grid();
    let gate = |street, side| Gate::new(street, side, "gate");
    let wall = Wall::new("wall", "town-wall", 300, 20)
        .gate(gate("south", Face::West))
        .gate(gate("south", Face::East))
        .gate(gate("west", Face::North));
    town.wall = Some(wall);
    for (name, from, at, to) in [
        ("inner-west", p(-150, -200), p(-150, 0), p(-150, 700)),
        ("inner-east", p(750, -200), p(750, 0), p(750, 700)),
        ("inner-north", p(-100, 650), p(0, 650), p(100, 650)),
    ] {
        let corner = format!("{name}-corner");
        let way = Way::new(name, from).straight(corner.as_str(), 40, "road");
        town.ways.push(way.straight(to, 40, "road"));
        town.junctions.push(Junction::new(corner, Place::Point(at)));
    }
    let found = findings(&town, false);
    assert!(found.is_empty(), "{found:#?}");
    let ends = |id: &str| {
        let segment = feature(&town, "street-segments", id);
        [segment["from"].clone(), segment["to"].clone()]
    };
    assert_eq!(
        ends("south-west"),
        ["south-west-gate-node", "inner-west-corner"]
    );
    assert_eq!(ends("south-1"), ["inner-west-corner", "west-x-south"]);
    assert_eq!(ends("south-2"), ["west-x-south", "east-x-south"]);
    assert_eq!(ends("south-3"), ["east-x-south", "inner-east-corner"]);
    assert_eq!(
        ends("south-east"),
        ["inner-east-corner", "south-east-gate-node"]
    );
    assert_eq!(
        ends("west-north"),
        ["inner-north-corner", "west-north-gate-node"]
    );
    // Without a junction there, the streets cannot cross.
    town.ways[1] = Way::new("inner-east", p(750, -200)).straight(p(750, 700), 40, "road");
    town.junctions.remove(1);
    let expected = "the streets `south` and `inner-east` meet where there is no junction";
    assert!(description_error(&town).contains(expected));
}

#[test]
fn a_strip_along_a_street_of_the_grid_is_measured_from_its_first_crossing() {
    let mut town = grid();
    let west = Gate::new("south", Face::West, "gate");
    town.wall = Some(Wall::new("wall", "town-wall", 300, 20).gate(west));
    let strip = Strip::new("row", "south", Side::Right, (100, 300), 150);
    town.strips = vec![strip.lots(vec![house(); 2])];
    let found = findings(&town, false);
    assert!(found.is_empty(), "{found:#?}");
    let first = json!([{"along": "south-1", "side": "right", "from": 100, "to": 200}]);
    assert_eq!(feature(&town, "parcels", "row-1")["frontage"], first);
}

#[test]
fn walls_gates_and_gateways_that_cannot_be_laid_out_are_refused() {
    fn course(town: &mut Town, line: Centreline) {
        wall(town).course = WallCourse::Along(line);
    }
    let cases: Vec<(&str, Change)> = vec![
        (
            "the street `high` crosses the wall `wall` 500 dm along it, at its crossing 1, and has \
             no gate there",
            Box::new(|t| wall(t).gates.clear()),
        ),
        (
            "has a gate at its crossing 3 of the wall `wall`, but the number of its crossings is 2",
            Box::new(|t| wall(t).gates.push(gate("high", 3).id("third"))),
        ),
        (
            "has two gates at its crossing 1",
            Box::new(|t| wall(t).gates.push(gate("high", 1).id("third"))),
        ),
        (
            "the street `high` is off the grid, so it has a start and an end, but no west end",
            Box::new(|t| wall(t).gates[0].at = Face::West.into()),
        ),
        (
            "the town has no street `low`",
            Box::new(|t| wall(t).gates.push(gate("low", 1))),
        ),
        (
            "the gate `high-1-gate` is at the junction `corner`",
            Box::new(|t| t.junctions.push(Junction::along("corner", "high", 500))),
        ),
        (
            "the street `low` starts in the wall `wall`",
            Box::new(|t| {
                t.junctions.push(Junction::along("corner", "high", 510));
                let low = Way::new("low", "corner").straight(p(10, 800), 40, "road");
                t.ways.push(low);
            }),
        ),
        (
            // It runs into the wall and out again on the same side.
            "the street `low` is in the wall `wall`",
            Box::new(|t| {
                t.junctions.push(Junction::along("corner", "high", 511));
                let low = Way::new("low", "corner").straight(p(5, 600), 40, "road");
                t.ways.push(low.straight(p(60, 800), 40, "road"));
            }),
        ),
        (
            "the street `high` ends in the wall `wall`",
            Box::new(|t| {
                t.ways[0].stretches[0].course = Course::Straight(p(5, 400).into());
            }),
        ),
        (
            "has a gate at its crossing 2 of the wall `wall`, but the number of its crossings is 1",
            Box::new(|t| {
                t.ways[0].stretches[0].course = Course::Straight(p(0, 400).into());
            }),
        ),
        (
            "the wall `wall` lies beyond the coordinate limit",
            Box::new(|t| wall(t).width = u32::MAX),
        ),
        (
            "the water `river` lies beyond the coordinate limit",
            Box::new(|t| {
                let line = vec![p(1600, 2000), p(1600, -500)];
                let width = u32::MAX;
                t.water[0].site = WaterSite::Line { line, width };
            }),
        ),
        (
            "the wall `wall` crosses or touches itself",
            Box::new(|t| {
                let line = Centreline::new(p(0, 0))
                    .straight(p(500, 500))
                    .straight(p(500, 0))
                    .straight(p(0, 500));
                course(t, line);
            }),
        ),
        (
            "the wall `wall` crosses or touches itself",
            Box::new(|t| {
                let line = Centreline::new(p(0, 0)).straight(p(500, 0));
                course(t, line.straight(p(0, 0)));
            }),
        ),
        (
            "the wall `wall` has a line with no parts",
            Box::new(|t| course(t, Centreline::new(p(0, 0)))),
        ),
        (
            "the wall `wall` has a curve through no points",
            Box::new(|t| course(t, Centreline::new(p(0, 0)).curve([]))),
        ),
        (
            "the wall `wall` passes the point 1 twice running",
            Box::new(|t| course(t, Centreline::new(p(0, 0)).straight(p(0, 0)))),
        ),
        (
            "the wall `wall` lies beyond the coordinate limit",
            Box::new(|t| course(t, Centreline::new(p(0, 0)).straight(p(i32::MAX, 0)))),
        ),
        (
            "the wall `wall` is around the grid, but the town has none",
            Box::new(|t| wall(t).course = WallCourse::AroundGrid { distance: 10 }),
        ),
        (
            "have no spacing",
            Box::new(|t| wall(t).towers.as_mut().unwrap().spacing = 0),
        ),
        (
            "is off the grid, so it has a start and an end, but no west end",
            Box::new(|t| t.region.gateways[0].at = Face::West.into()),
        ),
        (
            "the street `high` has two gateways at its start",
            Box::new(|t| t.region.gateways[1].at = GatewayPlace::Start),
        ),
    ];
    assert_refused(&walled(), cases);
}

#[test]
fn walls_that_do_not_fit_the_grid_are_refused() {
    fn along(town: &mut Town, from: Point, to: Point) {
        let line = Centreline::new(from).straight(to);
        town.wall = Some(Wall::along("wall", "town-wall", line, 20));
    }
    let cases: Vec<(&str, Change)> = vec![
        (
            "the street `west-street` crosses the wall `wall`",
            Box::new(|t| along(t, p(-300, 250), p(200, 250))),
        ),
        (
            "the wall `wall` runs through the block `south-west`",
            Box::new(|t| along(t, p(100, 100), p(400, 300))),
        ),
        (
            "the wall `wall` is not around the grid",
            Box::new(|t| {
                along(t, p(-300, 0), p(-300, 1000));
                let gate = Gate::new("market-street", Face::West, "gate");
                wall(t).gates.push(gate);
            }),
        ),
        (
            "has a gate at its crossing 1 of the wall `wall`, but the number of its crossings is 0",
            Box::new(|t| {
                along(t, p(-300, 0), p(-300, 1000));
                wall(t).gates.push(gate("market-street", 1));
            }),
        ),
    ];
    assert_refused(&sample(), cases);
}

#[test]
fn bridges_and_water_that_cannot_be_laid_out_are_refused() {
    /// Ends the street at `to`, which is past the second gate.
    fn end(town: &mut Town, to: Point) {
        town.ways[0].stretches[0].course = Course::Straight(to.into());
    }
    let cases: Vec<(&str, Change)> = vec![
        (
            "the street `high` crosses the water `river` 2100 dm along it, at its crossing 1, and \
             has no bridge there",
            Box::new(|t| t.ways[0].bridges.clear()),
        ),
        (
            "has a bridge at its crossing 2 of the water `river`, but the number of its crossings \
             is 1",
            Box::new(|t| {
                let bridge = Bridge::new("river", "bridge").crossing(2);
                t.ways[0].bridges.push(bridge);
            }),
        ),
        (
            "has two bridges at its crossing 1 of the water `river`",
            Box::new(|t| t.ways[0].bridges.push(Bridge::new("river", "footbridge"))),
        ),
        (
            "has a bridge over `lake`, which is not a line of open water of the town",
            Box::new(|t| t.ways[0].bridges.push(Bridge::new("lake", "bridge"))),
        ),
        (
            "has the work `paving` twice",
            Box::new(|t| t.ways[0].bridges[0].kind = "paving".into()),
        ),
        (
            "the junction `middle` is on the bridge of the street `high` over `river`",
            Box::new(|t| t.junctions.push(Junction::along("middle", "high", 2110))),
        ),
        (
            "the gate whose node is `high-3-gate-node` is on the bridge",
            Box::new(|t| {
                let line = Centreline::new(p(1620, 0)).straight(p(1620, 900));
                let wall = wall(t);
                wall.course = WallCourse::Along(line);
                wall.gates = vec![gate("high", 1).id("high-3-gate")];
            }),
        ),
        (
            "does not reach both banks",
            Box::new(|t| end(t, p(1600, 400))),
        ),
        (
            "does not reach both banks",
            Box::new(|t| {
                end(t, p(1620, 400));
                t.ways[0] = t.ways[0].clone().straight(p(2000, 600), 60, "road");
            }),
        ),
        (
            "the street `high` is in the water `river` 2050 dm along it, where it has no bridge",
            Box::new(|t| {
                end(t, p(1580, 400));
                t.ways[0].bridges.clear();
            }),
        ),
        (
            "the bridges of the street `high` over `river` and `channel` overlap",
            Box::new(|t| {
                let line = vec![p(1690, 0), p(1690, 900)];
                let site = WaterSite::Line { line, width: 100 };
                t.water.push(Water::new("river", site).id("channel"));
                t.ways[0].bridges.push(Bridge::new("channel", "bridge"));
            }),
        ),
        (
            "the water `river` has no width",
            Box::new(|t| {
                let centreline = Centreline::new(p(1600, 0)).straight(p(1600, 900));
                t.water[0].site = WaterSite::Along {
                    centreline,
                    width: 0,
                };
            }),
        ),
        (
            "the water `river` has a line with no parts",
            Box::new(|t| {
                t.water[0].site = WaterSite::Along {
                    centreline: Centreline::new(p(1600, 0)),
                    width: 20,
                };
            }),
        ),
        (
            "the water `water-2` is 2301 dm along the street `high`, which is 2300 dm long",
            Box::new(|t| {
                let site = WaterSite::Street {
                    street: "high".into(),
                    offset: 2301,
                    side: Side::Left,
                };
                t.water.push(Water::new("fountain", site));
            }),
        ),
    ];
    assert_refused(&walled(), cases);
}

/// Where the river of a random town runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum River {
    /// To the east of the wall.
    Outside,
    /// Under the wall and through the town, from south to north.
    NorthThrough,
    /// Under the wall and through the town, from west to east.
    EastThrough,
}

fn course_of_river(n: u64) -> River {
    match n % 4 {
        0 => River::NorthThrough,
        1 => River::EastThrough,
        _ => River::Outside,
    }
}

/// Whether the wall of the `n`th random town is closed.
fn is_closed(n: u64) -> bool {
    !matches!(n % 7, 0 | 3 | 5)
}

/// Whether the wall of the `n`th random town is open and ends beside the high street.
fn ends_at_street(n: u64) -> bool {
    matches!(n % 7, 0 | 3)
}

/// Whether the wall of the `n`th random town has a corner beside the gate to the south.
fn has_corner_at_gate(n: u64) -> bool {
    n.is_multiple_of(3)
}

/// A town around the junction `centre`, where a road from the north and one from the south meet the
/// high street, which runs east through it. The wall has eight parts of any slant, some of them
/// curved, or seven, and then it is open to the east. The high street crosses a closed wall twice, and
/// some open walls end beside it. In
/// some towns the wall has a corner beside the gate to the south. A river runs outside the wall to the
/// east, or cuts the town in two from south to north or from west to east. Strips of lots line all of
/// the streets, there is water in the high street, and some towns have a conduit across it.
fn random_town(n: u64) -> Town {
    let mut stream = Stream::new(Seed(1), n, 0, Purpose(6));
    let mut below = |bound: u32| stream.below(u64::from(bound)) as u32;
    // A point near `x` and `y`, by up to `reach` each way.
    let mut near = |x: i32, y: i32, reach: u32| {
        let mut off = || below(2 * reach + 1) as i32 - reach as i32;
        p(x + off(), y + off())
    };
    let west_bend = near(-300, 0, 150);
    let east_bend = near(400, 0, 100);
    let high = [
        near(-2200, 0, 300),
        west_bend,
        east_bend,
        near(2400, 0, 300),
    ];
    let south = [near(0, -2200, 300), near(100, -500, 100)];
    let north = near(0, 2200, 300);
    let directions = [
        (9, 4),
        (4, 9),
        (-4, 9),
        (-9, 4),
        (-9, -4),
        (-4, -9),
        (4, -9),
        (9, -4),
    ];
    let mut corners = directions.map(|(x, y)| near(110 * x, 110 * y, 150));
    if has_corner_at_gate(n) {
        // Where the road from the south crosses the wall, or up to 4 m from there.
        let (from, to) = (south[0], south[1]);
        let x = from.x + (to.x - from.x) * (-990 - from.y) / (to.y - from.y);
        corners[6] = near(x, -990, 40);
    }
    if ends_at_street(n) {
        // Both ends of the wall are up to 10 m from the middle of the high street there.
        let (from, to) = (east_bend, high[3]);
        let y = from.y + (to.y - from.y) * (990 - from.x) / (to.x - from.x);
        corners[0] = near(990, y + 50, 50);
        corners[7] = near(990, y - 50, 50);
    }
    let along = [-2600, -900, 900, 2600];
    let river = match course_of_river(n) {
        River::Outside => along.map(|y| near(1700, y, 150)),
        River::NorthThrough => along.map(|y| near(750, y, 100)),
        River::EastThrough => along.map(|x| near(x, 650, 100)),
    };
    let conduit = vec![near(-1500, -600, 200), near(1500, 300, 200)];

    let mut width = |least: u32, most: u32| least + below(most - least);
    let mut line = Centreline::new(corners[0]);
    let closed = is_closed(n);
    for corner in &corners[1..] {
        line = if width(0, 3) == 0 {
            line.curve([*corner])
        } else {
            line.straight(*corner)
        };
    }
    if closed {
        line = line.straight(corners[0]);
    }
    let mut wall = Wall::along("wall", "town-wall", line, width(10, 31))
        .towers("tower", width(150, 600))
        .gate(gate("high", 1))
        .gate(gate("north", 1))
        .gate(gate("south", 1));
    if closed {
        wall = wall.gate(gate("high", 2));
    }
    let (west, east) = (width(30, 110), width(30, 110));
    let mut ways = vec![
        Way::new("high", high[0])
            .straight(high[1], west, "road")
            .curve([high[2]], east, "road")
            .straight(high[3], east, "road"),
        Way::new("south", south[0])
            .straight(south[1], width(20, 80), "road")
            .curve(["centre"], width(20, 80), "road"),
        Way::new("north", "centre").straight(north, width(20, 80), "road"),
    ];
    // The high street, or the road to the north.
    let over = match course_of_river(n) {
        River::Outside | River::NorthThrough => 0,
        River::EastThrough => 2,
    };
    ways[over].bridges = vec![Bridge::new("river", "bridge")];
    let river = Centreline::new(river[0]).curve(river[1..].iter().copied());
    let river = WaterSite::Along {
        centreline: river,
        width: width(10, 150),
    };
    let fountain = WaterSite::Street {
        street: "high".into(),
        offset: width(0, 4000),
        side: [Side::Left, Side::Centre, Side::Right][width(0, 3) as usize],
    };
    let mut strips = Vec::new();
    let rows: [(&str, &[u32]); 3] = [("high", &[100, 2300]), ("south", &[100]), ("north", &[100])];
    for (way, starts) in rows {
        for &start in starts {
            for (side, name) in [(Side::Left, "left"), (Side::Right, "right")] {
                let start = start + width(0, 100);
                let along = (start, start + 13 * width(60, 100));
                let id = format!("{way}-{name}-{start}");
                let strip = Strip::new(id, way, side, along, width(100, 300));
                strips.push(strip.lots(vec![house(); 13]));
            }
        }
    }
    let mut water = vec![
        Water::new("river", river).id("river"),
        Water::new("fountain", fountain).id("fountain"),
    ];
    if n.is_multiple_of(5) {
        let site = WaterSite::Line {
            line: conduit,
            width: 6,
        };
        water.push(Water::new("aqueduct", site).id("conduit").conduit());
    }
    Town {
        junctions: vec![Junction::along("centre", "high", 1800 + width(0, 700))],
        ways,
        strips,
        wall: Some(wall),
        water,
        region: Region {
            gateways: vec![
                Gateway::new("high", GatewayPlace::Start, "road-gate"),
                Gateway::new("north", GatewayPlace::End, "road-gate"),
            ],
            ..Region::default()
        },
        ..Town::default()
    }
}

/// Asserts that every gate of `town` has a street through it, that no tower is in a street, that the
/// bridge is clear of the river at both ends, and that the fountain is in its street.
fn assert_crossings(town: &Town, n: u64) {
    let files = town.build().unwrap();
    let nodes = features(&files, "street-nodes");
    let node = |id: &serde_json::Value| {
        let node = nodes.iter().find(|node| node["id"] == *id).unwrap();
        point(&node["at"])
    };
    let mut streets: Vec<(Vec<Point>, u32)> = Vec::new();
    let mut bridges = Vec::new();
    for segment in features(&files, "street-segments") {
        let ends = [node(&segment["from"]), node(&segment["to"])];
        let line = [&ends[..1], &points(&segment["via"]), &ends[1..]].concat();
        if segment["works"] == json!(["bridge"]) {
            assert_eq!(line.len(), 2, "{n}: a bridge bends");
            bridges.push(ends);
        }
        let width = u32::try_from(segment["width"].as_u64().unwrap()).unwrap();
        streets.push((line, width));
    }
    let is_near = |line: &[Point], at: Point, reach: u32| {
        line.windows(2)
            .any(|w| squared_distance_to_segment(at, w[0], w[1]).is_within(reach))
    };
    let fortifications = features(&files, "fortifications");
    let gates = fortifications.iter().filter(|f| f["kind"] == "gate");
    let gates: Vec<_> = gates.map(|gate| &gate["id"]).collect();
    assert_eq!(gates.len(), town.wall.as_ref().unwrap().gates.len());
    for gate in gates {
        assert!(nodes.iter().any(|node| node["gate"] == *gate), "{n}");
    }
    let mut towers = 0;
    for tower in fortifications.iter().filter(|f| f["kind"] == "tower") {
        towers += 1;
        let at = point(&tower["at"]);
        let mut streets = streets.iter();
        // The line of a street is rounded at its nodes.
        let clear = !streets.any(|(line, width)| is_near(line, at, (width / 2).saturating_sub(1)));
        assert!(clear, "{n}: a tower at {at:?} is in a street");
    }
    assert!(towers > 0);
    let water = features(&files, "water");
    let river = water.iter().find(|water| water["id"] == "river").unwrap();
    let half = u32::try_from(river["width"].as_u64().unwrap() / 2).unwrap();
    assert_eq!(bridges.len(), 1);
    for end in bridges[0] {
        let line = points(&river["line"]);
        assert!(!is_near(&line, end, half.saturating_sub(1)), "{n}: {end:?}");
    }
    let fountain = water.iter().find(|w| w["id"] == "fountain").unwrap();
    let at = point(&fountain["at"]);
    let mut streets = streets.iter();
    assert!(
        streets.any(|(line, width)| is_near(line, at, width / 2 + 2)),
        "{n}: the fountain is off its street"
    );
}

/// Checks the first `count` of the random towns.
fn check_random_towns(count: u64) {
    let (mut built, mut shortened) = (0, 0);
    // How many towns were laid out of each kind in which faults are likeliest.
    let mut kinds: BTreeMap<&str, u64> = BTreeMap::new();
    for n in 0..count {
        let mut town = random_town(n);
        if let Err(message) = without_refused_strips(&mut town) {
            let known = [
                "does not reach both banks",
                "the number of its crossings is",
                "and has no gate there",
                "and has no bridge there",
                "crosses or touches itself",
                "is in the wall",
                "is on the bridge",
                "there is no junction",
                "right angle",
                "too tight",
                "bends inwards",
                "60 degrees",
                "less than 30 dm wide",
            ];
            assert!(known.iter().any(|k| message.contains(k)), "{n}: {message}");
            continue;
        }
        built += 1;
        let river = course_of_river(n);
        for (kind, is_one) in [
            ("a river from south to north", river == River::NorthThrough),
            ("a river from west to east", river == River::EastThrough),
            ("a corner at a gate", has_corner_at_gate(n)),
            ("an open wall that ends at a street", ends_at_street(n)),
            ("a street through two gates", {
                let mut gates = town.wall.iter().flat_map(|wall| &wall.gates);
                gates.any(|gate| gate.at == GatePlace::Crossing(2))
            }),
            ("a conduit", town.water.iter().any(|water| water.conduit)),
        ] {
            *kinds.entry(kind).or_default() += u64::from(is_one);
        }
        shortened += u64::from(!town.shortened().unwrap().is_empty());
        let found = findings(&town, true);
        assert!(found.is_empty(), "{n}: {found:#?}");
        assert_clear(&town);
        assert_crossings(&town, n);
    }
    assert!(built >= count / 2, "only {built} towns were laid out");
    for (kind, built) in kinds {
        assert!(built >= count / 20, "only {built} towns had {kind}");
    }
    assert!(
        shortened >= count / 2,
        "only {shortened} towns had a strip shortened"
    );
}

#[test]
fn random_towns_with_walls_gates_and_rivers_that_are_not_refused_validate() {
    check_random_towns(100);
}

#[test]
#[ignore = "a thousand towns, for the nightly run"]
fn many_random_towns_with_walls_gates_and_rivers_that_are_not_refused_validate() {
    check_random_towns(1000);
}
