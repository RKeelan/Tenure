//! The searches of a rebuild together, divided among the threads of the host.

use std::sync::Mutex;

use super::network::Network;
use super::runner::{Runner, lock, share};
use super::search::{Nearest, Search};
use super::tables::{Making, Plan, Row, Sums, Tables, Worker};

/// One of the searches.
enum Task<'t> {
    /// The nearest of some nodes of a network to each of its nodes.
    Nearest(&'t Network, &'t [u32], &'t mut Option<Nearest>),
    /// A row of the tables of a number.
    Row(usize, Row<'t>),
}

/// Makes the tables in `makings`, and the nearest to each node of a network for each of `ends`,
/// which has the nodes to choose from.
pub(super) fn rebuild(
    mut makings: Vec<Making<'_>>,
    ends: &[(&Network, Vec<u32>)],
    runner: &dyn Runner,
) -> (Vec<Tables>, Vec<Nearest>) {
    let mut nearest: Vec<Option<Nearest>> = ends.iter().map(|_| None).collect();
    let sums: Vec<Mutex<Option<Sums>>> = makings.iter().map(|_| Mutex::default()).collect();

    let found = ends.iter().zip(&mut nearest);
    let mut tasks: Vec<Task<'_>> = found
        .map(|((network, nodes), found)| Task::Nearest(network, nodes, found))
        .collect();
    let mut plans = Vec::new();
    for (number, making) in makings.iter_mut().enumerate() {
        let (plan, rows) = making.split();
        plans.push(plan);
        tasks.extend(rows.into_iter().map(|row| Task::Row(number, row)));
    }
    share(runner, tasks, |tasks| work(&plans, &sums, tasks));

    let sums = sums.iter().map(|sums| lock(sums).take());
    let tables = makings.into_iter().zip(sums);
    let tables = tables.map(|(making, sums)| making.finish([sums])).collect();
    let nearest = nearest.into_iter().flatten().collect();
    (tables, nearest)
}

/// Does some of the searches. The sums of a network's tables are added to those of the others before
/// the next network's are begun, so that no thread holds those of two.
fn work(
    plans: &[Plan<'_>],
    sums: &[Mutex<Option<Sums>>],
    tasks: &mut dyn Iterator<Item = Task<'_>>,
) {
    let mut current: Option<(usize, Worker<'_>)> = None;
    let hand_in = |worker: Option<(usize, Worker<'_>)>| {
        if let Some((number, worker)) = worker
            && let Some(new) = worker.finish()
        {
            let mut sums = lock(&sums[number]);
            *sums = Some(match sums.take() {
                Some(others) => others.plus(new),
                None => new,
            });
        }
    };
    for task in tasks {
        match task {
            Task::Nearest(network, nodes, found) => *found = Some(Nearest::new(network, nodes)),
            Task::Row(number, row) => {
                let mut worker = match current.take() {
                    Some((of, worker)) if of == number => worker,
                    other => {
                        hand_in(other);
                        Worker::new(plans[number], Search::of(plans[number].network))
                    }
                };
                worker.make(row);
                current = Some((number, worker));
            }
        }
    }
    hand_in(current);
}
