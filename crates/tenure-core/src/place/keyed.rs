//! Block tables in which every row has an identifier, with the index to match.

use std::borrow::Borrow;
use std::marker::PhantomData;

use super::blocks::{BlockRef, BlockTable, locate};
use super::index::ChunkedIndex;
use crate::table::{Columns, DuplicateId, Handle, Remap, StaleReference};

/// A block's identifiers beside its columns, so that each row's identifier is versioned with its
/// values.
#[derive(Clone)]
struct IdColumns<I, C> {
    ids: Vec<I>,
    columns: C,
}

impl<I, C: Default> Default for IdColumns<I, C> {
    fn default() -> Self {
        Self {
            ids: Vec::new(),
            columns: C::default(),
        }
    }
}

impl<I: Clone, C: Columns> Columns for IdColumns<I, C> {
    type Row = (I, C::Row);

    fn put(&mut self, slot: usize, (id, row): Self::Row) {
        if slot == self.ids.len() {
            self.ids.push(id);
        } else {
            self.ids[slot] = id;
        }
        self.columns.put(slot, row);
    }

    fn row(&self, slot: usize) -> Self::Row {
        (self.ids[slot].clone(), self.columns.row(slot))
    }

    fn gather(&mut self, order: &[usize]) {
        self.ids = order.iter().map(|&slot| self.ids[slot].clone()).collect();
        self.columns.gather(order);
    }
}

/// A [`BlockTable`] in which every row has an identifier, unique within the table, with a
/// [`ChunkedIndex`] from identifiers to handles that it keeps consistent with the rows.
///
/// Each row's identifier is held in its block beside the columns `C`, so the identifiers, the
/// rows and the index are versioned together: a clone shares all three, and inserting or removing
/// one row copies its block and one index chunk (two when chunks are split or merged), and
/// setting one row's values copies only its block. See the [module documentation](super).
pub struct KeyedBlockTable<T, I, C> {
    table: BlockTable<T, IdColumns<I, C>>,
    index: ChunkedIndex<I, T>,
}

impl<T, I, C> Clone for KeyedBlockTable<T, I, C> {
    /// A new version that shares every block and index chunk with this one.
    fn clone(&self) -> Self {
        Self {
            table: self.table.clone(),
            index: self.index.clone(),
        }
    }
}

impl<T, I: Ord + Clone, C: Columns + Clone> Default for KeyedBlockTable<T, I, C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, I: Ord + Clone, C: Columns + Clone> KeyedBlockTable<T, I, C> {
    /// An empty table.
    #[must_use]
    pub fn new() -> Self {
        Self {
            table: BlockTable::new(),
            index: ChunkedIndex::new(),
        }
    }

    /// Adds a row with the identifier `id` in the lowest free slot and returns its handle.
    ///
    /// # Errors
    ///
    /// If a live row already has `id`. The table is then unchanged.
    ///
    /// # Panics
    ///
    /// If the table already has `u32::MAX` slots.
    pub fn insert(&mut self, id: I, row: C::Row) -> Result<Handle<T>, DuplicateId<I>> {
        if self.index.get(&id).is_some() {
            return Err(DuplicateId(id));
        }
        let handle = self.table.insert((id.clone(), row));
        self.index.insert(id, handle)?;
        Ok(handle)
    }

    /// Removes the row `handle` addresses and its identifier, and returns the identifier, or
    /// returns `None` if `handle` is stale.
    pub fn remove(&mut self, handle: Handle<T>) -> Option<I> {
        let id = self.id(handle)?.clone();
        self.table.remove(handle);
        self.index.remove(&id);
        Some(id)
    }

    /// Removes the row with identifier `id` and returns the handle it had.
    pub fn remove_id<Q>(&mut self, id: &Q) -> Option<Handle<T>>
    where
        I: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let handle = self.index.remove(id)?;
        self.table.remove(handle);
        Some(handle)
    }

    /// The handle of the row with identifier `id`.
    #[must_use]
    pub fn handle<Q>(&self, id: &Q) -> Option<Handle<T>>
    where
        I: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.index.get(id)
    }

    /// The identifier of the row `handle` addresses, or `None` if `handle` is stale.
    #[must_use]
    pub fn id(&self, handle: Handle<T>) -> Option<&I> {
        let (index, local) = locate(handle.slot());
        self.table
            .contains(handle)
            .then(|| &self.table.blocks[index].columns.ids[local])
    }

    /// Whether `handle` addresses a live row.
    #[must_use]
    pub fn contains(&self, handle: Handle<T>) -> bool {
        self.table.contains(handle)
    }

    /// The values of the row `handle` addresses, or `None` if `handle` is stale.
    #[must_use]
    pub fn get(&self, handle: Handle<T>) -> Option<C::Row> {
        let (index, local) = locate(handle.slot());
        self.table
            .contains(handle)
            .then(|| self.table.blocks[index].columns.columns.row(local))
    }

    /// The columns of the block that holds the row `handle` addresses, for reading, and the row's
    /// slot within the block; `None` if `handle` is stale. It reads some of a row's values without
    /// a copy of the others.
    #[must_use]
    pub fn block(&self, handle: Handle<T>) -> Option<(&C, usize)> {
        let (index, local) = locate(handle.slot());
        self.table
            .contains(handle)
            .then(|| (&self.table.blocks[index].columns.columns, local))
    }

    /// Replaces the values of the row `handle` addresses, keeping its identifier. Returns false,
    /// and does nothing, if `handle` is stale. Copies the row's block if another version shares
    /// it.
    pub fn set(&mut self, handle: Handle<T>, row: C::Row) -> bool {
        match self.block_mut(handle) {
            Some((columns, local)) => {
                columns.put(local, row);
                true
            }
            None => false,
        }
    }

    /// The columns of the block that holds the row `handle` addresses, for writing, and the row's
    /// slot within the block; `None` if `handle` is stale. Copies the block if another version
    /// shares it. Identifiers cannot be changed this way.
    pub fn block_mut(&mut self, handle: Handle<T>) -> Option<(&mut C, usize)> {
        self.table
            .block_mut(handle)
            .map(|(columns, local)| (&mut columns.columns, local))
    }

    /// The number of live rows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.table.len()
    }

    /// Whether there are no live rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.table.is_empty()
    }

    /// The number of slots, live and free.
    #[must_use]
    pub fn slot_count(&self) -> usize {
        self.table.slot_count()
    }

    /// The number of blocks.
    #[must_use]
    pub fn block_count(&self) -> usize {
        self.table.block_count()
    }

    /// The number of blocks this version shares with `other`. The index's sharing is counted by
    /// [`ChunkedIndex::shared_chunks_with`].
    #[must_use]
    pub fn shared_blocks_with(&self, other: &Self) -> usize {
        self.table.shared_blocks_with(&other.table)
    }

    /// The handles of the live rows, in slot order.
    pub fn iter(&self) -> impl Iterator<Item = Handle<T>> + '_ {
        self.table.iter()
    }

    /// The blocks, in slot order, each with its identifiers, indexed like its columns by the slot
    /// within the block. Identifiers in free slots are left over from removed rows.
    pub fn blocks(&self) -> impl ExactSizeIterator<Item = (BlockRef<'_, T, C>, &[I])> + '_ {
        self.table.blocks().map(|block| {
            let IdColumns { ids, columns } = block.columns;
            let rows = BlockRef {
                index: block.index,
                slot_count: block.slot_count,
                generations: block.generations,
                live: block.live,
                columns,
                kind: PhantomData,
            };
            (rows, ids.as_slice())
        })
    }

    /// The index from identifiers to handles.
    #[must_use]
    pub fn index(&self) -> &ChunkedIndex<I, T> {
        &self.index
    }

    /// Moves the live rows to slots `0..len` in identifier order and drops the free slots. Every
    /// earlier handle becomes stale; rewrite references through the returned [`Remap`]. The
    /// table's own index is rebuilt.
    pub fn reorder_by_id(&mut self) -> Remap<T> {
        let order: Vec<usize> = self.index.iter().map(|(_, h)| h.slot()).collect();
        let remap = self.table.apply_order(&order);
        self.index = ChunkedIndex::from_sorted(
            self.index
                .iter()
                .filter_map(|(id, old)| remap.get(old).map(|new| (id.clone(), new))),
        );
        remap
    }

    /// Rewrites references in a column of this table through `remap`, as
    /// [`BlockTable::rewrite`] does.
    ///
    /// # Errors
    ///
    /// As [`BlockTable::rewrite`].
    pub fn rewrite<U>(
        &mut self,
        remap: &Remap<U>,
        column: impl Fn(&mut C) -> &mut Vec<Handle<U>>,
    ) -> Result<(), StaleReference> {
        self.table.rewrite(remap, |block: &mut IdColumns<I, C>| {
            column(&mut block.columns)
        })
    }

    /// Rewrites references held inside the values of a column of this table through `remap`, as
    /// [`BlockTable::rewrite_nested`] does.
    ///
    /// # Errors
    ///
    /// As [`BlockTable::rewrite`].
    pub fn rewrite_nested<U, V>(
        &mut self,
        remap: &Remap<U>,
        column: impl Fn(&mut C) -> &mut Vec<V>,
        references: impl Fn(&mut V, &mut dyn FnMut(&mut Handle<U>)),
    ) -> Result<(), StaleReference> {
        self.table.rewrite_nested(
            remap,
            |block: &mut IdColumns<I, C>| column(&mut block.columns),
            references,
        )
    }

    /// Rewrites optional references in a column of this table through `remap`, as
    /// [`BlockTable::rewrite_optional`] does.
    ///
    /// # Errors
    ///
    /// As [`BlockTable::rewrite`].
    pub fn rewrite_optional<U>(
        &mut self,
        remap: &Remap<U>,
        column: impl Fn(&mut C) -> &mut Vec<Option<Handle<U>>>,
    ) -> Result<(), StaleReference> {
        self.table
            .rewrite_optional(remap, |block: &mut IdColumns<I, C>| {
                column(&mut block.columns)
            })
    }
}
