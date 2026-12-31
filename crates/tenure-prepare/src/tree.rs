//! A search for the boxes near a place that doesn't look at all of them.

use crate::access::Bounds;

/// The most boxes that aren't divided further
const FEW: usize = 8;

/// The boxes of some things, divided in two again and again by where they are
pub(crate) struct Tree {
    /// Each box with its place in the list that the tree was made from
    items: Vec<(usize, Bounds)>,
    /// The box round each division. The halves of the one at `i` are at `2 * i + 1` and `2 * i + 2`.
    around: Vec<Bounds>,
}

impl Tree {
    pub(crate) fn new(boxes: impl IntoIterator<Item = Bounds>) -> Self {
        let mut tree = Self {
            items: boxes.into_iter().enumerate().collect(),
            around: Vec::new(),
        };
        divide(&mut tree.items, 0, &mut tree.around);
        tree
    }

    /// The places of the boxes that meet one, in the order of the list
    pub(crate) fn near(&self, bounds: &Bounds) -> Vec<usize> {
        let mut found = Vec::new();
        self.search(&self.items, 0, bounds, &mut found);
        found.sort_unstable();
        found
    }

    fn search(&self, items: &[(usize, Bounds)], i: usize, near: &Bounds, found: &mut Vec<usize>) {
        if !self.around[i].meet(near) {
            return;
        }
        if items.len() <= FEW {
            let items = items.iter().filter(|(_, bounds)| bounds.meet(near));
            found.extend(items.map(|&(place, _)| place));
            return;
        }
        let (first, second) = items.split_at(items.len() / 2);
        self.search(first, 2 * i + 1, near, found);
        self.search(second, 2 * i + 2, near, found);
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
