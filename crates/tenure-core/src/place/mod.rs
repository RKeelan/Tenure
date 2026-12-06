//! The place: the tables of the city document's features, held in fixed-size blocks behind shared
//! pointers. An edit copies the blocks it changes and no others, so other threads read a consistent
//! version of the place without locks and without copying it.
//!
//! This module holds the storage the place is built from. The row types of the layers are defined
//! with the layers; a place is a struct with one table per layer, deriving `Clone`, and every
//! property described here for one table holds for the struct.
//!
//! A block here is a block of storage, a run of [`BLOCK_ROWS`] consecutive slots, not a city block.
//!
//! # Pieces
//!
//! * [`BlockTable<T, C>`] is the block-structured counterpart of [`Table`](crate::table::Table):
//!   rows of kind `T` with their values in columns `C`, addressed by [`Handle<T>`]s. Each block
//!   holds its own [`Columns`] value, of up to [`BLOCK_ROWS`] slots, and the liveness and
//!   generation of each of its slots, behind an [`Arc`](std::sync::Arc).
//! * [`KeyedBlockTable<T, I, C>`] is the counterpart of
//!   [`KeyedTable`](crate::table::KeyedTable): every row has a unique identifier, held in its
//!   block beside the columns, and the table keeps a [`ChunkedIndex`] from identifiers to handles.
//! * [`ChunkedIndex<I, T>`] maps identifiers to handles in identifier order. Its entries are held
//!   in sorted chunks of about [`INDEX_CHUNK`] entries, each behind an `Arc`, so it is versioned
//!   the same way as the rows.
//! * [`BlockRef`] is a read-only view of one block, for code that reads columns directly.
//!
//! Handles, [`Columns`], [`Remap`], [`DuplicateId`], [`ReorderError`] and [`StaleReference`] are
//! those of [`crate::table`], and its rules hold here too: a handle is stable while its row lives
//! and stale for ever after, inserting takes the lowest free slot, removed rows' values stay in
//! the columns until the slot is reused, and identifiers, not handles, leave the process. A block
//! table allocates slots exactly as a [`Slots`](crate::table::Slots) does, so the same inserts and
//! removals give the same handles in a `Table` and a `BlockTable`.
//!
//! # Versions
//!
//! Cloning a table copies its vector of block pointers and its index's vector of chunk pointers,
//! not its rows: one pointer for each 64 rows. A clone is a version. Every version is independent:
//! an edit through one never changes what another sees, and a version never changes unless it is
//! edited through itself.
//!
//! An edit copies a block only if another version still shares it, and then copies only that
//! block. Inserting, removing or setting one row copies that row's block and, for a keyed table,
//! the one index chunk that holds its identifier (two when chunks are split or merged). A block
//! or chunk that no other version shares is changed in place. [`BlockTable::shared_blocks_with`]
//! and [`ChunkedIndex::shared_chunks_with`] count what two versions still share.
//!
//! The tables are `Send + Sync` whenever their columns and identifiers are, whatever the row
//! kind `T`. To let a worker read the place, clone it and move the clone to the worker, or put a
//! clone in an `Arc` that several workers hold. The writer goes on editing its own version, and
//! the worker reads its version, unchanged, for as long as it holds it. Nothing locks.
//!
//! # Costs
//!
//! [`BLOCK_ROWS`] is 64:
//!
//! * One edit of one row copies 64 rows. At 64 bytes of columns per row that is 4 KB, plus 256
//!   bytes of generations and one allocation per column, about a microsecond, the same whether the
//!   table has a hundred rows or a hundred thousand.
//! * At the ceiling the 100,000 parcels take 1,563 blocks, and the 310,000 rows across the
//!   six tables with ceilings take about 4,850. A table's pointer vector, which an edit to a
//!   table shared with another version also copies, is then 12.5 KB for the parcels, and cloning
//!   the whole place copies about 40 KB of pointers.
//! * A block's liveness is one `u64`, and a column of one-byte values is one 64-byte cache line
//!   per block; a column of four-byte values is four. Code that reads a column for every row
//!   reads it a block at a time, in slot order.
//! * Each block costs about 300 bytes beyond its values (the `Arc`, the generations and the
//!   masks) and one `Vec` header and allocation for each column: under 1 MB for the parcels.
//!
//! [`INDEX_CHUNK`] is also 64, for the same balance: an edit copies one chunk of up to 128
//! entries, and the chunk pointer vector has one pointer for every 64 or so identifiers.
//!
//! # Reordering and references
//!
//! As with [`crate::table`], tables are reordered only on load. A reorder moves the live rows to
//! slots `0..len`, makes every earlier handle stale, rebuilds every block, and returns a
//! [`Remap`]. Every reference to the table must then be rewritten: in a block table with
//! [`BlockTable::rewrite`] or [`BlockTable::rewrite_optional`], and in a
//! [`Table`](crate::table::Table) with [`Remap::rewrite`]. A load therefore inserts every row,
//! puts each keyed table in identifier order with [`KeyedBlockTable::reorder_by_id`], and
//! rewrites every reference column through the remaps.
//!
//! # Example
//!
//! ```
//! use tenure_core::place::{BlockTable, KeyedBlockTable};
//! use tenure_core::table::Handle;
//!
//! struct Parcel;
//! struct Structure;
//!
//! // Parcels have an area; structures have a height and stand on a parcel.
//! let mut parcels: KeyedBlockTable<Parcel, String, Vec<u32>> = KeyedBlockTable::new();
//! let mut structures: BlockTable<Structure, (Vec<u16>, Vec<Handle<Parcel>>)> = BlockTable::new();
//! let mill = parcels.insert("p-mill".to_owned(), 400).unwrap();
//! let forge = parcels.insert("p-forge".to_owned(), 250).unwrap();
//! let wheel = structures.insert((9, mill));
//!
//! // On load: put the parcels in identifier order and rewrite the references to them.
//! let remap = parcels.reorder_by_id();
//! structures.rewrite(&remap, |(_, parcel)| parcel).unwrap();
//! let (_, mill) = structures.get(wheel).unwrap();
//! assert_eq!(parcels.id(mill).map(String::as_str), Some("p-mill"));
//! assert!(!parcels.contains(forge));
//!
//! // A worker holds a version; the writer edits its own.
//! let version = parcels.clone();
//! let mill = parcels.handle("p-mill").unwrap();
//! parcels.set(mill, 450);
//! assert_eq!(version.get(mill), Some(400));
//! assert_eq!(parcels.get(mill), Some(450));
//! ```

mod blocks;
mod index;
mod keyed;

#[cfg(test)]
mod properties;
#[cfg(test)]
mod tests;

pub use blocks::{BLOCK_ROWS, BlockRef, BlockTable};
pub use index::{ChunkedIndex, INDEX_CHUNK};
pub use keyed::KeyedBlockTable;

#[cfg(doc)]
use crate::table::{Columns, DuplicateId, Handle, Remap, ReorderError, StaleReference};
