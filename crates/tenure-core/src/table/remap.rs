//! The old-to-new handle mapping a reorder produces, and the rewriting of references through it.

use std::fmt;
use std::num::NonZeroU32;

use super::{Handle, Slots};

const REMOVED: u32 = u32::MAX;

/// The mapping from a table's handles before a reorder to its handles after, which
/// [`Table::reorder`](super::Table::reorder) and the other reordering methods return.
///
/// After a reorder every handle the table issued before is stale, so every reference to the
/// table, in its own columns and in other tables, must be rewritten through the mapping:
/// [`rewrite`](Remap::rewrite) and [`rewrite_optional`](Remap::rewrite_optional) do this for a
/// whole column, and [`get`](Remap::get) for one handle.
pub struct Remap<T> {
    old_generations: Vec<NonZeroU32>,
    new_slots: Vec<u32>,
    generation: NonZeroU32,
    kind: std::marker::PhantomData<fn() -> T>,
}

impl<T> Remap<T> {
    /// `order[new_slot]` is the old slot of the row that moves to `new_slot`.
    pub(crate) fn new(
        old_generations: Vec<NonZeroU32>,
        order: &[usize],
        generation: NonZeroU32,
    ) -> Self {
        let mut new_slots = vec![REMOVED; old_generations.len()];
        for (new_slot, &old_slot) in order.iter().enumerate() {
            new_slots[old_slot] = new_slot as u32;
        }
        Self {
            old_generations,
            new_slots,
            generation,
            kind: std::marker::PhantomData,
        }
    }

    /// The new handle of the row `old` addressed, or `None` if `old` was already stale before the
    /// reorder.
    #[must_use]
    pub fn get(&self, old: Handle<T>) -> Option<Handle<T>> {
        let slot = old.slot();
        let new_slot = *self.new_slots.get(slot)?;
        (new_slot != REMOVED && self.old_generations[slot].get() == old.generation())
            .then(|| Handle::new(new_slot, self.generation))
    }

    /// Rewrites, through this mapping, the references in `column` that belong to live rows of
    /// `rows`, the table that holds the column. Values in free slots are left as they are.
    ///
    /// # Errors
    ///
    /// If a live row holds a reference that was stale before the reorder, which means the table
    /// held a dangling reference. The column is then left unchanged.
    pub fn rewrite<U>(
        &self,
        rows: &Slots<U>,
        column: &mut [Handle<T>],
    ) -> Result<(), StaleReference> {
        self.check(rows, |slot| Some(column[slot]))?;
        for row in rows {
            let reference = &mut column[row.slot()];
            if let Some(new) = self.get(*reference) {
                *reference = new;
            }
        }
        Ok(())
    }

    /// As [`rewrite`](Remap::rewrite), for a column of optional references. `None` stays `None`.
    ///
    /// # Errors
    ///
    /// As [`rewrite`](Remap::rewrite).
    pub fn rewrite_optional<U>(
        &self,
        rows: &Slots<U>,
        column: &mut [Option<Handle<T>>],
    ) -> Result<(), StaleReference> {
        self.check(rows, |slot| column[slot])?;
        for row in rows {
            let reference = &mut column[row.slot()];
            if let Some(new) = reference.and_then(|old| self.get(old)) {
                *reference = Some(new);
            }
        }
        Ok(())
    }

    fn check<U>(
        &self,
        rows: &Slots<U>,
        reference: impl Fn(usize) -> Option<Handle<T>>,
    ) -> Result<(), StaleReference> {
        for row in rows {
            if let Some(old) = reference(row.slot())
                && self.get(old).is_none()
            {
                return Err(StaleReference { slot: row.slot() });
            }
        }
        Ok(())
    }
}

/// A live row held a reference that was already stale when the referenced table was reordered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaleReference {
    /// The slot of the row that holds the reference.
    pub slot: usize,
}

impl fmt::Display for StaleReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the row in slot {} holds a stale reference", self.slot)
    }
}

impl std::error::Error for StaleReference {}
