//! Households by where they live, to find the nearest of those with the fewest lots.
//!
//! The homes are a k-d tree. The middle home of a range parts the others by the longer side of the
//! box around them all, half before it and half after. Each range keeps its box and the fewest
//! lots that any household in it has, so a search leaves out the ranges that can have nobody
//! better than the one it has found. A search or a change takes time in proportion to the depth of
//! the tree for homes spread as a town's are, however far off the nearest is.

use std::collections::BTreeMap;
use std::ops::Range;

use tenure_core::geom::{Point, Rect, squared_distance};

/// The homes of households, each with a number for the household.
pub(super) struct Nearby {
    /// The homes, in the order of the tree.
    homes: Vec<Home>,
    /// Where each household's home is among them.
    places: BTreeMap<usize, usize>,
}

struct Home {
    at: Point,
    household: usize,
    /// How many lots the household has.
    lots: u32,
    /// The box around the homes of the range of which this is the middle.
    bounds: Rect,
    /// The fewest lots that any household of the range has.
    fewest: u32,
}

impl Nearby {
    /// Homes, each given as where it is, the household's number and how many lots that has.
    pub(super) fn new(homes: Vec<(Point, usize, u32)>) -> Self {
        let homes = homes.into_iter().map(|(at, household, lots)| Home {
            at,
            household,
            lots,
            bounds: Rect::of_point(at),
            fewest: lots,
        });
        let mut homes: Vec<_> = homes.collect();
        arrange(&mut homes);
        let places = homes.iter().zip(0..);
        let places = places.map(|(home, place)| (home.household, place));
        Self {
            places: places.collect(),
            homes,
        }
    }

    /// The household with the fewest lots of those that `suits` accepts, and of several, the
    /// nearest to `from`, and then the one with the lowest number.
    pub(super) fn nearest(&self, from: Point, suits: impl Fn(usize) -> bool) -> Option<usize> {
        let mut best = None;
        self.search(0..self.homes.len(), from, &suits, &mut best);
        best.map(|(_, _, household)| household)
    }

    /// Counts one more lot for a household, if it is one of these.
    pub(super) fn add_lot(&mut self, household: usize) {
        let Some(&place) = self.places.get(&household) else {
            return;
        };
        self.homes[place].lots += 1;
        // The ranges that the home is in, the widest first.
        let mut ranges = Vec::new();
        let mut range = 0..self.homes.len();
        while middle(&range) != place {
            let [before, after] = halves(&range);
            ranges.push(range);
            range = if place < before.end { before } else { after };
        }
        ranges.push(range);
        for range in ranges.iter().rev() {
            let fewest = halves(range).into_iter().filter(|half| !half.is_empty());
            let fewest = fewest.map(|half| self.homes[middle(&half)].fewest).min();
            let home = &mut self.homes[middle(range)];
            home.fewest = fewest.map_or(home.lots, |fewest| fewest.min(home.lots));
        }
    }

    /// Looks in a range for a better one than `best`, which is given as its number of lots, its
    /// squared distance and its number.
    fn search(
        &self,
        range: Range<usize>,
        from: Point,
        suits: &impl Fn(usize) -> bool,
        best: &mut Option<(u32, u64, usize)>,
    ) {
        if range.is_empty() {
            return;
        }
        if best.is_some_and(|(lots, distance, _)| self.bound(&range, from) > (lots, distance)) {
            return;
        }
        let home = &self.homes[middle(&range)];
        let found = (home.lots, squared_distance(from, home.at), home.household);
        if best.is_none_or(|best| found < best) && suits(home.household) {
            *best = Some(found);
        }
        let mut halves = halves(&range);
        halves.sort_by_key(|half| (!half.is_empty()).then(|| self.bound(half, from)));
        for half in halves {
            self.search(half, from, suits, best);
        }
    }

    /// The fewest lots that a household of a range has, and the squared distance to its box. The
    /// range has a home at least.
    fn bound(&self, range: &Range<usize>, from: Point) -> (u32, u64) {
        let home = &self.homes[middle(range)];
        let (least, most) = (home.bounds.min(), home.bounds.max());
        let near = Point::new(from.x.clamp(least.x, most.x), from.y.clamp(least.y, most.y));
        (home.fewest, squared_distance(from, near))
    }
}

fn middle(range: &Range<usize>) -> usize {
    range.start + range.len() / 2
}

/// The homes of a range before its middle, and those after it.
fn halves(range: &Range<usize>) -> [Range<usize>; 2] {
    let middle = middle(range);
    [range.start..middle, middle + 1..range.end]
}

/// Puts homes in the order of the tree.
fn arrange(homes: &mut [Home]) {
    let points: Vec<_> = homes.iter().map(|home| home.at).collect();
    let Some(bounds) = Rect::of_points(&points) else {
        return;
    };
    let fewest = homes.iter().map(|home| home.lots).min().unwrap_or(0);
    let wide = bounds.width() >= bounds.height();
    let middle = middle(&(0..homes.len()));
    let (before, home, after) = homes.select_nth_unstable_by_key(middle, |home| {
        let Point { x, y } = home.at;
        let (first, second) = if wide { (x, y) } else { (y, x) };
        (first, second, home.household)
    });
    home.bounds = bounds;
    home.fewest = fewest;
    arrange(before);
    arrange(after);
}

#[cfg(test)]
mod tests {
    use tenure_core::random::{Purpose, Seed, Stream};

    use super::*;

    /// The tree finds whom a look at every home finds, as households take lots, with some passed
    /// over and many as near as each other.
    #[test]
    fn the_nearest_with_the_fewest_lots_is_found() {
        let mut draws = Stream::new(Seed(7), 0, 0, Purpose(0));
        let mut below = |bound| i32::try_from(draws.below(bound)).unwrap();
        let mut homes: Vec<_> = (0..150)
            .map(|household| (Point::new(below(40), below(25)), household, 0))
            .collect();
        let mut nearby = Nearby::new(homes.clone());
        for step in 0..600 {
            // Half of the lots are far from every home.
            let far = if step % 2 == 0 { 0 } else { 1000 };
            let from = Point::new(below(40) + far, below(25));
            let passed_over = usize::try_from(below(10)).unwrap();
            let suits = |household| household % 10 != passed_over;
            let suitable = homes.iter().filter(|home| suits(home.1));
            let nearest = suitable
                .map(|&(at, household, lots)| (lots, squared_distance(from, at), household))
                .min();
            let (_, _, nearest) = nearest.unwrap();
            assert_eq!(nearby.nearest(from, suits), Some(nearest));
            homes[nearest].2 += 1;
            nearby.add_lot(nearest);
        }
        assert_eq!(nearby.nearest(Point::new(0, 0), |_| false), None);
        assert_eq!(
            Nearby::new(Vec::new()).nearest(Point::new(0, 0), |_| true),
            None
        );
    }
}
