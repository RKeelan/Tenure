//! Property tests of tables against a simple model.

use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;

use super::*;

struct Row;
struct Referrer;

#[derive(Clone, Debug)]
enum Op {
    Insert(u32),
    /// Removes the handle at this index, modulo the number issued, whether or not it is live.
    Remove(usize),
    Compact,
}

fn ops() -> impl Strategy<Value = Vec<Op>> {
    prop::collection::vec(
        prop_oneof![
            6 => any::<u32>().prop_map(Op::Insert),
            5 => any::<usize>().prop_map(Op::Remove),
            1 => Just(Op::Compact),
        ],
        0..120,
    )
}

/// Applies `ops` to a table and returns every handle issued, in order.
fn run(ops: &[Op]) -> Vec<Handle<Row>> {
    let mut table = Table::<Row, Vec<u32>>::new();
    let mut issued = Vec::new();
    for op in ops {
        match *op {
            Op::Insert(value) => issued.push(table.insert(value)),
            Op::Remove(i) if !issued.is_empty() => {
                table.remove(issued[i % issued.len()]);
            }
            Op::Remove(_) => {}
            Op::Compact => {
                table.compact();
            }
        }
    }
    issued
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Every handle ever issued is live exactly while its row is, reads its own row's value, and
    /// is stale after removal, reuse of its slot and compaction. The live count follows inserts
    /// and removals, and compaction keeps every row's value.
    #[test]
    fn handles_match_a_model_of_the_rows(ops in ops()) {
        let mut table = Table::<Row, Vec<u32>>::new();
        // Every handle issued, with its row's value and whether it is still live.
        let mut model: Vec<(Handle<Row>, u32, bool)> = Vec::new();
        for op in ops {
            match op {
                Op::Insert(value) => model.push((table.insert(value), value, true)),
                Op::Remove(i) if !model.is_empty() => {
                    let count = model.len();
                    let entry = &mut model[i % count];
                    prop_assert_eq!(table.remove(entry.0), entry.2);
                    entry.2 = false;
                }
                Op::Remove(_) => {}
                Op::Compact => {
                    let remap = table.compact();
                    let mut moved = Vec::new();
                    for entry in &mut model {
                        let new = remap.get(entry.0);
                        prop_assert_eq!(new.is_some(), entry.2);
                        if let Some(new) = new {
                            moved.push((new, entry.1, true));
                            entry.2 = false;
                        }
                    }
                    model.extend(moved);
                }
            }
            for &(handle, value, live) in &model {
                prop_assert_eq!(table.contains(handle), live);
                prop_assert_eq!(table.get(handle), live.then_some(value));
            }
            let mut live: Vec<Handle<Row>> =
                model.iter().filter(|e| e.2).map(|e| e.0).collect();
            live.sort();
            prop_assert_eq!(table.len(), live.len());
            prop_assert_eq!(table.iter().collect::<Vec<_>>(), live);
        }
    }

    /// An insert takes the lowest free slot, or the next new one, and the same operations give
    /// the same handles.
    #[test]
    fn slots_are_reused_lowest_first_and_deterministically(ops in ops()) {
        let mut table = Table::<Row, Vec<u32>>::new();
        let mut issued = Vec::new();
        for op in &ops {
            match *op {
                Op::Insert(value) => {
                    let free: BTreeSet<usize> = (0..table.slot_count())
                        .filter(|&slot| !table.slots().is_live(slot))
                        .collect();
                    let expected = free.first().copied().unwrap_or(table.slot_count());
                    let handle = table.insert(value);
                    prop_assert_eq!(handle.slot(), expected);
                    issued.push(handle);
                }
                Op::Remove(i) if !issued.is_empty() => {
                    table.remove(issued[i % issued.len()]);
                }
                Op::Remove(_) => {}
                Op::Compact => {
                    table.compact();
                    prop_assert_eq!(table.slot_count(), table.len());
                }
            }
        }
        prop_assert_eq!(run(&ops), issued);
    }

    /// The index of a keyed table always holds exactly the live rows' identifiers, each mapped to
    /// the handle of the row that has it.
    #[test]
    fn the_index_matches_the_rows(
        ops in prop::collection::vec(
            prop_oneof![
                4 => (0..24u64, any::<u32>()).prop_map(|(id, v)| (0, id, v)),
                2 => (0..24u64).prop_map(|id| (1, id, 0)),
                2 => any::<u64>().prop_map(|i| (2, i, 0)),
                1 => Just((3, 0, 0)),
            ],
            0..120,
        )
    ) {
        let mut table = KeyedTable::<Row, u64, Vec<u32>>::new();
        let mut model: BTreeMap<u64, u32> = BTreeMap::new();
        for (kind, id, value) in ops {
            match kind {
                0 => {
                    let result = table.insert(id, value);
                    prop_assert_eq!(result.is_ok(), !model.contains_key(&id));
                    model.entry(id).or_insert(value);
                }
                1 => {
                    prop_assert_eq!(table.remove_id(&id).is_some(), model.remove(&id).is_some());
                }
                2 => {
                    let live: Vec<Handle<Row>> = table.table().iter().collect();
                    if !live.is_empty() {
                        let handle = live[(id % live.len() as u64) as usize];
                        let removed = table.remove(handle);
                        prop_assert!(removed.is_some());
                        prop_assert!(model.remove(&removed.unwrap()).is_some());
                        prop_assert_eq!(table.remove(handle), None);
                    }
                }
                _ => {
                    table.reorder_by_id();
                    let ids: Vec<u64> = model.keys().copied().collect();
                    prop_assert_eq!(table.ids(), ids.as_slice());
                }
            }
            prop_assert_eq!(table.len(), model.len());
            prop_assert_eq!(table.index().len(), model.len());
            let indexed: Vec<u64> = table.index().iter().map(|(&id, _)| id).collect();
            prop_assert_eq!(indexed, model.keys().copied().collect::<Vec<_>>());
            for (&id, &value) in &model {
                let handle = table.handle(&id);
                prop_assert!(handle.is_some());
                let handle = handle.unwrap();
                prop_assert_eq!(table.id(handle), Some(&id));
                prop_assert_eq!(table.table().get(handle), Some(value));
            }
            for handle in table.table().iter() {
                let id = table.id(handle).copied();
                prop_assert!(id.is_some_and(|id| table.handle(&id) == Some(handle)));
            }
        }
    }

    /// Reordering a table keeps every row's values, and rewriting another table's references
    /// through the mapping keeps every reference pointing at the same row, whichever table is
    /// reordered first.
    #[test]
    fn reordering_preserves_values_and_rewritten_references(
        values in prop::collection::vec(any::<u32>(), 1..80),
        removed in prop::collection::vec(any::<bool>(), 80),
        keys in prop::collection::vec(any::<u16>(), 80),
        references in prop::collection::vec((any::<usize>(), any::<Option<usize>>(), any::<bool>()), 0..80),
        referrers_first in any::<bool>(),
    ) {
        let mut targets = Table::<Row, Vec<u32>>::new();
        let handles: Vec<Handle<Row>> = values.iter().map(|&v| targets.insert(v)).collect();
        for (handle, &remove) in handles.iter().zip(&removed) {
            if remove {
                targets.remove(*handle);
            }
        }
        let live: Vec<Handle<Row>> = targets.iter().collect();
        prop_assume!(!live.is_empty());

        let mut referrers =
            Table::<Referrer, (Vec<Handle<Row>>, Vec<Option<Handle<Row>>>)>::new();
        // Each live referrer with the target values its references should read.
        let mut expected = Vec::new();
        for &(to, maybe, remove) in &references {
            let to = live[to % live.len()];
            let maybe = maybe.map(|i| live[i % live.len()]);
            let referrer = referrers.insert((to, maybe));
            if remove {
                referrers.remove(referrer);
            } else {
                expected.push((
                    referrer,
                    targets.get(to).unwrap(),
                    maybe.map(|h| targets.get(h).unwrap()),
                ));
            }
        }

        let mut referrer_remap = None;
        if referrers_first {
            referrer_remap = Some(referrers.compact());
        }
        let before: Vec<(Handle<Row>, u32)> =
            live.iter().map(|&h| (h, targets.get(h).unwrap())).collect();
        let remap = targets.reorder_by_key(|handle, _| keys[handle.slot()]);
        for (old, value) in before {
            let new = remap.get(old);
            prop_assert!(new.is_some());
            prop_assert_eq!(targets.get(new.unwrap()), Some(value));
            prop_assert!(!targets.contains(old));
        }
        let mut by_key = live.clone();
        by_key.sort_by_key(|h| (keys[h.slot()], h.slot()));
        for (slot, old) in by_key.into_iter().enumerate() {
            prop_assert_eq!(remap.get(old).map(Handle::slot), Some(slot));
        }
        prop_assert_eq!(targets.slot_count(), live.len());

        if !referrers_first {
            referrer_remap = Some(referrers.compact());
        }
        let (rows, (to, maybe)) = referrers.parts_mut();
        prop_assert!(remap.rewrite(rows, to).is_ok());
        prop_assert!(remap.rewrite_optional(rows, maybe).is_ok());

        let referrer_remap = referrer_remap.unwrap();
        prop_assert_eq!(referrers.len(), expected.len());
        for (referrer, to_value, maybe_value) in expected {
            let referrer = referrer_remap.get(referrer).unwrap();
            let (to, maybe) = referrers.get(referrer).unwrap();
            prop_assert_eq!(targets.get(to), Some(to_value));
            prop_assert_eq!(maybe.map(|h| targets.get(h).unwrap()), maybe_value);
        }
    }
}
