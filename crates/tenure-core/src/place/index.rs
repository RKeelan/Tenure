//! The identifier-to-handle index, held in sorted chunks behind shared pointers.

use std::borrow::Borrow;
use std::cmp::Ordering;
use std::sync::Arc;

use crate::table::{DuplicateId, Handle};

/// The number of entries in a chunk of a [`ChunkedIndex`] built from sorted entries, and the
/// number in each half when a chunk that has grown past twice this size is split.
pub const INDEX_CHUNK: usize = 64;

type Chunk<I, T> = Vec<(I, Handle<T>)>;

/// A map from identifiers to handles, ordered by identifier, that is cheap to clone and whose
/// edits copy only the part they change.
///
/// The entries are held in chunks, each sorted, each behind an `Arc`, and each holding only
/// identifiers greater than those of the chunk before it. A chunk holds at most twice
/// [`INDEX_CHUNK`] entries and is never empty. A lookup is a binary search over the chunks' last
/// identifiers and then within one chunk.
///
/// Cloning the index copies the vector of chunk pointers. Inserting or removing an identifier
/// copies the one chunk that holds it, if another version shares that chunk; a split or a merge
/// of small neighbours can make that two chunks. This is the [`IdIndex`](crate::table::IdIndex)
/// of a [`KeyedBlockTable`](super::KeyedBlockTable), versioned with its rows.
pub struct ChunkedIndex<I, T> {
    chunks: Vec<Arc<Chunk<I, T>>>,
    len: usize,
}

impl<I, T> Clone for ChunkedIndex<I, T> {
    /// A new version that shares every chunk with this one.
    fn clone(&self) -> Self {
        Self {
            chunks: self.chunks.clone(),
            len: self.len,
        }
    }
}

impl<I: Ord + Clone, T> Default for ChunkedIndex<I, T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<I: Ord + Clone, T> ChunkedIndex<I, T> {
    /// An empty index.
    #[must_use]
    pub fn new() -> Self {
        Self {
            chunks: Vec::new(),
            len: 0,
        }
    }

    /// An index of `entries`, which must be in strictly ascending order of identifier, in chunks
    /// of [`INDEX_CHUNK`] entries.
    pub(super) fn from_sorted(entries: impl IntoIterator<Item = (I, Handle<T>)>) -> Self {
        let mut chunks = Vec::new();
        let mut current = Vec::with_capacity(INDEX_CHUNK);
        let mut len = 0;
        for entry in entries {
            debug_assert!(
                current
                    .last()
                    .is_none_or(|(last, _): &(I, Handle<T>)| *last < entry.0)
            );
            current.push(entry);
            len += 1;
            if current.len() == INDEX_CHUNK {
                chunks.push(Arc::new(std::mem::replace(
                    &mut current,
                    Vec::with_capacity(INDEX_CHUNK),
                )));
            }
        }
        if !current.is_empty() {
            chunks.push(Arc::new(current));
        }
        Self { chunks, len }
    }

    /// The position of the first chunk whose last identifier is not less than `id`: the chunk
    /// that holds `id`, if any does. Equal to the number of chunks if `id` is greater than every
    /// identifier.
    fn chunk_of<Q>(&self, id: &Q) -> usize
    where
        I: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.chunks
            .partition_point(|chunk| chunk.last().is_some_and(|(last, _)| last.borrow() < id))
    }

    fn search<Q>(chunk: &Chunk<I, T>, id: &Q) -> Result<usize, usize>
    where
        I: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        chunk.binary_search_by(|(entry, _)| entry.borrow().cmp(id))
    }

    /// The handle `id` maps to.
    #[must_use]
    pub fn get<Q>(&self, id: &Q) -> Option<Handle<T>>
    where
        I: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let chunk = self.chunks.get(self.chunk_of(id))?;
        Self::search(chunk, id)
            .ok()
            .map(|position| chunk[position].1)
    }

    /// Maps `id` to `handle`.
    ///
    /// # Errors
    ///
    /// If `id` is already in the index, which is left unchanged.
    pub fn insert(&mut self, id: I, handle: Handle<T>) -> Result<(), DuplicateId<I>> {
        if self.chunks.is_empty() {
            self.chunks.push(Arc::new(vec![(id, handle)]));
            self.len = 1;
            return Ok(());
        }
        // An identifier beyond the last chunk's goes at the end of the last chunk.
        let index = self.chunk_of(&id).min(self.chunks.len() - 1);
        let Err(position) = Self::search(&self.chunks[index], &id) else {
            return Err(DuplicateId(id));
        };
        let chunk = Arc::make_mut(&mut self.chunks[index]);
        chunk.insert(position, (id, handle));
        if chunk.len() > 2 * INDEX_CHUNK {
            let upper = chunk.split_off(INDEX_CHUNK);
            self.chunks.insert(index + 1, Arc::new(upper));
        }
        self.len += 1;
        Ok(())
    }

    /// Removes `id` and returns the handle it mapped to.
    pub fn remove<Q>(&mut self, id: &Q) -> Option<Handle<T>>
    where
        I: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let index = self.chunk_of(id);
        let position = Self::search(self.chunks.get(index)?, id).ok()?;
        let chunk = Arc::make_mut(&mut self.chunks[index]);
        let (_, handle) = chunk.remove(position);
        self.len -= 1;
        let remaining = chunk.len();
        if remaining == 0 {
            self.chunks.remove(index);
        } else if remaining < INDEX_CHUNK / 2 {
            self.merge_around(index);
        }
        Some(handle)
    }

    /// Merges the small chunk at `index` with a neighbour, the next if there is one, if the two
    /// fit in one chunk.
    fn merge_around(&mut self, index: usize) {
        let lower = match index.cmp(&(self.chunks.len() - 1)) {
            Ordering::Less => index,
            _ if index > 0 => index - 1,
            _ => return,
        };
        if self.chunks[lower].len() + self.chunks[lower + 1].len() > 2 * INDEX_CHUNK {
            return;
        }
        let upper = Arc::unwrap_or_clone(self.chunks.remove(lower + 1));
        Arc::make_mut(&mut self.chunks[lower]).extend(upper);
    }

    /// The number of identifiers.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the index is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The number of chunks.
    #[must_use]
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// The number of chunks this version shares with `other`, wherever they are in each.
    #[must_use]
    pub fn shared_chunks_with(&self, other: &Self) -> usize {
        // Both vectors are in identifier order and chunks never overlap, so a shared chunk is at
        // the same place in the order of both: a merge of the two sorted runs finds every one.
        let mut shared = 0;
        let (mut a, mut b) = (0, 0);
        while let (Some(left), Some(right)) = (self.chunks.get(a), other.chunks.get(b)) {
            if Arc::ptr_eq(left, right) {
                shared += 1;
                a += 1;
                b += 1;
            } else if left.last().map(|(id, _)| id) <= right.last().map(|(id, _)| id) {
                a += 1;
            } else {
                b += 1;
            }
        }
        shared
    }

    /// The identifiers and their handles, in identifier order.
    pub fn iter(&self) -> impl Iterator<Item = (&I, Handle<T>)> {
        self.chunks
            .iter()
            .flat_map(|chunk| chunk.iter().map(|(id, handle)| (id, *handle)))
    }
}
