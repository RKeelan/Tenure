//! The search for the least level distance from one node to every other.

use super::buckets::Buckets;
use super::levy::{ListMaker, Lists, NO_POINTS};
use super::network::Network;

/// The next step at the start of a search, and where there is no way to it.
pub(super) const NO_STEP: u8 = u8::MAX;

/// The level distance in a search of a node that it has not reached.
pub(super) const FAR: u32 = u32::MAX;

/// The nodes that a search has reached and not visited yet.
pub(super) trait Waiting {
    /// Adds a node that has been reached at the distance `level`, which was `before`, or [`FAR`].
    fn add(&mut self, node: u32, level: u32, before: u32);

    /// Takes a node that no way can be shorter to than its distance in `levels`, once each. After
    /// the last, another search can begin.
    fn next(&mut self, levels: &[u32]) -> Option<u32>;
}

/// The nodes that wait in a search, kept in one of two ways that give the same results.
enum Order {
    Heap(Box<Queue<u32>>),
    Buckets(Buckets),
}

/// A search outward from a node, whose memory is used again by the next.
pub(super) struct Search {
    /// The level distance of each node from the start, or [`FAR`].
    pub level: Vec<u32>,
    /// The measured length of the way that the next steps give from each node reached.
    pub length: Vec<u32>,
    waiting: Order,
}

impl Search {
    /// A search of any network with a number of nodes.
    pub fn new(nodes: usize) -> Self {
        Self {
            level: vec![FAR; nodes],
            length: vec![0; nodes],
            waiting: Order::Heap(Box::default()),
        }
    }

    /// The quickest search of `network`.
    pub fn of(network: &Network) -> Self {
        let mut search = Self::new(network.nodes().len());
        if let Some(buckets) = Buckets::new(network) {
            search.waiting = Order::Buckets(buckets);
        }
        search
    }

    /// Finds the least level distance from `start` to each node, and writes in `next` each node's
    /// next step toward the start: the first of its arms that starts a way of that distance. A way
    /// whose distance does not fit in 32 bits is no way, and the next step of a node without one is
    /// left as it is.
    pub fn run(&mut self, network: &Network, start: u32, next: &mut [u8]) {
        self.run_from(network, &[start], next);
    }

    /// The same outward from several nodes at once, so that each node's distance is that from the
    /// nearest of them.
    fn run_from(&mut self, network: &Network, starts: &[u32], next: &mut [u8]) {
        let (level, length) = (&mut self.level, &mut self.length);
        match &mut self.waiting {
            Order::Heap(heap) => outward(network, starts, &mut **heap, level, length, next),
            Order::Buckets(buckets) => outward(network, starts, buckets, level, length, next),
        }
    }
}

/// Searches outward from `starts`, with the nodes that wait in `waiting`.
fn outward(
    network: &Network,
    starts: &[u32],
    waiting: &mut impl Waiting,
    level: &mut [u32],
    length: &mut [u32],
    next: &mut [u8],
) {
    level.fill(FAR);
    for &start in starts {
        level[start as usize] = 0;
        next[start as usize] = NO_STEP;
        waiting.add(start, 0, FAR);
    }
    while let Some(node) = waiting.next(level) {
        let arms = network.arms(node);
        // Every segment has a level distance above 0, so whatever is on a way of the least
        // distance is nearer, and has been visited.
        let step = next[node as usize];
        length[node as usize] = arms
            .get(usize::from(step))
            .map_or(0, |arm| length[arm.to as usize].saturating_add(arm.length));
        let here = level[node as usize];
        for arm in arms {
            let farther = here.saturating_add(arm.level);
            let known = &mut level[arm.to as usize];
            let step = &mut next[arm.to as usize];
            if farther < *known {
                waiting.add(arm.to, farther, *known);
                *known = farther;
                *step = arm.back;
            } else if farther == *known && farther != FAR {
                *step = arm.back.min(*step);
            }
        }
    }
}

/// The nearest to a node of some others, and the way to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Reach {
    /// The other node, by its position in the network.
    pub node: u32,
    /// The level distance to it.
    pub level: u32,
    /// The measured length of the way.
    pub length: u32,
    /// The list of the levy points on the way, from the first node, by its number.
    pub levies: u32,
}

/// The nearest to each node of a network of some of its nodes, by level distance.
#[derive(Clone, Debug)]
pub(super) struct Nearest {
    reach: Vec<Reach>,
    lists: Lists,
}

impl Nearest {
    /// Searches outward from `starts`. Of several that are equally near to a node, it takes the
    /// first in identifier order, and of equal ways there, the one with the first segment.
    pub fn new(network: &Network, starts: &[u32]) -> Self {
        let nodes = network.nodes().len();
        let mut search = Search::of(network);
        search.run_from(network, starts, &mut vec![NO_STEP; nodes]);
        let level = |node: u32| search.level[node as usize];
        let mut order: Vec<u32> = (0..nodes as u32).filter(|&n| level(n) != FAR).collect();
        order.sort_by_key(|&node| level(node));
        // A node without a way has the distance `FAR`, and so has one not visited yet.
        let none = Reach {
            node: 0,
            level: FAR,
            length: 0,
            levies: NO_POINTS,
        };
        let mut lists = ListMaker::new(network);
        let mut nearest = vec![none; nodes];
        for node in order {
            let ways = network.arms(node).iter().filter_map(|arm| {
                let on = nearest[arm.to as usize];
                (on.level.checked_add(arm.level) == Some(level(node))).then_some((arm, on))
            });
            nearest[node as usize] = match ways.min_by_key(|(_, on)| on.node) {
                Some((arm, on)) => Reach {
                    node: on.node,
                    level: level(node),
                    length: on.length.saturating_add(arm.length),
                    levies: lists.along(node, arm.segment, on.levies),
                },
                // Only a start has no way, since every segment has a level distance above 0.
                None => Reach {
                    node,
                    level: 0,
                    length: 0,
                    levies: lists.at_node(node, NO_POINTS),
                },
            };
        }
        Self {
            reach: nearest,
            lists: lists.finish(),
        }
    }

    /// The levy points on the way from `node` to the nearest, in order.
    pub fn levies(&self, node: u32) -> impl Iterator<Item = u32> + '_ {
        self.lists.points(self.reach[node as usize].levies)
    }

    /// The nearest to `node`, if there is a way to any.
    pub fn get(&self, node: u32) -> Option<Reach> {
        let reach = self.reach[node as usize];
        (reach.level != FAR).then_some(reach)
    }
}

/// Nodes, or other things, that wait to be visited, the nearest first: a radix heap. It doesn't
/// order those that are equally near.
///
/// What is added is never nearer than what was last taken. So a node waits by the highest binary
/// digit in which its distance differs from the last one taken, and is sorted only when it is among
/// the nearest.
pub(super) struct Queue<T> {
    /// The nodes with their distances, by the number of the digit. The first list has the distance
    /// last taken.
    lists: [Vec<(u32, T)>; 33],
    last: u32,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self {
            lists: std::array::from_fn(|_| Vec::new()),
            last: 0,
        }
    }
}

impl<T> Queue<T> {
    pub fn push(&mut self, level: u32, node: T) {
        let digit = u32::BITS - (level ^ self.last).leading_zeros();
        self.lists[digit as usize].push((level, node));
    }

    /// Takes one of the nearest.
    pub fn pop(&mut self) -> Option<(u32, T)> {
        self.sort_nearest()?;
        self.lists[0].pop()
    }

    /// Fills the first list, if it is empty, with those that are nearest. It gives `None` if nothing
    /// waits.
    fn sort_nearest(&mut self) -> Option<()> {
        if self.lists[0].is_empty() {
            let digit = self.lists.iter().position(|list| !list.is_empty())?;
            let mut list = std::mem::take(&mut self.lists[digit]);
            self.last = list.iter().map(|(level, _)| *level).min()?;
            for (level, node) in list.drain(..) {
                self.push(level, node);
            }
            // The nodes have all moved to lists before this one, whose memory is kept.
            self.lists[digit] = list;
        }
        Some(())
    }
}

impl Waiting for Queue<u32> {
    fn add(&mut self, node: u32, level: u32, _before: u32) {
        self.push(level, node);
    }

    fn next(&mut self, levels: &[u32]) -> Option<u32> {
        while let Some((level, node)) = self.pop() {
            // A node whose distance has become less waits more than once.
            if level == levels[node as usize] {
                return Some(node);
            }
        }
        self.last = 0;
        None
    }
}
