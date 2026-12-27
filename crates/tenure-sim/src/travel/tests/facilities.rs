//! Tests of the facilities nearest to homes.

use tenure_core::random::{Purpose, Seed, Stream};
use tenure_gen::synthetic::Size;

use super::super::search::{FAR, NO_STEP, Search};
use super::accuracy;
use super::*;

/// The draws of facilities.
const FACILITIES: Purpose = Purpose(3);

/// A place `offset` along a segment, `aside` from its feature.
pub(super) fn on(city: &PhysicalLayers, segment: &str, offset: u32, aside: u32) -> Place {
    let segment = city.streets.segments.handle(segment).unwrap();
    Place {
        site: Site::Segment(segment, offset),
        at: Point::new(0, 0),
        aside,
    }
}

pub(super) fn at(city: &PhysicalLayers, network: &Network, node: &str) -> Place {
    let node = city.streets.nodes.handle(node).unwrap();
    network.node_place(node).unwrap()
}

/// The numbers and distances of the facilities nearest to `home`, of those in `facilities`, which
/// are numbered in order.
fn few(
    network: &Network,
    facilities: &[Place],
    catchment: Option<u32>,
    home: &Place,
) -> Vec<(u16, u32)> {
    let few = NearestFew::new(network, (0..).zip(facilities.iter().copied()), catchment);
    let near = few.of(network, home);
    near.map(|near| (near.facility, near.level)).collect()
}

/// One street of 10 nodes, 16 m apart.
pub(super) fn street() -> (PhysicalLayers, Network) {
    let mut draft = Draft::default();
    add_row(&mut draft, "a", 10, 0);
    let city = draft.finish();
    let network = network(&city);
    (city, network)
}

#[test]
fn a_home_has_the_four_nearest_in_order_of_distance() {
    let (city, network) = street();
    let wells = ["a-009", "a-000", "a-005", "a-003", "a-004", "a-008"];
    let wells = wells.map(|node| at(&city, &network, node));
    // The home is 6 m past the fourth node.
    let home = on(&city, "street-a-004", 60, 0);
    let expected = [(3, 60), (4, 100), (2, 260), (1, 540)];
    assert_eq!(few(&network, &wells, None, &home), expected);
}

#[test]
fn a_home_has_fewer_than_four_where_there_are_no_more() {
    let (city, network) = street();
    let wells = [at(&city, &network, "a-009"), at(&city, &network, "a-000")];
    let home = at(&city, &network, "a-002");
    let expected = [(1, 320), (0, 1120)];
    assert_eq!(few(&network, &wells, None, &home), expected);
    assert!(few(&network, &[], None, &home).is_empty());
}

#[test]
fn the_first_by_number_of_equally_near_facilities_comes_first() {
    let (city, network) = street();
    // Six wells are 32 m away, three on each side.
    let wells = ["a-006", "a-002", "a-002", "a-006", "a-006", "a-002"];
    let wells = wells.map(|node| at(&city, &network, node));
    let home = at(&city, &network, "a-004");
    let expected = [(0, 320), (1, 320), (2, 320), (3, 320)];
    assert_eq!(few(&network, &wells, None, &home), expected);
}

#[test]
fn a_facility_on_the_same_segment_is_reached_along_it() {
    let (city, network) = street();
    let wells = [
        on(&city, "street-a-004", 150, 0),
        on(&city, "street-a-004", 20, 5),
        on(&city, "street-a-005", 0, 0),
    ];
    let home = on(&city, "street-a-004", 60, 7);
    let expected = [(1, 40 + 5 + 7), (0, 90 + 7), (2, 100 + 7)];
    assert_eq!(few(&network, &wells, None, &home), expected);
}

#[test]
fn a_facility_on_the_same_segment_may_be_nearer_by_other_streets() {
    let mut draft = Draft::default();
    draft.node("a", 0, 0);
    draft.node("b", 100, 0);
    draft.street("short", "a", "b", "road");
    let via = vec![Point::new(0, 1000), Point::new(100, 1000)];
    draft.street_through("long", "a", "b", "road", via);
    let city = draft.finish();
    let network = network(&city);
    // The long street is 210 m, and the short one is 10 m.
    let well = on(&city, "long", 2050, 0);
    let home = on(&city, "long", 30, 0);
    assert_eq!(few(&network, &[well], None, &home), [(0, 180)]);
}

#[test]
fn a_facility_that_no_way_leads_to_is_not_near() {
    let mut draft = Draft::default();
    add_row(&mut draft, "a", 3, 0);
    add_row(&mut draft, "b", 3, 300);
    let city = draft.finish();
    let closed = SegmentState {
        way: Way::Closed,
        ..OPEN
    };
    let state = |name: &str| {
        if name == "street-a-002" { closed } else { OPEN }
    };
    let network = network_with(&city, state);
    let wells = [
        on(&city, "street-b-001", 0, 0),
        on(&city, "street-a-002", 0, 0),
        on(&city, "street-a-001", 0, 0),
    ];
    let home = on(&city, "street-a-001", 50, 0);
    assert_eq!(few(&network, &wells, None, &home), [(2, 50)]);
    // A home that is not on the network is near nothing.
    let home = on(&city, "street-a-002", 50, 0);
    assert!(few(&network, &wells, None, &home).is_empty());
}

#[test]
fn a_facility_whose_catchment_a_home_is_outside_is_not_near() {
    let (city, network) = street();
    let wells = ["a-000", "a-002", "a-003"].map(|node| at(&city, &network, node));
    let home = at(&city, &network, "a-000");
    let all = [(0, 0), (1, 320), (2, 480)];
    assert_eq!(few(&network, &wells, Some(48), &home), all);
    assert_eq!(few(&network, &wells, Some(47), &home), all[..2]);
    // The straight line from the street counts.
    let home = Place { aside: 1, ..home };
    let nearer = [(0, 1), (1, 321)];
    assert_eq!(few(&network, &wells, Some(48), &home), nearer);
}

#[test]
fn facilities_keep_their_numbers_when_only_some_are_searched_for() {
    let (city, network) = street();
    let wells = ["a-001", "a-007"].map(|node| at(&city, &network, node));
    let few = NearestFew::new(&network, [(7, wells[1]), (3, wells[0])], None);
    let near = few.of(&network, &at(&city, &network, "a-004"));
    let near: Vec<_> = near.map(|near| near.facility).collect();
    assert_eq!(near, [3, 7]);
}

/// The four facilities nearest to each of `homes`, by a search from each facility.
fn plain(network: &Network, facilities: &[Place], homes: &[Place]) -> Vec<Vec<(u16, u32)>> {
    let mut near = vec![Vec::new(); homes.len()];
    let mut search = Search::new(network.nodes().len());
    let mut next = vec![NO_STEP; network.nodes().len()];
    for (number, facility) in (0..).zip(facilities) {
        let ends = network.ends(facility).unwrap();
        let levels = ends.map(|end| {
            search.run(network, end.node, &mut next);
            search.level.clone()
        });
        for (home, near) in homes.iter().zip(&mut near) {
            let from = network.ends(home).unwrap();
            let mut least = u32::MAX;
            for (end, levels) in ends.iter().zip(&levels) {
                for start in from {
                    let between = levels[start.node as usize];
                    if between != FAR {
                        least = least.min(start.level + between + end.level);
                    }
                }
            }
            if let (Site::Segment(one, _), Site::Segment(other, _)) = (home.site, facility.site)
                && one == other
            {
                least = least.min(from[0].level.abs_diff(ends[0].level));
            }
            if least != u32::MAX {
                near.push((number, least + home.aside + facility.aside));
            }
        }
    }
    for near in &mut near {
        near.sort_by_key(|&(number, level)| (level, number));
        near.truncate(4);
    }
    near
}

#[test]
fn the_nearest_in_a_city_are_those_that_a_search_from_each_facility_finds() {
    let seed = Seed(1);
    let (city, [even, uneven]) = accuracy::city(seed, &Size::tenth());
    let segments = &city.physical.streets.segments;
    let mut levies = LevyPoints::default();
    for segment in segments.iter().step_by(100) {
        levies.add_work(segment, id("bridge"));
    }
    let tolled = uneven.clone().with_levies(&levies);
    for network in [even, uneven, tolled] {
        let homes = accuracy::homes(&city, &network);
        let mut draws = Stream::new(seed, 0, 0, FACILITIES);
        let mut draw = |bound: usize| draws.below(bound as u64) as usize;
        let mut wells: Vec<Place> = Vec::new();
        for number in 0..200 {
            // Every fourth is where another is, and so equally near to every home.
            let well = if number % 4 == 3 {
                wells[draw(number)]
            } else {
                let aside = 10 * draw(20) as u32;
                Place {
                    aside,
                    ..homes[draw(homes.len())]
                }
            };
            wells.push(well);
        }
        let few = NearestFew::new(&network, (0..).zip(wells.iter().copied()), None);
        let plain = plain(&network, &wells, &homes);
        for (home, plain) in homes.iter().zip(plain) {
            let near = few.of(&network, home);
            let near: Vec<_> = near.map(|near| (near.facility, near.level)).collect();
            assert_eq!(near, plain, "{home:?}");
        }
    }
}
