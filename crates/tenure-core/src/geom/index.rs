//! A spatial index of bounding boxes: a hierarchical grid.

use std::collections::BTreeMap;

use super::{Point, Rect};

/// The finest cells are 2<sup>6</sup> dm, 6.4 m, on a side, about the width of a narrow parcel.
const BASE_SHIFT: u32 = 6;

/// The number of levels. The coarsest cells are 2<sup>32</sup> dm on a side, larger than any box
/// of `i32` coordinates.
const LEVELS: usize = 27;

/// A cell: its level, then its row and column at that level.
type Cell = (u8, i64, i64);

/// A spatial index that maps keys to bounding boxes and finds the keys whose boxes meet a box or
/// a point.
///
/// Keys are supplied by the caller, typically a table's row handles, and are unique: inserting a
/// key that is present moves it. Queries return keys in ascending order, so their results depend
/// only on the index's contents, never on the order of insertions and removals.
///
/// # Structure and cost
///
/// The index is a hierarchical grid. Level `L` divides the plane into square cells
/// 2<sup>6+L</sup> dm on a side, from 6.4 m at level 0 to beyond any plane at the top. Each item
/// lives in one cell: at the lowest level whose cells are at least as large as the item's longer
/// side, in the cell holding its south-west corner. An item therefore reaches at most one cell
/// past its own on each axis, and a query visits, at each level that holds items, only the cells
/// whose items could reach the query box. Cells are kept in a `BTreeMap`, so only occupied cells
/// take memory and the plane needs no fixed extent.
///
/// Inserting, moving or removing an item costs `O(log n)`. Querying a small box costs `O(log n)`
/// for each occupied level, plus the items it finds and their near neighbours. A query box many
/// cells high scans whole levels, at worst every item once.
///
/// A uniform grid would need a cell size to suit both 5 m parcels and kilometre-long walls and
/// districts, and would register a large item in every cell it covers. An R-tree adapts to sizes
/// as this does, but its shape depends on the order of insertions, and removals and moves need
/// rebalancing. Here each item's cell depends only on its box, so an edit to one item touches one
/// cell and the structure is the same however the index was built.
#[derive(Clone, Debug)]
pub struct SpatialIndex<K> {
    /// Each key's box.
    items: BTreeMap<K, Rect>,
    /// Each occupied cell's items, sorted by key.
    cells: BTreeMap<Cell, Vec<(K, Rect)>>,
    /// How many items each level holds, so that queries skip empty levels.
    level_counts: [usize; LEVELS],
}

impl<K> Default for SpatialIndex<K> {
    fn default() -> Self {
        SpatialIndex {
            items: BTreeMap::new(),
            cells: BTreeMap::new(),
            level_counts: [0; LEVELS],
        }
    }
}

/// The level whose cells are the smallest that are at least as large as the box's longer side.
fn level_of(rect: &Rect) -> usize {
    let extent = rect.width().max(rect.height()) as u64;
    let base = 1_u64 << BASE_SHIFT;
    if extent <= base {
        return 0;
    }
    // The number of bits in extent - 1 is the base-2 logarithm of extent, rounded up.
    let bits = u64::BITS - (extent - 1).leading_zeros();
    (bits - BASE_SHIFT) as usize
}

/// The cell at `level` holding point `p`.
fn cell_of(level: usize, p: Point) -> Cell {
    let shift = BASE_SHIFT + level as u32;
    (
        level as u8,
        i64::from(p.y) >> shift,
        i64::from(p.x) >> shift,
    )
}

impl<K: Ord + Copy> SpatialIndex<K> {
    /// An empty index.
    pub fn new() -> Self {
        Self::default()
    }

    /// The number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the index has no items.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The box of `key`, if it is present.
    pub fn get(&self, key: &K) -> Option<Rect> {
        self.items.get(key).copied()
    }

    /// Inserts `key` with box `rect`, or moves it there if it is present, and returns its
    /// previous box.
    pub fn insert(&mut self, key: K, rect: Rect) -> Option<Rect> {
        let previous = self.remove(&key);
        let level = level_of(&rect);
        let entries = self.cells.entry(cell_of(level, rect.min())).or_default();
        let at = entries.partition_point(|(k, _)| *k < key);
        entries.insert(at, (key, rect));
        self.items.insert(key, rect);
        self.level_counts[level] += 1;
        previous
    }

    /// Removes `key` and returns its box, or `None` if it was not present.
    pub fn remove(&mut self, key: &K) -> Option<Rect> {
        let rect = self.items.remove(key)?;
        let level = level_of(&rect);
        let cell = cell_of(level, rect.min());
        let entries = self
            .cells
            .get_mut(&cell)
            .expect("every item is in the cell of its box");
        let at = entries
            .binary_search_by(|(k, _)| k.cmp(key))
            .expect("every item is in the cell of its box");
        entries.remove(at);
        if entries.is_empty() {
            self.cells.remove(&cell);
        }
        self.level_counts[level] -= 1;
        Some(rect)
    }

    /// The keys and boxes of every item, in ascending order of key.
    pub fn iter(&self) -> impl Iterator<Item = (K, Rect)> + '_ {
        self.items.iter().map(|(k, r)| (*k, *r))
    }

    /// The keys of the items whose boxes share at least one point with `rect`, edges and corners
    /// included, in ascending order.
    pub fn query_rect(&self, rect: Rect) -> Vec<K> {
        self.query_counted(rect).0
    }

    /// What [`query_rect`](SpatialIndex::query_rect) gives, and the steps that finding it took: the
    /// rows, cells and items looked at. It is for a caller that limits its work.
    pub fn query_counted(&self, rect: Rect) -> (Vec<K>, u64) {
        let mut found = Vec::new();
        let mut steps = 0;
        for (level, &count) in self.level_counts.iter().enumerate() {
            if count == 0 {
                continue;
            }
            // An item's south-west corner is at most one cell size west and south of any point
            // it covers, so its cell is at most one row and column before the query's.
            let (_, row_lo, col_lo) = cell_of(level, rect.min());
            let (_, row_hi, col_hi) = cell_of(level, rect.max());
            let (row_lo, col_lo) = (row_lo - 1, col_lo - 1);
            let level = level as u8;
            let mut looked = 0;
            let mut take = |entries: &Vec<(K, Rect)>| {
                steps += entries.len() as u64;
                found.extend(
                    entries
                        .iter()
                        .filter(|(_, r)| r.intersects(&rect))
                        .map(|(k, _)| *k),
                );
            };
            if (row_hi - row_lo + 1) as u64 > count as u64 {
                // More rows than items: scanning the whole level is cheaper.
                let whole = (level, i64::MIN, i64::MIN)..=(level, i64::MAX, i64::MAX);
                for ((_, _, col), entries) in self.cells.range(whole) {
                    looked += 1;
                    if (col_lo..=col_hi).contains(col) {
                        take(entries);
                    }
                }
            } else {
                for row in row_lo..=row_hi {
                    looked += 1;
                    for (_, entries) in self
                        .cells
                        .range((level, row, col_lo)..=(level, row, col_hi))
                    {
                        take(entries);
                    }
                }
            }
            steps += looked;
        }
        found.sort_unstable();
        (found, steps)
    }

    /// The keys of the items whose boxes contain `p`, edges and corners included, in ascending
    /// order.
    pub fn query_point(&self, p: Point) -> Vec<K> {
        self.query_rect(Rect::of_point(p))
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::Sequence;
    use super::*;

    fn p(x: i32, y: i32) -> Point {
        Point::new(x, y)
    }

    fn r(x0: i32, y0: i32, x1: i32, y1: i32) -> Rect {
        Rect::new(p(x0, y0), p(x1, y1))
    }

    #[test]
    fn levels_fit_their_items() {
        assert_eq!(level_of(&Rect::of_point(p(5, 5))), 0);
        assert_eq!(level_of(&r(0, 0, 64, 10)), 0);
        assert_eq!(level_of(&r(0, 0, 65, 10)), 1);
        assert_eq!(level_of(&r(0, 0, 10, 128)), 1);
        assert_eq!(level_of(&r(0, 0, 10, 129)), 2);
        assert_eq!(
            level_of(&r(i32::MIN, i32::MIN, i32::MAX, i32::MAX)),
            LEVELS - 1
        );
        assert_eq!(cell_of(0, p(-1, 64)), (0, 1, -1));
        assert_eq!(cell_of(1, p(-129, 127)), (1, 0, -2));
    }

    #[test]
    fn insert_get_and_remove() {
        let mut index = SpatialIndex::new();
        assert!(index.is_empty());
        assert_eq!(index.insert(7_u32, r(0, 0, 10, 10)), None);
        assert_eq!(index.insert(3, r(100, 100, 110, 110)), None);
        assert_eq!(index.len(), 2);
        assert_eq!(index.get(&7), Some(r(0, 0, 10, 10)));
        assert_eq!(index.query_point(p(5, 5)), vec![7]);
        assert_eq!(index.query_point(p(105, 105)), vec![3]);

        // Moving an item.
        assert_eq!(
            index.insert(7, r(100, 100, 5000, 5000)),
            Some(r(0, 0, 10, 10))
        );
        assert_eq!(index.len(), 2);
        assert!(index.query_point(p(5, 5)).is_empty());
        assert_eq!(index.query_point(p(105, 105)), vec![3, 7]);

        assert_eq!(index.remove(&3), Some(r(100, 100, 110, 110)));
        assert_eq!(index.remove(&3), None);
        assert_eq!(index.query_point(p(105, 105)), vec![7]);
        assert_eq!(
            index.iter().collect::<Vec<_>>(),
            vec![(7, r(100, 100, 5000, 5000))]
        );
        assert_eq!(index.remove(&7), Some(r(100, 100, 5000, 5000)));
        assert!(index.is_empty());
        assert!(index.cells.is_empty());
        assert_eq!(index.level_counts, [0; LEVELS]);
    }

    #[test]
    fn a_query_counts_the_rows_and_items_that_it_looks_at() {
        let mut index = SpatialIndex::new();
        for key in 0..5 {
            index.insert(key, r(0, 0, 10, 10));
        }
        // One in the same cell, and one far from it.
        index.insert(5, r(20, 20, 30, 30));
        index.insert(6, r(6400, 0, 6410, 10));
        let (found, steps) = index.query_counted(Rect::of_point(p(5, 5)));
        assert_eq!((found, steps), (vec![0, 1, 2, 3, 4], 2 + 6));
    }

    #[test]
    fn queries_include_edges_and_corners() {
        let mut index = SpatialIndex::new();
        index.insert(1, r(0, 0, 64, 64));
        index.insert(2, r(64, 64, 128, 128));
        index.insert(3, Rect::of_point(p(64, 0)));
        assert_eq!(index.query_point(p(64, 64)), vec![1, 2]);
        assert_eq!(index.query_point(p(64, 0)), vec![1, 3]);
        assert_eq!(index.query_rect(r(65, 0, 200, 63)), Vec::<i32>::new());
        assert_eq!(index.query_rect(r(-1000, -1000, 1000, 1000)), vec![1, 2, 3]);
    }

    #[test]
    fn items_across_cell_boundaries_and_the_origin() {
        let mut index = SpatialIndex::new();
        // Each box straddles cell boundaries at its level, and some straddle the origin.
        index.insert(1, r(-1, -1, 1, 1));
        index.insert(2, r(63, 63, 65, 65));
        index.insert(3, r(-200, 50, -70, 120));
        index.insert(4, r(i32::MIN, i32::MIN, i32::MAX, i32::MAX));
        assert_eq!(index.query_point(p(0, 0)), vec![1, 4]);
        assert_eq!(index.query_point(p(65, 63)), vec![2, 4]);
        assert_eq!(index.query_point(p(-70, 120)), vec![3, 4]);
        assert_eq!(index.query_point(p(i32::MAX, i32::MIN)), vec![4]);
        assert_eq!(
            index.query_rect(r(i32::MIN, i32::MIN, i32::MAX, i32::MAX)),
            vec![1, 2, 3, 4]
        );
    }

    fn random_rect(seq: &mut Sequence) -> Rect {
        let corner = seq.point(-50_000, 50_000);
        // Mostly parcels and buildings, some points, and the occasional street, wall or district.
        let size = match seq.range(0, 9) {
            0 => 0,
            1..=6 => 400,
            7 | 8 => 4000,
            _ => 60_000,
        };
        let (w, h) = (seq.range(0, size), seq.range(0, size));
        Rect::new(corner, p(corner.x + w, corner.y + h))
    }

    fn brute_force(items: &BTreeMap<u32, Rect>, query: &Rect) -> Vec<u32> {
        items
            .iter()
            .filter(|(_, r)| r.intersects(query))
            .map(|(k, _)| *k)
            .collect()
    }

    #[test]
    fn queries_agree_with_a_brute_force_scan() {
        let mut seq = Sequence::new(20);
        let mut index = SpatialIndex::new();
        let mut model = BTreeMap::new();
        for step in 0..6000 {
            let key = seq.range(0, 2999) as u32;
            match seq.range(0, 3) {
                0 => assert_eq!(index.remove(&key), model.remove(&key)),
                _ => {
                    let rect = random_rect(&mut seq);
                    assert_eq!(index.insert(key, rect), model.insert(key, rect));
                }
            }
            if step % 20 == 0 {
                assert_eq!(index.len(), model.len());
                let q = random_rect(&mut seq);
                assert_eq!(index.query_rect(q), brute_force(&model, &q), "{q:?}");
                let pt = seq.point(-50_000, 50_000);
                assert_eq!(
                    index.query_point(pt),
                    brute_force(&model, &Rect::of_point(pt))
                );
                // A tall, thin query, which takes the whole-level path at the fine levels.
                let tall = Rect::new(p(pt.x, -60_000), p(pt.x + 50, 60_000));
                assert_eq!(index.query_rect(tall), brute_force(&model, &tall));
            }
        }
        assert_eq!(index.iter().collect::<BTreeMap<_, _>>(), model);
        let total: usize = index.cells.values().map(Vec::len).sum();
        assert_eq!(total, model.len());
        assert_eq!(index.level_counts.iter().sum::<usize>(), model.len());
    }

    #[test]
    fn structure_does_not_depend_on_insertion_order() {
        let mut seq = Sequence::new(21);
        let items: Vec<(u32, Rect)> = (0..500).map(|k| (k, random_rect(&mut seq))).collect();
        let mut forward = SpatialIndex::new();
        for &(k, rect) in &items {
            forward.insert(k, rect);
        }
        let mut backward = SpatialIndex::new();
        for &(k, rect) in items.iter().rev() {
            // Insert somewhere else first, then move, to vary the history as well as the order.
            backward.insert(k, r(0, 0, 1, 1));
            backward.insert(k, rect);
        }
        assert_eq!(format!("{forward:?}"), format!("{backward:?}"));
        for _ in 0..50 {
            let q = random_rect(&mut seq);
            assert_eq!(forward.query_rect(q), backward.query_rect(q));
        }
    }
}
