//! Row tables of plain values, addressed by handles made of a slot and a generation.
//!
//! Every feature and every entity is a row in a table. A table stores each field as a column, a
//! `Vec` of plain values indexed by slot, so a system that reads a field for every row reads one
//! contiguous slice in slot order.
//!
//! # Pieces
//!
//! * [`Handle<T>`] addresses one row of a table of `T`s. `T` is a marker type, usually an empty
//!   struct named for the kind of row, so a handle to a dwelling cannot be used on the households
//!   table. A handle is a `u32` slot and a `u32` generation.
//! * [`Slots<T>`] is the allocator: which slots are live, their generations, and which are free.
//!   It holds no values, so a store that keeps its columns some other way can use it alone.
//! * [`Columns`] is implemented by the set of columns a table holds: a single `Vec<V>`, a tuple
//!   of them, or a struct of them, which [`columns!`](crate::columns) defines.
//! * [`Table<T, C>`] pairs a `Slots<T>` with columns `C` and is what most code uses.
//! * [`IdIndex<I, T>`] maps identifiers to handles, in identifier order.
//! * [`KeyedTable<T, I, C>`] is a table with an identifier for every row and the index to match,
//!   kept consistent on every insert, removal and reorder.
//! * [`Remap<T>`] is the old-to-new mapping a reorder returns, used to rewrite references.
//!
//! # Rules
//!
//! * A handle is stable for as long as its row lives. Removing a row frees its slot and raises
//!   the slot's generation, so the handle, and every copy of it, is stale from then on: lookups
//!   with it return `None` and removals with it return `false`, even after the slot is reused.
//! * Inserting takes the lowest free slot, or a new slot at the end. The same sequence of inserts
//!   and removals therefore gives the same handles every time, and the number of slots follows
//!   the number of live rows rather than the number ever inserted.
//! * A removed row's values stay in the columns until the slot is reused. Code that reads the
//!   columns directly must skip free slots, by iterating [`Table::iter`] or checking
//!   [`Slots::is_live`].
//! * Identifiers, not handles, are stored in files and snapshots and sent in commands and
//!   messages. Run-time entities have 64-bit identifiers; document features have text
//!   identifiers. [`IdIndex`] works with any ordered identifier type.
//! * Tables are reordered only on load. A reorder moves the live rows to slots `0..len` in the
//!   order given, drops the free slots, and makes every earlier handle stale. Every reference to
//!   the table, in any table's columns, must then be rewritten through the returned [`Remap`].
//!   Nothing in a result may depend on which slot a row occupies.
//!
//! # Example
//!
//! ```
//! use tenure_core::table::{Handle, KeyedTable, Table};
//!
//! struct Dwelling;
//! struct Household;
//!
//! // Dwellings have one column, their floor area; households have a size and a dwelling.
//! let mut dwellings: KeyedTable<Dwelling, u64, Vec<u32>> = KeyedTable::new();
//! let mut households: Table<Household, (Vec<u8>, Vec<Handle<Dwelling>>)> = Table::new();
//!
//! let house = dwellings.insert(907, 60).unwrap();
//! let shop = dwellings.insert(310, 45).unwrap();
//! let family = households.insert((5, house));
//! households.insert((2, shop));
//!
//! assert_eq!(dwellings.handle(&907), Some(house));
//! assert_eq!(households.get(family), Some((5, house)));
//!
//! // On load: put the dwellings in identifier order and rewrite the households' references.
//! let remap = dwellings.reorder_by_id();
//! let (rows, (_, dwelling)) = households.parts_mut();
//! remap.rewrite(rows, dwelling).unwrap();
//!
//! let house = dwellings.handle(&907).unwrap();
//! assert_eq!(house.slot(), 1);
//! assert_eq!(households.get(family), Some((5, house)));
//! assert_eq!(dwellings.table().get(house), Some(60));
//! ```

mod columns;
mod handle;
mod keyed;
mod remap;
mod slots;

#[cfg(test)]
mod properties;

use std::fmt;

pub use handle::Handle;
pub use keyed::{DuplicateId, IdIndex, KeyedTable};
pub use remap::{Remap, StaleReference};
pub use slots::{Iter, Slots};

/// The columns of a table: one value per slot for each field.
///
/// It is implemented for `Vec<V>` of any `Copy` type, a table with one column, and for tuples of
/// up to eight `Columns`, whose row is the tuple of their rows. A struct of named columns
/// implements it by delegating to each field:
///
/// ```
/// use tenure_core::table::{Columns, Table};
///
/// #[derive(Default)]
/// struct HouseholdColumns {
///     size: Vec<u8>,
///     money: Vec<i64>,
/// }
///
/// #[derive(Clone, Copy, Debug, PartialEq)]
/// struct HouseholdRow {
///     size: u8,
///     money: i64,
/// }
///
/// impl Columns for HouseholdColumns {
///     type Row = HouseholdRow;
///
///     fn put(&mut self, slot: usize, row: HouseholdRow) {
///         self.size.put(slot, row.size);
///         self.money.put(slot, row.money);
///     }
///
///     fn row(&self, slot: usize) -> HouseholdRow {
///         HouseholdRow { size: self.size.row(slot), money: self.money.row(slot) }
///     }
///
///     fn gather(&mut self, order: &[usize]) {
///         self.size.gather(order);
///         self.money.gather(order);
///     }
/// }
///
/// struct Household;
/// let mut households = Table::<Household, HouseholdColumns>::new();
/// let h = households.insert(HouseholdRow { size: 4, money: 120 });
/// assert_eq!(households.columns().money[h.slot()], 120);
/// ```
pub trait Columns: Default {
    /// The values of one row, one for each column.
    type Row;

    /// Writes `row` at `slot`. `slot` is either below the current length of the columns, which
    /// overwrites, or equal to it, which appends.
    fn put(&mut self, slot: usize, row: Self::Row);

    /// The values at `slot`.
    fn row(&self, slot: usize) -> Self::Row;

    /// Replaces the columns with the values at the slots in `order`, so that the value at
    /// `order[i]` moves to `i` and the columns have `order.len()` values.
    fn gather(&mut self, order: &[usize]);
}

impl<V: Copy> Columns for Vec<V> {
    type Row = V;

    fn put(&mut self, slot: usize, row: V) {
        if slot == self.len() {
            self.push(row);
        } else {
            self[slot] = row;
        }
    }

    fn row(&self, slot: usize) -> V {
        self[slot]
    }

    fn gather(&mut self, order: &[usize]) {
        *self = order.iter().map(|&slot| self[slot]).collect();
    }
}

macro_rules! tuple_columns {
    ($($name:ident $index:tt),+) => {
        impl<$($name: Columns),+> Columns for ($($name,)+) {
            type Row = ($($name::Row,)+);

            fn put(&mut self, slot: usize, row: Self::Row) {
                $(self.$index.put(slot, row.$index);)+
            }

            fn row(&self, slot: usize) -> Self::Row {
                ($(self.$index.row(slot),)+)
            }

            fn gather(&mut self, order: &[usize]) {
                $(self.$index.gather(order);)+
            }
        }
    };
}

tuple_columns!(A 0);
tuple_columns!(A 0, B 1);
tuple_columns!(A 0, B 1, C 2);
tuple_columns!(A 0, B 1, C 2, D 3);
tuple_columns!(A 0, B 1, C 2, D 3, E 4);
tuple_columns!(A 0, B 1, C 2, D 3, E 4, F 5);
tuple_columns!(A 0, B 1, C 2, D 3, E 4, F 5, G 6);
tuple_columns!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7);

/// A table of rows of kind `T`, with its values in the columns `C`.
///
/// Every column has [`slot_count`](Table::slot_count) values; those in free slots are left over
/// from removed rows. Read a column directly through [`columns`](Table::columns), indexing it with
/// [`Handle::slot`], or read a whole row with [`get`](Table::get).
pub struct Table<T, C> {
    slots: Slots<T>,
    columns: C,
}

impl<T, C: Columns> Default for Table<T, C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, C: Columns> Table<T, C> {
    /// An empty table.
    #[must_use]
    pub fn new() -> Self {
        Self {
            slots: Slots::new(),
            columns: C::default(),
        }
    }

    /// Adds a row in the lowest free slot and returns its handle.
    pub fn insert(&mut self, row: C::Row) -> Handle<T> {
        let handle = self.slots.allocate();
        self.columns.put(handle.slot(), row);
        handle
    }

    /// Removes the row `handle` addresses, making `handle` stale. Returns false, and does
    /// nothing, if `handle` is already stale.
    pub fn remove(&mut self, handle: Handle<T>) -> bool {
        self.slots.free(handle)
    }

    /// Whether `handle` addresses a live row.
    #[must_use]
    pub fn contains(&self, handle: Handle<T>) -> bool {
        self.slots.contains(handle)
    }

    /// The values of the row `handle` addresses, or `None` if `handle` is stale.
    #[must_use]
    pub fn get(&self, handle: Handle<T>) -> Option<C::Row> {
        self.contains(handle)
            .then(|| self.columns.row(handle.slot()))
    }

    /// Replaces the values of the row `handle` addresses. Returns false, and does nothing, if
    /// `handle` is stale.
    pub fn set(&mut self, handle: Handle<T>, row: C::Row) -> bool {
        let live = self.contains(handle);
        if live {
            self.columns.put(handle.slot(), row);
        }
        live
    }

    /// The number of live rows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// Whether there are no live rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// The number of slots, live and free, which is the length of every column.
    #[must_use]
    pub fn slot_count(&self) -> usize {
        self.slots.slot_count()
    }

    /// The handles of the live rows, in slot order.
    #[must_use]
    pub fn iter(&self) -> Iter<'_, T> {
        self.slots.iter()
    }

    /// The table's slot allocator, which says which slots are live.
    #[must_use]
    pub fn slots(&self) -> &Slots<T> {
        &self.slots
    }

    /// The columns, for reading.
    #[must_use]
    pub fn columns(&self) -> &C {
        &self.columns
    }

    /// The columns, for writing values. Every column must keep
    /// [`slot_count`](Table::slot_count) values; a value written to a free slot affects no row.
    #[must_use]
    pub fn columns_mut(&mut self) -> &mut C {
        &mut self.columns
    }

    /// The slot allocator and the columns together, so that a column can be written while the
    /// allocator says which slots are live, as [`Remap::rewrite`] needs.
    #[must_use]
    pub fn parts_mut(&mut self) -> (&Slots<T>, &mut C) {
        (&self.slots, &mut self.columns)
    }

    /// Moves the live rows to slots `0..len`, keeping their order, and drops the free slots.
    /// Every earlier handle becomes stale; rewrite references through the returned [`Remap`].
    pub fn compact(&mut self) -> Remap<T> {
        let order: Vec<usize> = self.slots.iter().map(Handle::slot).collect();
        self.apply_order(&order)
    }

    /// Moves the live rows to slots `0..len` in the order of `order`, which must hold the handle
    /// of every live row exactly once, and drops the free slots. Every earlier handle becomes
    /// stale; rewrite references through the returned [`Remap`].
    ///
    /// # Errors
    ///
    /// If `order` is not a permutation of the live rows' handles. The table is then unchanged.
    pub fn reorder(&mut self, order: &[Handle<T>]) -> Result<Remap<T>, ReorderError> {
        if order.len() != self.len() {
            return Err(ReorderError::WrongLength {
                expected: self.len(),
                found: order.len(),
            });
        }
        let mut seen = vec![false; self.slot_count()];
        let mut slots = Vec::with_capacity(order.len());
        for (position, &handle) in order.iter().enumerate() {
            if !self.contains(handle) {
                return Err(ReorderError::Stale { position });
            }
            if std::mem::replace(&mut seen[handle.slot()], true) {
                return Err(ReorderError::Duplicate { position });
            }
            slots.push(handle.slot());
        }
        Ok(self.apply_order(&slots))
    }

    /// Moves the live rows to slots `0..len` in ascending order of `key`, with ties kept in slot
    /// order, and drops the free slots. Every earlier handle becomes stale; rewrite references
    /// through the returned [`Remap`].
    pub fn reorder_by_key<K: Ord>(&mut self, mut key: impl FnMut(Handle<T>, &C) -> K) -> Remap<T> {
        let mut keyed: Vec<(K, usize)> = self
            .slots
            .iter()
            .map(|handle| (key(handle, &self.columns), handle.slot()))
            .collect();
        // Slots are distinct, so the pairs are too and the order is fully determined.
        keyed.sort_unstable();
        let order: Vec<usize> = keyed.into_iter().map(|(_, slot)| slot).collect();
        self.apply_order(&order)
    }

    /// Moves the row at slot `order[i]` to slot `i`. Every slot in `order` must be live and
    /// distinct, and `order` must name every live slot.
    pub(crate) fn apply_order(&mut self, order: &[usize]) -> Remap<T> {
        debug_assert_eq!(order.len(), self.len());
        self.columns.gather(order);
        let (generation, old_generations) = self.slots.reset_live(order.len());
        Remap::new(old_generations, order, generation)
    }
}

/// Why [`Table::reorder`] refused an order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReorderError {
    /// The order did not have one handle for each live row.
    WrongLength {
        /// The number of live rows.
        expected: usize,
        /// The number of handles in the order.
        found: usize,
    },
    /// The handle at `position` in the order was stale.
    Stale {
        /// The handle's position in the order.
        position: usize,
    },
    /// The handle at `position` in the order appeared earlier in it too.
    Duplicate {
        /// The handle's position in the order.
        position: usize,
    },
}

impl fmt::Display for ReorderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongLength { expected, found } => {
                write!(
                    f,
                    "the order has {found} handles but the table has {expected} rows"
                )
            }
            Self::Stale { position } => write!(f, "the handle at {position} is stale"),
            Self::Duplicate { position } => write!(f, "the handle at {position} is repeated"),
        }
    }
}

impl std::error::Error for ReorderError {}

#[cfg(test)]
mod tests {
    use super::*;

    struct Place;
    struct Person;

    type Places = Table<Place, (Vec<u32>, Vec<i64>)>;

    fn places(values: &[(u32, i64)]) -> (Places, Vec<Handle<Place>>) {
        let mut table = Places::new();
        let handles = values.iter().map(|&row| table.insert(row)).collect();
        (table, handles)
    }

    #[test]
    fn inserted_rows_can_be_read_written_and_removed() {
        let (mut table, h) = places(&[(1, 10), (2, 20), (3, 30)]);
        assert_eq!(table.len(), 3);
        assert_eq!(table.get(h[1]), Some((2, 20)));
        assert!(table.set(h[1], (4, 40)));
        assert_eq!(table.columns().0[h[1].slot()], 4);
        table.columns_mut().1[h[2].slot()] = 33;
        assert_eq!(table.get(h[2]), Some((3, 33)));
        assert!(table.remove(h[1]));
        assert!(!table.contains(h[1]));
        assert_eq!(table.get(h[1]), None);
        assert!(!table.set(h[1], (5, 50)));
        assert!(!table.remove(h[1]));
        assert_eq!(table.len(), 2);
        assert_eq!(table.slot_count(), 3);
        assert_eq!(table.iter().collect::<Vec<_>>(), [h[0], h[2]]);
        let reused = table.insert((6, 60));
        assert_eq!(reused.slot(), 1);
        assert_eq!(table.get(h[1]), None);
        assert_eq!(table.get(reused), Some((6, 60)));
    }

    #[test]
    fn a_new_table_is_empty() {
        let table = Table::<Place, Vec<u8>>::default();
        assert!(table.is_empty());
        assert_eq!(table.slots().len(), 0);
    }

    #[test]
    fn tuples_of_up_to_eight_columns_store_rows() {
        let mut one = Table::<Place, (Vec<u8>,)>::new();
        let h = one.insert((1,));
        assert_eq!(one.get(h), Some((1,)));
        type Eight = (
            Vec<u8>,
            Vec<u16>,
            Vec<u32>,
            Vec<u64>,
            Vec<i8>,
            Vec<i16>,
            Vec<i32>,
            Vec<i64>,
        );
        let mut eight = Table::<Place, Eight>::new();
        let a = eight.insert((1, 2, 3, 4, 5, 6, 7, 8));
        let b = eight.insert((9, 10, 11, 12, 13, 14, 15, 16));
        eight.reorder(&[b, a]).unwrap();
        assert_eq!(eight.columns().7, [16, 8]);
        let mut three = Table::<Place, (Vec<u8>, Vec<u8>, Vec<u8>)>::new();
        let h = three.insert((1, 2, 3));
        let mut four = Table::<Place, (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>)>::new();
        four.insert((1, 2, 3, 4));
        let mut five = Table::<Place, (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>)>::new();
        five.insert((1, 2, 3, 4, 5));
        let mut six = Table::<Place, (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>)>::new();
        six.insert((1, 2, 3, 4, 5, 6));
        let mut seven = Table::<
            Place,
            (
                Vec<u8>,
                Vec<u8>,
                Vec<u8>,
                Vec<u8>,
                Vec<u8>,
                Vec<u8>,
                Vec<u8>,
            ),
        >::new();
        seven.insert((1, 2, 3, 4, 5, 6, 7));
        assert_eq!(three.get(h), Some((1, 2, 3)));
        assert_eq!(four.len() + five.len() + six.len() + seven.len(), 4);
    }

    #[test]
    fn compacting_keeps_slot_order_and_drops_free_slots() {
        let (mut table, h) = places(&[(1, 10), (2, 20), (3, 30), (4, 40)]);
        table.remove(h[0]);
        table.remove(h[2]);
        let remap = table.compact();
        assert_eq!(table.slot_count(), 2);
        assert_eq!(table.columns().0, [2, 4]);
        let second = remap.get(h[1]).unwrap();
        let fourth = remap.get(h[3]).unwrap();
        assert_eq!((second.slot(), fourth.slot()), (0, 1));
        assert_eq!(table.get(second), Some((2, 20)));
        assert_eq!(remap.get(h[0]), None);
        assert!(h.iter().all(|&old| !table.contains(old)));
    }

    #[test]
    fn reordering_by_key_sorts_rows_and_keeps_ties_in_slot_order() {
        let (mut table, h) = places(&[(3, 10), (1, 20), (3, 30), (2, 40)]);
        let remap = table.reorder_by_key(|handle, columns| columns.0[handle.slot()]);
        assert_eq!(table.columns().1, [20, 40, 10, 30]);
        assert_eq!(remap.get(h[2]).map(Handle::slot), Some(3));
    }

    #[test]
    fn reorder_refuses_an_order_that_is_not_a_permutation_of_live_rows() {
        let (mut table, h) = places(&[(1, 10), (2, 20), (3, 30)]);
        table.remove(h[2]);
        assert_eq!(
            table.reorder(&[h[0]]).err(),
            Some(ReorderError::WrongLength {
                expected: 2,
                found: 1
            })
        );
        assert_eq!(
            table.reorder(&[h[0], h[2]]).err(),
            Some(ReorderError::Stale { position: 1 })
        );
        assert_eq!(
            table.reorder(&[h[1], h[1]]).err(),
            Some(ReorderError::Duplicate { position: 1 })
        );
        assert_eq!(table.get(h[0]), Some((1, 10)));
        let remap = table.reorder(&[h[1], h[0]]).unwrap();
        assert_eq!(table.get(remap.get(h[0]).unwrap()), Some((1, 10)));
        for error in [
            ReorderError::WrongLength {
                expected: 2,
                found: 1,
            },
            ReorderError::Stale { position: 1 },
            ReorderError::Duplicate { position: 1 },
        ] {
            assert!(!error.to_string().is_empty());
        }
    }

    #[test]
    fn rewriting_references_follows_the_reorder_and_skips_free_slots() {
        let (mut table, h) = places(&[(1, 10), (2, 20), (3, 30)]);
        let mut people = Table::<Person, (Vec<Handle<Place>>, Vec<Option<Handle<Place>>>)>::new();
        let a = people.insert((h[2], Some(h[0])));
        let b = people.insert((h[0], None));
        let gone = people.insert((h[1], Some(h[1])));
        people.remove(gone);
        table.remove(h[1]);

        let remap = table.reorder(&[h[2], h[0]]).unwrap();
        let (rows, (home, work)) = people.parts_mut();
        remap.rewrite(rows, home).unwrap();
        remap.rewrite_optional(rows, work).unwrap();

        let (home_a, work_a) = people.get(a).unwrap();
        assert_eq!(table.get(home_a), Some((3, 30)));
        assert_eq!(table.get(work_a.unwrap()), Some((1, 10)));
        assert_eq!(people.get(b).unwrap().1, None);
        assert_eq!(people.columns().0[gone.slot()], h[1]);
    }

    #[test]
    fn rewriting_a_stale_reference_fails_and_changes_nothing() {
        let (mut table, h) = places(&[(1, 10), (2, 20)]);
        let mut people = Table::<Person, (Vec<Handle<Place>>, Vec<Option<Handle<Place>>>)>::new();
        people.insert((h[0], Some(h[0])));
        let dangling = people.insert((h[1], Some(h[1])));
        table.remove(h[1]);
        let remap = table.compact();
        let (rows, (home, work)) = people.parts_mut();
        let error = StaleReference {
            slot: dangling.slot(),
        };
        assert_eq!(remap.rewrite(rows, home), Err(error));
        assert_eq!(remap.rewrite_optional(rows, work), Err(error));
        assert_eq!(home.as_slice(), [h[0], h[1]]);
        assert_eq!(work.as_slice(), [Some(h[0]), Some(h[1])]);
        assert!(error.to_string().contains("slot 1"));
    }

    #[test]
    fn a_remap_ignores_handles_beyond_the_old_table() {
        let (mut big, h) = places(&[(1, 10), (2, 20)]);
        let (mut small, _) = places(&[(1, 10)]);
        let remap = small.compact();
        assert_eq!(remap.get(h[1]), None);
        big.compact();
    }
}
