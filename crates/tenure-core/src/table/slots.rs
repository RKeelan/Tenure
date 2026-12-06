//! The slot allocator, which issues handles and tracks which slots hold live rows.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::marker::PhantomData;
use std::num::NonZeroU32;

use super::Handle;

/// The bookkeeping for a table's rows without their values: which slots are live, each slot's
/// generation, and which slots are free for reuse.
///
/// A [`Table`](super::Table) pairs a `Slots` with its columns. Any other store of rows, such as one
/// whose columns are held in blocks, can use a `Slots` in the same way: call [`allocate`] and write
/// the row's values at the handle's slot (the slot is either free and below [`slot_count`], or
/// equal to the old `slot_count`, in which case the store grows by one), and call [`free`] when the
/// row is removed.
///
/// Allocation always takes the lowest free slot, so the same sequence of allocations and frees
/// gives the same slots and generations every time. The number of slots is the most rows that have
/// been live at once since the table was created or last reordered.
///
/// A slot's generation rises by one each time its row is freed. A slot freed with the largest
/// generation is retired and never reused, so a handle is never reissued; that takes about four
/// billion removals from the one slot.
///
/// [`allocate`]: Slots::allocate
/// [`free`]: Slots::free
/// [`slot_count`]: Slots::slot_count
pub struct Slots<T> {
    generations: Vec<NonZeroU32>,
    live: Vec<u64>,
    free: BinaryHeap<Reverse<u32>>,
    len: usize,
    first_generation: NonZeroU32,
    kind: PhantomData<fn() -> T>,
}

impl<T> Default for Slots<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Slots<T> {
    /// An allocator with no slots.
    #[must_use]
    pub fn new() -> Self {
        Self {
            generations: Vec::new(),
            live: Vec::new(),
            free: BinaryHeap::new(),
            len: 0,
            first_generation: NonZeroU32::MIN,
            kind: PhantomData,
        }
    }

    /// Takes the lowest free slot, or a new slot at the end if none is free, marks it live and
    /// returns its handle.
    ///
    /// # Panics
    ///
    /// If the table already has `u32::MAX` slots.
    pub fn allocate(&mut self) -> Handle<T> {
        let slot = match self.free.pop() {
            Some(Reverse(slot)) => slot,
            None => {
                let slot = u32::try_from(self.generations.len())
                    .ok()
                    .filter(|&slot| slot < u32::MAX)
                    .expect("a table has at most u32::MAX slots");
                self.generations.push(self.first_generation);
                if self.live.len() * 64 <= slot as usize {
                    self.live.push(0);
                }
                slot
            }
        };
        self.set_live(slot as usize, true);
        self.len += 1;
        Handle::new(slot, self.generations[slot as usize])
    }

    /// Frees the slot of the row `handle` addresses and raises the slot's generation, which makes
    /// `handle` and every copy of it stale. Returns false, and does nothing, if `handle` is already
    /// stale.
    pub fn free(&mut self, handle: Handle<T>) -> bool {
        if !self.contains(handle) {
            return false;
        }
        let slot = handle.slot();
        self.set_live(slot, false);
        self.len -= 1;
        if let Some(next) = self.generations[slot].checked_add(1) {
            self.generations[slot] = next;
            self.free.push(Reverse(handle.raw_slot()));
        }
        true
    }

    /// Whether `handle` addresses a live row.
    #[must_use]
    pub fn contains(&self, handle: Handle<T>) -> bool {
        let slot = handle.slot();
        self.is_live(slot) && self.generations[slot].get() == handle.generation()
    }

    /// The handle of the live row in `slot`, if the slot is live.
    #[must_use]
    pub fn handle(&self, slot: usize) -> Option<Handle<T>> {
        self.is_live(slot)
            .then(|| Handle::new(slot as u32, self.generations[slot]))
    }

    /// Whether `slot` holds a live row.
    #[must_use]
    pub fn is_live(&self, slot: usize) -> bool {
        self.live
            .get(slot / 64)
            .is_some_and(|word| word & (1 << (slot % 64)) != 0)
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

    /// The number of slots, live and free. Every column of the table has this many values.
    #[must_use]
    pub fn slot_count(&self) -> usize {
        self.generations.len()
    }

    /// The handles of the live rows, in slot order.
    #[must_use]
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            slots: self,
            next_word: 0,
            base: 0,
            bits: 0,
        }
    }

    /// Replaces every slot with `count` live slots, numbered from zero, all with a generation
    /// greater than any this allocator has issued, so every earlier handle is stale. Returns that
    /// generation and the generations the slots had before.
    pub(crate) fn reset_live(&mut self, count: usize) -> (NonZeroU32, Vec<NonZeroU32>) {
        let highest = self
            .generations
            .iter()
            .copied()
            .max()
            .unwrap_or(self.first_generation);
        let generation = highest.saturating_add(1);
        self.first_generation = generation;
        let old = std::mem::replace(&mut self.generations, vec![generation; count]);
        self.live = vec![u64::MAX; count.div_ceil(64)];
        if let Some(last) = self.live.last_mut()
            && !count.is_multiple_of(64)
        {
            *last = (1 << (count % 64)) - 1;
        }
        self.free.clear();
        self.len = count;
        (generation, old)
    }

    fn set_live(&mut self, slot: usize, live: bool) {
        let word = &mut self.live[slot / 64];
        let bit = 1 << (slot % 64);
        if live {
            *word |= bit;
        } else {
            *word &= !bit;
        }
    }

    #[cfg(test)]
    pub(crate) fn set_generation(&mut self, slot: usize, generation: u32) {
        self.generations[slot] = NonZeroU32::new(generation).unwrap();
    }
}

impl<'a, T> IntoIterator for &'a Slots<T> {
    type Item = Handle<T>;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The handles of a table's live rows, in slot order. See [`Slots::iter`].
pub struct Iter<'a, T> {
    slots: &'a Slots<T>,
    next_word: usize,
    base: usize,
    bits: u64,
}

impl<T> Iterator for Iter<'_, T> {
    type Item = Handle<T>;

    fn next(&mut self) -> Option<Handle<T>> {
        while self.bits == 0 {
            self.bits = *self.slots.live.get(self.next_word)?;
            self.base = self.next_word * 64;
            self.next_word += 1;
        }
        let slot = self.base + self.bits.trailing_zeros() as usize;
        self.bits &= self.bits - 1;
        Some(Handle::new(slot as u32, self.slots.generations[slot]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Row;

    #[test]
    fn allocation_takes_the_lowest_free_slot() {
        let mut slots = Slots::<Row>::new();
        let handles: Vec<_> = (0..5).map(|_| slots.allocate()).collect();
        assert_eq!(
            handles.iter().map(|h| h.slot()).collect::<Vec<_>>(),
            [0, 1, 2, 3, 4]
        );
        assert!(slots.free(handles[3]));
        assert!(slots.free(handles[1]));
        assert_eq!(slots.allocate().slot(), 1);
        assert_eq!(slots.allocate().slot(), 3);
        assert_eq!(slots.allocate().slot(), 5);
        assert_eq!(slots.slot_count(), 6);
        assert_eq!(slots.len(), 6);
    }

    #[test]
    fn a_freed_handle_is_stale_even_after_its_slot_is_reused() {
        let mut slots = Slots::<Row>::new();
        let old = slots.allocate();
        assert!(slots.contains(old));
        assert!(slots.free(old));
        assert!(!slots.contains(old));
        assert!(!slots.free(old));
        let new = slots.allocate();
        assert_eq!(new.slot(), old.slot());
        assert_eq!(new.generation(), old.generation() + 1);
        assert!(!slots.contains(old));
        assert!(!slots.free(old));
        assert!(slots.contains(new));
    }

    #[test]
    fn a_slot_freed_at_the_largest_generation_is_retired() {
        let mut slots = Slots::<Row>::new();
        let first = slots.allocate();
        slots.set_generation(first.slot(), u32::MAX);
        let last = slots.handle(first.slot()).unwrap();
        assert!(slots.free(last));
        assert!(!slots.contains(last));
        assert_eq!(slots.allocate().slot(), 1);
        assert!(!slots.is_live(0));
    }

    #[test]
    fn iteration_visits_live_slots_in_order_across_words() {
        let mut slots = Slots::<Row>::new();
        let handles: Vec<_> = (0..200).map(|_| slots.allocate()).collect();
        for h in &handles {
            if h.slot() % 3 != 0 && h.slot() != 130 {
                slots.free(*h);
            }
        }
        for h in &handles[64..128] {
            slots.free(*h);
        }
        let expected: Vec<usize> = (0..200)
            .filter(|s| (s % 3 == 0 && !(64..128).contains(s)) || *s == 130)
            .collect();
        let seen: Vec<usize> = (&slots).into_iter().map(Handle::slot).collect();
        assert_eq!(seen, expected);
        assert_eq!(slots.len(), expected.len());
        assert!(slots.iter().all(|h| slots.contains(h)));
    }

    #[test]
    fn an_empty_allocator_has_no_rows() {
        let slots = Slots::<Row>::default();
        assert!(slots.is_empty());
        assert_eq!(slots.iter().next(), None);
        assert_eq!(slots.handle(0), None);
        assert!(!slots.is_live(1000));
    }

    #[test]
    fn resetting_makes_every_earlier_handle_stale() {
        let mut slots = Slots::<Row>::new();
        let handles: Vec<_> = (0..70).map(|_| slots.allocate()).collect();
        slots.free(handles[5]);
        let (generation, old) = slots.reset_live(66);
        assert_eq!(old.len(), 70);
        assert_eq!(generation.get(), 3);
        assert_eq!(slots.len(), 66);
        assert_eq!(slots.slot_count(), 66);
        assert!(handles.iter().all(|h| !slots.contains(*h)));
        assert_eq!(slots.iter().count(), 66);
        assert!(!slots.is_live(66));
        assert_eq!(slots.allocate().generation(), 3);
    }
}
