//! What the columns of the run state's tables have in common: identifiers, references to rows and
//! to features of the place, and positions in the ruleset's lists.
//!
//! A table is read whole and its section finished before any of its values is used. A value that
//! then breaks a rule is a [`BadValue`], which [`Reader::bad_value`] makes a [`SnapshotError`].

use std::io::Read;

use tenure_core::document::Id;
use tenure_core::place::KeyedBlockTable;
use tenure_core::ruleset::society::{MAX_DIMENSIONS, SocietySection};
use tenure_core::table::{Columns, Handle, KeyedTable};

use super::{Problem, Reader, SectionReader, SnapshotError, Value};
use crate::id::{IdAllocator, Identified, RunId};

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
    /// The error of a rule of the run state that the table of `section` breaks in no one row.
    pub(crate) fn bad_section(&self, section: &'static str, message: String) -> SnapshotError {
        self.error(Some(section), Problem::Invalid(message))
    }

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
    /// The number of rows.
    pub(crate) fn len(&self) -> usize {
        self.values.len()
    }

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

    /// Checks that a row is after the one before it, by `key`, of which this column is the first.
    pub(crate) fn check_order<K: Ord>(
        &self,
        row: usize,
        key: impl Fn(usize) -> K,
    ) -> Result<(), BadValue> {
        if row > 0 && key(row) <= key(row - 1) {
            return Err(self.bad(row, "the row is not after the row before"));
        }
        Ok(())
    }

    /// What the value in a row stands for, where it may not stand for nothing.
    pub(crate) fn required<V>(&self, row: usize, meaning: Option<V>) -> Result<V, BadValue> {
        meaning.ok_or_else(|| self.bad(row, "the value is missing"))
    }
}

impl Column<u64> {
    /// The identifier in a row, which must be one that `ids` has given.
    pub(crate) fn identifier<T: Identified>(
        &self,
        row: usize,
        ids: &IdAllocator<T>,
    ) -> Result<RunId<T>, BadValue> {
        let value = self.get(row);
        let id = ids.given_id(value);
        id.ok_or_else(|| {
            let kind = T::KIND;
            self.bad(
                row,
                format!("{value:#x} is not a given {kind:?} identifier"),
            )
        })
    }

    /// The identifiers of the table's own rows, which `ids` has given and which are in ascending
    /// order, so that none is there twice.
    pub(crate) fn identifiers<T: Identified>(
        &self,
        ids: &IdAllocator<T>,
    ) -> Result<Vec<RunId<T>>, BadValue> {
        let rows = 0..self.len();
        rows.map(|row| {
            if row > 0 && self.get(row) <= self.get(row - 1) {
                return Err(self.bad(row, "the identifier is not after that of the row before"));
            }
            self.identifier(row, ids)
        })
        .collect()
    }

    /// The row of `table` that the value refers to, or `None` if it is 0.
    pub(crate) fn reference<T: Identified, C: Columns>(
        &self,
        row: usize,
        ids: &IdAllocator<T>,
        table: &KeyedTable<T, RunId<T>, C>,
    ) -> Result<Option<Handle<T>>, BadValue> {
        if self.get(row) == 0 {
            return Ok(None);
        }
        let handle = table.handle(&self.identifier(row, ids)?);
        let handle = handle.ok_or_else(|| self.bad(row, "there is no row with the identifier"));
        handle.map(Some)
    }
}

impl Column<u32> {
    /// The feature that the value refers to, or `None` if it is 0. `features` are those of the
    /// layer, as [`features_in_order`] gives them.
    pub(crate) fn feature<T>(
        &self,
        row: usize,
        features: &[Handle<T>],
    ) -> Result<Option<Handle<T>>, BadValue> {
        let Some(at) = self.get(row).checked_sub(1) else {
            return Ok(None);
        };
        let feature = features.get(at as usize).copied();
        let feature =
            feature.ok_or_else(|| self.bad(row, format!("the place has no feature {at}")));
        feature.map(Some)
    }
}

impl Column<u16> {
    /// The position that the value gives in a list of the ruleset with `count` items, each a
    /// `what`, or `None` if it is 0. `make` gives the position the type that the run state has for
    /// it, or `None` if that has no room for it.
    pub(crate) fn position<P>(
        &self,
        row: usize,
        what: &str,
        count: usize,
        make: impl FnOnce(usize) -> Option<P>,
    ) -> Result<Option<P>, BadValue> {
        let Some(at) = self.get(row).checked_sub(1).map(usize::from) else {
            return Ok(None);
        };
        let position = if at < count { make(at) } else { None };
        let position = position.ok_or_else(|| self.bad(row, format!("there is no {what} {at}")));
        position.map(Some)
    }
}

impl Column<[u8; MAX_DIMENSIONS]> {
    /// The statuses in a row. `counts` has the number of those of each dimension, as
    /// [`status_counts`] gives it.
    pub(crate) fn statuses(
        &self,
        row: usize,
        counts: &[usize; MAX_DIMENSIONS],
    ) -> Result<[u8; MAX_DIMENSIONS], BadValue> {
        let statuses = self.get(row);
        for (at, (&status, &count)) in statuses.iter().zip(counts).enumerate() {
            if usize::from(status) >= count {
                let message = format!("there is no status {status} in dimension {at}");
                return Err(self.bad(row, message));
            }
        }
        Ok(statuses)
    }
}

/// The number of the ruleset's statuses in each dimension. A dimension that the ruleset does not
/// have counts as one with a single status, since everybody has 0 in it.
pub(crate) fn status_counts(society: &SocietySection) -> [usize; MAX_DIMENSIONS] {
    let mut counts = [1; MAX_DIMENSIONS];
    for (count, dimension) in counts.iter_mut().zip(&society.dimensions) {
        let declared = society.statuses.iter();
        let held = declared.filter(|status| status.dimension == dimension.id);
        *count = held.count();
    }
    counts
}

/// A position as a byte, or `None` if it is above 255.
pub(crate) fn byte(at: usize) -> Option<u8> {
    u8::try_from(at).ok()
}

/// The number of rows of a table, as [`SectionWriter::table`](super::SectionWriter::table) takes
/// it. That refuses a number for which there is no room here.
pub(crate) fn row_count(rows: usize) -> u32 {
    u32::try_from(rows).unwrap_or(u32::MAX)
}

/// The value that stands for a position in a list of the ruleset, or for none.
pub(crate) fn position_value(position: Option<usize>) -> u16 {
    position.map_or(0, |at| {
        u16::try_from(at + 1).expect("a position in the run state is a byte")
    })
}

/// The features of a layer in the order of their identifiers.
pub(crate) fn features_in_order<T, C: Columns + Clone>(
    features: &KeyedBlockTable<T, Id, C>,
) -> Vec<Handle<T>> {
    let features = features.index().iter();
    features.map(|(_, feature)| feature).collect()
}

/// The values that stand for the features of a layer.
pub(crate) struct FeatureValues<'a, T, C> {
    features: &'a KeyedBlockTable<T, Id, C>,
    /// The value of the feature in each slot.
    by_slot: Vec<u32>,
}

impl<'a, T, C: Columns + Clone> FeatureValues<'a, T, C> {
    /// The values for `features`.
    pub(crate) fn new(features: &'a KeyedBlockTable<T, Id, C>) -> Self {
        let mut by_slot = vec![0; features.slot_count()];
        for (value, (_, feature)) in (1..).zip(features.index().iter()) {
            by_slot[feature.slot()] = value;
        }
        Self { features, by_slot }
    }

    /// The value for `feature`.
    ///
    /// # Panics
    ///
    /// If the layer no longer has the feature. No row may refer to one that is gone.
    pub(crate) fn of(&self, feature: Handle<T>) -> u32 {
        assert!(
            self.features.contains(feature),
            "a row of the run refers to a feature that the place does not have"
        );
        self.by_slot[feature.slot()]
    }
}
