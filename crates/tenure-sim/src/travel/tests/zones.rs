//! Tests of how the nodes of a network are grouped into zones.

use super::super::network::Network;
use super::super::zones::{Grouping, MOST_FOOT_ZONES, Zones};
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
    Zones::new(network, plane(), MOST_FOOT_ZONES, None)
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
    let zones = Zones::new(&network, plane(), 4, None);
    let streets = [vec![0, 1], vec![2, 3, 4], vec![5, 6], vec![7, 8, 9, 10]];
    assert_eq!(members(&network, &zones), streets);
    assert_eq!(zones.near, [[0], [1], [2], [3]]);

    // With fewer zones than parts, the largest have one, and of two as large, the first.
    let zones = Zones::new(&network, plane(), 3, None);
    let streets = [vec![0, 1], vec![2, 3, 4], vec![7, 8, 9, 10]];
    assert_eq!(members(&network, &zones), streets);
    assert_eq!([zones.of(5), zones.of(6)], [None, None]);
}

#[test]
fn a_run_keeps_its_grouping_until_there_are_a_tenth_more_zones() {
    let network = network(&long_street());
    let group = |most, kept| Zones::new(&network, plane(), most, kept).grouping;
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
    let first = Zones::new(&network, plane(), 20, None);
    let again = Zones::new(&network, plane(), 20, Some(first.grouping));
    let zones = |zones: &Zones| (0..42).map(|node| zones.of(node)).collect::<Vec<_>>();
    assert_eq!(first.count(), 20);
    assert_eq!([first.of(40), first.of(41)], [None, None]);
    assert_eq!(zones(&again), zones(&first));
}
