//! Tests of trips by cart and by boat.

use std::path::Path;

use tenure_core::layers::{LAYERS, Layers};
use tenure_core::table::Handle;

use super::super::search::{Nearest, Reach};
use super::super::zones::MOST_CARRIAGE_ZONES;
use super::*;

/// The state of a segment that is named for its kind: `road`, `path`, which carts can't use, or
/// `canal`, with a number.
pub(super) fn state(name: &str) -> SegmentState {
    match name.split('-').next().unwrap() {
        "path" => SegmentState {
            carts: false,
            ..OPEN
        },
        "canal" => SegmentState {
            way: Way::Water,
            carts: false,
            ..OPEN
        },
        _ => OPEN,
    }
}

/// The networks of a city on level ground whose gateways are at the nodes `gateways`.
pub(super) fn travel_in(
    city: &PhysicalLayers,
    gateways: &[&str],
    state: impl Fn(&str) -> SegmentState,
) -> CityTravel {
    travel_with(city, gateways, state, LevyPoints::default())
}

/// The same with levy points.
pub(super) fn travel_with(
    city: &PhysicalLayers,
    gateways: &[&str],
    state: impl Fn(&str) -> SegmentState,
    levies: LevyPoints,
) -> CityTravel {
    let gateways: Vec<_> = gateways.iter().map(|name| node(city, name)).collect();
    let state = |segment| state(city.streets.segments.id(segment).unwrap().as_str());
    CityTravel::new(
        &city.streets,
        &level_ground(),
        plane(),
        &gateways,
        state,
        levies,
        Groupings::default(),
    )
}

pub(super) fn node(city: &PhysicalLayers, name: &str) -> Handle<StreetNode> {
    city.streets.nodes.handle(name).unwrap()
}

/// The place at a node, whatever network it is on.
pub(super) fn at(city: &PhysicalLayers, name: &str) -> Place {
    let node = node(city, name);
    Place {
        site: Site::Node(node),
        at: city.streets.nodes.get(node).unwrap().1.0,
        aside: 0,
    }
}

/// The place `offset` along a segment, at the point `x`, `y`.
pub(super) fn on(city: &PhysicalLayers, segment: &str, offset: u32, x: i32, y: i32) -> Place {
    Place {
        site: Site::Segment(city.streets.segments.handle(segment).unwrap(), offset),
        at: Point::new(x, y),
        aside: 0,
    }
}

fn trip(level: u64, length: u64) -> Option<Trip> {
    Some(Trip { level, length })
}

/// Draws nodes at points, and segments named for their kinds between them.
pub(super) fn draw(nodes: &[(&str, i32, i32)], segments: &[(&str, &str, &str)]) -> PhysicalLayers {
    let mut draft = Draft::default();
    for &(name, x, y) in nodes {
        draft.node(name, x, y);
    }
    for &(name, from, to) in segments {
        draft.street(name, from, to, "road");
    }
    draft.finish()
}

/// A road of 100 m from `a` to `c` by `b`, 40 m from `a`; a path from `b` 30 m north to `d`;
/// and a road from `d` 20 m north to `e` that joins no other.
fn hill() -> PhysicalLayers {
    draw(
        &[
            ("a", 0, 0),
            ("b", 400, 0),
            ("c", 1000, 0),
            ("d", 400, 300),
            ("e", 400, 500),
        ],
        &[
            ("path-1", "b", "d"),
            ("road-1", "a", "b"),
            ("road-2", "b", "c"),
            ("road-3", "d", "e"),
        ],
    )
}

#[test]
fn a_cart_goes_round_by_road_where_a_porter_takes_the_path() {
    // From `a` to `c` the path is 50 m. The road is 70 m, of which 30 m count as 60.
    let city = draw(
        &[("a", 0, 0), ("b", 0, 400), ("c", 300, 400), ("d", 700, 400)],
        &[
            ("path-1", "a", "c"),
            ("road-1", "a", "b"),
            ("road-2", "b", "c"),
            ("road-3", "c", "d"),
        ],
    );
    let travel = travel_in(&city, &["a"], |name| match name {
        "road-2" => SegmentState {
            works: 2000,
            ..OPEN
        },
        _ => state(name),
    });
    let (a, d) = (at(&city, "a"), at(&city, "d"));
    assert_eq!(travel.by_land(ByLand::Foot, &a, &d), trip(90, 90));
    assert_eq!(travel.by_land(ByLand::Cart, &a, &d), trip(140, 110));
    assert_eq!(travel.by_land(ByLand::Cart, &d, &a), trip(140, 110));
    // A path that is closed keeps nobody out, so carts use the foot network.
    let shut = travel_in(&city, &["a"], |name| match name {
        "path-1" => SegmentState {
            way: Way::Closed,
            ..state(name)
        },
        _ => OPEN,
    });
    assert_eq!(shut.groupings().cart, None);
    assert_eq!(travel.groupings().cart, Some(Grouping::Nodes));
    for by in [ByLand::Foot, ByLand::Cart] {
        assert_eq!(shut.by_land(by, &a, &d), trip(110, 110));
    }
}

#[test]
fn a_place_that_carts_do_not_reach_has_a_cart_end() {
    let city = hill();
    let travel = travel_in(&city, &["a"], state);
    let cart = |from: &Place, to: &Place| {
        let there = travel.by_land(ByLand::Cart, from, to);
        assert_eq!(there, travel.by_land(ByLand::Cart, to, from));
        there
    };
    let (a, b) = (at(&city, "a"), at(&city, "b"));
    let path = on(&city, "path-1", 100, 400, 100);
    // 10 m down the path and 40 along the road, and 7 m from the street to the door.
    assert_eq!(cart(&path, &a), trip(50, 50));
    let set_back = Place { aside: 70, ..path };
    assert_eq!(cart(&set_back, &a), trip(57, 57));
    // The road from `d` to `e` joins no other road, so what is on it has its cart end at `b` too.
    let cut_off = on(&city, "road-3", 50, 400, 350);
    assert_eq!(cart(&cut_off, &a), trip(75, 75));
    assert_eq!(cart(&at(&city, "e"), &b), trip(50, 50));
    // By way of the cart end that they share.
    assert_eq!(cart(&cut_off, &path), trip(45, 45));
    // Two places on one segment go along it, wherever it is.
    assert_eq!(
        cart(&path, &on(&city, "path-1", 250, 400, 250)),
        trip(15, 15)
    );
    assert_eq!(
        cart(&cut_off, &on(&city, "road-3", 150, 400, 450)),
        trip(10, 10)
    );
}

#[test]
fn a_trip_uses_the_cart_end_that_makes_it_shortest() {
    // Roads of 40 m from `a` to `b` and 30 m on to `c`, and a path of 50 m from `a` to `c`.
    let city = draw(
        &[("a", 0, 0), ("b", 0, 400), ("c", 300, 400)],
        &[
            ("path-1", "a", "c"),
            ("road-1", "a", "b"),
            ("road-2", "b", "c"),
        ],
    );
    let travel = travel_in(&city, &["a"], state);
    let cart = |from: &Place, to: &Place| {
        let there = travel.by_land(ByLand::Cart, from, to);
        assert_eq!(there, travel.by_land(ByLand::Cart, to, from));
        there
    };
    // 30 m from `a` and 20 m from `c`, to places 1 m along the road from each.
    let path = on(&city, "path-1", 300, 180, 240);
    assert_eq!(cart(&path, &on(&city, "road-1", 10, 0, 10)), trip(31, 31));
    assert_eq!(
        cart(&path, &on(&city, "road-2", 290, 290, 400)),
        trip(21, 21)
    );
}

#[test]
fn a_cart_goes_along_a_segment_from_a_node_at_its_end() {
    let city = hill();
    let travel = travel_in(&city, &["a"], state);
    let cart = |from: &Place, to: &Place| {
        let there = travel.by_land(ByLand::Cart, from, to);
        assert_eq!(there, travel.by_land(ByLand::Cart, to, from));
        there
    };
    let (d, e) = (at(&city, "d"), at(&city, "e"));
    let path = on(&city, "path-1", 290, 400, 290);
    assert_eq!(cart(&e, &e), trip(0, 0));
    assert_eq!(cart(&d, &e), trip(20, 20));
    assert_eq!(cart(&d, &path), trip(1, 1));
    assert_eq!(cart(&d, &Place { aside: 70, ..path }), trip(8, 8));
    // Where there is no cart network to go to, that is no way either.
    let none = travel_in(&city, &["a"], |_| state("path"));
    for (from, to) in [(&e, &e), (&d, &path), (&path, &d)] {
        assert_eq!(none.by_land(ByLand::Cart, from, to), None);
    }

    // A square of 40 by 30 m, less one side, with a path across it.
    let city = draw(
        &[("a", 0, 0), ("b", 0, 400), ("c", 300, 400)],
        &[
            ("path-1", "a", "c"),
            ("road-1", "a", "b"),
            ("road-2", "b", "c"),
        ],
    );
    let slow = |slow: &'static str| {
        move |name: &str| SegmentState {
            works: if name == slow { 10_000 } else { 1000 },
            ..state(name)
        }
    };
    // From `b` to a place 1 m before `c`, a porter goes by the path, which a cart can't use.
    let (b, c) = (at(&city, "b"), at(&city, "c"));
    let travel = travel_in(&city, &["a"], slow("road-2"));
    let house = on(&city, "road-2", 290, 290, 400);
    assert_eq!(travel.by_land(ByLand::Foot, &b, &house), trip(100, 91));
    assert_eq!(travel.by_land(ByLand::Cart, &b, &house), trip(290, 29));
    // From `c` to a place 10 m from `a` on the path, the roads are quicker if the path is slow.
    let travel = travel_in(&city, &["a"], slow("path-1"));
    let house = on(&city, "path-1", 100, 60, 80);
    assert_eq!(travel.by_land(ByLand::Cart, &c, &house), trip(170, 80));
}

#[test]
fn the_parts_that_count_keep_their_zones_among_many_that_are_cut_off() {
    // A road of 50 m from `a` to `b`, a path from there to `e` and a canal of 40 m to `h`, among 260
    // roads and 260 canals of three nodes that join nothing.
    let mut draft = Draft::default();
    for (name, x, y) in [("a", 0, 0), ("b", 500, 0), ("e", 500, 100), ("h", 900, 0)] {
        draft.node(name, x, y);
    }
    draft.street("canal-main", "b", "h", "road");
    draft.street("path-main", "b", "e", "road");
    draft.street("road-main", "a", "b", "road");
    for (kind, south) in [("canal", 1000), ("road", 20_000)] {
        for n in 0..260 {
            let node = |at: i32| format!("{kind}-{n:03}-{at}");
            for at in 0..3 {
                draft.node(&node(at), 100 * at, south + 20 * n);
                if at > 0 {
                    let street = format!("{kind}-{n:03}-to-{at}");
                    draft.street(&street, &node(at - 1), &node(at), "road");
                }
            }
        }
    }
    let city = draft.finish();
    let travel = travel_in(&city, &["a", "h"], state);
    let groupings = travel.groupings();
    assert_eq!(groupings.cart, Some(Grouping::Nodes));
    assert_eq!(groupings.water, Some(Grouping::Nodes));
    let [a, e, h] = ["a", "e", "h"].map(|name| at(&city, name));
    assert_eq!(travel.by_land(ByLand::Cart, &a, &e), trip(60, 60));
    assert_eq!(travel.by_boat(ByLand::Cart, &a, &h), boat(50, 40, 0));
}

#[test]
fn carts_go_to_the_parts_of_their_network_with_gateways_or_to_the_largest() {
    let city = hill();
    let from_path = |gateways: &[&str]| {
        let travel = travel_in(&city, gateways, state);
        let path = on(&city, "path-1", 100, 400, 100);
        ["a", "e"].map(|to| travel.by_land(ByLand::Cart, &path, &at(&city, to)))
    };
    // With no gateway it is the part of three nodes. The cart end of `e` is then `b`.
    assert_eq!(from_path(&[]), [trip(50, 50), trip(60, 60)]);
    // `d` is 20 m from the place, and the cart end of `a` is `d` as well.
    assert_eq!(from_path(&["e"]), [trip(90, 90), trip(40, 40)]);
    // With both, the path joins the two parts, and each trip goes by the end that leads to its own.
    assert_eq!(from_path(&["a", "e"]), [trip(50, 50), trip(40, 40)]);
    // No road leads from one part to the other.
    let travel = travel_in(&city, &["a", "e"], state);
    let (a, e) = (at(&city, "a"), at(&city, "e"));
    assert_eq!(travel.by_land(ByLand::Cart, &a, &e), None);
}

#[test]
fn an_empty_cart_network_gives_no_way() {
    let city = hill();
    let travel = travel_in(&city, &["a"], |_| state("path"));
    let (a, c) = (at(&city, "a"), at(&city, "c"));
    assert_eq!(travel.by_land(ByLand::Foot, &a, &c), trip(100, 100));
    assert_eq!(travel.by_land(ByLand::Cart, &a, &c), None);
    let [near, far] = [100, 200].map(|x| on(&city, "road-1", x, x as i32, 0));
    assert_eq!(travel.by_land(ByLand::Cart, &near, &far), None);
}

#[test]
fn equally_near_nodes_and_ways_are_chosen_by_identifier() {
    // `m` is 50 m from `a` and from `b`. From `n` to `m` the slow street of 30 m takes as long as
    // the 90 m by `k`.
    let city = draw(
        &[
            ("a", 1000, 0),
            ("b", 0, 0),
            ("k", 500, 600),
            ("m", 500, 0),
            ("n", 500, 300),
        ],
        &[
            ("s-1", "m", "b"),
            ("s-2", "m", "a"),
            ("s-3", "n", "m"),
            ("s-4", "m", "k"),
            ("s-5", "k", "n"),
        ],
    );
    let network = network_with(&city, |name| SegmentState {
        works: if name == "s-3" { 3000 } else { 1000 },
        ..OPEN
    });
    let nearest = Nearest::new(&network, &[0, 1]);
    let reach = |node, level, length| {
        Some(Reach {
            node,
            level,
            length,
            levies: 0,
        })
    };
    assert_eq!(nearest.get(0), reach(0, 0, 0));
    assert_eq!(nearest.get(3), reach(0, 500, 500));
    assert_eq!(nearest.get(4), reach(0, 1400, 800));
    assert_eq!(Nearest::new(&network, &[]).get(4), None);
}

/// A canal of 200 m from `p` to `r` by `q`, halfway. A road of 30 m leads from `p` to `a`, a path
/// of 30 m from `q` to `b`, and a road of 40 m from `r` to `c`. A road of 100 m joins `a` to `b`,
/// and another joins `b` to `c`.
pub(super) fn canal() -> PhysicalLayers {
    draw(
        &[
            ("a", 0, 300),
            ("b", 1000, 300),
            ("c", 2000, 400),
            ("p", 0, 0),
            ("q", 1000, 0),
            ("r", 2000, 0),
        ],
        &[
            ("canal-1", "p", "q"),
            ("canal-2", "q", "r"),
            ("path-1", "q", "b"),
            ("road-1", "a", "p"),
            ("road-2", "a", "b"),
            ("road-3", "c", "r"),
            ("road-4", "b", "c"),
        ],
    )
}

fn boat(to_landing: u64, on_water: u64, from_landing: u64) -> Option<BoatTrip> {
    let trip = |metres| Trip {
        level: metres,
        length: metres,
    };
    Some(BoatTrip {
        to_landing: trip(to_landing),
        on_water: trip(on_water),
        from_landing: trip(from_landing),
    })
}

#[test]
fn goods_go_by_boat_between_the_landings_nearest_on_the_land_network() {
    let city = canal();
    let travel = travel_in(&city, &[], state);
    let (a, b, c) = (at(&city, "a"), at(&city, "b"), at(&city, "c"));
    let by = |by, from: &Place, to: &Place| travel.by_boat(by, from, to);
    for land in [ByLand::Foot, ByLand::Cart] {
        assert_eq!(by(land, &a, &c), boat(30, 200, 40));
        assert_eq!(by(land, &c, &a), boat(40, 200, 30));
    }
    // From 30 m along the road from `a`, `p` is 60 m away, with 5 m to the door.
    let house = Place {
        aside: 50,
        ..on(&city, "road-2", 300, 300, 300)
    };
    assert_eq!(by(ByLand::Cart, &house, &c), boat(65, 200, 40));
    // Only the path leads to the landing at `q`, so a cart from `b` goes to `p`.
    assert_eq!(by(ByLand::Foot, &b, &c), boat(30, 100, 40));
    assert_eq!(by(ByLand::Cart, &b, &c), boat(130, 200, 40));
    // What is on the path goes by its cart end, at `b`. What is at a landing needs no cart.
    let path = on(&city, "path-1", 200, 1000, 200);
    assert_eq!(by(ByLand::Cart, &path, &c), boat(140, 200, 40));
    assert_eq!(by(ByLand::Cart, &at(&city, "q"), &c), boat(0, 100, 40));
    // Both use the landing at `p`.
    assert_eq!(by(ByLand::Foot, &a, &house), None);
    // Nobody goes along the canal on land.
    let dry = travel_in(&city, &[], |name| match name {
        "canal-1" | "canal-2" => SegmentState {
            way: Way::Closed,
            ..state(name)
        },
        _ => state(name),
    });
    assert_eq!(dry.by_boat(ByLand::Foot, &a, &c), None);
    assert_eq!(
        (dry.groupings().water, dry.groupings().foot),
        (None, Some(Grouping::Nodes))
    );
}

#[test]
fn a_landing_on_a_cut_off_piece_of_road_is_not_used_by_carts() {
    // `p` is at the end of a road of 20 m to `b`, from which only a path of 10 m leads on to `c`.
    // From `c` the road leads 200 m to `d`, on the canal at its other end.
    let nodes = [("b", 0, 200), ("c", 0, 300), ("d", 2000, 300), ("p", 0, 0)];
    let roads = [
        ("canal-1", "p", "d"),
        ("path-1", "b", "c"),
        ("road-1", "p", "b"),
        ("road-2", "c", "d"),
    ];
    let city = draw(&nodes, &roads);
    let travel = travel_in(&city, &["d"], state);
    let (b, c, d) = (at(&city, "b"), at(&city, "c"), at(&city, "d"));
    // The canal measures √(2000² + 300²) dm.
    assert_eq!(travel.by_boat(ByLand::Foot, &c, &d), boat(30, 202, 0));
    // By cart, `b` and `c` have the landing at `d`, as `d` itself has.
    assert_eq!(travel.by_boat(ByLand::Cart, &c, &d), None);
    assert_eq!(travel.by_boat(ByLand::Cart, &b, &d), None);

    // If the canal ends short of `d`, no landing is left for carts from `c`.
    let nodes = [nodes.as_slice(), &[("q", 1000, 0), ("r", 1000, 100)]].concat();
    let roads = [
        ("canal-1", "p", "q"),
        ("path-1", "b", "c"),
        ("path-2", "q", "r"),
        ("road-1", "p", "b"),
        ("road-2", "c", "d"),
    ];
    let city = draw(&nodes, &roads);
    let travel = travel_in(&city, &["d"], state);
    let (c, q) = (at(&city, "c"), at(&city, "q"));
    assert_eq!(travel.by_boat(ByLand::Foot, &c, &q), boat(30, 100, 0));
    assert_eq!(travel.by_boat(ByLand::Cart, &c, &q), None);
}

#[test]
fn a_cart_goes_along_its_segment_to_a_landing_at_the_end() {
    // From `b` to the landing at `l` a path is 30 m, and the road by `k` 90 m.
    let city = draw(
        &[("b", 0, 300), ("k", 400, 0), ("l", 0, 0), ("m", 1000, 900)],
        &[
            ("canal-1", "l", "m"),
            ("path-1", "l", "b"),
            ("road-1", "k", "l"),
            ("road-2", "b", "k"),
        ],
    );
    let travel = travel_in(&city, &["m"], state);
    let (b, m) = (at(&city, "b"), at(&city, "m"));
    // The canal measures √(1000² + 900²) dm.
    let path = on(&city, "path-1", 290, 0, 290);
    assert_eq!(travel.by_boat(ByLand::Cart, &path, &m), boat(29, 135, 0));
    assert_eq!(travel.by_boat(ByLand::Cart, &b, &m), boat(90, 135, 0));
}

#[test]
fn a_landing_may_be_nearer_by_the_farther_cart_end() {
    // The landing `p` is 10 m by road from `a`, and 80 m from `b`. A path of 30 m joins the two.
    let city = draw(
        &[
            ("a", 0, 0),
            ("b", 0, 300),
            ("k", 400, 0),
            ("m", 100, 900),
            ("p", 100, 0),
        ],
        &[
            ("canal-1", "p", "m"),
            ("path-1", "a", "b"),
            ("road-1", "a", "p"),
            ("road-2", "p", "k"),
            ("road-3", "k", "b"),
        ],
    );
    let travel = travel_in(&city, &["m"], state);
    // `b` is 10 m away, and `a` 20 m.
    let path = on(&city, "path-1", 200, 0, 200);
    let boat_from = travel.by_boat(ByLand::Cart, &path, &at(&city, "m"));
    assert_eq!(boat_from, boat(30, 90, 0));
}

#[test]
fn a_gateway_on_the_water_is_a_landing_and_its_part_the_one_that_counts() {
    // `sea` is on no land. The canal from `x` to `z` by `y` has more nodes and no gateway.
    let city = draw(
        &[
            ("a", 0, 0),
            ("b", 100, 0),
            ("sea", 0, 900),
            ("x", 200, 0),
            ("y", 200, 500),
            ("z", 200, 900),
        ],
        &[
            ("canal-1", "a", "sea"),
            ("canal-2", "x", "y"),
            ("canal-3", "y", "z"),
            ("road-1", "a", "b"),
            ("road-2", "b", "x"),
        ],
    );
    let (sea, x) = (at(&city, "sea"), at(&city, "x"));
    let travel = travel_in(&city, &["sea"], state);
    assert_eq!(travel.by_boat(ByLand::Foot, &sea, &x), boat(0, 90, 20));
    assert_eq!(travel.by_land(ByLand::Foot, &sea, &x), None);
    // Without the gateway the longer canal counts, whose only landing is `x`.
    let inland = travel_in(&city, &[], state);
    assert_eq!(inland.by_boat(ByLand::Foot, &sea, &x), None);
    // With one on each, both count, and no water joins them.
    let both = travel_in(&city, &["sea", "z"], state);
    assert_eq!(both.by_boat(ByLand::Foot, &sea, &x), None);
}

#[test]
fn slope_and_crowding_do_not_change_a_way_on_water() {
    let city = draw(&[("a", 0, 0), ("b", 1000, 0)], &[("canal-1", "a", "b")]);
    let terrain = tenure_core::layers::terrain::Terrain {
        spot_heights: [(0, 0), (1000, 2000)]
            .map(|(x, height)| tenure_core::layers::terrain::SpotHeight {
                at: Point::new(x, 0),
                height,
            })
            .to_vec(),
        ..Default::default()
    };
    let heights = HeightGrid::bake(plane(), &terrain).unwrap();
    let crowded = |way| {
        move |_| SegmentState {
            way,
            works: 1100,
            band: Band::Full,
            ..OPEN
        }
    };
    let water = Network::water(&city.streets, &heights, &[], crowded(Way::Water)).unwrap();
    assert_eq!(water.segments()[0].level, 1100);
    let land = Network::foot(&city.streets, &heights, crowded(Way::Land));
    assert!(land.segments()[0].level > 2105);
    assert!(Network::water(&city.streets, &heights, &[], crowded(Way::Land)).is_none());
}

#[test]
fn the_storage_order_of_segments_changes_nothing() {
    let city = canal();
    let mut moved = canal();
    // Four segments are taken out, and put back where others of them were.
    let segments = &mut moved.streets.segments;
    let taken = ["road-2", "path-1", "canal-1", "road-1"].map(|name| {
        let handle = segments.handle(name).unwrap();
        let row = segments.get(handle).unwrap();
        segments.remove(handle).unwrap();
        (id(name), row)
    });
    for (name, row) in taken {
        segments.insert(name, row).unwrap();
    }
    let slots = |city: &PhysicalLayers| {
        let index = city.streets.segments.index();
        index.iter().map(|(_, at)| at.slot()).collect::<Vec<_>>()
    };
    assert_ne!(slots(&city), slots(&moved));
    let trips = |city: &PhysicalLayers| {
        let travel = travel_in(city, &["c"], state);
        let mut places: Vec<Place> = ["a", "b", "c", "p", "q", "r"]
            .map(|name| at(city, name))
            .to_vec();
        places.push(on(city, "path-1", 200, 1000, 200));
        places.push(on(city, "road-2", 300, 300, 300));
        let mut trips = Vec::new();
        for (from, to) in places
            .iter()
            .flat_map(|a| places.iter().map(move |b| (a, b)))
        {
            for by in [ByLand::Foot, ByLand::Cart] {
                trips.push((travel.by_land(by, from, to), travel.by_boat(by, from, to)));
            }
        }
        trips
    };
    assert_eq!(trips(&city), trips(&moved));
}

#[test]
fn a_large_cart_network_has_at_most_250_zones() {
    let mut draft = Draft::default();
    add_row(&mut draft, "a", 600, 0);
    draft.node("up", 0, 300);
    draft.street("path-1", "a-000", "up", "road");
    let city = draft.finish();
    let travel = travel_in(&city, &["a-000"], state);
    let groupings = travel.groupings();
    assert_ne!(groupings.foot, groupings.cart);
    let network = Network::cart(&city.streets, &level_ground(), &[], |segment| {
        state(city.streets.segments.id(segment).unwrap().as_str())
    });
    let tables = TravelTables::with_zones(network.unwrap(), plane(), MOST_CARRIAGE_ZONES, None);
    assert_eq!(Some(tables.grouping()), groupings.cart);
    // From `up` to the other end of the street: 30 m to its cart end and 599 streets of 16 m.
    let cart = travel.by_land(ByLand::Cart, &at(&city, "up"), &at(&city, "a-599"));
    assert_eq!(cart, trip(9614, 9614));
}

#[test]
fn a_mode_goes_by_cart_if_it_has_capital() {
    let ruleset = ruleset();
    let modes = &ruleset.mechanisms.markets.carriage.as_ref().unwrap().modes;
    let by = ["ox-cart", "drove"].map(|mode| ByLand::of(modes.get(mode).unwrap()));
    assert_eq!(by, [ByLand::Cart, ByLand::Foot]);
}

#[test]
fn carts_are_kept_out_of_the_lane_of_a_reference_town() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ruleset = Ruleset::read_dir(&root.join("rulesets/high-medieval-france")).unwrap();
    let town = root.join("cities/high-medieval-france");
    let mut document = ParsedDocument::read_dir(&town, &LAYERS).unwrap();
    let town = Layers::load(&mut document).unwrap();
    let streets = &town.physical.streets;
    let gateways = &town.region.gateways;
    let nodes = gateways
        .iter()
        .map(|gateway| gateways.get(gateway).unwrap().1.node);
    let nodes: Vec<_> = nodes.collect();
    let state = |segment| {
        let (_, row) = streets.segments.get(segment).unwrap();
        let works = row.works.iter();
        let works: Vec<_> = works
            .map(|kind| Work {
                kind,
                condition: 1000,
            })
            .collect();
        SegmentState::new(&ruleset.mechanisms, &row.kind, &works, Band::Free, |_| true)
    };
    let heights = level_ground();
    let levies = LevyPoints::new(&ruleset.mechanisms, &town.physical, state);
    let travel = CityTravel::new(
        streets,
        &heights,
        plane(),
        &nodes,
        state,
        levies,
        Groupings::default(),
    );
    assert!(travel.groupings().cart.is_some() && travel.groupings().water.is_none());

    // The lane is 60 m long. From 10 m along it a cart goes back to the corner, and then as far as
    // from the corner itself.
    let lane = on(&town.physical, "well-lane-1", 100, 1607, 771);
    let corner = at(&town.physical, "well-corner");
    let end = at(&town.physical, "well-lane-end");
    let level = |by, from: &Place, to: &Place| travel.by_land(by, from, to).unwrap().level;
    let gate = travel.foot().network().node_place(nodes[0]).unwrap();
    let from_corner = level(ByLand::Cart, &corner, &gate);
    let from_lane = level(ByLand::Cart, &lane, &gate);
    assert!(from_lane.abs_diff(from_corner + 10) <= 1);
    assert_eq!(level(ByLand::Foot, &corner, &end), 60);
    assert!(level(ByLand::Cart, &corner, &end) > 60);

    // The main street goes through the wall at both ends, by gates that take a toll.
    let ends =
        ["market-street-node-1", "market-street-node-11"].map(|name| at(&town.physical, name));
    let gates = ["market-street-1-gate", "market-street-2-gate"];
    let gates = gates.map(|name| LevyPoint::Gate {
        gate: town.physical.fortifications.handle(name).unwrap(),
        work: id("gate"),
    });
    for by in [ByLand::Foot, ByLand::Cart] {
        let passed = travel.levies_by_land(by, &ends[0], &ends[1]).unwrap();
        assert_eq!(passed, [&gates[0], &gates[1]]);
        let inside = travel.levies_by_land(by, &lane, &corner).unwrap();
        assert!(inside.is_empty());
    }
}
