//! The search for the least level distance from one node to every other.

use super::network::Network;

/// The next step at the start of a search, and where there is no way to it.
pub(super) const NO_STEP: u8 = u8::MAX;

/// The level distance in a search of a node that it has not reached.
pub(super) const FAR: u32 = u32::MAX;

/// A search outward from a node, whose memory is used again by the next.
pub(super) struct Search {
    /// The level distance of each node from the start, or [`FAR`].
    pub level: Vec<u32>,
    /// The measured length of the way that the next steps give from each node reached.
    pub length: Vec<u32>,
    waiting: Queue,
}

impl Search {
    pub fn new(nodes: usize) -> Self {
        Self {
            level: vec![FAR; nodes],
            length: vec![0; nodes],
            waiting: Queue::default(),
        }
    }

    /// Finds the least level distance from `start` to each node, and writes in `next` each node's
    /// next step toward the start: the first of its arms that starts a way of that distance. A way
    /// whose distance does not fit in 32 bits is no way, and the next step of a node without one is
    /// left as it is.
    pub fn run(&mut self, network: &Network, start: u32, next: &mut [u8]) {
        self.level.fill(FAR);
        self.level[start as usize] = 0;
        next[start as usize] = NO_STEP;
        self.waiting.last = 0;
        self.waiting.push(0, start);
        while let Some((level, node)) = self.waiting.pop() {
            if level != self.level[node as usize] {
                continue;
            }
            let arms = network.arms(node);
            // Every segment has a level distance above 0, so whatever is on a way of the least
            // distance is nearer, and has been visited.
            let step = next[node as usize];
            self.length[node as usize] = arms.get(usize::from(step)).map_or(0, |arm| {
                self.length[arm.to as usize].saturating_add(arm.length)
            });
            for arm in arms {
                let farther = level.saturating_add(arm.level);
                let known = &mut self.level[arm.to as usize];
                let step = &mut next[arm.to as usize];
                if farther < *known {
                    *known = farther;
                    *step = arm.back;
                    self.waiting.push(farther, arm.to);
                } else if farther == *known && farther != FAR {
                    *step = arm.back.min(*step);
                }
            }
        }
    }
}

/// Nodes that wait to be visited, the nearest first: a radix heap.
///
/// What is added is never nearer than what was last taken. So a node waits by the highest binary
/// digit in which its distance differs from the last one taken, and is sorted only when it is among
/// the nearest.
struct Queue {
    /// The nodes with their distances, by the number of the digit. The first list has the distance
    /// last taken.
    lists: [Vec<(u32, u32)>; 33],
    last: u32,
}

impl Default for Queue {
    fn default() -> Self {
        Self {
            lists: std::array::from_fn(|_| Vec::new()),
            last: 0,
        }
    }
}

impl Queue {
    fn push(&mut self, level: u32, node: u32) {
        let digit = u32::BITS - (level ^ self.last).leading_zeros();
        self.lists[digit as usize].push((level, node));
    }

    fn pop(&mut self) -> Option<(u32, u32)> {
        if self.lists[0].is_empty() {
            let digit = self.lists.iter().position(|list| !list.is_empty())?;
            let mut list = std::mem::take(&mut self.lists[digit]);
            self.last = list.iter().map(|&(level, _)| level).min()?;
            for (level, node) in list.drain(..) {
                self.push(level, node);
            }
            // The nodes have all moved to lists before this one, whose memory is kept.
            self.lists[digit] = list;
        }
        self.lists[0].pop()
    }
}
