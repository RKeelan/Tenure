//! Writing a run down as a snapshot and reading it back, as `docs/specs/snapshots.md` specifies.
//!
//! [`Run::save`](crate::step::Run::save) writes a whole run and
//! [`Run::load`](crate::step::Run::load) reads one. A run can also be written as two streams that
//! do not wait for each other, the first from a [`SnapshotStart`].
//!
//! The file format is the start of the file, its sections cut into blocks, their hashes, and the
//! columns of a table:
//!
//! - [`Writer`] writes sections to a stream, and [`write_end`] the end of the file.
//! - [`Reader`] reads them, in the order in which its caller asks for them. A file may be damaged
//!   or made by anybody, so whatever is wrong with one is a [`SnapshotError`]. No number in the
//!   file decides how much memory is taken before that many bytes have come.
//!
//! The sections are the [`Header`], the ruleset and the place, each as a [`FileSet`], the
//! [`Identifiers`], and the tables of the run state, which the module of each table writes and
//! reads.

use tenure_core::ruleset::society::MAX_DIMENSIONS;

mod error;
mod files;
mod header;
mod identifiers;
mod read;
mod run;
mod tables;
#[cfg(test)]
pub(crate) mod tests;
mod write;

pub use error::{Problem, SnapshotError};
pub use files::{FileSet, RULESET_LIMIT, hash, place_files, size};
pub use header::Header;
pub use identifiers::Identifiers;
pub use read::{Reader, SectionReader};
pub use run::SnapshotStart;
pub(crate) use tables::{
    BadValue, Column, FeatureValues, byte, features_in_order, position_value, row_count,
    status_counts,
};
pub use write::{Hashes, SectionWriter, Writer, write_end};

/// The bytes that every snapshot begins with.
pub const MAGIC: [u8; 8] = *b"TENURE\x1a\n";

/// The number of the file format.
pub const FORMAT: u32 = 7;

/// The most rows that a table has. The positions of that many rows, and the room that they take in
/// groups, are within the 32 bits of a slot.
pub const MOST_ROWS: u32 = 1 << 28;

/// The bytes in every block of a section but the last, which may have fewer.
const BLOCK: usize = 65_536;

/// The name and the version of the section that ends a file.
const END: (&str, u32) = ("end", 1);

/// The most bytes that a [`Value`] takes.
const WIDEST: usize = 8;

/// A value of a fixed number of bytes, the least significant first.
pub trait Value: Copy + Default {
    /// The number of bytes, at most 8.
    const WIDTH: u8;

    /// Adds the value's bytes to `bytes`.
    fn put(self, bytes: &mut Vec<u8>);

    /// The value of `bytes`, of which there are [`Value::WIDTH`].
    fn get(bytes: &[u8]) -> Self;
}

/// Makes integers values.
macro_rules! integers {
    ($($integer:ty: $width:literal),* $(,)?) => {$(
        impl Value for $integer {
            const WIDTH: u8 = $width;

            fn put(self, bytes: &mut Vec<u8>) {
                bytes.extend_from_slice(&self.to_le_bytes());
            }

            fn get(bytes: &[u8]) -> Self {
                let mut value = [0; $width];
                value.copy_from_slice(bytes);
                Self::from_le_bytes(value)
            }
        }
    )*};
}

integers!(u8: 1, u16: 2, u32: 4, u64: 8, i16: 2, i32: 4, i64: 8);

/// A status in each dimension.
impl Value for [u8; 6] {
    const WIDTH: u8 = 6;

    fn put(self, bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&self);
    }

    fn get(bytes: &[u8]) -> Self {
        let mut value = [0; 6];
        value.copy_from_slice(bytes);
        value
    }
}

const _: () = assert!(
    MAX_DIMENSIONS == 6,
    "the file format has a byte for each of 6 dimensions"
);
