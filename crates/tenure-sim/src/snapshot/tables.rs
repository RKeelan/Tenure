//! What the tables of the run state have in common.
//!
//! A table is read whole and its section finished before any of its values is used. A value that
//! then breaks a rule is a [`BadValue`], which [`Reader::bad_value`] makes a [`SnapshotError`].

use std::io::Read;

use super::{Problem, Reader, SectionReader, SnapshotError, Value};

/// A value of a table that breaks a rule of the run state.
#[derive(Debug)]
pub(crate) struct BadValue {
    column: &'static str,
    row: usize,
    message: String,
}

/// A column that has been read, with its name for the errors of its values.
pub(crate) struct Column<T> {
    name: &'static str,
    values: Vec<T>,
}

impl<R: Read> SectionReader<'_, R> {
    /// Reads the next column of the table, as [`SectionReader::column`] does.
    pub(crate) fn named_column<T: Value>(
        &mut self,
        name: &'static str,
    ) -> Result<Column<T>, SnapshotError> {
        let values = self.column(name)?;
        Ok(Column { name, values })
    }
}

impl<R: Read> Reader<R> {
    /// The error of a value in the table of `section`.
    pub(crate) fn bad_value(&self, section: &'static str, bad: BadValue) -> SnapshotError {
        SnapshotError {
            column: Some(bad.column),
            row: u32::try_from(bad.row).ok(),
            ..self.error(Some(section), Problem::Invalid(bad.message))
        }
    }
}

impl<T: Value> Column<T> {
    /// The value in a row.
    pub(crate) fn get(&self, row: usize) -> T {
        self.values[row]
    }

    /// The error of the value in a row, which breaks the rule that `message` says.
    pub(crate) fn bad(&self, row: usize, message: impl Into<String>) -> BadValue {
        BadValue {
            column: self.name,
            row,
            message: message.into(),
        }
    }
}

/// The number of rows of a table, as [`SectionWriter::table`](super::SectionWriter::table) takes
/// it. That refuses a number for which there is no room here.
pub(crate) fn row_count(rows: usize) -> u32 {
    u32::try_from(rows).unwrap_or(u32::MAX)
}
