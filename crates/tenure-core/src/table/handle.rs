//! Handles: a slot and a generation, typed by the table they address.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::num::NonZeroU32;

/// The address of a row in a table whose rows are of kind `T`.
///
/// A handle is a slot, the row's position in the table's columns, and a generation, which the
/// table raises each time the slot's row is removed. A handle therefore addresses one row for that
/// row's whole life, and once the row is removed the handle is stale and every table operation
/// treats it as absent, even after the slot holds another row.
///
/// `T` is a marker that keeps handles to different tables apart; it costs nothing at run time and
/// need not implement anything. A handle is 8 bytes, and so is `Option<Handle<T>>`, because the
/// generation is never zero.
///
/// Handles are for use within one process. They are never written to files or snapshots or sent
/// in commands or messages; identifiers are.
pub struct Handle<T> {
    slot: u32,
    generation: NonZeroU32,
    kind: PhantomData<fn() -> T>,
}

impl<T> Handle<T> {
    pub(crate) fn new(slot: u32, generation: NonZeroU32) -> Self {
        Self {
            slot,
            generation,
            kind: PhantomData,
        }
    }

    /// The handle's slot, which indexes the table's columns.
    #[must_use]
    pub fn slot(self) -> usize {
        self.slot as usize
    }

    /// The handle's generation.
    #[must_use]
    pub fn generation(self) -> u32 {
        self.generation.get()
    }

    pub(crate) fn raw_slot(self) -> u32 {
        self.slot
    }
}

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Handle<T> {}

impl<T> PartialEq for Handle<T> {
    fn eq(&self, other: &Self) -> bool {
        self.slot == other.slot && self.generation == other.generation
    }
}

impl<T> Eq for Handle<T> {}

impl<T> PartialOrd for Handle<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Handles order by slot, then by generation.
impl<T> Ord for Handle<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.slot, self.generation).cmp(&(other.slot, other.generation))
    }
}

impl<T> Hash for Handle<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.slot.hash(state);
        self.generation.hash(state);
    }
}

impl<T> fmt::Debug for Handle<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Handle({}v{})", self.slot, self.generation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Row;

    fn handle(slot: u32, generation: u32) -> Handle<Row> {
        Handle::new(slot, NonZeroU32::new(generation).unwrap())
    }

    #[test]
    fn a_handle_and_an_optional_handle_are_eight_bytes() {
        assert_eq!(size_of::<Handle<Row>>(), 8);
        assert_eq!(size_of::<Option<Handle<Row>>>(), 8);
    }

    #[test]
    fn handles_order_by_slot_then_generation() {
        assert!(handle(1, 5) < handle(2, 1));
        assert!(handle(2, 1) < handle(2, 2));
        assert_eq!(
            handle(3, 4).partial_cmp(&handle(3, 4)),
            Some(Ordering::Equal)
        );
    }

    #[test]
    fn a_handle_reports_its_slot_and_generation() {
        let h = handle(7, 3);
        assert_eq!(h.slot(), 7);
        assert_eq!(h.generation(), 3);
        assert_eq!(h.clone(), h);
        assert_eq!(format!("{h:?}"), "Handle(7v3)");
    }

    #[test]
    fn equal_handles_hash_equally() {
        use std::hash::DefaultHasher;
        let digest = |h: Handle<Row>| {
            let mut hasher = DefaultHasher::new();
            h.hash(&mut hasher);
            hasher.finish()
        };
        assert_eq!(digest(handle(2, 9)), digest(handle(2, 9)));
    }
}
