//! Tests of versions, copying, reordering and threads.

use std::rc::Rc;

use super::*;
use crate::table::{Handle, ReorderError, StaleReference, Table};

/// A row kind that is neither `Send` nor `Sync`, to show that handles and tables do not need it
/// to be.
struct Parcel(#[allow(dead_code)] Rc<()>);
struct Structure;

type Parcels = KeyedBlockTable<Parcel, u64, (Vec<u32>, Vec<i64>)>;
type Structures =
    BlockTable<Structure, (Vec<u16>, Vec<Handle<Parcel>>, Vec<Option<Handle<Parcel>>>)>;

/// A table of `count` parcels with identifiers `1000 + 7 * i` and values derived from `i`.
fn parcels(count: u64) -> (Parcels, Vec<Handle<Parcel>>) {
    let mut table = Parcels::new();
    let handles = (0..count)
        .map(|i| table.insert(1000 + 7 * i, (i as u32, -(i as i64))).unwrap())
        .collect();
    (table, handles)
}

/// Every live row of `table`: its handle, identifier and values.
fn contents(table: &Parcels) -> Vec<(Handle<Parcel>, u64, (u32, i64))> {
    table
        .iter()
        .map(|h| (h, *table.id(h).unwrap(), table.get(h).unwrap()))
        .collect()
}

#[test]
fn a_reader_holding_an_earlier_version_sees_it_whole_across_an_edit_of_several_blocks() {
    let (mut table, h) = parcels(640);
    assert_eq!(table.block_count(), 10);
    let version = table.clone();
    let before = contents(&version);

    // Edits in blocks 0, 3, 5 and 9: a set, a removal, a write through a block's columns, an
    // insert into the freed slot and a removal by identifier.
    assert!(table.set(h[5], (5, 5)));
    assert_eq!(table.remove(h[200]), Some(1000 + 7 * 200));
    let (columns, local) = table.block_mut(h[330]).unwrap();
    columns.1[local] = 33;
    let reused = table.insert(9, (9, 9)).unwrap();
    assert_eq!(reused.slot(), 200);
    assert_eq!(table.remove_id(&(1000 + 7 * 600)), Some(h[600]));

    assert_eq!(contents(&version), before);
    assert_eq!(version.len(), 640);
    assert_eq!(version.index().len(), 640);
    assert_eq!(version.handle(&(1000 + 7 * 200)), Some(h[200]));
    assert_eq!(version.handle(&9), None);
    assert!(!version.contains(reused));
    assert!(
        version
            .index()
            .iter()
            .all(|(id, h)| version.id(h) == Some(id))
    );

    assert_eq!(table.len(), 639);
    assert_eq!(table.get(h[5]), Some((5, 5)));
    assert_eq!(table.get(h[330]), Some((330, 33)));
    assert_eq!(table.handle(&9), Some(reused));
    assert_eq!(table.handle(&(1000 + 7 * 200)), None);
    assert!(table.index().iter().all(|(id, h)| table.id(h) == Some(id)));
}

#[test]
fn only_touched_blocks_are_copied() {
    let mut table = BlockTable::<Structure, Vec<u32>>::new();
    let h: Vec<_> = (0..640).map(|i| table.insert(i)).collect();
    let version = table.clone();
    assert_eq!(table.shared_blocks_with(&version), 10);

    // Two edits in block 2 and one each in blocks 4 and 7 copy three blocks.
    table.set(h[130], 1);
    table.set(h[131], 2);
    table.remove(h[300]);
    table.block_mut(h[470]).unwrap().0[470 % BLOCK_ROWS] = 3;
    assert_eq!(table.shared_blocks_with(&version), 7);
    assert_eq!(version.shared_blocks_with(&table), 7);

    // A block no other version shares is changed in place.
    let later = table.clone();
    table.set(h[132], 4);
    table.set(h[471], 5);
    assert_eq!(table.shared_blocks_with(&later), 8);
    assert_eq!(table.shared_blocks_with(&version), 7);

    // Reading never copies.
    assert_eq!(table.get(h[0]), Some(0));
    assert_eq!(table.iter().count(), 639);
    assert_eq!(table.shared_blocks_with(&later), 8);
}

#[test]
fn an_edit_of_a_keyed_row_copies_one_block_and_one_index_chunk() {
    let (mut table, _) = parcels(1000);
    table.reorder_by_id();
    assert_eq!(
        table.index().chunk_count(),
        1000_usize.div_ceil(INDEX_CHUNK)
    );
    let version = table.clone();
    let chunks = table.index().chunk_count();
    let blocks = table.block_count();

    // Inserting an identifier inside the fourth chunk's range appends a row to the last block.
    table.insert(1000 + 7 * 200 + 1, (1, 1)).unwrap();
    assert_eq!(table.shared_blocks_with(&version), blocks - 1);
    assert_eq!(
        table.index().shared_chunks_with(version.index()),
        chunks - 1
    );

    // Removing one in the eighth chunk copies that chunk and the row's block.
    let gone = table.remove_id(&(1000 + 7 * 500)).unwrap();
    assert_eq!(gone.slot() / BLOCK_ROWS, 7);
    assert_eq!(table.shared_blocks_with(&version), blocks - 2);
    assert_eq!(
        table.index().shared_chunks_with(version.index()),
        chunks - 2
    );

    // Setting values copies a block and no chunk.
    let h = table.handle(&(1000 + 7 * 10)).unwrap();
    table.set(h, (0, 0));
    assert_eq!(table.shared_blocks_with(&version), blocks - 3);
    assert_eq!(
        table.index().shared_chunks_with(version.index()),
        chunks - 2
    );
    assert_eq!(version.index().len(), 1000);
    assert_eq!(table.index().len(), 1000);
}

#[test]
fn identifiers_survive_reordering_and_references_are_rewritten() {
    // Parcels inserted out of identifier order, across several blocks, with some removed.
    let mut parcels = KeyedBlockTable::<Parcel, String, Vec<u32>>::new();
    let mut handles = Vec::new();
    for i in 0..300_u32 {
        let id = format!("p-{:04}", (i * 37) % 300);
        handles.push((id.clone(), parcels.insert(id, i).unwrap()));
    }
    for (_, h) in handles.iter().step_by(5) {
        parcels.remove(*h);
    }
    let mut structures = Structures::new();
    let mut expected = Vec::new();
    for (i, (id, h)) in handles.iter().enumerate().filter(|(i, _)| i % 5 != 0) {
        let other = (i % 3 == 0).then(|| handles[(i + 1) % 300].1);
        let other = other.filter(|&o| parcels.contains(o));
        let s = structures.insert((i as u16, *h, other));
        expected.push((s, id.clone(), other.map(|o| parcels.id(o).unwrap().clone())));
    }
    let version = parcels.clone();

    let remap = parcels.reorder_by_id();
    structures.rewrite(&remap, |(_, parcel, _)| parcel).unwrap();
    structures
        .rewrite_optional(&remap, |(_, _, other)| other)
        .unwrap();

    // Slots now follow identifier order, and every reference reaches the same identifier.
    let ids: Vec<&String> = parcels.iter().map(|h| parcels.id(h).unwrap()).collect();
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(parcels.slot_count(), parcels.len());
    for (s, id, other) in &expected {
        let (_, parcel, second) = structures.get(*s).unwrap();
        assert_eq!(parcels.id(parcel), Some(id));
        assert_eq!(parcels.handle(id.as_str()), Some(parcel));
        assert_eq!(second.map(|o| parcels.id(o).unwrap()), other.as_ref());
    }
    // Every earlier handle is stale in the reordered table and live in the earlier version.
    for (id, h) in &handles {
        assert!(!parcels.contains(*h));
        if version.contains(*h) {
            assert_eq!(version.id(*h), Some(id));
            assert_eq!(remap.get(*h), parcels.handle(id.as_str()));
        }
    }
    let (block, ids) = parcels.blocks().next().unwrap();
    assert_eq!(ids[0], "p-0001");
    assert_eq!(
        block.columns()[0],
        parcels.get(block.handle(0).unwrap()).unwrap()
    );
}

#[test]
fn a_rewrite_refuses_a_dangling_reference_and_changes_no_value() {
    let (mut parcels, h) = parcels(3);
    let mut structures = Structures::new();
    structures.insert((1, h[0], Some(h[0])));
    let dangling = structures.insert((2, h[1], Some(h[1])));
    parcels.remove(h[1]);
    let remap = parcels.reorder_by_id();
    let error = StaleReference {
        slot: dangling.slot(),
    };
    assert_eq!(structures.rewrite(&remap, |(_, p, _)| p), Err(error));
    assert_eq!(
        structures.rewrite_optional(&remap, |(_, _, p)| p),
        Err(error)
    );
    assert_eq!(structures.get(dangling), Some((2, h[1], Some(h[1]))));

    // A keyed table's own references are rewritten the same way.
    let (mut targets, t) = self::parcels(2);
    let mut links =
        KeyedBlockTable::<Structure, u8, (Vec<Handle<Parcel>>, Vec<Option<Handle<Parcel>>>)>::new();
    let kept = links.insert(1, (t[0], None)).unwrap();
    let dangling = links.insert(2, (t[0], Some(t[1]))).unwrap();
    targets.remove(t[1]);
    let remap = targets.reorder_by_id();
    assert!(links.rewrite(&remap, |(p, _)| p).is_ok());
    assert_eq!(
        links.rewrite_optional(&remap, |(_, p)| p),
        Err(StaleReference {
            slot: dangling.slot()
        })
    );
    assert_eq!(links.get(kept), Some((remap.get(t[0]).unwrap(), None)));
}

#[test]
fn reordering_a_block_table_matches_a_table() {
    let mut blocks = BlockTable::<Structure, (Vec<u32>, Vec<i64>)>::new();
    let mut table = Table::<Structure, (Vec<u32>, Vec<i64>)>::new();
    let values: Vec<(u32, i64)> = (0..150).map(|i| ((i * 53) % 150, i64::from(i))).collect();
    let h: Vec<_> = values.iter().map(|&row| blocks.insert(row)).collect();
    for &row in &values {
        table.insert(row);
    }
    for &gone in &h[10..80] {
        blocks.remove(gone);
        table.remove(gone);
    }
    let a = blocks.reorder_by_key(|_, (key, _)| key);
    let b = table.reorder_by_key(|handle, columns| columns.0[handle.slot()]);
    for &old in &h {
        assert_eq!(a.get(old), b.get(old));
        if let Some(new) = a.get(old) {
            assert_eq!(blocks.get(new), table.get(new));
        }
    }
    assert_eq!(blocks.slot_count(), 80);
    assert_eq!(blocks.block_count(), 2);

    let order: Vec<_> = blocks.iter().collect();
    assert_eq!(
        blocks.reorder(&order[1..]).err(),
        Some(ReorderError::WrongLength {
            expected: 80,
            found: 79
        })
    );
    assert_eq!(
        blocks.reorder(&[&order[..79], &[h[0]]].concat()).err(),
        Some(ReorderError::Stale { position: 79 })
    );
    assert_eq!(
        blocks.reorder(&[&order[..79], &[order[0]]].concat()).err(),
        Some(ReorderError::Duplicate { position: 79 })
    );
    let reversed: Vec<_> = order.iter().rev().copied().collect();
    let remap = blocks.reorder(&reversed).unwrap();
    assert_eq!(remap.get(order[0]).map(Handle::slot), Some(79));
    let first = remap.get(order[79]).unwrap();
    let remap = blocks.compact();
    assert_eq!(remap.get(first).map(Handle::slot), Some(0));
}

#[test]
fn a_row_is_read_in_its_block() {
    let (mut table, handles) = parcels(400);
    for &handle in &[handles[0], handles[330]] {
        let ((first, second), local) = table.block(handle).unwrap();
        assert_eq!(table.get(handle), Some((first[local], second[local])));
    }
    table.remove(handles[330]);
    assert!(table.block(handles[330]).is_none());
}

#[test]
fn an_empty_table_has_no_rows_or_blocks() {
    let mut table = BlockTable::<Structure, Vec<u8>>::default();
    assert!(table.is_empty());
    assert_eq!(table.block_count(), 0);
    assert_eq!(table.blocks().len(), 0);
    let stale = {
        let h = table.insert(1);
        table.remove(h);
        h
    };
    assert!(!table.remove(stale));
    assert!(!table.set(stale, 2));
    assert_eq!(table.get(stale), None);
    assert!(table.block_mut(stale).is_none());
    table.compact();
    assert_eq!(table.slot_count(), 0);
    assert!(!table.contains(stale));

    let mut keyed = KeyedBlockTable::<Structure, u8, Vec<u8>>::default();
    assert!(keyed.is_empty());
    assert_eq!(keyed.reorder_by_id().get(stale), None);
    assert!(ChunkedIndex::<u8, Structure>::default().is_empty());
}

#[test]
fn a_keyed_table_refuses_a_duplicate_and_frees_identifiers_on_removal() {
    let (mut table, h) = parcels(3);
    assert_eq!(
        table.insert(1000, (0, 0)),
        Err(crate::table::DuplicateId(1000))
    );
    assert_eq!(table.len(), 3);
    assert_eq!(table.remove(h[0]), Some(1000));
    assert_eq!(table.remove(h[0]), None);
    assert_eq!(table.id(h[0]), None);
    assert_eq!(table.get(h[0]), None);
    assert!(!table.set(h[0], (1, 1)));
    assert_eq!(table.remove_id(&1000), None);
    let again = table.insert(1000, (2, 2)).unwrap();
    assert_eq!(again.slot(), 0);
    assert_eq!(table.slot_count(), 3);
    assert!(!table.is_empty());
}

#[test]
fn a_block_view_reports_its_slots_and_live_rows() {
    let mut table = BlockTable::<Structure, Vec<u32>>::new();
    let h: Vec<_> = (0..70).map(|i| table.insert(i)).collect();
    table.remove(h[65]);
    let views: Vec<_> = table.blocks().collect();
    let last = views[1];
    assert_eq!((last.first_slot(), last.slot_count()), (64, 6));
    assert_eq!(last.columns()[1], 65);
    assert!(last.is_live(0) && !last.is_live(1) && !last.is_live(BLOCK_ROWS));
    assert_eq!(last.handle(0), Some(h[64]));
    assert_eq!(last.handle(1), None);
    assert_eq!(last.handles().count(), 5);
    assert_eq!(views[0].handles().collect::<Vec<_>>(), h[..64]);
}

#[test]
fn tables_and_their_versions_can_be_sent_to_and_shared_between_threads() {
    fn send_and_sync<V: Send + Sync>() {}
    send_and_sync::<BlockTable<Parcel, (Vec<u32>, Vec<Handle<Parcel>>)>>();
    send_and_sync::<KeyedBlockTable<Parcel, String, Vec<u32>>>();
    send_and_sync::<ChunkedIndex<String, Parcel>>();
}

#[test]
fn a_version_on_another_thread_reads_consistently_while_the_original_is_edited() {
    let (mut table, h) = parcels(2000);
    let version = table.clone();
    let expected = contents(&version);
    std::thread::scope(|scope| {
        let reader = scope.spawn(move || {
            for _ in 0..50 {
                assert_eq!(contents(&version), expected);
                for (id, handle) in version.index().iter() {
                    assert_eq!(version.id(handle), Some(id));
                }
            }
            version.len()
        });
        for round in 0..20_u32 {
            for (i, &handle) in h.iter().enumerate().skip(round as usize).step_by(37) {
                table.set(handle, (round, i as i64));
            }
            let id = 1_000_000 + u64::from(round);
            table.insert(id, (round, 0)).unwrap();
            table.remove(h[100 + round as usize]);
        }
        assert_eq!(reader.join().unwrap(), 2000);
    });
    assert_eq!(table.len(), 2000);
}
