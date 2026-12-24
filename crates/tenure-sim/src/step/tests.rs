//! Tests of the step, with systems that exist only here.

use std::collections::BTreeMap;

use tenure_core::layers::actors::Sex;
use tenure_core::random::{Purpose, Seed, random};

use super::*;
use crate::events::{EventKind, EventNumber};
use crate::population::{Person, PersonId, PersonRow, Relation, Standing};

const DEATH: EventKind<Person> = EventKind::new(EventNumber::TestDeath);

/// What an observer is told: each system as it begins, and again as it ends with its rows.
#[derive(Default)]
struct Log(Vec<(System, Option<u64>)>);

impl Observer for Log {
    fn begin(&mut self, system: System) {
        self.0.push((system, None));
    }

    fn end(&mut self, system: System, rows: u64) {
        self.0.push((system, Some(rows)));
    }
}

/// Adds a household of one person.
fn add_person(run: &mut Run, born: i32) -> PersonId {
    let household = run.population.add_household(Standing::Ordinary {
        class: 0,
        grade: None,
    });
    let person = PersonRow {
        born,
        sex: Sex::Female,
        relation: Relation::Head,
        statuses: [0; 6],
    };
    run.population.add_person(household, person).unwrap()
}

/// A birth a day, to a household of its own.
fn births(run: &mut Run, day: u32, rows: &mut Rows) {
    add_person(run, day.try_into().unwrap());
    rows.add(1);
}

fn weekly(run: &mut Run, day: u32, rows: &mut Rows) {
    assert_eq!(run.households_due(Span::Week, day, rows).len(), 2);
}

/// Each person whose death is due is followed in their household by an heir, who is given the next
/// identifier and a day of death that depends on it. The order in which deaths are taken therefore
/// changes who is given which identifier.
fn deaths(run: &mut Run, day: u32, rows: &mut Rows) {
    for person in run.events.take(DEATH, rows) {
        let Some(address) = run.population.address(person) else {
            continue;
        };
        let row = run.population.remove_person(person).unwrap();
        let heir = run.population.add_person(address.household, row).unwrap();
        let days = u32::try_from(heir.get() % 5).unwrap();
        run.events.file(day + 1 + days, DEATH, heir);
    }
}

#[test]
fn systems_run_in_order_and_are_observed_with_their_rows() {
    let mut run = Run::default();
    let people: Vec<PersonId> = (0..14).map(|born| add_person(&mut run, -born)).collect();
    run.events.file(0, DEATH, people[4]);
    run.events.file(0, DEATH, people[9]);
    // The event of a person who is gone is taken and does nothing.
    run.population.remove_person(people[9]).unwrap();
    let mut log = Log::default();
    let passes: [(System, Pass); 3] = [
        (System::Calendar, births),
        (System::Weekly, weekly),
        (System::Health, deaths),
    ];
    run.step_through(&passes, &mut log);
    assert_eq!(
        log.0,
        [
            (System::Calendar, None),
            (System::Calendar, Some(1)),
            (System::Weekly, None),
            (System::Weekly, Some(15)),
            (System::Health, None),
            (System::Health, Some(2)),
        ]
    );
    assert_eq!(run.population.address(people[4]), None);
    assert_eq!(run.population.person_count(), 14);
}

#[test]
fn the_first_step_runs_day_0() {
    let mut run = Run::default();
    assert_eq!(run.events.next_day(), 0);
    for _ in 0..3 {
        run.step_through(&[(System::Monthly, births)], &mut ());
    }
    assert_eq!(run.events.next_day(), 3);
    let born: Vec<i32> = run
        .population
        .households()
        .table()
        .iter()
        .flat_map(|household| run.population.members(household))
        .map(|(_, person)| person.born)
        .collect();
    assert_eq!(born, [0, 1, 2]);
}

#[test]
fn the_order_in_which_events_are_filed_changes_nothing() {
    let start = |shuffled: bool| {
        let mut run = Run::default();
        let people: Vec<PersonId> = (0..60).map(|born| add_person(&mut run, -born)).collect();
        // Everyone has two deaths filed, and the later one finds them gone.
        let mut events: Vec<(u32, PersonId)> = (0..)
            .zip(&people)
            .flat_map(|(count, &person)| [(count % 7, person), (7 + count % 11, person)])
            .collect();
        if shuffled {
            events.sort_by_key(|&(day, person)| random(Seed(1), person.get(), day, Purpose(0), 0));
        }
        for (day, person) in events {
            run.events.file(day, DEATH, person);
        }
        run
    };
    let (mut run, mut shuffled) = (start(false), start(true));
    for day in 0..40 {
        assert_eq!(
            run.digest(&Dwellings::default()),
            shuffled.digest(&Dwellings::default()),
            "before day {day}"
        );
        run.step_through(&[(System::Health, deaths)], &mut ());
        shuffled.step_through(&[(System::Health, deaths)], &mut ());
    }
    assert_eq!(
        run.digest(&Dwellings::default()),
        shuffled.digest(&Dwellings::default())
    );
}

#[test]
fn the_digest_covers_the_day_and_the_events_to_come() {
    let start = |death: u32| {
        let mut run = Run::default();
        let person = add_person(&mut run, 0);
        run.events.file(death, DEATH, person);
        run
    };
    let differing = |a: &Run, b: &Run| -> Vec<&'static str> {
        let columns = |run: &Run| {
            run.digest(&Dwellings::default())
                .columns()
                .collect::<BTreeMap<_, _>>()
        };
        let (a, b) = (columns(a), columns(b));
        let mut names: Vec<_> = a.keys().chain(b.keys()).copied().collect();
        names.sort_unstable();
        names.dedup();
        names.retain(|name| a.get(name) != b.get(name));
        names
    };
    let run = start(5);
    assert_eq!(differing(&run, &start(5)), Vec::<&str>::new());
    assert_eq!(differing(&run, &start(6)), ["events.day"]);
    let mut stepped = start(5);
    stepped.step(&mut ());
    assert_eq!(differing(&run, &stepped), ["run.day"]);
    assert_eq!(Run::default().digest(&Dwellings::default()).total(), 0);
}

#[test]
fn a_household_does_the_work_of_a_span_once_in_any_span_and_evenly() {
    let mut run = Run::default();
    let first: Vec<_> = (0..100)
        .map(|born| {
            let person = add_person(&mut run, -born);
            (person, run.population.address(person).unwrap().household)
        })
        .collect();
    for born in 0..900 {
        add_person(&mut run, -born);
    }
    // Free the first slots and use some of them again, so that slots are out of order.
    for (person, household) in first {
        run.population.remove_person(person).unwrap();
        run.population.remove_household(household).unwrap();
    }
    for born in 0..10 {
        add_person(&mut run, -born);
    }
    let count = run.population.households().len();
    assert_eq!(count, 910);
    for span in [Span::Week, Span::Month] {
        let days = span.days() as usize;
        let mut last_done = BTreeMap::new();
        for day in 0..3 * span.days() {
            let mut rows = Rows::default();
            let due = run.households_due(span, day, &mut rows);
            assert_eq!(rows.0, 910);
            assert!(due.is_sorted_by(|a, b| a.0 < b.0));
            assert!((count / days..=count.div_ceil(days)).contains(&due.len()));
            for (id, household) in due {
                assert_eq!(run.population.households().id(household), Some(&id));
                assert!(Span::Week.is_due(id, day));
                match last_done.insert(id, day) {
                    Some(last) => assert_eq!(day - last, span.days()),
                    None => assert!(day < span.days()),
                }
            }
        }
        assert_eq!(last_done.len(), count);
    }
}

#[test]
#[should_panic(expected = "events of kind 1")]
fn an_event_that_no_system_takes_is_a_fault() {
    let mut run = Run::default();
    let person = add_person(&mut run, 0);
    run.events.file(0, DEATH, person);
    run.step(&mut ());
}

#[test]
#[should_panic(expected = "in the order of `System`")]
fn systems_out_of_order_are_a_fault() {
    let passes: [(System, Pass); 2] = [(System::Health, deaths), (System::Weekly, weekly)];
    Run::default().step_through(&passes, &mut ());
}
