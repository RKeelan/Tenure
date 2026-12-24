//! Tests of which nodes and segments a network has.

use super::*;

/// The names of the nodes and of the segments of a network, in order.
fn names(city: &PhysicalLayers, network: &Network) -> (Vec<String>, Vec<String>) {
    let streets = &city.streets;
    let nodes = network.nodes().iter();
    let segments = network.segments().iter();
    (
        nodes
            .map(|node| streets.nodes.id(node.handle).unwrap().to_string())
            .collect(),
        segments
            .map(|segment| streets.segments.id(segment.handle).unwrap().to_string())
            .collect(),
    )
}

#[test]
fn the_foot_network_has_the_open_segments_on_land_and_their_nodes() {
    let mut draft = Draft::default();
    draft.node("d", 0, 0);
    draft.node("c", 300, 0);
    draft.node("b", 300, 400);
    draft.node("a", 600, 0);
    draft.node("lone", 900, 0);
    draft.street("s-3", "d", "c", "road");
    draft.street("s-1", "d", "b", "footpath");
    draft.street("s-2", "b", "c", "canal");
    draft.street("s-4", "c", "a", "road");
    draft.street("s-5", "c", "c", "road");
    let city = draft.finish();

    let network = network_with(&city, |name| match name {
        "s-2" => SegmentState {
            way: Way::Water,
            ..OPEN
        },
        "s-4" => SegmentState {
            way: Way::Closed,
            ..OPEN
        },
        "s-3" => SegmentState {
            band: Band::Busy,
            ..OPEN
        },
        _ => OPEN,
    });
    // `a` has only a closed segment, and `lone` has none.
    let (nodes, segments) = names(&city, &network);
    assert_eq!(nodes, ["b", "c", "d"]);
    assert_eq!(segments, ["s-1", "s-3", "s-5"]);

    let found: Vec<_> = network.segments().iter().collect();
    let shape = found.iter().map(|s| (s.from, s.to, s.length, s.level));
    // 300 × 1.115 is 334.5. The loop at `c` has no length, and the least level distance.
    assert_eq!(
        shape.collect::<Vec<_>>(),
        [(2, 0, 500, 500), (2, 1, 300, 335), (1, 1, 0, 1)]
    );
    let arm = |segment: u32, to, back| Arm {
        segment,
        to,
        level: found[segment as usize].level,
        length: found[segment as usize].length,
        back,
    };
    assert_eq!(network.arms(0), [arm(0, 2, 0)]);
    assert_eq!(network.arms(1), [arm(1, 2, 1)]);
    assert_eq!(network.arms(2), [arm(0, 0, 0), arm(1, 1, 0)]);

    let segment = |name| network.segment(city.streets.segments.handle(name).unwrap());
    assert_eq!([segment("s-3"), segment("s-4")], [Some(1), None]);
    let node = |name| network.node(city.streets.nodes.handle(name).unwrap());
    assert_eq!([node("c"), node("lone")], [Some(1), None]);
}

#[test]
fn a_segments_length_is_measured_along_its_vertices() {
    let mut draft = Draft::default();
    draft.node("a", 0, 0);
    draft.node("b", 300, 400);
    draft.street_through("bent", "a", "b", "road", vec![Point::new(300, 0)]);
    let city = draft.finish();
    let network = network(&city);
    assert_eq!(network.segments()[0].length, 700);
}

#[test]
fn a_node_has_at_most_255_segments() {
    let mut draft = Draft::default();
    draft.node("hub", 0, 0);
    for n in 0..256 {
        let leaf = format!("leaf-{n:03}");
        draft.node(&leaf, 10 * n + 10, 0);
        draft.street(&format!("spoke-{n:03}"), &leaf, "hub", "road");
    }
    let city = draft.finish();
    let network = network(&city);
    // The last spoke is left out, and with it its leaf, which has no other.
    assert_eq!(
        (network.nodes().len(), network.segments().len()),
        (256, 255)
    );
    let hub = network.node(city.streets.nodes.handle("hub").unwrap());
    assert_eq!(network.arms(hub.unwrap()).len(), 255);
    assert_eq!(
        network.node(city.streets.nodes.handle("leaf-255").unwrap()),
        None
    );
}
