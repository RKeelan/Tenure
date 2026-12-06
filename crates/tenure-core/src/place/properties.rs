//! Property tests of block tables and the chunked index against the plain tables and a map, with
//! versions taken along the way.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use proptest::prelude::*;

use super::*;
use crate::table::{Handle, KeyedTable, Table};

struct Row;

#[derive(Clone, Debug)]
enum Op {
    Insert(u32),
    /// Acts on the handle at this index, modulo the number issued, whether or not it is live.
    Remove(usize),
    Set(usize, u32),
    Compact,
    /// Keeps a version of the table as it is now.
    Version,
}

fn ops(compacts: u32) -> impl Strategy<Value = Vec<Op>> {
    prop::collection::vec(
        prop_oneof![
            8 => any::<u32>().prop_map(Op::Insert),
            5 => any::<usize>().prop_map(Op::Remove),
            3 => (any::<usize>(), any::<u32>()).prop_map(|(i, v)| Op::Set(i, v)),
            compacts => Just(Op::Compact),
            1 => Just(Op::Version),
        ],
        0..400,
    )
}

/// The live rows of a block table, in slot order.
fn rows(table: &BlockTable<Row, Vec<u32>>) -> Vec<(Handle<Row>, u32)> {
    table.iter().map(|h| (h, table.get(h).unwrap())).collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// A block table issues the same handles as a table and holds the same values, and every
    /// version taken along the way still holds what it held when it was taken.
    #[test]
    fn a_block_table_matches_a_table_and_keeps_its_versions(ops in ops(1)) {
        let mut blocks = BlockTable::<Row, Vec<u32>>::new();
        let mut table = Table::<Row, Vec<u32>>::new();
        let mut issued: Vec<Handle<Row>> = Vec::new();
        let mut versions = Vec::new();
        for op in ops {
            match op {
                Op::Insert(value) => {
                    let handle = blocks.insert(value);
                    prop_assert_eq!(handle, table.insert(value));
                    issued.push(handle);
                }
                Op::Remove(i) if !issued.is_empty() => {
                    let handle = issued[i % issued.len()];
                    prop_assert_eq!(blocks.remove(handle), table.remove(handle));
                }
                Op::Set(i, value) if !issued.is_empty() => {
                    let handle = issued[i % issued.len()];
                    prop_assert_eq!(blocks.set(handle, value), table.set(handle, value));
                }
                Op::Remove(_) | Op::Set(..) => {}
                Op::Compact => {
                    let a = blocks.compact();
                    let b = table.compact();
                    for &old in &issued {
                        prop_assert_eq!(a.get(old), b.get(old));
                    }
                }
                Op::Version => versions.push((blocks.clone(), rows(&blocks))),
            }
            prop_assert_eq!(blocks.len(), table.len());
            prop_assert_eq!(blocks.slot_count(), table.slot_count());
        }
        prop_assert_eq!(blocks.iter().collect::<Vec<_>>(), table.iter().collect::<Vec<_>>());
        for &handle in &issued {
            prop_assert_eq!(blocks.get(handle), table.get(handle));
        }
        for (version, seen) in &versions {
            prop_assert_eq!(&rows(version), seen);
        }
    }

    /// A keyed block table keeps the same identifiers, handles and index as a keyed table, through
    /// removals by handle and by identifier and reorders by identifier, and its versions keep
    /// their index consistent with their rows.
    #[test]
    fn a_keyed_block_table_matches_a_keyed_table(
        ops in prop::collection::vec((0..4_u8, 0..300_u16, any::<u32>()), 0..400),
    ) {
        let mut blocks = KeyedBlockTable::<Row, u16, Vec<u32>>::new();
        let mut table = KeyedTable::<Row, u16, Vec<u32>>::new();
        let mut versions = Vec::new();
        for (kind, id, value) in ops {
            match kind {
                0 | 1 => prop_assert_eq!(blocks.insert(id, value), table.insert(id, value)),
                2 => prop_assert_eq!(blocks.remove_id(&id), table.remove_id(&id)),
                _ if value % 16 == 0 => {
                    let a = blocks.reorder_by_id();
                    let b = table.reorder_by_id();
                    let old = Handle::new(u32::from(id), std::num::NonZeroU32::MIN);
                    prop_assert_eq!(a.get(old), b.get(old));
                }
                _ if value % 4 == 0 => versions.push(blocks.clone()),
                _ => {
                    let handle = table.handle(&id).unwrap_or(Handle::new(0, std::num::NonZeroU32::MIN));
                    prop_assert_eq!(blocks.remove(handle), table.remove(handle));
                }
            }
            prop_assert_eq!(blocks.len(), table.len());
        }
        let a: Vec<_> = blocks.index().iter().map(|(&id, h)| (id, h)).collect();
        let b: Vec<_> = table.index().iter().map(|(&id, h)| (id, h)).collect();
        prop_assert_eq!(a, b);
        for handle in table.table().iter() {
            prop_assert_eq!(blocks.id(handle), table.id(handle));
            prop_assert_eq!(blocks.get(handle), table.table().get(handle));
        }
        for version in &versions {
            prop_assert_eq!(version.index().len(), version.len());
            for (id, handle) in version.index().iter() {
                prop_assert_eq!(version.id(handle), Some(id));
            }
            for (block, ids) in version.blocks() {
                for handle in block.handles() {
                    prop_assert_eq!(version.handle(&ids[handle.slot() - block.first_slot()]), Some(handle));
                }
            }
        }
    }

    /// The chunked index holds what a map holds through inserts and removals that split and
    /// merge chunks, every chunk stays within its bounds, and its versions are unchanged by later
    /// edits.
    #[test]
    fn a_chunked_index_matches_a_map_and_keeps_its_versions(
        ops in prop::collection::vec((0..8_u8, 0..1500_u16), 0..1500),
    ) {
        let mut index = ChunkedIndex::<u16, Row>::new();
        let mut map = BTreeMap::new();
        let mut versions = Vec::new();
        for (kind, id) in ops {
            let handle = Handle::new(u32::from(id), std::num::NonZeroU32::MIN);
            match kind {
                0..=3 => {
                    let expected = match map.entry(id) {
                        Entry::Occupied(_) => Err(crate::table::DuplicateId(id)),
                        Entry::Vacant(entry) => {
                            entry.insert(handle);
                            Ok(())
                        }
                    };
                    prop_assert_eq!(index.insert(id, handle), expected);
                }
                4..=6 => prop_assert_eq!(index.remove(&id), map.remove(&id)),
                _ => versions.push((index.clone(), map.clone())),
            }
            prop_assert_eq!(index.len(), map.len());
            prop_assert_eq!(index.get(&id), map.get(&id).copied());
        }
        prop_assert!(index.iter().map(|(&id, h)| (id, h)).eq(map.iter().map(|(&id, &h)| (id, h))));
        let bound = 2 * INDEX_CHUNK * index.chunk_count();
        prop_assert!(index.len() <= bound);
        for (version, seen) in &versions {
            prop_assert!(version.iter().map(|(&id, h)| (id, h)).eq(seen.iter().map(|(&id, &h)| (id, h))));
            prop_assert!(version.shared_chunks_with(&index) <= version.chunk_count());
        }
    }
}
