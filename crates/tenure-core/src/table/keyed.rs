//! The identifier-to-handle index, and tables that keep one.

use std::borrow::Borrow;
use std::collections::BTreeMap;
use std::fmt;

use super::{Columns, Handle, Remap, Table};

/// A map from identifiers to handles, ordered by identifier.
///
/// `I` is any ordered identifier: a run's 64-bit identifiers, the stable hash of a document
/// feature's text identifier, or the text itself. Lookups take anything `I` borrows as, so an
/// index of `String`s can be searched with a `&str`.
///
/// The index is a B-tree. It is changed throughout a run, as shipments and households come and
/// go, so it needs insertion and removal in logarithmic time, which a sorted array lacks, and its
/// iteration order must not depend on a hash.
pub struct IdIndex<I, T> {
    map: BTreeMap<I, Handle<T>>,
}

impl<I: Ord, T> Default for IdIndex<I, T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<I: Ord, T> IdIndex<I, T> {
    /// An empty index.
    #[must_use]
    pub fn new() -> Self {
        Self {
            map: BTreeMap::new(),
        }
    }

    /// Maps `id` to `handle`.
    ///
    /// # Errors
    ///
    /// If `id` is already in the index, which is left unchanged.
    pub fn insert(&mut self, id: I, handle: Handle<T>) -> Result<(), DuplicateId<I>> {
        if self.map.contains_key(&id) {
            return Err(DuplicateId(id));
        }
        self.map.insert(id, handle);
        Ok(())
    }

    /// The handle `id` maps to.
    #[must_use]
    pub fn get<Q>(&self, id: &Q) -> Option<Handle<T>>
    where
        I: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.map.get(id).copied()
    }

    /// Removes `id` and returns the handle it mapped to.
    pub fn remove<Q>(&mut self, id: &Q) -> Option<Handle<T>>
    where
        I: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.map.remove(id)
    }

    /// The number of identifiers.
    #[must_use]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Whether the index is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// The identifiers and their handles, in identifier order.
    pub fn iter(&self) -> impl Iterator<Item = (&I, Handle<T>)> {
        self.map.iter().map(|(id, &handle)| (id, handle))
    }

    /// Rewrites every handle through `remap`, after the table it indexes was reordered, and drops
    /// any identifier whose handle was already stale.
    pub fn remap(&mut self, remap: &Remap<T>) {
        self.map.retain(|_, handle| match remap.get(*handle) {
            Some(new) => {
                *handle = new;
                true
            }
            None => false,
        });
    }
}

/// An identifier that was already in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DuplicateId<I>(pub I);

impl<I: fmt::Debug> fmt::Display for DuplicateId<I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the identifier {:?} is already in use", self.0)
    }
}

impl<I: fmt::Debug> std::error::Error for DuplicateId<I> {}

/// A table in which every row has an identifier, unique within the table, with an index from
/// identifiers to handles that it keeps consistent with the rows.
///
/// The identifiers are kept in a column of their own beside the columns `C`.
pub struct KeyedTable<T, I, C> {
    table: Table<T, C>,
    ids: Vec<I>,
    index: IdIndex<I, T>,
}

impl<T, I: Ord + Clone, C: Columns> Default for KeyedTable<T, I, C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, I: Ord + Clone, C: Columns> KeyedTable<T, I, C> {
    /// An empty table.
    #[must_use]
    pub fn new() -> Self {
        Self {
            table: Table::new(),
            ids: Vec::new(),
            index: IdIndex::new(),
        }
    }

    /// Adds a row with the identifier `id` in the lowest free slot and returns its handle.
    ///
    /// # Errors
    ///
    /// If a live row already has `id`. The table is then unchanged.
    pub fn insert(&mut self, id: I, row: C::Row) -> Result<Handle<T>, DuplicateId<I>> {
        if self.index.get(&id).is_some() {
            return Err(DuplicateId(id));
        }
        let handle = self.table.insert(row);
        let slot = handle.slot();
        if slot == self.ids.len() {
            self.ids.push(id.clone());
        } else {
            self.ids[slot] = id.clone();
        }
        self.index.map.insert(id, handle);
        Ok(handle)
    }

    /// Removes the row `handle` addresses and its identifier, and returns the identifier, or
    /// returns `None` if `handle` is stale.
    pub fn remove(&mut self, handle: Handle<T>) -> Option<I> {
        if !self.table.remove(handle) {
            return None;
        }
        let id = self.ids[handle.slot()].clone();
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
        self.table
            .contains(handle)
            .then(|| &self.ids[handle.slot()])
    }

    /// The table of rows. Its columns can be changed through
    /// [`columns_mut`](KeyedTable::columns_mut); rows are added and removed only through the
    /// `KeyedTable`, so the index stays consistent.
    #[must_use]
    pub fn table(&self) -> &Table<T, C> {
        &self.table
    }

    /// The columns, for writing.
    #[must_use]
    pub fn columns_mut(&mut self) -> &mut C {
        self.table.columns_mut()
    }

    /// The column of identifiers, indexed by slot. Values in free slots are left over from
    /// removed rows.
    #[must_use]
    pub fn ids(&self) -> &[I] {
        &self.ids
    }

    /// The index from identifiers to handles.
    #[must_use]
    pub fn index(&self) -> &IdIndex<I, T> {
        &self.index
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

    /// Moves the live rows to slots `0..len` in identifier order and drops the free slots. Every
    /// earlier handle becomes stale; rewrite references through the returned [`Remap`]. The
    /// table's own index is rewritten.
    pub fn reorder_by_id(&mut self) -> Remap<T> {
        let order: Vec<usize> = self.index.iter().map(|(_, h)| h.slot()).collect();
        let remap = self.table.apply_order(&order);
        self.ids = order.iter().map(|&slot| self.ids[slot].clone()).collect();
        self.index.remap(&remap);
        remap
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Feature;

    type Features = KeyedTable<Feature, String, Vec<u16>>;

    #[test]
    fn rows_are_found_by_identifier_and_identifiers_by_handle() {
        let mut features = Features::default();
        let well = features.insert("town-well".to_owned(), 3).unwrap();
        let gate = features.insert("east-gate".to_owned(), 7).unwrap();
        assert_eq!(features.handle("town-well"), Some(well));
        assert_eq!(features.id(gate).map(String::as_str), Some("east-gate"));
        assert_eq!(features.table().get(gate), Some(7));
        features.columns_mut()[gate.slot()] = 8;
        assert_eq!(features.table().get(gate), Some(8));
        assert_eq!(features.len(), 2);
        assert!(!features.is_empty());
        assert_eq!(features.ids(), ["town-well", "east-gate"]);
        let ids: Vec<&str> = features.index().iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["east-gate", "town-well"]);
    }

    #[test]
    fn a_duplicate_identifier_is_refused() {
        let mut features = Features::new();
        features.insert("mill".to_owned(), 1).unwrap();
        let error = features.insert("mill".to_owned(), 2).unwrap_err();
        assert_eq!(error, DuplicateId("mill".to_owned()));
        assert!(error.to_string().contains("\"mill\""));
        assert_eq!(features.len(), 1);
    }

    #[test]
    fn removal_by_handle_or_identifier_frees_the_identifier() {
        let mut features = Features::new();
        let mill = features.insert("mill".to_owned(), 1).unwrap();
        let ford = features.insert("ford".to_owned(), 2).unwrap();
        assert_eq!(features.remove(mill).as_deref(), Some("mill"));
        assert_eq!(features.remove(mill), None);
        assert_eq!(features.id(mill), None);
        assert_eq!(features.handle("mill"), None);
        assert_eq!(features.remove_id("ford"), Some(ford));
        assert_eq!(features.remove_id("ford"), None);
        assert!(features.is_empty());
        let mill = features.insert("mill".to_owned(), 3).unwrap();
        assert_eq!(mill.slot(), 0);
        assert_eq!(features.ids()[0], "mill");
    }

    #[test]
    fn reordering_by_identifier_rewrites_the_index() {
        let mut features = Features::new();
        let c = features.insert("c".to_owned(), 3).unwrap();
        features.insert("a".to_owned(), 1).unwrap();
        let gone = features.insert("z".to_owned(), 26).unwrap();
        features.insert("b".to_owned(), 2).unwrap();
        features.remove(gone);
        let remap = features.reorder_by_id();
        assert_eq!(features.ids(), ["a", "b", "c"]);
        assert_eq!(features.table().columns(), &[1, 2, 3]);
        assert_eq!(remap.get(c), features.handle("c"));
        for (slot, id) in ["a", "b", "c"].into_iter().enumerate() {
            assert_eq!(features.handle(id).map(Handle::slot), Some(slot));
        }
    }

    #[test]
    fn an_index_drops_identifiers_whose_handles_were_stale() {
        let mut table = Table::<Feature, Vec<u8>>::new();
        let kept = table.insert(1);
        let removed = table.insert(2);
        let mut index = IdIndex::<u64, Feature>::default();
        assert!(index.is_empty());
        index.insert(10, kept).unwrap();
        index.insert(20, removed).unwrap();
        assert_eq!(index.insert(10, removed), Err(DuplicateId(10)));
        table.remove(removed);
        let remap = table.compact();
        index.remap(&remap);
        assert_eq!(index.len(), 1);
        assert_eq!(index.get(&10), remap.get(kept));
        assert_eq!(index.remove(&10), remap.get(kept));
    }
}
