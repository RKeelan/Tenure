//! Tests of the events in snapshots.

use tenure_core::layers::actors::Sex;

use super::*;
use crate::digest::Digest;
use crate::events::{EventKind, EventNumber};
use crate::fixtures::town_run;
use crate::population::{Household, Person, PersonRow, Relation, Standing};
use crate::snapshot::tests::file_of;

const DEATH: EventKind<Person> = EventKind::new(EventNumber::TestDeath);
const DIVISION: EventKind<Household> = EventKind::new(EventNumber::TestDivision);
const HIGHEST: EventKind<Person> = EventKind::new(EventNumber::TestHighest);

/// The numbers of the first identifiers of each kind, less one.
const HOUSEHOLD: u64 = 1 << 48;
const PERSON: u64 = 2 << 48;

/// The first day that has not begun.
const NEXT_DAY: u32 = 5;

/// An event as the specification has it.
fn event(kind: u64, subject: u64) -> u64 {
    (kind << 53) | subject
}

/// What [`some_events`] is saved as: the day and the event.
fn rows() -> Vec<(u32, u64)> {
    vec![
        (5, event(1, PERSON + 1)),
        (5, event(1, PERSON + 2)),
        (5, event(2, HOUSEHOLD + 1)),
        (9, event(1, PERSON + 1)),
        (2_147_483_647, event(2047, PERSON + 2)),
    ]
}

fn write(rows: &[(u32, u64)], writer: &mut Writer<Vec<u8>>) {
    let mut section = writer.section("events", 1).unwrap();
    section.table(row_count(rows.len()), 2).unwrap();
    let days = rows.iter().map(|row| row.0);
    section.column("day", days).unwrap();
    let events = rows.iter().map(|row| row.1);
    section.column("event", events).unwrap();
    section.finish().unwrap();
}

/// Events of two people and a household, filed in another order than that of the table, and one of
/// them twice. With them is how many identifiers have been given.
fn some_events() -> (EventQueue, Identifiers) {
    let mut run = town_run();
    let household = run.population.add_household(Standing::Ordinary {
        class: 0,
        grade: None,
    });
    let [first, second] = [Relation::Head, Relation::Spouse].map(|relation| {
        let person = PersonRow {
            born: 0,
            sex: Sex::Female,
            relation,
            statuses: [0; 6],
            occupation: None,
            kept_by: None,
        };
        run.population.add_person(household, person).unwrap()
    });
    let household = *run.population.households().id(household).unwrap();
    let mut events = EventQueue {
        next_day: NEXT_DAY,
        ..EventQueue::default()
    };
    events.file(2_147_483_647, HIGHEST, second);
    events.file(9, DEATH, first);
    events.file(5, DIVISION, household);
    events.file(5, DEATH, second);
    events.file(5, DEATH, first);
    events.file(5, DEATH, second);
    (events, Identifiers::of(&run))
}

fn load(file: &[u8], identifiers: &Identifiers) -> Result<EventQueue, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let events = EventQueue::load(&mut reader, identifiers, NEXT_DAY)?;
    reader.end()?;
    Ok(events)
}

#[test]
fn events_have_the_rows_that_are_specified_and_come_back() {
    let (events, identifiers) = some_events();
    let digest = |events: &EventQueue| {
        let mut digest = Digest::default();
        events.add_to_digest(&mut digest);
        digest
    };
    let file = file_of(|writer| events.save(writer).unwrap());
    assert_eq!(file, file_of(|writer| write(&rows(), writer)));
    let loaded = load(&file, &identifiers).unwrap();
    assert_eq!(digest(&loaded), digest(&events));
    assert_eq!(file_of(|writer| loaded.save(writer).unwrap()), file);
}

/// One change to the rows.
type Change = fn(&mut Vec<(u32, u64)>);

/// Reads the table with one change each, and checks where the error is and what it says.
#[test]
fn an_event_that_breaks_a_rule_is_refused() {
    let cases: [(Change, &str); 9] = [
        (
            |rows| rows[1] = rows[0],
            "column `day`, row 1: the row is not after the row before",
        ),
        (
            |rows| rows.swap(2, 3),
            "column `day`, row 3: the row is not after the row before",
        ),
        (|rows| rows[0].0 = 4, "column `day`, row 0: day 4 has begun"),
        (
            |rows| rows[4].0 = 2_147_483_648,
            "column `day`, row 4: a run has no day 2147483648",
        ),
        (
            |rows| rows[0].1 = event(0, PERSON + 1),
            "column `event`, row 0: there is no kind of event 0",
        ),
        (
            |rows| rows[3].1 = event(3, PERSON + 1),
            "column `event`, row 3: there is no kind of event 3",
        ),
        (
            |rows| rows[3].1 = event(1, HOUSEHOLD + 1),
            "column `event`, row 3: 0x1000000000001 is not a given Person identifier",
        ),
        (
            |rows| rows[3].1 = event(1, PERSON),
            "column `event`, row 3: 0x2000000000000 is not a given Person identifier",
        ),
        (
            |rows| rows[3].1 = event(1, PERSON + 3),
            "column `event`, row 3: 0x2000000000003 is not a given Person identifier",
        ),
    ];
    let (_, identifiers) = some_events();
    for (change, message) in cases {
        let mut rows = rows();
        change(&mut rows);
        let error = load(&file_of(|writer| write(&rows, writer)), &identifiers);
        let error = error.err().expect(message).to_string();
        let expected = format!("section `events`, {message} (written by version 1 of the game)");
        assert_eq!(error, expected);
    }
}

#[test]
#[should_panic(expected = "events of kind 1")]
fn events_are_not_saved_while_the_day_has_some_left() {
    let (mut events, _) = some_events();
    events.begin_day();
    let _ = file_of(|writer| events.save(writer).unwrap());
}

#[test]
#[should_panic(expected = "is listed with the rows")]
fn a_kind_of_event_happens_only_to_the_rows_that_it_is_listed_with() {
    let _ = EventKind::<Household>::new(EventNumber::TestDeath);
}
