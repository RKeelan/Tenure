//! Tests of whole runs in snapshots.

use serde_json::json;
use tenure_core::ruleset::number::Text;

use super::*;
use crate::command::Command;
use crate::fixtures::town_run;
use crate::snapshot::Problem;

/// A command that adds a street node to the small town of the fixtures.
fn command() -> Command {
    let node = json!({ "edit": "add-street-node", "id": "mill-end", "status": "canon",
                       "record": { "at": [1700, 1100] } });
    serde_json::from_value(json!({ "command": "edit-streets", "edits": [node] })).unwrap()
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
    run.first_day = -200_000;
    run.queue(command()).unwrap();
    run.step(&mut (), &mut ());
    let file = run.save(Vec::new(), "1").unwrap();
    let mut loaded = Run::load(&file[..], file.len() as u64).unwrap();
    assert_eq!(Header::of(&loaded), Header::of(&run));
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
