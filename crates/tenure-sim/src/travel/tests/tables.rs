//! Tests of the tables that the searches make.

use tenure_core::random::Seed;
use tenure_gen::synthetic::Size;

use super::super::search::{FAR, NO_STEP, Search};
use super::super::tables::{Making, Tables, Worker};
use super::super::zones::{MOST_FOOT_ZONES, Zones};
use super::*;

/// A grid whose segments take from one to two and a half times as long as level ones.
fn uneven_grid() -> Network {
    let city = grid(30);
    network_with(&city, |name| {
        let number = name
            .bytes()
            .fold(0, |sum, byte| (31 * sum + u32::from(byte)) % 7);
        SegmentState {
            works: 1000 + 250 * number,
            ..OPEN
        }
    })
}

fn tables(network: &Network, most: usize) -> Tables {
    Tables::new(network, Zones::new(network, &plane(), most, None))
}

#[test]
fn the_next_steps_give_the_distance_and_the_length() {
    let network = uneven_grid();
    let tables = tables(&network, 100);
    let mut search = Search::new(network.nodes().len());
    let mut next = vec![NO_STEP; network.nodes().len()];
    for to in 0..tables.zones.count() as u16 {
        search.run(&network, tables.zones.centres[usize::from(to)], &mut next);
        // No segment is a shorter way than the search found, so what it found is the least.
        for segment in network.segments() {
            let ends = [segment.from, segment.to].map(|node| search.level[node as usize]);
            assert!(ends[0].abs_diff(ends[1]) <= segment.level);
        }
        for from in 0..tables.zones.count() as u16 {
            let start = tables.zones.centres[usize::from(from)];
            let (mut node, mut level, mut length) = (start, 0, 0);
            while let Some(next) = tables.next(node, to) {
                let arm = network.arms(node)[next];
                let segment = network.segments()[arm.segment as usize];
                level += segment.level;
                length += segment.length;
                node = arm.to;
            }
            assert_eq!(node, tables.zones.centres[usize::from(to)]);
            assert_eq!(level, search.level[start as usize]);
            let metres = |decimetres: u32| ((decimetres + 5) / 10) as u16;
            let between = tables.between(from, to).unwrap();
            assert_eq!(between, (metres(level), metres(length)));
            assert_eq!(between.0, tables.between(to, from).unwrap().0);
        }
    }
}

#[test]
fn the_first_segment_by_identifier_is_taken_among_equal_ways() {
    let mut draft = Draft::default();
    for (name, x, y) in [("a", 0, 0), ("b", 300, 0), ("c", 300, 300), ("d", 0, 300)] {
        draft.node(name, x, y);
    }
    draft.street("s-1", "d", "c", "road");
    draft.street("s-2", "a", "b", "road");
    draft.street("s-3", "b", "c", "road");
    draft.street("s-4", "a", "d", "road");
    let network = network(&draft.finish());
    let tables = tables(&network, 500);
    // From `a` to `c`, `s-2` comes before `s-4`. From `c` to `a`, `s-1` comes before `s-3`.
    let first = |from: u32, to| network.arms(from)[tables.next(from, to).unwrap()].segment;
    assert_eq!([first(0, 2), first(2, 0)], [1, 0]);
    assert_eq!(tables.next(0, 0), None);
    assert_eq!(tables.between(0, 2), Some((60, 60)));
}

#[test]
fn a_nodes_corrections_say_how_much_farther_it_is_than_its_centre() {
    let network = network(&long_street());
    let tables = tables(&network, 500);
    // The nodes 16 to 19 are a zone with its centre at 17, and are 16 m apart.
    let zone = tables.zones.of(16).unwrap();
    let east = [16, 17, 18, 19].map(|node| tables.correction(node, 0));
    assert_eq!(east, [16, 0, -16, -32].map(Some));
    let west = [16, 17, 18, 19].map(|node| tables.correction(node, 8));
    assert_eq!(west, [-16, 0, 16, 32].map(Some));
    // There is nothing to the north.
    assert_eq!(tables.correction(16, 4), None);

    let near = |zone| [16, 19].map(|node| tables.near(node, zone));
    // The zones of the nodes 15 and 20 are a node each.
    assert_eq!(near(zone - 1), [Some(16), Some(64)]);
    assert_eq!(near(zone), [Some(16), Some(32)]);
    assert_eq!(near(zone + 1), [Some(64), Some(16)]);
    assert_eq!(near(zone + 2), [None, None]);

    // To its own centre the ways of the zone measure 64 m together, and to each of the next two 160.
    let detour = tables.detour([zone, zone], 0);
    let sums = [detour.straight, detour.level, detour.length];
    assert_eq!(sums, [3840; 3]);
}

#[test]
fn a_distance_that_does_not_fit_in_a_table_is_the_greatest_that_does() {
    // Streets of 10 km across the plane and back, each of which takes as long as 19,140 km.
    let mut draft = Draft::default();
    let name = |n: i32| format!("n-{n:02}");
    for n in 0..24 {
        draft.node(&name(n), 100_000 * (n % 2), 10 * n);
        if n > 0 {
            draft.street(&format!("s-{n:02}"), &name(n - 1), &name(n), "road");
        }
    }
    let worst = SegmentState {
        works: 1_000_000,
        band: Band::Full,
        ..OPEN
    };
    let network = network_with(&draft.finish(), |_| worst);
    let mut search = Search::new(24);
    let mut next = vec![NO_STEP; 24];
    search.run(&network, 0, &mut next);
    assert_eq!(search.level[22], 22 * 191_400_000);
    // Another street would make 4,402,200,000 dm, which 32 bits do not hold.
    assert_eq!((search.level[23], next[23]), (FAR, NO_STEP));
    let tables = tables(&network, 500);
    assert_eq!(tables.between(0, 1), Some((65_534, 10_000)));
    assert_eq!(tables.between(0, 22), Some((65_534, 65_534)));
    assert_eq!(tables.between(0, 23), None);
}

/// The tables that `count` workers make, when each row goes to the one that `deal` gives for its
/// number.
fn made_by(
    network: &Network,
    zones: Zones,
    count: usize,
    backwards: bool,
    deal: impl Fn(usize) -> usize,
) -> Tables {
    let mut making = Making::new(network, zones);
    let (plan, rows) = making.split();
    let new = || Worker::new(plan, Search::of(network));
    let mut workers: Vec<Worker<'_>> = (0..count).map(|_| new()).collect();
    let mut rows: Vec<_> = rows.into_iter().enumerate().collect();
    if backwards {
        rows.reverse();
    }
    for (number, row) in rows {
        workers[deal(number)].make(row);
    }
    let mut sums: Vec<_> = workers.into_iter().map(Worker::finish).collect();
    if backwards {
        sums.reverse();
    }
    making.finish(sums)
}

#[test]
fn the_tables_are_the_same_however_the_rows_are_divided_among_workers() {
    let (city, [even, uneven]) = accuracy::city(Seed(1), &Size::tenth());
    let mut levies = LevyPoints::default();
    for segment in city.physical.streets.segments.iter().step_by(100) {
        levies.add_work(segment, id("bridge"));
    }
    let tolled = uneven.clone().with_levies(&levies);
    // The last has a zone for each node, and so no sums.
    let small = network(&grid(5));
    for network in [even, uneven, tolled, small] {
        let zones = Zones::new(&network, &plane(), MOST_FOOT_ZONES, None);
        let count = zones.count();
        let alone = Tables::new(&network, zones.clone());
        let made = |workers, backwards, deal: &dyn Fn(usize) -> usize| {
            made_by(&network, zones.clone(), workers, backwards, deal)
        };
        assert!(made(1, true, &|_| 0) == alone);
        assert!(made(3, false, &|row| row % 3) == alone);
        // The first of these makes most of the rows, and the last none.
        let uneven = |row| if row % 5 == 0 { row % 7 } else { 0 };
        assert!(made(8, true, &uneven) == alone);
        if count <= 25 {
            // There are more workers than rows.
            assert!(made(26, false, &|row| row) == alone);
        }
    }
}
