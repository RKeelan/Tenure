//! Tests of how the nodes of a network are grouped into zones.

use tenure_core::geom::COORD_LIMIT;

use super::super::network::Network;
use super::super::zones::{GREATEST_SIDE, Grouping, MOST_FOOT_ZONES, Zones};
use super::carriage::draw;
use super::*;

/// The nodes of each zone, after checking that segments inside it join them all, that the zones are
/// numbered by their first nodes, and that each centre is in its zone.
fn members(network: &Network, zones: &Zones) -> Vec<Vec<u32>> {
    let mut members = vec![Vec::new(); zones.count()];
    let mut most = 0;
    for node in 0..network.nodes().len() as u32 {
        if let Some(zone) = zones.of(node).map(usize::from) {
            assert!(zone <= most, "the zone {zone} comes before {most}");
            most = most.max(zone + 1);
            members[zone].push(node);
        }
    }
    assert_eq!(most, zones.count());
    for (zone, nodes) in members.iter().enumerate() {
        let mut found = vec![nodes[0]];
        let mut at = 0;
        while let Some(&node) = found.get(at) {
            let inside = network.arms(node).iter().map(|arm| arm.to);
            for to in inside.filter(|to| nodes.contains(to)) {
                if !found.contains(&to) {
                    found.push(to);
                }
            }
            at += 1;
        }
        assert_eq!(found.len(), nodes.len(), "the zone {zone} is in parts");
        assert!(nodes.contains(&zones.centres[zone]));
    }
    members
}

fn foot_zones(network: &Network) -> Zones {
    Zones::new(network, &plane(), MOST_FOOT_ZONES, None)
}

#[test]
fn each_node_of_a_small_network_is_a_zone() {
    let network = network(&grid(4));
    let zones = foot_zones(&network);
    assert_eq!(zones.grouping, Grouping::Nodes);
    let alone: Vec<Vec<u32>> = (0..16).map(|node| vec![node]).collect();
    assert_eq!(members(&network, &zones), alone);
    assert_eq!(zones.near[5], [1, 4, 5, 6, 9]);
}

#[test]
fn the_zones_of_a_regular_grid_are_compact() {
    let network = network(&grid(40));
    let zones = foot_zones(&network);
    let Grouping::Cells(side) = zones.grouping else {
        panic!("1,600 nodes are more than the zones may be");
    };
    assert!(zones.count() <= MOST_FOOT_ZONES);
    // A cell, and a street into each cell beside it.
    let most = 10 * side as i32 + 2 * 500;
    for nodes in members(&network, &zones) {
        let points = nodes.iter().map(|&node| network.nodes()[node as usize].at);
        let bounds = Rect::of_points(&points.collect::<Vec<_>>()).unwrap();
        let widest = bounds.width().max(bounds.height());
        assert!(widest <= most.into(), "a zone is {widest} dm across");
    }
}

#[test]
fn single_nodes_in_a_row_do_not_chain_into_one_zone() {
    let network = network(&long_street());
    let zones = foot_zones(&network);
    // The nodes are 16 m apart. In cells of 16 m or less each is alone, for 600 zones. In cells of
    // 17 m one pair in 17 nodes shares a cell, from the first. Those are the only pieces that are
    // not small, and the single nodes beside a pair join it. The other nodes stay alone, since only
    // single nodes are beside them.
    assert_eq!(zones.grouping, Grouping::Cells(17));
    let members = members(&network, &zones);
    // There are 36 pairs, and all but the first have a node on either side.
    assert_eq!(zones.count(), 600 - 36 - 71);
    assert_eq!(members[..3], [vec![0, 1, 2], vec![3], vec![4]]);
    assert!(members.contains(&vec![16, 17, 18, 19]));
    assert!(members.iter().all(|nodes| nodes.len() <= 4));
    // The middle of the four is as near to the second as to the third.
    let zone = usize::from(zones.of(16).unwrap());
    assert_eq!(zones.centres[zone], 17);
    let zone = zone as u16;
    assert_eq!(zones.near[usize::from(zone)], [zone - 1, zone, zone + 1]);
}

#[test]
fn two_halves_touch_only_at_their_bridge() {
    let city = river();
    let network = network(&city);
    let zones = foot_zones(&network);
    members(&network, &zones);
    let bank = |node: u32| node / 300;
    let zone = |node| zones.of(node).unwrap();
    for node in 0..600 {
        for near in &zones.near[usize::from(zone(node))] {
            let centre = zones.centres[usize::from(*near)];
            let beside_bridge = node % 300 <= 2 && centre % 300 <= 2;
            assert!(bank(node) == bank(centre) || beside_bridge);
        }
    }
    assert_ne!(zone(0), zone(300));
    assert!(zones.near_position(zone(0), zone(300)).is_some());
}

/// Four streets that don't meet, of 2, 3, 2 and 4 nodes.
fn separate_streets() -> PhysicalLayers {
    let mut draft = Draft::default();
    for (row, count, y) in [("a", 2, 0), ("b", 3, 2000), ("c", 2, 4000), ("d", 4, 6000)] {
        add_row(&mut draft, row, count, y);
    }
    draft.finish()
}

#[test]
fn separate_parts_never_share_a_zone() {
    let network = network(&separate_streets());
    let zones = Zones::new(&network, &plane(), 4, None);
    let streets = [vec![0, 1], vec![2, 3, 4], vec![5, 6], vec![7, 8, 9, 10]];
    assert_eq!(members(&network, &zones), streets);
    assert_eq!(zones.near, [[0], [1], [2], [3]]);

    // With fewer zones than parts, the largest have one, and of two as large, the first.
    let zones = Zones::new(&network, &plane(), 3, None);
    let streets = [vec![0, 1], vec![2, 3, 4], vec![7, 8, 9, 10]];
    assert_eq!(members(&network, &zones), streets);
    assert_eq!([zones.of(5), zones.of(6)], [None, None]);
}

#[test]
fn a_run_keeps_its_grouping_until_there_are_a_tenth_more_zones() {
    let network = network(&long_street());
    let group = |most, kept| Zones::new(&network, &plane(), most, kept).grouping;
    let kept = Some(Grouping::Cells(17));
    // There are 493 zones in cells of 17 m, and 495 is a tenth more than 450.
    assert_eq!(group(450, kept), Grouping::Cells(17));
    assert_ne!(group(448, kept), Grouping::Cells(17));
    assert_eq!(group(500, Some(Grouping::Cells(100))), Grouping::Cells(100));
    // There are 600 nodes, and 600 is a tenth more than 546.
    assert_eq!(group(547, Some(Grouping::Nodes)), Grouping::Nodes);
    assert_ne!(group(546, Some(Grouping::Nodes)), Grouping::Nodes);
}

#[test]
fn zones_made_again_with_the_grouping_kept_are_the_same() {
    // There are 21 separate streets and at most 20 zones, so that one street has none, although 21
    // is not a tenth more than 20.
    let mut draft = Draft::default();
    for n in 0..21 {
        add_row(&mut draft, &format!("r-{n:02}"), 2, 2000 * n);
    }
    let network = network(&draft.finish());
    let first = Zones::new(&network, &plane(), 20, None);
    let again = Zones::new(&network, &plane(), 20, Some(first.grouping));
    let zones = |zones: &Zones| (0..42).map(|node| zones.of(node)).collect::<Vec<_>>();
    assert_eq!(first.count(), 20);
    assert_eq!([first.of(40), first.of(41)], [None, None]);
    assert_eq!(zones(&again), zones(&first));
}

/// Whether two nodes that a street joins, at the given places along one axis, are in the same cell
/// of `side` metres on a plane whose bounds go from 0 to `size` on both axes.
fn share_a_cell(size: i32, side: u32, [a, b]: [i32; 2]) -> bool {
    let bounds = Rect::new(Point::new(0, 0), Point::new(size, size));
    let plane = Plane::around(bounds).unwrap();
    let along = |[a, b]: [(i32, i32); 2]| {
        let nodes = [("a", a.0, a.1), ("b", b.0, b.1)];
        let network = network(&draw(&nodes, &[("road-1", "a", "b")]));
        let kept = Grouping::Cells(side);
        let zones = Zones::new(&network, &plane, 500, Some(kept));
        assert_eq!(zones.grouping, kept);
        zones.count() == 1
    };
    // The two axes are alike.
    let east = along([(a, 0), (b, 0)]);
    assert_eq!(along([(0, a), (0, b)]), east, "{a} and {b}");
    east
}

#[test]
fn cells_are_counted_from_the_bounds_as_far_as_the_streets_go() {
    // The bounds are 400 m across, and the plane goes from -10,000 to 14,000.
    let cases = [
        ([0, 999], true),
        ([999, 1000], false),
        // The far edge of the bounds is in the last cell inside them.
        ([3999, 4000], true),
        ([4000, 4001], false),
        // Beyond the bounds the cells are as large as within them.
        ([4001, 4999], true),
        ([4999, 5000], false),
        ([-1, 0], false),
        ([-1000, -1], true),
        ([-1001, -1000], false),
        // Beyond the plane they are too.
        ([13_999, 14_000], false),
        ([14_000, 14_999], true),
        ([14_000, 20_000], false),
        ([-11_000, -10_001], true),
        ([-11_001, -11_000], false),
    ];
    for (nodes, share) in cases {
        assert_eq!(share_a_cell(4000, 100, nodes), share, "{nodes:?}");
    }
}

#[test]
fn a_cell_as_large_as_the_bounds_takes_all_within_them() {
    assert!(share_a_cell(4000, 400, [0, 4000]));
    assert!(!share_a_cell(4000, 399, [0, 4000]));
    assert!(!share_a_cell(4000, 400, [-1, 4000]));
}

#[test]
fn the_largest_cell_takes_every_place_that_a_city_may_have() {
    let ends = [-COORD_LIMIT, COORD_LIMIT];
    assert!(share_a_cell(4000, GREATEST_SIDE, ends));
    assert!(!share_a_cell(4000, GREATEST_SIDE - 1, ends));
}

#[test]
fn streets_beyond_the_first_plane_of_a_city_have_many_zones() {
    // Streets 50 m apart, over a square of 1,550 m.
    let network = network(&grid(32));
    let at = |x, y, size| Rect::new(Point::new(x, y), Point::new(x + size, y + size));
    let cases = [
        // The city was empty, or 40 m across, and the plane goes 1 km beyond that.
        at(0, 0, 0),
        at(0, 0, 400),
        // The city was empty, and the streets are around a place 5 km to the north and the east.
        at(-42_250, -42_250, 0),
        // The streets go beyond the east side of the plane, and no other.
        at(-2250, 7750, 0),
    ];
    for bounds in cases {
        let plane = Plane::around(bounds).unwrap();
        let zones = Zones::new(&network, &plane, MOST_FOOT_ZONES, Some(Grouping::Nodes));
        let Grouping::Cells(side) = zones.grouping else {
            panic!("1,024 nodes are more than the zones may be");
        };
        assert!(side <= 100, "cells of {side} m from {bounds:?}");
        assert!((100..=500).contains(&zones.count()), "{}", zones.count());
        members(&network, &zones);
        let again = Zones::new(&network, &plane, MOST_FOOT_ZONES, Some(zones.grouping));
        assert_eq!(again, zones);
    }
}

#[test]
fn cells_larger_than_the_bounds_give_the_zones_that_one_cell_would() {
    // More separate parts than zones, so that the largest cells are tried.
    let network = network(&separate_streets());
    let bounds = Rect::new(Point::new(0, 0), Point::new(6000, 6000));
    let plane = Plane::around(bounds).unwrap();
    let zones = Zones::new(&network, &plane, 3, None);
    assert_eq!(zones.grouping, Grouping::Cells(GREATEST_SIDE));
    let streets = [vec![0, 1], vec![2, 3, 4], vec![7, 8, 9, 10]];
    assert_eq!(members(&network, &zones), streets);
    let zones = |side| Zones::new(&network, &plane, 4, Some(Grouping::Cells(side)));
    let of = |zones: &Zones| (0..11).map(|node| zones.of(node)).collect::<Vec<_>>();
    for side in [600, 601, 2600, 2601] {
        assert_eq!(of(&zones(side)), of(&zones(GREATEST_SIDE)), "{side} m");
    }
}
