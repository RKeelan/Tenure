//! Tests of the searches that the tables are made by.

use tenure_core::random::{Purpose, Seed, Stream};
use tenure_gen::synthetic::Size;

use super::super::buckets::Buckets;
use super::super::search::{FAR, NO_STEP, Search};
use super::super::tables::Tables;
use super::super::zones::{MOST_FOOT_ZONES, Zones};
use super::*;

/// The draws of the state of each segment.
const STATES: Purpose = Purpose(4);

/// A grid of 144 nodes, a tenth of whose segments are closed. The others are of different level
/// distances, which are 500 dm multiplied by the factors `works`, drawn at random.
fn network_of(works: &[u32], seed: u64) -> Network {
    let mut draws = Stream::new(Seed(seed), 0, 0, STATES);
    let mut state = || SegmentState {
        way: if draws.below(10) == 0 {
            Way::Closed
        } else {
            Way::Land
        },
        works: works[draws.below(works.len() as u64) as usize],
        ..OPEN
    };
    let city = grid(12);
    let segments = &city.streets.segments;
    let states: Vec<_> = segments.iter().map(|s| (s, state())).collect();
    Network::foot(&city.streets, &level_ground(), |segment| {
        states
            .iter()
            .find(|(other, _)| *other == segment)
            .unwrap()
            .1
    })
}

/// The distances, the lengths and the next steps to `start`, found by trying every segment until
/// none is a shorter way.
fn plain(network: &Network, start: u32) -> (Vec<u32>, Vec<u32>, Vec<u8>) {
    let nodes = network.nodes().len();
    let mut level = vec![FAR; nodes];
    level[start as usize] = 0;
    loop {
        let before = level.clone();
        for segment in network.segments() {
            let ends = [segment.from as usize, segment.to as usize];
            for [from, to] in [ends, [ends[1], ends[0]]] {
                level[to] = level[to].min(level[from].saturating_add(segment.level));
            }
        }
        if level == before {
            break;
        }
    }
    let mut next = vec![NO_STEP; nodes];
    for node in (0..nodes).filter(|&node| level[node] != FAR && node != start as usize) {
        let arms = network.arms(node as u32).iter();
        let mut on = arms.map(|arm| level[arm.to as usize].saturating_add(arm.level));
        next[node] = on.position(|way| way == level[node]).unwrap() as u8;
    }
    let length = (0..nodes).map(|node| {
        let (mut node, mut length) = (node as u32, 0);
        while let Some(arm) = network.arms(node).get(usize::from(next[node as usize])) {
            length += arm.length;
            node = arm.to;
        }
        length
    });
    let length = length.collect();
    (level, length, next)
}

/// Checks the searches from every node of a network by a plain one, with the same memory for all.
fn check(network: &Network, mut search: Search) {
    let nodes = network.nodes().len();
    for start in 0..nodes as u32 {
        let mut next = vec![NO_STEP; nodes];
        search.run(network, start, &mut next);
        let (level, length, steps) = plain(network, start);
        assert_eq!(search.level, level);
        assert_eq!(next, steps);
        for node in (0..nodes).filter(|&node| level[node] != FAR) {
            assert_eq!(search.length[node], length[node]);
        }
    }
}

#[test]
fn a_search_finds_the_shortest_ways_whatever_the_lengths_of_the_segments() {
    // Many ways are equally long. The lengths of the last differ up to a thousand times.
    let factors: [&[u32]; 4] = [
        &[1000],
        &[1000, 1001, 1500],
        &[1000, 2000, 3000, 50_000],
        &[1000, 1100, 7300, 1_000_000],
    ];
    for (works, seed) in factors.into_iter().zip(1..) {
        let network = network_of(works, seed);
        assert!(Buckets::new(&network).is_some(), "{works:?}");
        check(&network, Search::of(&network));
        check(&network, Search::new(network.nodes().len()));
    }
}

#[test]
fn segments_of_too_many_lengths_are_searched_without_buckets() {
    // From 1 dm to 50 km.
    let network = network_of(&[1, 1000, 1500, 1_000_000], 1);
    assert!(Buckets::new(&network).is_none());
    check(&network, Search::of(&network));
}

#[test]
fn a_network_without_segments_has_no_buckets() {
    let city = grid(2);
    let network = network_with(&city, |_| SegmentState {
        way: Way::Closed,
        ..OPEN
    });
    assert!(Buckets::new(&network).is_none());
}

#[test]
fn the_tables_of_a_city_are_the_same_with_and_without_buckets() {
    let (city, [even, uneven]) = accuracy::city(Seed(1), &Size::tenth());
    let mut levies = LevyPoints::default();
    for segment in city.physical.streets.segments.iter().step_by(100) {
        levies.add_work(segment, id("bridge"));
    }
    let tolled = uneven.clone().with_levies(&levies);
    for network in [even, uneven, tolled] {
        assert!(Buckets::new(&network).is_some());
        let zones = Zones::new(&network, &plane(), MOST_FOOT_ZONES, None);
        let heap = Search::new(network.nodes().len());
        let plain = Tables::by(heap, &network, zones.clone());
        assert!(Tables::new(&network, zones) == plain);
    }
}
