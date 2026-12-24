//! Tests of where the features of a city are on a network.

use tenure_core::layers::cadastre::{CityBlock, CityBlockRecord, Parcel, ParcelRecord};
use tenure_core::layers::position::{Position, Side, Span};
use tenure_core::layers::structures::{Structure, StructureRecord};

use super::*;

fn square(x: i32, y: i32, side: i32) -> Vec<Point> {
    let corners = [(x, y), (x + side, y), (x + side, y + side), (x, y + side)];
    corners.map(|(x, y)| Point::new(x, y)).to_vec()
}

/// A road from west to east, a canal 20 m north of it, and a block over both.
fn city(frontage: Vec<Span<Id>>, entrances: Vec<Position<Id>>) -> PhysicalLayers {
    let mut draft = Draft::default();
    draft.node("a", 0, 200);
    draft.node("b", 1000, 200);
    draft.node("c", 0, 0);
    draft.node("d", 1000, 0);
    draft.street("canal", "a", "b", "canal");
    draft.street("road", "c", "d", "road");
    let block = CityBlockRecord {
        generation: 0,
        ring: square(100, 50, 300),
    };
    draft.add::<CityBlock>(id("block"), block);
    let parcel = ParcelRecord {
        city_block: id("block"),
        frontage,
        ring: square(100, 50, 200),
        points: Vec::new(),
    };
    draft.add::<Parcel>(id("parcel"), parcel);
    let house = StructureRecord {
        parcel: id("parcel"),
        kind: id("house"),
        roof: None,
        wall: None,
        height: 500,
        entrances,
        footprint: square(110, 60, 100),
    };
    draft.add::<Structure>(id("house"), house);
    draft.finish()
}

fn span(along: &str, from: u32, to: u32) -> Span<Id> {
    Span {
        along: id(along),
        side: Side::Left,
        from,
        to,
    }
}

fn entrance(along: &str, offset: u32) -> Position<Id> {
    Position {
        along: id(along),
        side: Side::Left,
        offset,
    }
}

/// Walkers can use the road, and not the canal.
fn on_foot(name: &str) -> SegmentState {
    let way = if name == "canal" {
        Way::Water
    } else {
        Way::Land
    };
    SegmentState { way, ..OPEN }
}

/// The places of the parcel and of the house.
fn places(city: &PhysicalLayers) -> [Place; 2] {
    let network = network_with(city, on_foot);
    let parcel = city.cadastre.parcels.handle("parcel").unwrap();
    let house = city.structures.handle("house").unwrap();
    [
        network.parcel_place(city, parcel).unwrap(),
        network.structure_place(city, house).unwrap(),
    ]
}

/// A place `offset` along the road, `aside` from its feature.
fn on_road(city: &PhysicalLayers, offset: u32, aside: u32) -> Place {
    let road = city.streets.segments.handle("road").unwrap();
    Place {
        site: Site::Segment(road, offset),
        at: Point::new(offset as i32, 0),
        aside,
    }
}

#[test]
fn a_building_is_at_its_first_entrance_on_the_network() {
    let entrances = vec![
        entrance("canal", 150),
        entrance("road", 160),
        entrance("road", 120),
    ];
    let spans = vec![
        span("canal", 100, 300),
        span("road", 100, 201),
        span("road", 220, 300),
    ];
    let city = city(spans, entrances);
    assert_eq!(
        places(&city),
        [on_road(&city, 150, 0), on_road(&city, 160, 0)]
    );
}

#[test]
fn a_building_without_an_entrance_is_at_its_parcels_frontage() {
    let entrances = vec![entrance("canal", 150)];
    let city = city(vec![span("road", 100, 300)], entrances);
    assert_eq!(places(&city), [on_road(&city, 200, 0); 2]);
}

#[test]
fn a_feature_that_no_street_serves_is_at_the_nearest_point_of_one() {
    // The parcel's middle is at (200, 150), nearer to the canal, and the house's at (160, 110).
    let city = city(Vec::new(), Vec::new());
    let expected = [on_road(&city, 200, 150), on_road(&city, 160, 110)];
    assert_eq!(places(&city), expected);

    let shut = network_with(&city, |_| SegmentState {
        way: Way::Closed,
        ..OPEN
    });
    let parcel = city.cadastre.parcels.handle("parcel").unwrap();
    assert_eq!(shut.parcel_place(&city, parcel), None);
}

#[test]
fn a_place_divides_its_segment_in_proportion() {
    let city = city(Vec::new(), Vec::new());
    let network = network_with(&city, |name| SegmentState {
        works: 1337,
        ..on_foot(name)
    });
    let end = |node, level, length| End {
        node,
        level,
        length,
    };
    // The road is 1000 long and 1337 level. A quarter of that is 334.25. The canal's nodes are not
    // on the network, so the road's are the first two.
    let quarter = on_road(&city, 250, 0);
    let ends = [end(0, 334, 250), end(1, 1003, 750)];
    assert_eq!(network.ends(&quarter), Some(ends));
    let beyond = on_road(&city, 2000, 0);
    let ends = [end(0, 1337, 1000), end(1, 0, 0)];
    assert_eq!(network.ends(&beyond), Some(ends));

    // A gateway is at its node.
    let node = |name| city.streets.nodes.handle(name).unwrap();
    let gateway = network.node_place(node("d")).unwrap();
    let there = (gateway.site, gateway.at, gateway.aside);
    assert_eq!(there, (Site::Node(node("d")), Point::new(1000, 0), 0));
    assert_eq!(network.ends(&gateway), Some([end(1, 0, 0); 2]));
    assert_eq!(network.node_place(node("a")), None);

    // A place on a segment that has closed since is not on the network.
    let shut = network_with(&city, |_| SegmentState {
        way: Way::Closed,
        ..OPEN
    });
    assert_eq!(shut.ends(&quarter), None);
}
