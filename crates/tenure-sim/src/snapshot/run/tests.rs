//! Tests of whole runs in snapshots.

use std::fmt::Write as _;

use serde_json::json;
use tenure_core::ruleset::number::Text;
use tenure_core::ruleset::working_time::Latitude;

use super::*;
use crate::command::Command;
use crate::fixtures::{full_run, town_run};
use crate::snapshot::tests::{file, start};
use crate::snapshot::{FORMAT, Problem};

/// A command that adds a street node to the small town of the fixtures.
fn command() -> Command {
    let node = json!({ "edit": "add-street-node", "id": "mill-end", "status": "canon",
                       "record": { "at": [1700, 1100] } });
    serde_json::from_value(json!({ "command": "edit-streets", "edits": [node] })).unwrap()
}

/// Where the parts of each section in `sections` end: its name and version, the length of each
/// block, the block, and the hash. The last length is the 0 that ends the body.
fn edges(sections: &[u8]) -> Vec<Vec<usize>> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < sections.len() {
        at += 1 + usize::from(sections[at]) + 4;
        let mut edges = vec![at];
        loop {
            let length = sections[at..at + 4].try_into().unwrap();
            at += 4;
            edges.push(at);
            let length = usize::try_from(u32::from_le_bytes(length)).unwrap();
            if length == 0 {
                break;
            }
            at += length;
            edges.push(at);
        }
        at += blake3::OUT_LEN;
        edges.push(at);
        found.push(edges);
    }
    found
}

/// The number of the format, and the name and the version of each section of a snapshot. After
/// those of a table are its columns, each with the number of bytes in a value.
fn format_of(file: &[u8]) -> String {
    let name = |at: usize| {
        let end = at + 1 + usize::from(file[at]);
        (str::from_utf8(&file[at + 1..end]).unwrap(), end)
    };
    let number = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap());
    let mut format = format!("format {FORMAT}\n");
    let first = start(FORMAT, b"1").len();
    let mut from = first;
    for edges in edges(&file[first..]) {
        let (section, at) = name(from);
        write!(format, "{section} {}", number(at)).unwrap();
        if !["header", "ruleset", "place", "end"].contains(&section) {
            assert_eq!(edges.len(), 5, "{section} has more than one block");
            let body = first + edges[1];
            let rows = usize::try_from(number(body)).unwrap();
            let columns = u16::from_le_bytes([file[body + 4], file[body + 5]]);
            let mut at = body + 6;
            for column in 0..columns {
                let (name, end) = name(at);
                let width = file[end];
                let before = if column == 0 { ':' } else { ',' };
                write!(format, "{before} {name} {width}").unwrap();
                at = end + 1 + rows * usize::from(width);
            }
            assert_eq!(at, first + edges[2], "{section} is not read to its end");
        }
        format.push('\n');
        from = first + edges[edges.len() - 1];
    }
    format
}

/// Loads a run from a file of its tables alone, with the header, ruleset and place of `run`.
fn load_tables(file: &[u8], run: &Run) -> Result<Run, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let loaded = Run::load_tables(&mut reader, run.snapshot_start())?;
    reader.end()?;
    Ok(loaded)
}

#[test]
fn a_run_is_not_of_a_kind_of_settlement_that_its_ruleset_lacks() {
    let mut run = town_run();
    let kinds = run.ruleset().mechanisms.settlements.settlement_kinds.len();
    let last = u32::try_from(kinds).unwrap() - 1;
    run.settlement_kind = Some(last);
    let load = |run: &Run| {
        let file = run.save(Vec::new(), "1").unwrap();
        Run::load(&file[..], file.len() as u64)
    };
    assert_eq!(load(&run).unwrap().settlement_kind, Some(last));
    run.settlement_kind = Some(last + 1);
    let error = load(&run).err().unwrap().to_string();
    let expected = format!("section `header`: there is no kind of settlement {kinds}");
    assert!(error.starts_with(&expected), "{error}");
}

/// What can be given to another thread.
fn sent<T: Send + 'static>(value: T) -> T {
    value
}

#[test]
fn the_first_stream_is_of_the_run_as_it_was_and_joins_the_second() {
    let mut run = town_run();
    run.step(&mut (), &mut ());
    let whole = run.save(Vec::new(), "1").unwrap();

    let start = sent(run.snapshot_start());
    let (tables, tables_hashes) = run.save_tables(Vec::new()).unwrap();
    run.queue(command()).unwrap();
    let mut outcomes = Vec::new();
    run.step(&mut (), &mut outcomes);
    assert_eq!(outcomes[0].refusal, None);
    let (mut file, hashes) = start.write(Vec::new(), "1").unwrap();
    file.extend(tables);
    write_end(&mut file, &hashes, &tables_hashes).unwrap();
    assert!(file == whole);
    assert!(run.save(Vec::new(), "1").unwrap() != whole);
}

#[test]
fn a_run_comes_back_with_what_the_digest_does_not_cover() {
    let mut run = town_run();
    run.outside_routes = full_run().outside_routes;
    run.first_day = -200_000;
    run.settlement_kind = Some(3);
    run.latitude = Latitude::from_tenths(407);
    run.queue(command()).unwrap();
    run.step(&mut (), &mut ());
    let file = run.save(Vec::new(), "1").unwrap();
    let mut loaded = Run::load(&file[..], file.len() as u64).unwrap();
    assert_eq!(Header::of(&loaded), Header::of(&run));
    assert_eq!(loaded.outside_routes, run.outside_routes);
    assert_eq!(loaded.outside_routes.iter().len(), 2);
    assert_eq!(loaded.ruleset(), run.ruleset());
    let nodes = &loaded.place().physical.streets.nodes;
    assert!(nodes.handle("mill-end").is_some());
    // Tickets count from the start again.
    let ticket = loaded.queue(command()).unwrap();
    assert_eq!(ticket, town_run().queue(command()).unwrap());
}

#[test]
fn a_file_is_refused_if_it_is_too_long_or_its_end_does_not_match() {
    let mut file = town_run().save(Vec::new(), "1").unwrap();
    let length = file.len() as u64;
    let refused = |file: &[u8], limit| Run::load(file, limit).err().unwrap();
    assert!(matches!(
        refused(&file, length - 1).problem,
        Problem::TooLong
    ));
    *file.last_mut().unwrap() ^= 1;
    let error = refused(&file, length);
    assert_eq!(error.section, Some("end"));
    assert!(matches!(error.problem, Problem::Hash));
}

/// If this fails, a change has altered what a snapshot has. `docs/specs/snapshots.md` says which
/// number goes up for it, and `format.txt` changes with it.
#[test]
fn a_snapshot_has_the_sections_and_columns_that_are_checked_in() {
    let file = full_run().save(Vec::new(), "1").unwrap();
    assert_eq!(format_of(&file), include_str!("../format.txt"));
}

#[test]
fn a_file_that_ends_early_is_refused() {
    let whole = full_run().save(Vec::new(), "1").unwrap();
    let length = whole.len() as u64;
    assert!(Run::load(&whole[..], length).is_ok());
    let first = start(FORMAT, b"1").len();
    let edges = edges(&whole[first..]).concat();
    let (last, edges) = edges.split_last().unwrap();
    assert_eq!(first + last, whole.len());
    for edge in edges {
        let end = first + edge;
        assert!(Run::load(&whole[..end], length).is_err(), "ends at {end}");
    }
}

/// Changes each byte of the tables but those of the hashes, which are made to match the changed
/// tables, so that the checks of what the tables say are all that is left to refuse them.
#[test]
fn changed_tables_give_an_error_or_a_run_that_is_saved_as_them() {
    let run = full_run();
    let (tables, _) = run.save_tables(Vec::new()).unwrap();
    let edges = edges(&tables);
    let mut parts = vec![start(FORMAT, b"1")];
    let mut from = 0;
    for edges in edges {
        let (body, end) = (edges[1], edges[edges.len() - 1]);
        let rows = &tables[body..body + 4];
        assert_ne!(rows, [0; 4], "table {} is empty", parts.len());
        parts.push(tables[from..end].to_vec());
        from = end;
    }
    assert!(load_tables(&file(&parts), &run).is_ok());

    let mut loaded = 0;
    for part in 1..parts.len() {
        let right = parts[part].clone();
        let hashed = right.len() - blake3::OUT_LEN;
        for at in 0..hashed {
            for change in [1, 0x80, 0xff] {
                let changed = &mut parts[part];
                changed[at] ^= change;
                let hash = blake3::hash(&changed[..hashed]);
                changed[hashed..].copy_from_slice(hash.as_bytes());
                if let Ok(run) = load_tables(&file(&parts), &run) {
                    let (saved, _) = run.save_tables(Vec::new()).unwrap();
                    let place = format!("byte {at} of section {part} changed by {change}");
                    assert!(saved == parts[1..].concat(), "{place}");
                    loaded += 1;
                }
                parts[part].clone_from(&right);
            }
        }
    }
    assert!(loaded > 0);
}

#[test]
fn a_ruleset_that_would_not_load_is_not_saved() {
    let mut run = town_run();
    let most = usize::try_from(RULESET_LIMIT).unwrap();
    let ruleset = Arc::make_mut(&mut run.ruleset);
    ruleset.manifest.name = Text::new(&"a".repeat(most)).unwrap();
    let error = run.save(Vec::new(), "1").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}

#[test]
#[should_panic(expected = "queued commands must be applied")]
fn the_first_stream_is_not_taken_with_commands_queued() {
    let mut run = town_run();
    run.queue(command()).unwrap();
    let _ = run.snapshot_start();
}

#[test]
#[should_panic(expected = "queued commands must be applied")]
fn the_tables_are_not_saved_with_commands_queued() {
    let mut run = town_run();
    run.queue(command()).unwrap();
    let _ = run.save_tables(Vec::new());
}
