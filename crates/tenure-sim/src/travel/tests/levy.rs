//! Tests of the levy points that goods pass, and of how they divide zones.

use std::path::Path;

use tenure_core::layers::fortifications::{Fortification, FortificationRecord};

use super::super::levy::join;
use super::super::tables::Tables;
use super::super::zones::Zones;
use super::carriage::{at, canal, draw, node, on, state, travel_with};
use super::*;

impl Draft {
    /// Adds a gate that stands at a point.
    fn gate(&mut self, name: &str, x: i32, y: i32) {
        let record = FortificationRecord {
            kind: id("gate"),
            on: None,
            at: Some(Point::new(x, y)),
            line: None,
            width: None,
            ring: None,
        };
        self.add::<Fortification>(id(name), record);
    }

    /// Adds a path that joins nothing. Carts can't use it, so the city has a cart network of its own.
    fn path_apart(&mut self) {
        self.node("x", 90_000, 90_000);
        self.node("y", 90_000, 90_300);
        self.street("path-apart", "x", "y", "road");
    }
}

/// Gates with the names that the tests give them, which are those of their nodes.
fn walls() -> PhysicalLayers {
    let mut draft = Draft::default();
    for name in ["a", "a-300", "b", "g", "h", "p", "r"] {
        draft.gate(name, 0, 0);
    }
    for n in 150..156 {
        draft.gate(&format!("a-{n}"), 0, 0);
    }
    draft.finish()
}

/// The levy points at the nodes `gates`, and of works on segments.
fn points(city: &PhysicalLayers, gates: &[&str], works: &[(&str, &str)]) -> LevyPoints {
    let (walls, mut points) = (walls(), LevyPoints::default());
    for name in gates {
        let gate = walls.fortifications.handle(*name).unwrap();
        points.add_gate(node(city, name), gate, id("gate"));
    }
    for &(segment, work) in works {
        let segment = city.streets.segments.handle(segment).unwrap();
        points.add_work(segment, id(work));
    }
    points
}

/// The names of levy points: a gate, a segment with its work, or a kind of leg.
fn names(city: &PhysicalLayers, points: Vec<&LevyPoint>) -> Vec<String> {
    let walls = walls();
    let name = |point: &LevyPoint| match point {
        LevyPoint::Gate { gate, .. } => walls.fortifications.id(*gate).unwrap().to_string(),
        LevyPoint::Work { segment, work } => {
            format!("{} {work}", city.streets.segments.id(*segment).unwrap())
        }
        LevyPoint::Leg { kind } => kind.to_string(),
    };
    points.into_iter().map(name).collect()
}

/// The levy points of a trip by land.
fn by_land(
    city: &PhysicalLayers,
    travel: &CityTravel,
    by: ByLand,
    from: &Place,
    to: &Place,
) -> Vec<String> {
    names(city, travel.levies_by_land(by, from, to).unwrap())
}

#[test]
fn the_ruleset_and_the_state_of_the_segments_decide_the_points() {
    let ruleset = ruleset();
    let mut draft = Draft::default();
    for (name, x) in [("a", 0), ("b", 1000), ("c", 2000), ("d", 3000), ("e", 4000)] {
        draft.node(name, x, 0);
    }
    for (name, from, to, kind, works) in [
        ("s-1", "a", "b", "river", vec![]),
        ("s-2", "b", "c", "river", vec![id("paving"), id("bridge")]),
        ("s-3", "c", "d", "road", vec![id("paving")]),
        ("s-4", "d", "e", "river", vec![]),
    ] {
        let record = StreetSegmentRecord {
            from: id(from),
            to: id(to),
            kind: id(kind),
            works,
            rank: None,
            width: 40,
            via: Vec::new(),
        };
        draft.add::<StreetSegment>(id(name), record);
    }
    let city = draft.finish();
    let state = |segment| {
        let (_, row) = city.streets.segments.get(segment).unwrap();
        let works = row.works.iter();
        let works = works.map(|kind| Work {
            kind,
            condition: 1000,
        });
        let works: Vec<_> = works.collect();
        SegmentState::new(&ruleset.mechanisms, &row.kind, &works, Band::Free, |_| true)
    };
    // The bridge makes `s-2` a road, which owes no toll as a river, and there is no toll for paving.
    let segment = |name: &str| city.streets.segments.handle(name).unwrap();
    let mut expected = LevyPoints::default();
    expected.add_leg(segment("s-1"), &id("river"));
    expected.add_work(segment("s-2"), id("bridge"));
    expected.add_leg(segment("s-4"), &id("river"));
    assert_eq!(LevyPoints::new(&ruleset.mechanisms, &city, state), expected);
}

#[test]
fn goods_pass_the_points_of_their_way_in_order() {
    // A straight road of three streets, with a gate at `g` and two tolled works beyond it.
    let city = draw(
        &[("a", 0, 0), ("c", 1000, 0), ("d", 1500, 0), ("g", 500, 0)],
        &[
            ("road-1", "a", "g"),
            ("road-2", "g", "c"),
            ("road-3", "c", "d"),
        ],
    );
    let works = [("road-2", "bridge"), ("road-2", "causeway")];
    let travel = travel_with(&city, &["a"], state, points(&city, &["g"], &works));
    let passed = |from: &Place, to: &Place| by_land(&city, &travel, ByLand::Foot, from, to);
    let [a, c, d, g] = ["a", "c", "d", "g"].map(|name| at(&city, name));
    let both = ["road-2 bridge", "road-2 causeway"];
    assert_eq!(passed(&a, &d), ["g", both[0], both[1]]);
    assert_eq!(passed(&d, &a), [both[0], both[1], "g"]);
    // The gate is passed at the end of a way and at its start, and once by what stays there.
    assert_eq!(passed(&a, &g), ["g"]);
    assert_eq!(passed(&g, &d), ["g", both[0], both[1]]);
    assert_eq!(passed(&g, &g), ["g"]);
    let near = on(&city, "road-1", 400, 400, 0);
    let bridge = on(&city, "road-2", 100, 600, 0);
    assert_eq!(passed(&near, &d), ["g", both[0], both[1]]);
    // Goods go only part of the way over the bridge that one of the places is on.
    assert_eq!(passed(&near, &bridge), ["g"]);
    let none: [&str; 0] = [];
    assert_eq!(passed(&bridge, &d), none);
    assert_eq!(passed(&bridge, &c), none);
    assert_eq!(passed(&bridge, &on(&city, "road-2", 400, 900, 0)), none);
    assert_eq!(passed(&a, &near), none);
}

#[test]
fn the_points_of_a_cart_are_those_of_the_ways_to_its_cart_ends_too() {
    // Roads from `a` to `b`, and a path on from there by `e` to `f`, over a footbridge.
    let city = draw(
        &[("a", 0, 0), ("b", 500, 0), ("e", 500, 300), ("f", 500, 600)],
        &[
            ("path-1", "b", "e"),
            ("path-2", "e", "f"),
            ("road-1", "a", "b"),
        ],
    );
    let points = points(&city, &["b"], &[("path-1", "footbridge")]);
    let travel = travel_with(&city, &["a"], state, points);
    let passed = |from: &Place, to: &Place| by_land(&city, &travel, ByLand::Cart, from, to);
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|name| at(&city, name));
    let bridge = "path-1 footbridge";
    // Both the way to the cart end and the way on from it have the gate at `b`.
    for beyond in [&e, &f, &on(&city, "path-2", 100, 500, 400)] {
        assert_eq!(passed(beyond, &a), [bridge, "b"]);
        assert_eq!(passed(&a, beyond), ["b", bridge]);
    }
    // Along one segment, to a node or from it.
    let on_bridge = on(&city, "path-1", 100, 500, 100);
    assert_eq!(passed(&b, &on_bridge), ["b"]);
    assert_eq!(passed(&on_bridge, &a), ["b"]);
    assert_eq!(passed(&b, &e), ["b", bridge]);
    assert_eq!(passed(&e, &b), [bridge, "b"]);
    assert_eq!(passed(&b, &b), ["b"]);
    let none: [&str; 0] = [];
    assert_eq!(passed(&f, &f), none);
}

#[test]
fn of_equal_ways_the_points_are_those_of_the_one_that_is_measured() {
    // A path of 52 m from `a` to `c`. To `b` a slow road of 20 m leads from `a`, and one of 48 m that
    // takes as long from `c`.
    let city = draw(
        &[("a", 0, 0), ("b", 0, 200), ("c", 480, 200)],
        &[
            ("path-1", "a", "c"),
            ("road-1", "a", "b"),
            ("road-2", "b", "c"),
        ],
    );
    let slow = |name: &str| SegmentState {
        works: if name == "road-1" { 2400 } else { 1000 },
        ..state(name)
    };
    let works = [("road-1", "bridge"), ("road-2", "causeway")];
    let travel = travel_with(&city, &["a"], slow, points(&city, &[], &works));
    let b = at(&city, "b");
    let trips = |offset| {
        let place = on(&city, "path-1", offset, 240, 100);
        let there = travel.by_land(ByLand::Cart, &place, &b).unwrap();
        let back = travel.by_land(ByLand::Cart, &b, &place).unwrap();
        let passed = [
            by_land(&city, &travel, ByLand::Cart, &place, &b),
            by_land(&city, &travel, ByLand::Cart, &b, &place),
        ];
        (there.length, back.length, passed)
    };
    let bridge = || vec!["road-1 bridge".to_owned()];
    let causeway = || vec!["road-2 causeway".to_owned()];
    // From the middle of the path both ways are as long, and the first cart end is taken.
    assert_eq!(trips(260), (46, 46, [bridge(), bridge()]));
    assert_eq!(trips(262), (74, 74, [causeway(), causeway()]));
}

#[test]
fn a_trip_by_boat_passes_a_point_where_its_ways_meet_once() {
    let city = canal();
    let mut levies = points(&city, &["p", "r"], &[("road-3", "bridge")]);
    for name in ["canal-1", "canal-2"] {
        levies.add_leg(city.streets.segments.handle(name).unwrap(), &id("canal"));
    }
    let travel = travel_with(&city, &[], state, levies);
    let passed = |by, from: &Place, to: &Place| {
        let levies = travel.levies_by_boat(by, from, to).unwrap();
        [levies.to_landing, levies.on_water, levies.from_landing].map(|part| names(&city, part))
    };
    let [a, b, c, p] = ["a", "b", "c", "p"].map(|name| at(&city, name));
    let parts =
        |parts: [&[&str]; 3]| parts.map(|part| part.iter().map(|s| (*s).to_owned()).collect());
    let expected: [Vec<String>; 3] = parts([&["p"], &["canal", "r"], &["road-3 bridge"]]);
    for by in [ByLand::Foot, ByLand::Cart] {
        assert_eq!(passed(by, &a, &c), expected);
        // From the landing itself, the gate is first passed by boat.
        let expected: [Vec<String>; 3] = parts([&[], &["p", "canal", "r"], &["road-3 bridge"]]);
        assert_eq!(passed(by, &p, &c), expected);
    }
    let expected: [Vec<String>; 3] = parts([&["road-3 bridge", "r"], &["canal", "p"], &[]]);
    assert_eq!(passed(ByLand::Cart, &c, &a), expected);
    // A porter takes the path to the landing at `q`.
    let expected: [Vec<String>; 3] = parts([&[], &["canal", "r"], &["road-3 bridge"]]);
    assert_eq!(passed(ByLand::Foot, &b, &c), expected);
}

#[test]
fn no_zone_lies_on_both_sides_of_a_toll() {
    // The gate is at the node 300, and the bridge between the nodes 99 and 100.
    let city = long_street();
    let levies = points(&city, &["a-300"], &[("street-a-100", "bridge")]);
    let network = network(&city).with_levies(&levies);
    let zones = Zones::new(&network, &plane(), 500, None);
    assert!(matches!(zones.grouping, Grouping::Cells(_)));
    let zone = |node| zones.of(node).unwrap();
    let gate = zone(300);
    assert!((0..600).all(|node| (zone(node) == gate) == (node == 300)));
    // The zones on either side of the gate touch, and so do those at the ends of the bridge.
    assert_ne!(zone(299), zone(301));
    assert!(zones.near_position(zone(299), zone(301)).is_some());
    assert_ne!(zone(99), zone(100));
    assert!(zones.near_position(zone(99), zone(100)).is_some());

    let travel = travel_with(&city, &[], |_| OPEN, levies);
    let passed = |from: &Place, to: &Place| by_land(&city, &travel, ByLand::Foot, from, to);
    let [west, before, after, east] =
        ["a-010", "a-299", "a-301", "a-590"].map(|name| at(&city, name));
    assert_eq!(passed(&west, &east), ["street-a-100 bridge", "a-300"]);
    assert_eq!(passed(&east, &west), ["a-300", "street-a-100 bridge"]);
    assert_eq!(passed(&before, &after), ["a-300"]);
    // A house 1 m from the gate belongs to the streets on its own side.
    let house = on(&city, "street-a-301", 10, 48_010, 0);
    let none: [&str; 0] = [];
    assert_eq!(passed(&house, &east), none);
    assert_eq!(passed(&house, &before), ["a-300"]);
    let foot = travel.by_land(ByLand::Foot, &before, &after).unwrap();
    assert_eq!((foot.level, foot.length), (32, 32));
}

#[test]
fn levy_points_do_not_divide_zones_if_there_would_be_too_many() {
    let city = long_street();
    let streets: Vec<String> = (1..600).map(|n| format!("street-a-{n:03}")).collect();
    let works: Vec<_> = streets
        .iter()
        .map(|name| (name.as_str(), "bridge"))
        .collect();
    let network = network(&city).with_levies(&points(&city, &[], &works));
    let zones = |most, kept| Zones::new(&network, &plane(), most, kept);
    // The zones are those of a street without tolls.
    let undivided = zones(500, None);
    assert_eq!(undivided.grouping, Grouping::Undivided(17));
    assert_eq!(undivided.count(), 493);
    assert_eq!(zones(500, Some(undivided.grouping)), undivided);
    // With only one toll left there is room to divide zones again, in cells of the same size.
    let one = network_with(&city, |_| OPEN).with_levies(&points(&city, &[], &works[..1]));
    let again = Zones::new(&one, &plane(), 500, Some(undivided.grouping));
    assert_eq!(again.grouping, Grouping::Cells(17));
    assert_ne!(again.of(0), again.of(1));
    // With room for them there is a zone for each node, whatever the size of the cells.
    let divided = zones(550, Some(Grouping::Cells(100)));
    assert_eq!(
        (divided.grouping, divided.count()),
        (Grouping::Cells(100), 600)
    );
}

/// A loaded run makes its tables again from the grouping that was saved, and an unbroken run keeps
/// those that it has, so the zones must be the same.
#[test]
fn zones_made_again_from_any_grouping_that_was_kept_are_the_same() {
    let again = |network: &Network, most: usize, first: &Zones| {
        let again = Zones::new(network, &plane(), most, Some(first.grouping));
        assert_eq!(again, *first, "at most {most} zones");
    };
    // One street of 200 nodes, and 40 streets apart of 2 nodes, with a toll on every other street.
    let mut row = Draft::default();
    add_row(&mut row, "a", 200, 0);
    let mut apart = Draft::default();
    for n in 0..40 {
        add_row(&mut apart, &format!("r-{n:02}"), 2, 2000 * n);
    }
    let [row, apart] = [row, apart].map(Draft::finish);
    let tolled = |city: &PhysicalLayers| {
        let mut levies = LevyPoints::default();
        for (_, segment) in city.streets.segments.index().iter().step_by(2) {
            levies.add_work(segment, id("bridge"));
        }
        network(city).with_levies(&levies)
    };
    let (free, tolls) = (network(&row), tolled(&row));

    // More zones than are allowed, but not a tenth more.
    let cells = Grouping::Cells(40);
    let count = |network, kept| Zones::new(network, &plane(), 1000, Some(kept)).count();
    // Without tolls the cells have the zones that they have when tolls don't divide them.
    let undivided = count(&free, cells);
    for (network, kept, count) in [
        (&free, Grouping::Nodes, 200),
        (&tolls, Grouping::Nodes, 200),
        (&free, cells, undivided),
        (&tolls, cells, count(&tolls, cells)),
        (&tolls, Grouping::Undivided(40), undivided),
    ] {
        let most = count - 1;
        let first = Zones::new(network, &plane(), most, Some(kept));
        assert_eq!((first.grouping, first.count()), (kept, count));
        again(network, most, &first);
    }

    // Groupings that are chosen, or that take the place of one that is kept.
    let kept = [
        None,
        Some(Grouping::Nodes),
        Some(cells),
        Some(Grouping::Undivided(40)),
        Some(Grouping::Undivided(10_000)),
    ];
    let mut kinds = [false; 3];
    for network in [free, tolls, network(&apart), tolled(&apart)] {
        for most in [20, 60, 90, 150, 250] {
            for kept in kept {
                let first = Zones::new(&network, &plane(), most, kept);
                again(&network, most, &first);
                let kind = match first.grouping {
                    Grouping::Nodes => 0,
                    Grouping::Cells(_) => 1,
                    Grouping::Undivided(_) => 2,
                };
                kinds[kind] = true;
            }
        }
    }
    assert_eq!(kinds, [true; 3]);
}

#[test]
fn the_lists_have_the_points_on_the_way_that_the_next_steps_give() {
    let city = grid(30);
    let streets = &city.streets;
    let mut walls = Draft::default();
    for (name, _) in streets.nodes.index().iter() {
        walls.gate(name.as_str(), 0, 0);
    }
    let walls = walls.finish();
    let mut levies = LevyPoints::default();
    for (index, (name, node)) in streets.nodes.index().iter().enumerate() {
        if index % 41 == 7 {
            let gate = walls.fortifications.handle(name.as_str()).unwrap();
            levies.add_gate(node, gate, id("gate"));
        }
    }
    for (index, (_, segment)) in streets.segments.index().iter().enumerate() {
        if index % 13 == 5 {
            levies.add_work(segment, id("bridge"));
        }
    }
    let network = network(&city).with_levies(&levies);
    let tables = Tables::new(&network, Zones::new(&network, &plane(), 200, None));
    let tolls = network.tolls();
    let mut some = false;
    for to in 0..tables.zones.count() as u16 {
        for from in 0..tables.zones.count() as u16 {
            let mut node = tables.zones.centres[usize::from(from)];
            let mut passed: Vec<u32> = tolls.at_node(node).into_iter().collect();
            while let Some(next) = tables.next(node, to) {
                let arm = network.arms(node)[next];
                passed.extend(tolls.on_segment(arm.segment));
                passed.extend(tolls.at_node(arm.to));
                node = arm.to;
            }
            some |= passed.len() > 2;
            assert_eq!(tables.levies(from, to), passed);
        }
    }
    assert!(some);
}

#[test]
fn a_gate_with_a_node_at_each_face_of_the_wall_is_one_point() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ruleset = Ruleset::read_dir(&root.join("rulesets/high-medieval-france")).unwrap();
    let mut draft = Draft::default();
    draft.gate("g", 520, 0);
    for (name, x, gate) in [
        ("a", 0, None),
        ("b", 1000, None),
        ("face-1", 500, Some(id("g"))),
        ("face-2", 540, Some(id("g"))),
    ] {
        let at = Point::new(x, 0);
        draft.add::<StreetNode>(id(name), StreetNodeRecord { gate, at });
    }
    draft.street("road-1", "a", "face-1", "road");
    draft.street("road-2", "face-1", "face-2", "road");
    draft.street("road-3", "face-2", "b", "road");
    let city = draft.finish();
    let levies = LevyPoints::new(&ruleset.mechanisms, &city, |_| OPEN);
    let travel = travel_with(&city, &["a"], state, levies);
    let gate = LevyPoint::Gate {
        gate: city.fortifications.handle("g").unwrap(),
        work: id("gate"),
    };
    let (a, b) = (at(&city, "a"), at(&city, "b"));
    let inside = on(&city, "road-2", 20, 520, 0);
    for by in [ByLand::Foot, ByLand::Cart] {
        for (from, to) in [(&a, &b), (&b, &a), (&a, &inside), (&inside, &b)] {
            assert_eq!(travel.levies_by_land(by, from, to).unwrap(), [&gate]);
        }
    }
}

/// A street of 302 nodes from `a-000` to `h`, 16 m apart but for the last 60 m, `lane`, from `g`; and
/// one of 300 nodes that goes on from there, `b-000` to `b-299`, 16 m apart.
fn street_through_a_wall() -> PhysicalLayers {
    let mut draft = Draft::default();
    add_row(&mut draft, "a", 300, 0);
    draft.node("g", 48_000, 0);
    draft.node("h", 48_600, 0);
    draft.street("street-g", "a-299", "g", "road");
    draft.street("lane", "g", "h", "road");
    for n in 0..300 {
        let name = format!("b-{n:03}");
        draft.node(&name, 48_760 + 160 * n, 0);
        let from = if n == 0 {
            "h".to_owned()
        } else {
            format!("b-{:03}", n - 1)
        };
        draft.street(&format!("street-{name}"), &from, &name, "road");
    }
    draft.path_apart();
    draft.finish()
}

/// Checks trips on foot and by cart both ways: the distance within a metre, and the levy points.
fn check(city: &PhysicalLayers, travel: &CityTravel, trips: &[(&Place, &Place, u64, &[&str])]) {
    let groupings = travel.groupings();
    for grouping in [groupings.foot, groupings.cart] {
        assert!(matches!(grouping, Some(Grouping::Cells(_))));
    }
    for by in [ByLand::Foot, ByLand::Cart] {
        for &(from, to, level, points) in trips {
            for (from, to) in [(from, to), (to, from)] {
                let trip = travel.by_land(by, from, to).unwrap();
                assert!(
                    trip.level.abs_diff(level) <= 1 && trip.length.abs_diff(level) <= 1,
                    "{trip:?} is not {level} m"
                );
                assert_eq!(by_land(city, travel, by, from, to), points);
            }
        }
    }
}

#[test]
fn a_house_beside_a_gate_is_left_by_the_gate_or_by_the_street_inside() {
    let city = street_through_a_wall();
    let travel = travel_with(&city, &[], state, points(&city, &["h"], &[]));
    // The house is 1 m from the gate and 59 m from the zone that it belongs to.
    let house = on(&city, "lane", 590, 48_590, 0);
    let far = on(&city, "street-b-031", 40, 53_600, 0);
    let near = on(&city, "street-b-000", 10, 48_610, 0);
    let (inside, corner) = (at(&city, "a-200"), at(&city, "g"));
    let trips: [(&Place, &Place, u64, &[&str]); 4] = [
        (&house, &far, 501, &["h"]),
        (&house, &near, 2, &["h"]),
        (&house, &inside, 1659, &[]),
        (&house, &corner, 59, &[]),
    ];
    check(&city, &travel, &trips);

    let network = travel.foot().network();
    let first = |to: &Place| {
        let arm = travel.foot().route(&house, to).unwrap().next().unwrap();
        let segment = network.segments()[arm.segment as usize].handle;
        city.streets.segments.id(segment).unwrap().to_string()
    };
    assert_eq!(first(&far), "street-b-000");
    assert_eq!(first(&inside), "street-g");
}

#[test]
fn between_two_gates_goods_pass_the_one_that_they_leave_by() {
    let city = street_through_a_wall();
    let travel = travel_with(&city, &[], state, points(&city, &["g", "h"], &[]));
    // The house is 1 m from the first gate and 59 m from the second.
    let house = on(&city, "lane", 10, 48_010, 0);
    let [west, beside, far, near] =
        ["a-200", "a-299", "b-030", "b-001"].map(|name| at(&city, name));
    let trips: [(&Place, &Place, u64, &[&str]); 4] = [
        (&house, &far, 555, &["h"]),
        (&house, &near, 91, &["h"]),
        (&house, &west, 1601, &["g"]),
        (&house, &beside, 17, &["g"]),
    ];
    check(&city, &travel, &trips);
}

#[test]
fn a_distance_rounded_to_metres_does_not_send_goods_back_through_a_gate() {
    // From `g`, 0.3 m from the house, it is 110.4 m to `c` and counts as 110 m. From `n`, 59.5 m
    // from the house, it is 50.6 m and counts as 51 m. So the way by `g` is 0.2 m shorter in the
    // table, although it goes back past the house.
    let city = draw(
        &[("a", 0, 0), ("c", 1604, 0), ("g", 500, 0), ("n", 1098, 0)],
        &[
            ("road-1", "a", "g"),
            ("road-2", "g", "n"),
            ("road-3", "n", "c"),
        ],
    );
    let travel = travel_with(&city, &["a"], state, points(&city, &["g"], &[]));
    let house = on(&city, "road-2", 3, 503, 0);
    let (a, c) = (at(&city, "a"), at(&city, "c"));
    let none: [&str; 0] = [];
    for by in [ByLand::Foot, ByLand::Cart] {
        assert_eq!(by_land(&city, &travel, by, &house, &c), none);
        assert_eq!(by_land(&city, &travel, by, &c, &house), none);
        assert_eq!(by_land(&city, &travel, by, &house, &a), ["g"]);
        assert_eq!(by_land(&city, &travel, by, &a, &house), ["g"]);
    }
}

#[test]
fn a_trip_has_each_point_once_over_all_its_parts() {
    let mut passed = vec![4, 2];
    join(&mut passed, [3, 2, 5, 4]);
    assert_eq!(passed, [4, 2, 3, 5]);

    // Every street has a toll, so that they don't divide the zones of the cart network. A path leads
    // to a house from each of six gates' nodes, which are not all at the centres of their zones.
    let mut draft = Draft::default();
    add_row(&mut draft, "a", 300, 0);
    for n in 150..156 {
        draft.node(&format!("house-{n}"), 160 * n, 300);
        let (from, to) = (format!("a-{n}"), format!("house-{n}"));
        draft.street(&format!("path-{n}"), &from, &to, "road");
    }
    let city = draft.finish();
    let streets: Vec<String> = (1..300).map(|n| format!("street-a-{n:03}")).collect();
    let works: Vec<_> = streets
        .iter()
        .map(|name| (name.as_str(), "bridge"))
        .collect();
    let gates: Vec<String> = (150..156).map(|n| format!("a-{n}")).collect();
    let gates: Vec<&str> = gates.iter().map(String::as_str).collect();
    let travel = travel_with(&city, &["a-000"], state, points(&city, &gates, &works));
    let grouping = travel.groupings().cart;
    assert!(matches!(grouping, Some(Grouping::Undivided(_))));
    for gate in gates {
        let house = at(&city, &gate.replace('a', "house"));
        for to in ["a-000", "a-299"] {
            let mut passed = by_land(&city, &travel, ByLand::Cart, &house, &at(&city, to));
            assert!(passed.iter().any(|point| point == gate));
            let points = passed.len();
            passed.sort();
            passed.dedup();
            assert_eq!(passed.len(), points);
        }
    }
}

/// The networks of a city whose nodes are grouped by cells of `side` metres. The city has a path
/// apart, so that it has a cart network of its own.
fn zoned(city: &PhysicalLayers, levies: LevyPoints, side: u32) -> CityTravel {
    let grouping = Some(Grouping::Cells(side));
    let kept = Groupings {
        foot: grouping,
        cart: grouping,
        water: None,
    };
    let heights = level_ground();
    let travel = CityTravel::new(
        &city.streets,
        &heights,
        &plane(),
        &[],
        |segment| state(city.streets.segments.id(segment).unwrap().as_str()),
        levies,
        kept,
    );
    assert_eq!(travel.groupings(), kept);
    travel
}

#[test]
fn a_trip_to_a_gate_may_leave_by_the_farther_end_of_its_street() {
    // The house is 45 m from `z`, whose zone also has `u`, from which a street of 100 m leads to the
    // gate. It is 55 m from `w`, which is 5 m from the gate.
    let city = draw(
        &[
            ("g", 1000, 50),
            ("u", 0, 30),
            ("w", 1000, 0),
            ("x", 90_000, 90_000),
            ("y", 90_000, 90_300),
            ("z", 0, 0),
        ],
        &[
            ("road-1", "z", "w"),
            ("road-2", "w", "g"),
            ("road-3", "z", "u"),
            ("road-4", "u", "g"),
            ("path-apart", "x", "y"),
        ],
    );
    let travel = zoned(&city, points(&city, &["g"], &[]), 20);
    let zones = [("u", "z"), ("w", "z")].map(|(a, b)| {
        let network = travel.foot().network();
        let zones = Zones::new(network, &plane(), 500, Some(Grouping::Cells(20)));
        let [a, b] = [a, b].map(|name| zones.of(network.node(node(&city, name)).unwrap()));
        a == b
    });
    assert_eq!(zones, [true, false]);
    let house = on(&city, "road-1", 450, 450, 0);
    let gate = at(&city, "g");
    for by in [ByLand::Foot, ByLand::Cart] {
        for (from, to) in [(&house, &gate), (&gate, &house)] {
            let level = travel.by_land(by, from, to).unwrap().level;
            assert!((55..=60).contains(&level), "{level} m");
            assert_eq!(by_land(&city, &travel, by, from, to), ["g"]);
        }
    }
}

#[test]
fn a_house_in_a_lane_to_a_gate_goes_inside_without_a_toll() {
    // The lane is 60 m long, from the gate to `i`, and goes on 20 m to `j`.
    let city = draw(
        &[
            ("g", 0, 0),
            ("i", 600, 0),
            ("j", 800, 0),
            ("x", 90_000, 90_000),
            ("y", 90_000, 90_300),
        ],
        &[
            ("path-apart", "x", "y"),
            ("road-1", "g", "i"),
            ("road-2", "i", "j"),
        ],
    );
    let travel = zoned(&city, points(&city, &["g"], &[]), 15);
    let house = on(&city, "road-1", 300, 300, 0);
    let shop = on(&city, "road-2", 100, 700, 0);
    let gate = at(&city, "g");
    let trips: [(&Place, &Place, u64, &[&str]); 2] =
        [(&house, &shop, 40, &[]), (&house, &gate, 30, &["g"])];
    check(&city, &travel, &trips);
}

#[test]
fn a_house_on_a_bridge_does_not_owe_the_toll_of_another() {
    // Two bridges of 100 m join two banks. The way between the middles of the banks is by the second.
    let city = draw(
        &[
            ("a", 0, 0),
            ("b", 0, 1000),
            ("c", 400, 0),
            ("d", 400, 1000),
            ("e", 700, 0),
            ("f", 700, 1000),
            ("x", 90_000, 90_000),
            ("y", 90_000, 90_300),
        ],
        &[
            ("bank-1", "a", "c"),
            ("bank-2", "c", "e"),
            ("bank-3", "b", "d"),
            ("bank-4", "d", "f"),
            ("bridge-1", "a", "b"),
            ("bridge-2", "e", "f"),
            ("path-apart", "x", "y"),
        ],
    );
    let works = [("bridge-1", "bridge"), ("bridge-2", "bridge")];
    let travel = zoned(&city, points(&city, &[], &works), 80);
    // The house is 40 m along the first bridge.
    let house = on(&city, "bridge-1", 400, 0, 400);
    let [b, c, d] = ["b", "c", "d"].map(|name| at(&city, name));
    let none: [&str; 0] = [];
    assert_eq!(by_land(&city, &travel, ByLand::Foot, &house, &b), none);
    let trips: [(&Place, &Place, u64, &[&str]); 3] = [
        (&house, &d, 100, &[]),
        (&house, &c, 80, &[]),
        (&c, &d, 160, &["bridge-2 bridge"]),
    ];
    check(&city, &travel, &trips);
}

#[test]
fn a_house_at_the_very_end_of_its_path_does_not_go_back_along_it() {
    // The house is at the end of a path that comes to `a` from a gate, 30 m away, where another path
    // goes on.
    let city = draw(
        &[("a", 0, 0), ("b", 0, 500), ("g", 300, 0), ("h", 300, 200)],
        &[
            ("path-1", "a", "g"),
            ("path-2", "g", "h"),
            ("road-1", "a", "b"),
        ],
    );
    let travel = travel_with(&city, &["b"], state, points(&city, &["g"], &[]));
    let house = on(&city, "path-1", 300, 300, 0);
    let b = at(&city, "b");
    let none: [&str; 0] = [];
    for (from, to) in [(&house, &b), (&b, &house)] {
        let trip = travel.by_land(ByLand::Cart, from, to).unwrap();
        assert_eq!((trip.level, trip.length), (80, 80));
        assert_eq!(by_land(&city, &travel, ByLand::Cart, from, to), none);
    }

    // The same on the way to a landing, at the end of the road from `a` to `p`.
    let city = canal();
    let travel = travel_with(&city, &[], state, points(&city, &["a"], &[]));
    let house = on(&city, "road-1", 0, 0, 300);
    for by in [ByLand::Foot, ByLand::Cart] {
        let trip = travel.by_boat(by, &house, &at(&city, "c")).unwrap();
        assert_eq!((trip.to_landing.level, trip.to_landing.length), (30, 30));
        let levies = travel.levies_by_boat(by, &house, &at(&city, "c")).unwrap();
        assert_eq!(names(&city, levies.to_landing), none);
    }
}

#[test]
fn points_are_in_the_order_in_which_goods_first_pass_them() {
    let city = draw(
        &[("a", 0, 0), ("c", 1000, 0), ("d", 1500, 0), ("g", 500, 0)],
        &[
            ("road-1", "a", "g"),
            ("road-2", "g", "c"),
            ("road-3", "c", "d"),
        ],
    );
    let mut levies = points(&city, &["g"], &[("road-2", "bridge")]);
    for name in ["road-1", "road-3"] {
        levies.add_leg(city.streets.segments.handle(name).unwrap(), &id("road"));
    }
    let travel = travel_with(&city, &["a"], state, levies);
    let passed = |from: &str, to: &str| {
        let (from, to) = (at(&city, from), at(&city, to));
        by_land(&city, &travel, ByLand::Foot, &from, &to)
    };
    assert_eq!(passed("a", "d"), ["road", "g", "road-2 bridge"]);
    assert_eq!(passed("d", "a"), ["road", "road-2 bridge", "g"]);
}

#[test]
fn a_house_just_inside_a_gate_crosses_the_town_without_a_toll() {
    // A lane of 60 m leads in from the gate to `n`, in a zone with `m`. A street goes east from each
    // of them, and one goes west from the gate, all with a node every 100 m.
    let mut draft = Draft::default();
    draft.node("g", 3000, 0);
    draft.node("m", 3600, 400);
    draft.node("n", 3600, 0);
    draft.street("lane", "g", "n", "road");
    draft.street("street", "m", "n", "road");
    for (row, start, x, step, y, count) in [
        ("p", "n", 3600, 1000, 0, 5),
        ("q", "m", 3600, 1000, 400, 5),
        ("w", "g", 3000, -1000, 0, 3),
    ] {
        let mut from = start.to_owned();
        for n in 1..=count {
            let to = format!("{row}-{n}");
            draft.node(&to, x + step * n, y);
            draft.street(&format!("street-{to}"), &from, &to, "road");
            from = to;
        }
    }
    draft.path_apart();
    let city = draft.finish();
    let travel = zoned(&city, points(&city, &["g"], &[]), 50);
    // The house is 1 m inside the gate. The way from `n` is 40 m shorter than from `m` to one half of
    // the streets in the east and 40 m longer to the other, so the correction of `n` is 0, and the
    // trip by `n` to `p-5` is estimated as 40 m too long. That by the gate is only 2 m too long.
    let house = on(&city, "lane", 10, 3010, 0);
    let [east, west] = ["p-5", "w-3"].map(|name| at(&city, name));
    let none: [&str; 0] = [];
    for by in [ByLand::Foot, ByLand::Cart] {
        for (from, to) in [(&house, &east), (&east, &house)] {
            assert_eq!(travel.by_land(by, from, to).unwrap().level, 599);
            assert_eq!(by_land(&city, &travel, by, from, to), none);
        }
    }
    check(&city, &travel, &[(&house, &west, 301, &["g"])]);
}
