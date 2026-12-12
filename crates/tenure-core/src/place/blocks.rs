//! Tables whose rows are held in fixed-size blocks behind shared pointers.

use std::marker::PhantomData;
use std::num::NonZeroU32;
use std::sync::Arc;

use crate::table::{Columns, Handle, Remap, ReorderError, StaleReference};

/// The number of slots in a block. See the [module documentation](super) for why it is 64.
pub const BLOCK_ROWS: usize = 64;

const _: () = assert!(
    BLOCK_ROWS == u64::BITS as usize,
    "a block's masks are one u64"
);

/// One block: up to [`BLOCK_ROWS`] slots, with each slot's generation and liveness and the
/// columns' values. Slot `i` of the block is slot `index * BLOCK_ROWS + i` of the table.
#[derive(Clone)]
pub(super) struct Block<C> {
    /// The generation of each slot. Entries beyond the block's slots are unused.
    pub(super) generations: [NonZeroU32; BLOCK_ROWS],
    /// The live slots.
    pub(super) live: u64,
    /// The free slots that may be reused: freed slots, less those retired at the largest
    /// generation.
    pub(super) free: u64,
    /// One value per slot of the block for each column.
    pub(super) columns: C,
}

impl<C: Columns> Block<C> {
    fn new(generation: NonZeroU32) -> Self {
        Self {
            generations: [generation; BLOCK_ROWS],
            live: 0,
            free: 0,
            columns: C::default(),
        }
    }
}

/// The block and the slot within it of a table's slot.
pub(super) fn locate(slot: usize) -> (usize, usize) {
    (slot / BLOCK_ROWS, slot % BLOCK_ROWS)
}

fn bit(local: usize) -> u64 {
    1 << local
}

/// The positions of the set bits of `word`, lowest first.
pub(super) fn bits(mut word: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        (word != 0).then(|| {
            let position = word.trailing_zeros() as usize;
            word &= word - 1;
            position
        })
    })
}

/// A table of rows of kind `T`, with its values in columns `C`, held in blocks of
/// [`BLOCK_ROWS`] slots behind shared pointers.
///
/// It behaves as a [`Table`](crate::table::Table) does, and issues the same handles for the same
/// inserts and removals, but a clone shares every block with the original, and an edit copies
/// only the block it changes, and only if another version shares it. See the
/// [module documentation](super).
///
/// Read a row with [`get`](Self::get), or read columns directly a block at a time with
/// [`blocks`](Self::blocks).
pub struct BlockTable<T, C> {
    pub(super) blocks: Vec<Arc<Block<C>>>,
    /// One bit per block, set if the block has a free slot that may be reused.
    has_free: Vec<u64>,
    slot_count: usize,
    len: usize,
    /// The generation a new slot starts at.
    first_generation: NonZeroU32,
    kind: PhantomData<fn() -> T>,
}

impl<T, C> Clone for BlockTable<T, C> {
    /// A new version that shares every block with this one.
    fn clone(&self) -> Self {
        Self {
            blocks: self.blocks.clone(),
            has_free: self.has_free.clone(),
            slot_count: self.slot_count,
            len: self.len,
            first_generation: self.first_generation,
            kind: PhantomData,
        }
    }
}

impl<T, C: Columns + Clone> Default for BlockTable<T, C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, C: Columns + Clone> BlockTable<T, C> {
    /// An empty table.
    #[must_use]
    pub fn new() -> Self {
        Self {
            blocks: Vec::new(),
            has_free: Vec::new(),
            slot_count: 0,
            len: 0,
            first_generation: NonZeroU32::MIN,
            kind: PhantomData,
        }
    }

    /// Adds a row in the lowest free slot and returns its handle. Copies the slot's block if
    /// another version shares it.
    ///
    /// # Panics
    ///
    /// If the table already has `u32::MAX` slots.
    pub fn insert(&mut self, row: C::Row) -> Handle<T> {
        let (handle, block) = self.allocate();
        block.columns.put(handle.slot() % BLOCK_ROWS, row);
        handle
    }

    /// Marks the lowest free slot live, or a new slot at the end if none is free, and returns its
    /// handle and its block, made unique to this version.
    fn allocate(&mut self) -> (Handle<T>, &mut Block<C>) {
        let reusable = self
            .has_free
            .iter()
            .position(|&word| word != 0)
            .map(|word| word * 64 + self.has_free[word].trailing_zeros() as usize);
        let (index, local) = match reusable {
            Some(index) => {
                let block = Arc::make_mut(&mut self.blocks[index]);
                let local = block.free.trailing_zeros() as usize;
                block.free &= !bit(local);
                if block.free == 0 {
                    self.has_free[index / 64] &= !(1 << (index % 64));
                }
                (index, local)
            }
            None => {
                let slot = self.slot_count;
                assert!(
                    u32::try_from(slot).is_ok_and(|slot| slot < u32::MAX),
                    "a table has at most u32::MAX slots"
                );
                let (index, local) = locate(slot);
                if local == 0 {
                    self.blocks
                        .push(Arc::new(Block::new(self.first_generation)));
                    if self.has_free.len() * 64 < self.blocks.len() {
                        self.has_free.push(0);
                    }
                }
                self.slot_count += 1;
                (index, local)
            }
        };
        self.len += 1;
        let block = Arc::make_mut(&mut self.blocks[index]);
        block.live |= bit(local);
        let slot = (index * BLOCK_ROWS + local) as u32;
        (Handle::new(slot, block.generations[local]), block)
    }

    /// Removes the row `handle` addresses, making `handle` stale. Returns false, and does
    /// nothing, if `handle` is already stale. Copies the row's block if another version shares
    /// it.
    pub fn remove(&mut self, handle: Handle<T>) -> bool {
        if !self.contains(handle) {
            return false;
        }
        let (index, local) = locate(handle.slot());
        let block = Arc::make_mut(&mut self.blocks[index]);
        block.live &= !bit(local);
        self.len -= 1;
        // A slot freed at the largest generation is retired: it is never reused, so no handle is
        // issued twice.
        if let Some(next) = block.generations[local].checked_add(1) {
            block.generations[local] = next;
            block.free |= bit(local);
            self.has_free[index / 64] |= 1 << (index % 64);
        }
        true
    }

    /// Whether `handle` addresses a live row.
    #[must_use]
    pub fn contains(&self, handle: Handle<T>) -> bool {
        let (index, local) = locate(handle.slot());
        self.blocks.get(index).is_some_and(|block| {
            block.live & bit(local) != 0 && block.generations[local].get() == handle.generation()
        })
    }

    /// The values of the row `handle` addresses, or `None` if `handle` is stale.
    #[must_use]
    pub fn get(&self, handle: Handle<T>) -> Option<C::Row> {
        let (index, local) = locate(handle.slot());
        self.contains(handle)
            .then(|| self.blocks[index].columns.row(local))
    }

    /// Replaces the values of the row `handle` addresses. Returns false, and does nothing, if
    /// `handle` is stale. Copies the row's block if another version shares it.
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
    /// shares it. A value written to a free slot affects no row.
    pub fn block_mut(&mut self, handle: Handle<T>) -> Option<(&mut C, usize)> {
        if !self.contains(handle) {
            return None;
        }
        let (index, local) = locate(handle.slot());
        Some((&mut Arc::make_mut(&mut self.blocks[index]).columns, local))
    }

    /// The number of live rows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether there are no live rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The number of slots, live and free.
    #[must_use]
    pub fn slot_count(&self) -> usize {
        self.slot_count
    }

    /// The number of blocks, which is the slot count divided by [`BLOCK_ROWS`], rounded up.
    #[must_use]
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    /// The number of blocks this version shares with `other`: those at the same position in both
    /// that neither has copied since they last shared it.
    #[must_use]
    pub fn shared_blocks_with(&self, other: &Self) -> usize {
        self.blocks
            .iter()
            .zip(&other.blocks)
            .filter(|(a, b)| Arc::ptr_eq(a, b))
            .count()
    }

    /// The handles of the live rows, in slot order.
    pub fn iter(&self) -> impl Iterator<Item = Handle<T>> + '_ {
        self.blocks().flat_map(BlockRef::handles)
    }

    /// The blocks, in slot order, for reading columns directly.
    pub fn blocks(&self) -> impl ExactSizeIterator<Item = BlockRef<'_, T, C>> + '_ {
        self.blocks
            .iter()
            .enumerate()
            .map(|(index, block)| BlockRef {
                index,
                slot_count: (self.slot_count - index * BLOCK_ROWS).min(BLOCK_ROWS),
                generations: &block.generations,
                live: block.live,
                columns: &block.columns,
                kind: PhantomData,
            })
    }

    /// Moves the live rows to slots `0..len`, keeping their order, and drops the free slots.
    /// Every earlier handle becomes stale; rewrite references through the returned [`Remap`].
    pub fn compact(&mut self) -> Remap<T> {
        let order: Vec<usize> = self.iter().map(Handle::slot).collect();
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
        let mut seen = vec![false; self.slot_count];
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
    pub fn reorder_by_key<K: Ord>(
        &mut self,
        mut key: impl FnMut(Handle<T>, C::Row) -> K,
    ) -> Remap<T> {
        let mut keyed: Vec<(K, usize)> = self
            .iter()
            .map(|handle| {
                let (index, local) = locate(handle.slot());
                (
                    key(handle, self.blocks[index].columns.row(local)),
                    handle.slot(),
                )
            })
            .collect();
        // Slots are distinct, so the pairs are too and the order is fully determined.
        keyed.sort_unstable();
        let order: Vec<usize> = keyed.into_iter().map(|(_, slot)| slot).collect();
        self.apply_order(&order)
    }

    /// Moves the row at slot `order[i]` to slot `i`, building new blocks, and gives every slot a
    /// generation greater than any issued before. Every slot in `order` must be live and
    /// distinct, and `order` must name every live slot.
    pub(super) fn apply_order(&mut self, order: &[usize]) -> Remap<T> {
        debug_assert_eq!(order.len(), self.len);
        let old_generations: Vec<NonZeroU32> = (0..self.slot_count)
            .map(|slot| {
                let (index, local) = locate(slot);
                self.blocks[index].generations[local]
            })
            .collect();
        let highest = old_generations
            .iter()
            .copied()
            .max()
            .unwrap_or(self.first_generation);
        let generation = highest.saturating_add(1);

        let mut blocks = Vec::with_capacity(order.len().div_ceil(BLOCK_ROWS));
        let mut current = Block::<C>::new(generation);
        for (new_slot, &old_slot) in order.iter().enumerate() {
            let local = new_slot % BLOCK_ROWS;
            if local == 0 && new_slot > 0 {
                let full = std::mem::replace(&mut current, Block::new(generation));
                blocks.push(Arc::new(full));
            }
            let (index, old_local) = locate(old_slot);
            current
                .columns
                .put(local, self.blocks[index].columns.row(old_local));
            current.live |= bit(local);
        }
        if !order.is_empty() {
            blocks.push(Arc::new(current));
        }

        self.has_free = vec![0; blocks.len().div_ceil(64)];
        self.blocks = blocks;
        self.slot_count = order.len();
        self.len = order.len();
        self.first_generation = generation;
        Remap::new(old_generations, order, generation)
    }

    /// Rewrites, through `remap`, the references in a column of live rows of this table, after
    /// the table they refer to was reordered. `column` picks the column out of a block's columns.
    /// Values in free slots are left as they are.
    ///
    /// Every block with a live row is made unique to this version, which copies it if another
    /// version shares it: a rewrite follows a reorder, on load, and touches every row.
    ///
    /// # Errors
    ///
    /// If a live row holds a reference that was stale before the reorder, which means the table
    /// held a dangling reference. The column's values are then left unchanged.
    pub fn rewrite<U>(
        &mut self,
        remap: &Remap<U>,
        column: impl Fn(&mut C) -> &mut Vec<Handle<U>>,
    ) -> Result<(), StaleReference> {
        self.rewrite_with(remap, column, Some, |new| new)
    }

    /// As [`rewrite`](Self::rewrite), for a column of optional references. `None` stays `None`.
    ///
    /// # Errors
    ///
    /// As [`rewrite`](Self::rewrite).
    pub fn rewrite_optional<U>(
        &mut self,
        remap: &Remap<U>,
        column: impl Fn(&mut C) -> &mut Vec<Option<Handle<U>>>,
    ) -> Result<(), StaleReference> {
        self.rewrite_with(remap, column, |old| old, Some)
    }

    /// As [`rewrite`](Self::rewrite), for references held inside the values of a column, such as
    /// a list of handles in each row or a handle inside an enum. `references` calls the function
    /// it is given once for each reference inside a value, and does nothing else.
    ///
    /// # Errors
    ///
    /// As [`rewrite`](Self::rewrite).
    pub fn rewrite_nested<U, V>(
        &mut self,
        remap: &Remap<U>,
        column: impl Fn(&mut C) -> &mut Vec<V>,
        references: impl Fn(&mut V, &mut dyn FnMut(&mut Handle<U>)),
    ) -> Result<(), StaleReference> {
        for (index, block) in self.blocks.iter_mut().enumerate() {
            let live = block.live;
            if live == 0 {
                continue;
            }
            let values = column(&mut Arc::make_mut(block).columns);
            for local in bits(live) {
                let mut stale = false;
                references(&mut values[local], &mut |reference| {
                    stale |= remap.get(*reference).is_none();
                });
                if stale {
                    return Err(StaleReference {
                        slot: index * BLOCK_ROWS + local,
                    });
                }
            }
        }
        for block in &mut self.blocks {
            let live = block.live;
            if live == 0 {
                continue;
            }
            let values = column(&mut Arc::make_mut(block).columns);
            for local in bits(live) {
                references(&mut values[local], &mut |reference| {
                    if let Some(rewritten) = remap.get(*reference) {
                        *reference = rewritten;
                    }
                });
            }
        }
        Ok(())
    }

    fn rewrite_with<U, R: Copy>(
        &mut self,
        remap: &Remap<U>,
        column: impl Fn(&mut C) -> &mut Vec<R>,
        old: impl Fn(R) -> Option<Handle<U>>,
        new: impl Fn(Handle<U>) -> R,
    ) -> Result<(), StaleReference> {
        for (index, block) in self.blocks.iter_mut().enumerate() {
            let live = block.live;
            if live == 0 {
                continue;
            }
            let values = column(&mut Arc::make_mut(block).columns);
            for local in bits(live) {
                if old(values[local]).is_some_and(|reference| remap.get(reference).is_none()) {
                    return Err(StaleReference {
                        slot: index * BLOCK_ROWS + local,
                    });
                }
            }
        }
        for block in &mut self.blocks {
            let live = block.live;
            if live == 0 {
                continue;
            }
            let values = column(&mut Arc::make_mut(block).columns);
            for local in bits(live) {
                if let Some(rewritten) =
                    old(values[local]).and_then(|reference| remap.get(reference))
                {
                    values[local] = new(rewritten);
                }
            }
        }
        Ok(())
    }
}

/// A read-only view of one block of a [`BlockTable`] or [`KeyedBlockTable`](super::KeyedBlockTable).
///
/// The block's slots are the table's slots `first_slot()..first_slot() + slot_count()`, and the
/// columns hold one value for each, indexed by the slot within the block. Values in free slots
/// are left over from removed rows; skip them with [`is_live`](Self::is_live) or
/// [`handles`](Self::handles).
pub struct BlockRef<'a, T, C> {
    pub(super) index: usize,
    pub(super) slot_count: usize,
    pub(super) generations: &'a [NonZeroU32; BLOCK_ROWS],
    pub(super) live: u64,
    pub(super) columns: &'a C,
    pub(super) kind: PhantomData<fn() -> T>,
}

impl<T, C> Clone for BlockRef<'_, T, C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, C> Copy for BlockRef<'_, T, C> {}

impl<'a, T, C> BlockRef<'a, T, C> {
    /// The table slot of the block's first slot.
    #[must_use]
    pub fn first_slot(&self) -> usize {
        self.index * BLOCK_ROWS
    }

    /// The number of slots in the block: [`BLOCK_ROWS`], or fewer in the last block.
    #[must_use]
    pub fn slot_count(&self) -> usize {
        self.slot_count
    }

    /// The block's columns, indexed by the slot within the block.
    #[must_use]
    pub fn columns(&self) -> &'a C {
        self.columns
    }

    /// Whether slot `local` of the block holds a live row.
    #[must_use]
    pub fn is_live(&self, local: usize) -> bool {
        local < BLOCK_ROWS && self.live & bit(local) != 0
    }

    /// The handle of the live row in slot `local` of the block, if the slot is live.
    #[must_use]
    pub fn handle(&self, local: usize) -> Option<Handle<T>> {
        self.is_live(local)
            .then(|| Handle::new((self.first_slot() + local) as u32, self.generations[local]))
    }

    /// The handles of the block's live rows, in slot order.
    pub fn handles(self) -> impl Iterator<Item = Handle<T>> + 'a {
        let first = self.first_slot();
        let generations = self.generations;
        bits(self.live).map(move |local| Handle::new((first + local) as u32, generations[local]))
    }
}
