//! Rows stored together by the row that owns them, as the people of a household are.
//!
//! A [`Table`](tenure_core::table::Table) gives each row a slot of its own for as long as it lives,
//! wherever the lowest free slot is, so the people of one household would be spread over the
//! table and a pass over households would miss the processor's cache for each of them. Here the
//! rows of a group lie side by side, and move when the group grows or shrinks. They therefore have
//! no handles. A row is addressed by its group and its position in the group, and the owner of the
//! group keeps the [`Group`] as one of its own columns.
//!
//! # Blocks
//!
//! A group of `n` rows has a block of slots whose size is the least power of two that is at least
//! `n`, and an empty group has none. A group that outgrows its block, or would fit in the next
//! smaller size, moves to another block. A block that is given up is used again by the next group
//! that needs one of its size, the lowest first, and otherwise blocks are added at the end. The
//! same changes in the same order therefore give the same slots.
//!
//! A block is never divided or joined to another, so the number of slots is the most blocks of each
//! size that have been in use at once, added over the sizes. Eight groups of one row that are
//! emptied, and then one group of eight, take 16 slots. The number does not follow the length of
//! the run.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::ops::Range;

use tenure_core::table::Columns;

/// Where the rows of a group are. The default is an empty group.
///
/// Only the owner of a group keeps its `Group`, since every change to the group rewrites it. A copy
/// made before a change may name slots that belong to another group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Group {
    start: u32,
    len: u32,
}

impl Group {
    /// The number of rows.
    #[must_use]
    pub const fn len(self) -> usize {
        self.len as usize
    }

    /// Whether the group has no rows.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    /// The slots of the rows, for reading columns directly.
    #[must_use]
    pub const fn slots(self) -> Range<usize> {
        self.start as usize..self.start as usize + self.len as usize
    }
}

/// The size of the block of a group of `len` rows.
fn block_size(len: u32) -> u32 {
    if len == 0 {
        return 0;
    }
    len.checked_next_power_of_two()
        .expect("a group has at most 2^31 rows")
}

/// A store of rows in groups, with their values in the columns `C`.
///
/// Every column has [`slot_count`](GroupedRows::slot_count) values. Those outside every group are
/// left over from other rows.
#[derive(Default)]
pub struct GroupedRows<C> {
    columns: C,
    /// The starts of the free blocks of each size, by the size's power of two.
    free: [BinaryHeap<Reverse<u32>>; 32],
    slot_count: u32,
}

impl<C: Columns> GroupedRows<C>
where
    C::Row: Clone,
{
    /// Adds `row` at the end of `group`.
    ///
    /// # Panics
    ///
    /// If the store would have more than `u32::MAX` slots.
    pub fn push(&mut self, group: &mut Group, row: C::Row) {
        self.fit(group, group.len + 1, &row);
        self.columns.put(group.slots().end, row);
        group.len += 1;
    }

    /// Adds `rows` at the end of `group`, which moves once at most.
    ///
    /// # Panics
    ///
    /// If the store would have more than `u32::MAX` slots.
    pub fn extend(&mut self, group: &mut Group, rows: Vec<C::Row>) {
        let Some(filler) = rows.first().cloned() else {
            return;
        };
        let added = u32::try_from(rows.len()).ok();
        let len = added.and_then(|added| group.len.checked_add(added));
        self.fit(group, len.expect("a group has at most 2^31 rows"), &filler);
        for row in rows {
            self.columns.put(group.slots().end, row);
            group.len += 1;
        }
    }

    /// Removes the row at `position` in `group` and returns it. The last row of the group takes
    /// its position.
    ///
    /// # Panics
    ///
    /// If the group has no row at `position`.
    pub fn swap_remove(&mut self, group: &mut Group, position: usize) -> C::Row {
        assert!(position < group.len(), "the group has no row at {position}");
        let last = group.len() - 1;
        self.swap(*group, position, last);
        let removed = self.columns.row(group.slots().start + last);
        self.fit(group, group.len - 1, &removed);
        group.len -= 1;
        removed
    }

    /// Exchanges the rows at positions `a` and `b` in `group`.
    ///
    /// # Panics
    ///
    /// If the group has no row at one of them.
    pub fn swap(&mut self, group: Group, a: usize, b: usize) {
        assert!(
            a.max(b) < group.len(),
            "the group has no row at {}",
            a.max(b)
        );
        let start = group.slots().start;
        let first = self.columns.row(start + a);
        let second = self.columns.row(start + b);
        self.columns.put(start + a, second);
        self.columns.put(start + b, first);
    }

    /// The row at `position` in `group`, or `None` if the group is shorter.
    #[must_use]
    pub fn get(&self, group: Group, position: usize) -> Option<C::Row> {
        (position < group.len()).then(|| self.columns.row(group.slots().start + position))
    }

    /// The columns, for reading. The rows of a group are at its [`slots`](Group::slots).
    #[must_use]
    pub fn columns(&self) -> &C {
        &self.columns
    }

    /// The columns, for writing values. Every column must keep
    /// [`slot_count`](GroupedRows::slot_count) values.
    #[must_use]
    pub fn columns_mut(&mut self) -> &mut C {
        &mut self.columns
    }

    /// The number of slots, in groups and free, which is the length of every column.
    #[must_use]
    pub fn slot_count(&self) -> usize {
        self.slot_count as usize
    }

    /// Gives `group` a block of the size for `len` rows, if its own is of another size, and moves
    /// as many of its rows as fit. `filler` is written to slots that are new.
    fn fit(&mut self, group: &mut Group, len: u32, filler: &C::Row) {
        let old = block_size(group.len);
        let new = block_size(len);
        if old == new {
            return;
        }
        let start = if new == 0 { 0 } else { self.take(new, filler) };
        for offset in 0..group.len.min(len) {
            let row = self.columns.row((group.start + offset) as usize);
            self.columns.put((start + offset) as usize, row);
        }
        if old != 0 {
            self.free[old.trailing_zeros() as usize].push(Reverse(group.start));
        }
        group.start = start;
    }

    /// The start of the lowest free block of `size` slots, or of a new one at the end.
    fn take(&mut self, size: u32, filler: &C::Row) -> u32 {
        if let Some(Reverse(start)) = self.free[size.trailing_zeros() as usize].pop() {
            return start;
        }
        let start = self.slot_count;
        self.slot_count = start
            .checked_add(size)
            .expect("a store has at most u32::MAX slots");
        for slot in start..self.slot_count {
            self.columns.put(slot as usize, filler.clone());
        }
        start
    }
}

#[cfg(test)]
mod tests {
    use tenure_core::random::{Purpose, Seed, Stream};

    use super::*;

    type Numbers = GroupedRows<Vec<u32>>;

    fn rows(numbers: &Numbers, group: Group) -> Vec<u32> {
        (0..group.len())
            .map(|position| numbers.get(group, position).unwrap())
            .collect()
    }

    #[test]
    fn the_last_row_takes_the_place_of_one_removed() {
        let mut numbers = Numbers::default();
        let mut group = Group::default();
        for row in [10, 11, 12, 13] {
            numbers.push(&mut group, row);
        }
        assert_eq!(numbers.swap_remove(&mut group, 1), 11);
        assert_eq!(rows(&numbers, group), [10, 13, 12]);
        assert_eq!(numbers.swap_remove(&mut group, 2), 12);
        numbers.swap(group, 0, 1);
        assert_eq!(rows(&numbers, group), [13, 10]);
        assert_eq!(numbers.get(group, 2), None);
    }

    #[test]
    #[should_panic(expected = "no row at 1")]
    fn a_row_past_the_end_cannot_be_removed() {
        let mut numbers = Numbers::default();
        let mut group = Group::default();
        numbers.push(&mut group, 10);
        numbers.swap_remove(&mut group, 1);
    }

    #[test]
    fn a_block_given_up_is_used_again_lowest_first() {
        let mut numbers = Numbers::default();
        let mut groups = [Group::default(); 4];
        for group in &mut groups {
            numbers.push(group, 1);
        }
        numbers.swap_remove(&mut groups[2], 0);
        numbers.swap_remove(&mut groups[1], 0);
        assert!(groups[1].is_empty());
        let mut next = Group::default();
        numbers.push(&mut next, 2);
        assert_eq!(next.slots(), 1..2);
        assert_eq!(numbers.slot_count(), 4);
    }

    #[test]
    fn rows_added_together_take_only_the_block_that_they_need() {
        let mut numbers = Numbers::default();
        let mut group = Group::default();
        numbers.extend(&mut group, Vec::new());
        assert_eq!(numbers.slot_count(), 0);
        numbers.extend(&mut group, vec![1, 2, 3, 4, 5]);
        assert_eq!(numbers.slot_count(), 8);
        numbers.extend(&mut group, vec![6, 7, 8]);
        assert_eq!(numbers.slot_count(), 8);
        numbers.extend(&mut group, vec![9]);
        assert_eq!(rows(&numbers, group), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(numbers.slot_count(), 8 + 16);
    }

    /// Random changes to 40 groups leave each with the rows that a list of its own would have, no
    /// two sharing a slot, and the store stops growing.
    #[test]
    fn groups_match_lists_under_random_changes() {
        let mut draws = Stream::new(Seed(7), 0, 0, Purpose(0));
        let mut numbers = Numbers::default();
        let mut groups = [Group::default(); 40];
        let mut lists = vec![Vec::new(); 40];
        let mut slots_halfway = 0;
        for step in 0..40_000 {
            let chosen = draws.below(40) as usize;
            let (group, list) = (&mut groups[chosen], &mut lists[chosen]);
            // Groups drift towards nine rows, so that they cross the sizes of blocks often.
            if draws.below(18) as usize >= list.len() {
                numbers.push(group, step);
                list.push(step);
            } else {
                let position = draws.below(list.len() as u64) as usize;
                assert_eq!(
                    numbers.swap_remove(group, position),
                    list.swap_remove(position)
                );
            }
            if step == 20_000 {
                slots_halfway = numbers.slot_count();
            }
        }
        let mut used = vec![false; numbers.slot_count()];
        for (group, list) in groups.iter().zip(&lists) {
            assert_eq!(&rows(&numbers, *group), list);
            for slot in group.slots() {
                assert!(!std::mem::replace(&mut used[slot], true));
            }
        }
        // Forty groups of at most 18 rows need at most 40 blocks of each size up to 32.
        assert!(numbers.slot_count() <= 40 * (1 + 2 + 4 + 8 + 16 + 32));
        assert!(numbers.slot_count() <= slots_halfway * 5 / 4);
    }
}
