//! A search for the boxes near a place that doesn't look at all of them.

use crate::access::Bounds;

/// The most boxes that aren't divided further
const FEW: usize = 8;

/// The places found, and the number of boxes tested, including the boxes around divisions.
#[derive(Default)]
pub(crate) struct Search {
    pub places: Vec<usize>,
    pub tested: u64,
}

/// The boxes of some things, divided in two again and again by where they are
pub(crate) struct Tree {
    /// Each box with its place in the list that the tree was made from
    items: Vec<(usize, Bounds)>,
    /// The box round each division. The halves of the one at `i` are at `2 * i + 1` and `2 * i + 2`.
    around: Vec<Bounds>,
    /// The places of the boxes that aren't finite
    odd: Vec<usize>,
}

impl Tree {
    pub(crate) fn new(boxes: impl IntoIterator<Item = Bounds>) -> Self {
        let mut tree = Self {
            items: boxes.into_iter().enumerate().collect(),
            around: Vec::new(),
            odd: Vec::new(),
        };
        let odd = tree.items.iter().filter(|(_, bounds)| !bounds.is_finite());
        tree.odd = odd.map(|&(place, _)| place).collect();
        divide(&mut tree.items, 0, &mut tree.around);
        tree
    }

    /// The places of the boxes that meet one, in the order of the list
    pub(crate) fn near(&self, bounds: &Bounds) -> Search {
        self.matching(&|other| other.meet(bounds))
    }

    /// The places of the boxes that aren't apart from one, in the order of the list
    pub(crate) fn about(&self, bounds: &Bounds) -> Search {
        if !bounds.is_finite() {
            return Search {
                places: (0..self.items.len()).collect(),
                tested: 0,
            };
        }
        let mut found = self.near(bounds);
        if !self.odd.is_empty() {
            found.places.extend(&self.odd);
            found.places.sort_unstable();
            found.places.dedup();
        }
        found
    }

    /// The places of the boxes that pass a test, in the order of the list. A box has to pass if any part
    /// of it would.
    pub(crate) fn matching(&self, test: &impl Fn(&Bounds) -> bool) -> Search {
        let mut found = Search::default();
        self.search(&self.items, 0, test, &mut found);
        found.places.sort_unstable();
        found
    }

    fn search(
        &self,
        items: &[(usize, Bounds)],
        i: usize,
        test: &impl Fn(&Bounds) -> bool,
        found: &mut Search,
    ) {
        found.tested += 1;
        if !test(&self.around[i]) {
            return;
        }
        if items.len() <= FEW {
            found.tested += items.len() as u64;
            let items = items.iter().filter(|(_, bounds)| test(bounds));
            found.places.extend(items.map(|&(place, _)| place));
            return;
        }
        let (first, second) = items.split_at(items.len() / 2);
        self.search(first, 2 * i + 1, test, found);
        self.search(second, 2 * i + 2, test, found);
    }
}

fn divide(items: &mut [(usize, Bounds)], i: usize, around: &mut Vec<Bounds>) {
    // A box with a side that isn't a number meets no other. `min` and `max` leave it out.
    let all = items.iter().map(|&(_, bounds)| bounds);
    let nothing = Bounds {
        west: f64::INFINITY,
        east: f64::NEG_INFINITY,
        south: f64::INFINITY,
        north: f64::NEG_INFINITY,
    };
    let all = all.fold(nothing, |a, b| Bounds {
        west: a.west.min(b.west),
        east: a.east.max(b.east),
        south: a.south.min(b.south),
        north: a.north.max(b.north),
    });
    if around.len() <= i {
        around.resize(i + 1, nothing);
    }
    around[i] = all;
    if items.len() <= FEW {
        return;
    }
    let wide = all.east - all.west > all.north - all.south;
    let middle = |b: &Bounds| {
        if wide {
            b.west + b.east
        } else {
            b.south + b.north
        }
    };
    let half = items.len() / 2;
    items.select_nth_unstable_by(half, |(_, a), (_, b)| middle(a).total_cmp(&middle(b)));
    let (first, second) = items.split_at_mut(half);
    divide(first, 2 * i + 1, around);
    divide(second, 2 * i + 2, around);
}
