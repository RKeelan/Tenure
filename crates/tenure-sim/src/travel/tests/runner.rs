//! Tests of dividing the searches of a rebuild among threads.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

use tenure_core::random::Seed;
use tenure_gen::synthetic::Size;

use super::super::rebuild::rebuild;
use super::super::runner::share;
use super::super::tables::Making;
use super::super::zones::Zones;
use super::*;

/// Runs work on a number of threads.
struct Threads(usize);

#[expect(
    clippy::disallowed_methods,
    reason = "a host makes threads, which the simulation itself does not"
)]
impl Runner for Threads {
    fn run(&self, work: &(dyn Fn() + Sync)) {
        std::thread::scope(|scope| {
            for _ in 1..self.0 {
                scope.spawn(work);
            }
            work();
        });
    }
}

#[test]
fn the_searches_give_the_same_on_any_number_of_threads() {
    let (_, [even, uneven]) = accuracy::city(Seed(1), &Size::tenth());
    // The last has a zone for each node.
    let small = network(&grid(5));
    let networks = [&even, &uneven, &small];
    let ends = networks.map(|network| {
        let nodes = (0..network.nodes().len() as u32).step_by(7);
        (network, nodes.collect::<Vec<u32>>())
    });
    let made = |runner: &dyn Runner| {
        let makings =
            networks.map(|network| Making::new(network, Zones::new(network, &plane(), 200, None)));
        let (tables, nearest) = rebuild(makings.into(), &ends, runner);
        assert_eq!((tables.len(), nearest.len()), (3, 3));
        let nearest = nearest.iter().zip(networks).map(|(nearest, network)| {
            let nodes = 0..network.nodes().len() as u32;
            nodes.map(|node| nearest.get(node)).collect::<Vec<_>>()
        });
        let nearest: Vec<_> = nearest.collect();
        (tables, nearest)
    };
    let alone = made(&Alone);
    for threads in [2, 3, 8] {
        assert!(made(&Threads(threads)) == alone, "{threads} threads");
    }
}

#[test]
fn the_kinds_of_facility_give_the_same_on_any_number_of_threads() {
    let network = network(&grid(20));
    let place = |node: usize| network.node_place(network.nodes()[node].handle).unwrap();
    let kinds = || {
        (1..=5).map(|kind| {
            let places = (0..network.nodes().len()).step_by(17 * kind).map(place);
            let places: Vec<Place> = places.collect();
            ((0..).zip(places), (kind == 3).then_some(120))
        })
    };
    let near = |found: Vec<NearestFew>| {
        let nodes = 0..network.nodes().len();
        let near = found
            .iter()
            .flat_map(|few| nodes.clone().map(move |node| (few, place(node))));
        let near = near.map(|(few, home)| few.of(&network, &home).collect::<Vec<_>>());
        near.collect::<Vec<_>>()
    };
    let one_by_one =
        kinds().map(|(facilities, catchment)| NearestFew::new(&network, facilities, catchment));
    let one_by_one = near(one_by_one.collect());
    assert_eq!(
        near(NearestFew::of_kinds(&network, kinds(), &Alone)),
        one_by_one
    );
    // There are more threads than kinds.
    assert_eq!(
        near(NearestFew::of_kinds(&network, kinds(), &Threads(8))),
        one_by_one
    );
}

#[test]
fn a_panic_in_one_thread_ends_the_work() {
    let work = || {
        share(&Threads(3), (0..20).collect(), |tasks| {
            tasks.for_each(|task| assert_ne!(task, 7, "a task that fails"));
        });
    };
    assert!(catch_unwind(work).is_err());
}

/// Hides a panic in the work, or doesn't run it.
struct Careless(bool);

impl Runner for Careless {
    fn run(&self, work: &(dyn Fn() + Sync)) {
        if self.0 {
            // The rest is done, but not the task that failed.
            let _ = catch_unwind(AssertUnwindSafe(work));
            work();
        }
    }
}

#[test]
fn a_runner_that_leaves_work_undone_is_found_out() {
    for runs in [false, true] {
        let done = Mutex::new(Vec::new());
        let result = catch_unwind(AssertUnwindSafe(|| {
            share(&Careless(runs), (0..5).collect(), |tasks| {
                for task in tasks {
                    assert_ne!(task, 2, "a task that fails");
                    done.lock().unwrap().push(task);
                }
            });
        }));
        assert!(result.is_err());
        let expected: &[i32] = if runs { &[0, 1, 3, 4] } else { &[] };
        assert_eq!(done.into_inner().unwrap(), expected);
    }
}
