//! Tests of reading trips and routes from the tables.

use tenure_core::query::piece_length;

use super::super::search::Search;
use super::super::zones::{MOST_FOOT_ZONES, Zones};
use super::*;

/// A trip of so many metres on level ground, where the level distance is the length.
fn metres(metres: u64) -> Option<Trip> {
    Some(Trip {
        level: metres,
        length: metres,
    })
}

/// A place `offset` along a segment from west to east that starts `start` along its row.
fn along(city: &PhysicalLayers, name: &str, start: i32, y: i32, offset: u32) -> Place {
    let segment = city.streets.segments.handle(name).unwrap();
    Place {
        site: Site::Segment(segment, offset),
        at: Point::new(start + offset as i32, y),
        aside: 0,
    }
}

#[test]
fn a_small_town_is_read_exactly() {
    // A square of 30 by 40 m, whose south side is paved and west side is slow.
    let mut draft = Draft::default();
    for (name, x, y) in [("a", 0, 0), ("b", 300, 0), ("c", 300, 400), ("d", 0, 400)] {
        draft.node(name, x, y);
    }
    draft.street("ab", "a", "b", "road");
    draft.street("ad", "a", "d", "road");
    draft.street("bc", "b", "c", "road");
    draft.street("dc", "d", "c", "road");
    let city = draft.finish();
    let network = network_with(&city, |name| SegmentState {
        works: match name {
            "ab" => 500,
            "ad" => 3000,
            _ => 1000,
        },
        ..OPEN
    });
    let travel = TravelTables::new(network, &plane(), None);
    let trip = |from: &Place, to: &Place| {
        let there = travel.trip(from, to);
        assert_eq!(there, travel.trip(to, from));
        there.map(|trip| (trip.level, trip.length))
    };
    let south = |offset| along(&city, "ab", 0, 0, offset);
    let north = |offset| along(&city, "dc", 0, 400, offset);
    // Along the segment, 20 m count as 10.
    assert_eq!(trip(&south(50), &south(250)), Some((10, 20)));
    // From 10 m along the south side to 10 m along the north: 20 m to `b`, which count as 10, 40 to
    // `c` and 20 back. The way by `a` counts as 5 + 120 + 10 m.
    assert_eq!(trip(&south(100), &north(100)), Some((70, 80)));
    let aside = Place {
        aside: 70,
        ..north(100)
    };
    assert_eq!(trip(&south(100), &aside), Some((77, 87)));
    let corner = at_node(&city, &travel, "d");
    assert_eq!(trip(&corner, &north(100)), Some((10, 10)));
    assert_eq!(trip(&corner, &corner), Some((0, 0)));

    let names = |from: &Place, to: &Place| {
        let segments = travel.route(from, to).unwrap().map(|arm| {
            let segment = travel.network().segments()[arm.segment as usize];
            let id = city.streets.segments.id(segment.handle).unwrap();
            id.to_string()
        });
        segments.collect::<Vec<_>>()
    };
    assert_eq!(names(&south(100), &north(100)), ["bc"]);
    assert_eq!(
        names(&corner, &at_node(&city, &travel, "a")),
        ["dc", "bc", "ab"]
    );
    assert!(names(&south(50), &south(250)).is_empty());
}

#[test]
fn a_far_trip_is_corrected_at_both_ends() {
    let city = long_street();
    let travel = travel(&city);
    let node = |n: i32| at_node(&city, &travel, &format!("a-{n:03}"));
    // Along one street the corrections are exact. The nodes 16 to 19 are a zone, and so are 101 to
    // 104, while 100 is alone.
    assert_eq!(travel.trip(&node(19), &node(100)), metres(81 * 16));
    assert_eq!(travel.trip(&node(100), &node(19)), metres(81 * 16));
    assert_eq!(travel.trip(&node(16), &node(104)), metres(88 * 16));

    // The way goes up to the first node of the other zone.
    let route: Vec<Arm> = travel.route(&node(19), &node(104)).unwrap().collect();
    let nodes: Vec<u32> = route.iter().map(|arm| arm.to).collect();
    assert_eq!(nodes, (20..=101).collect::<Vec<_>>());

    // From 4 m past the node 19, whose zone the place is in, the way does not go back to the node.
    let place = along(&city, "street-a-020", 19 * 160, 0, 40);
    let mut route = travel.route(&place, &node(104)).unwrap();
    assert_eq!(route.next().map(|arm| arm.to), Some(21));
    // The trip does count those 4 m twice, as the only end in the place's zone is behind it.
    assert_eq!(travel.trip(&place, &node(104)), metres(85 * 16 + 4));
}

#[test]
fn a_point_of_the_compass_without_zones_does_not_change_a_correction() {
    // A straight street of 100 nodes, 101 m apart, at a slope of 0.2. Its direction lies between two
    // points of the compass, and every far centre is nearest to the one on the axis.
    let mut draft = Draft::default();
    let name = |n: i32| format!("n-{n:03}");
    for n in 0..100 {
        draft.node(&name(n), 990 * n, 200 * n);
        if n > 0 {
            draft.street(&format!("s-{n:03}"), &name(n - 1), &name(n), "road");
        }
    }
    let city = draft.finish();
    let travel = TravelTables::new(network(&city), &plane(), Some(Grouping::Cells(400)));
    let nodes: Vec<Place> = (0..100)
        .map(|n| at_node(&city, &travel, &name(n)))
        .collect();
    for (i, from) in nodes.iter().enumerate() {
        for (j, to) in nodes.iter().enumerate() {
            assert_eq!(travel.trip(from, to), metres(101 * i.abs_diff(j) as u64));
        }
    }
}

#[test]
fn a_near_trip_along_a_line_without_ways_takes_the_detour_of_its_zones() {
    // Two zones side by side in cells of 20 m, on streets that take three times as long, and far
    // away a zone with ordinary streets along the lines that the trip from `b` to `d` lies between.
    let mut draft = Draft::default();
    for (name, x, y) in [
        ("a", 190, 210),
        ("b", 190, 390),
        ("c", 210, 210),
        ("d", 390, 210),
        ("e", 5010, 5190),
        ("f", 5190, 5010),
        ("g", 5190, 5115),
    ] {
        draft.node(name, x, y);
    }
    draft.street("ab", "a", "b", "road");
    draft.street("ac", "a", "c", "road");
    draft.street("cd", "c", "d", "road");
    draft.street("ef", "e", "f", "road");
    draft.street("eg", "e", "g", "road");
    let city = draft.finish();
    let network = network_with(&city, |name| SegmentState {
        works: if name.starts_with('e') { 1000 } else { 3000 },
        ..OPEN
    });
    let travel = TravelTables::new(network, &plane(), Some(Grouping::Cells(20)));
    let [b, d] = ["b", "d"].map(|name| at_node(&city, &travel, name));
    let trip = travel.trip(&b, &d).unwrap();
    assert_eq!(travel.trip(&d, &b), Some(trip));
    // The straight line is 26.9 m. The ways of the two zones to their centres, `a` and `c`, measure
    // 80 m, take as long as 240 and are 78.1 m in straight lines. The way itself takes as long as
    // 114 m.
    assert_eq!((trip.level, trip.length), (83, 28));
}
#[test]
fn a_near_trip_is_kept_within_the_limits_that_the_centres_give() {
    let city = river();
    let travel = travel(&city);
    let node = |row: &str, n: i32| at_node(&city, &travel, &format!("{row}-{n:03}"));
    assert_eq!(travel.trip(&node("a", 19), &node("a", 20)), metres(16));
    assert_eq!(travel.trip(&node("a", 16), &node("a", 19)), metres(48));

    // The banks are 30 m apart, and the bridge is at the node 0. The zones of the first three nodes
    // of each bank touch, with their centres at the node 1. From the node 2 of one bank the centre
    // is 16 m away, and from the other's 78, so they are at least 62 m apart. They are 94.
    assert_eq!(travel.trip(&node("a", 2), &node("b", 2)), metres(62));
    // The table holds the distance to a centre itself.
    assert_eq!(travel.trip(&node("a", 2), &node("b", 1)), metres(78));
    // Farther along, the zones don't touch, and the way over the bridge is read from their centres.
    assert_eq!(
        travel.trip(&node("a", 100), &node("b", 100)),
        metres(2 * 1600 + 30)
    );
}

#[test]
fn a_paved_way_may_be_shorter_than_the_straight_line() {
    let city = long_street();
    let paved = SegmentState { works: 800, ..OPEN };
    let network = network_with(&city, |_| paved);
    let travel = TravelTables::new(network, &plane(), None);
    let trip = |from: &str, to: &str| {
        let [from, to] = [from, to].map(|name| at_node(&city, &travel, name));
        travel.trip(&from, &to).unwrap()
    };
    // The nodes 16 to 19 are a zone.
    let near = trip("a-016", "a-018");
    assert_eq!((near.level, near.length), (26, 32));
    let far = trip("a-000", "a-500");
    assert_eq!((far.level, far.length), (6400, 8000));
}

#[test]
fn there_is_no_way_between_separate_parts() {
    let mut draft = Draft::default();
    add_row(&mut draft, "a", 300, 0);
    add_row(&mut draft, "b", 300, 300);
    let city = draft.finish();
    let travel = travel(&city);
    let [a, b] = ["a-007", "b-007"].map(|name| at_node(&city, &travel, name));
    assert_eq!(travel.trip(&a, &b), None);
    assert!(travel.route(&a, &b).is_none());

    let mut small = Draft::default();
    add_row(&mut small, "a", 2, 0);
    add_row(&mut small, "b", 2, 300);
    let city = small.finish();
    let travel = self::travel(&city);
    let [a, b] = ["a-000", "b-000"].map(|name| at_node(&city, &travel, name));
    assert_eq!(travel.trip(&a, &b), None);
}

#[test]
fn a_route_leaves_out_the_segments_that_its_places_are_on() {
    let city = long_street();
    let travel = travel(&city);
    let nodes = |from: &Place, to: &Place| {
        let route = travel.route(from, to).unwrap();
        route.map(|arm| arm.to).collect::<Vec<_>>()
    };
    // The place is 4 m past the node 19, in the zone of the nodes 16 to 19, and the way to it from
    // the east comes to the node 20 first. The nodes 101 to 104 are a zone.
    let place = along(&city, "street-a-020", 19 * 160, 0, 40);
    let node = at_node(&city, &travel, "a-104");
    assert_eq!(nodes(&node, &place), (20..=103).rev().collect::<Vec<_>>());
    assert_eq!(nodes(&place, &node), (21..=101).collect::<Vec<_>>());
}

#[test]
fn a_route_within_a_zone_does_not_leave_it() {
    // Two zones side by side in cells of 20 m: `a` and `b`, which a slow street joins, and `d` and
    // `e`. The shortest way from `b` to `a` is by `d`.
    let mut draft = Draft::default();
    for (name, x) in [("a", 100), ("b", 190), ("d", 210), ("e", 300)] {
        draft.node(name, x, 100);
    }
    draft.street("ab", "a", "b", "road");
    draft.street("ad", "a", "d", "road");
    draft.street("bd", "b", "d", "road");
    draft.street("de", "d", "e", "road");
    let city = draft.finish();
    let network = network_with(&city, |name| SegmentState {
        works: if name == "ab" { 5000 } else { 1000 },
        ..OPEN
    });
    let travel = TravelTables::new(network, &plane(), Some(Grouping::Cells(20)));
    let near_b = along(&city, "bd", 190, 100, 5);
    let near_a = along(&city, "ab", 100, 100, 30);
    for (from, to) in [(near_b, near_a), (near_a, near_b)] {
        assert_eq!(travel.route(&from, &to).unwrap().count(), 0);
    }
    // To the other zone, the way sets off along the place's own segment, and starts at its end.
    let e = at_node(&city, &travel, "e");
    assert_eq!(travel.route(&near_b, &e).unwrap().count(), 0);
}

#[test]
fn an_estimate_is_the_same_both_ways_and_within_reach_of_the_exact_distance() {
    let city = grid(30);
    let travel = travel(&city);
    let network = travel.network();
    let zones = Zones::new(network, &plane(), MOST_FOOT_ZONES, None);
    let mut search = Search::new(network.nodes().len());
    let mut next = vec![0; network.nodes().len()];
    let mut levels = |node: u32| {
        search.run(network, node, &mut next);
        search.level.clone()
    };
    // Every 37th node, with the distances from it, and the distance to its zone's centre.
    let places: Vec<(Place, Vec<u32>, u32)> = (0..network.nodes().len())
        .step_by(37)
        .map(|node| {
            let place = network.node_place(network.nodes()[node].handle).unwrap();
            let levels = levels(node as u32);
            let centre = zones.centres[usize::from(zones.of(node as u32).unwrap())];
            let reach = levels[centre as usize];
            (place, levels, reach)
        })
        .collect();
    for (from, levels, reach) in &places {
        for (to, _, other_reach) in &places {
            let there = travel.trip(from, to).unwrap().level;
            assert_eq!(there, travel.trip(to, from).unwrap().level);
            assert!(10 * there + 5 >= piece_length(from.at, to.at));
            // Neither the estimate nor the exact distance differs from that between the centres by
            // more than the places are from them. The tables are rounded to metres.
            let exact = levels[network.ends(to).unwrap()[0].node as usize];
            let error = (10 * there).abs_diff(exact.into());
            assert!(error <= u64::from(2 * (reach + other_reach) + 20));
        }
    }
}
