//! The nodes that wait in a search, in buckets by distance.

use super::network::Network;
use super::search::{FAR, Waiting};

/// The most buckets that a search may have.
const MOST_BUCKETS: usize = 4096;

/// The buckets in a word of [`Buckets::filled`].
const WORD: usize = u64::BITS as usize;

/// Nodes that wait to be visited, in buckets of equal width by their distance.
///
/// No bucket is wider than the shortest segment. So the way to a node never goes by another node of
/// its bucket, and all in the nearest bucket have their least distance and can be visited in any
/// order. What is added is never farther from the nearest bucket than the longest segment, so the
/// same few buckets are used again in turn, as if in a ring.
pub(super) struct Buckets {
    /// The nodes in each bucket. A node whose distance has become less is in more than one, and is
    /// visited from the nearest.
    lists: Vec<Vec<u32>>,
    /// Whether each bucket may have nodes, as a binary digit.
    filled: Vec<u64>,
    /// The width of a bucket, as a power of two.
    width: u32,
    /// The number of the nearest bucket, counted from the start of the search.
    current: u32,
}

impl Buckets {
    /// Empty buckets for the segments of `network`, or `None` if they are of such different lengths
    /// that it would take too many.
    pub fn new(network: &Network) -> Option<Self> {
        let segments = network.segments().iter();
        let levels = segments.filter(|s| s.from != s.to).map(|s| s.level);
        let width = levels.clone().min()?.checked_ilog2()?;
        // The nearest bucket, and those up to the end of the longest segment from any place in it.
        let count = (levels.max()? >> width) as usize + 2;
        let count = count.next_power_of_two().max(WORD);
        (count <= MOST_BUCKETS).then(|| Self {
            lists: vec![Vec::new(); count],
            filled: vec![0; count / WORD],
            width,
            current: 0,
        })
    }

    /// The place in the ring of the bucket of a number.
    fn place(&self, number: u32) -> usize {
        number as usize & (self.lists.len() - 1)
    }

    /// How many buckets after the one at `place` the next is that may have nodes.
    fn ahead(&self, place: usize) -> Option<u32> {
        let (first, digit) = (place / WORD, place % WORD);
        let near = self.filled[first] >> digit;
        if near != 0 {
            return Some(near.trailing_zeros());
        }
        // The first word comes again at the end, for the buckets before `place`.
        (1..=self.filled.len()).find_map(|words| {
            let filled = self.filled[(first + words) % self.filled.len()];
            let ahead = (words * WORD - digit) as u32 + filled.trailing_zeros();
            (filled != 0).then_some(ahead)
        })
    }
}

impl Waiting for Buckets {
    fn add(&mut self, node: u32, level: u32, before: u32) {
        let number = level >> self.width;
        if before != FAR && before >> self.width == number {
            // It is in the bucket already.
            return;
        }
        let place = self.place(number);
        self.lists[place].push(node);
        self.filled[place / WORD] |= 1 << (place % WORD);
    }

    fn next(&mut self, levels: &[u32]) -> Option<u32> {
        loop {
            let place = self.place(self.current);
            while let Some(node) = self.lists[place].pop() {
                if levels[node as usize] >> self.width == self.current {
                    return Some(node);
                }
            }
            self.filled[place / WORD] &= !(1 << (place % WORD));
            let Some(ahead) = self.ahead(place) else {
                self.current = 0;
                return None;
            };
            self.current += ahead;
        }
    }
}
