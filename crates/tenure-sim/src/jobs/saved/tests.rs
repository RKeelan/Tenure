//! Tests of jobs in snapshots.

use tenure_core::layers::actors::Sex;
use tenure_core::layers::establishments::Premises;

use super::*;
use crate::digest::Digest;
use crate::establishments::EstablishmentRow;
use crate::fixtures::town_run;
use crate::population::{PersonRow, Relation, Standing};
use crate::snapshot::features_in_order;
use crate::snapshot::tests::file_of;
use crate::step::Run;

/// The numbers of the first identifiers of people and establishments, less one.
const PERSON: u64 = 2 << 48;
const ESTABLISHMENT: u64 = 9 << 48;

/// The establishments of [`some_jobs`]. The one post of a bakery has 3 positions, and that of a
/// bathhouse and that of a brewhouse as many as the output needs, but no more than 4 in a
/// bathhouse. The posts of a drapery have 1 and 6.
const BAKERY: u64 = ESTABLISHMENT + 1;
const BATHHOUSE: u64 = ESTABLISHMENT + 2;
const BREWHOUSE: u64 = ESTABLISHMENT + 3;
const DRAPERY: u64 = ESTABLISHMENT + 4;

/// The next day of the run whose jobs they are.
const NEXT_DAY: u32 = 12;

/// A row of the table, right or wrong, as the specification has it: person, establishment, post, term,
/// minutes and called.
type Row = (u64, u64, u16, u16, u16, u32);

/// What [`some_jobs`] is saved as.
fn rows() -> Vec<Row> {
    vec![
        (PERSON + 1, BAKERY, 1, 0, 0, 0),
        (PERSON + 2, DRAPERY, 2, 11, 600, NEXT_DAY),
        (PERSON + 3, BATHHOUSE, 1, 6, 0, 1),
        (PERSON + 5, BAKERY, 1, 0, 1440, 0),
    ]
}

fn write(rows: &[Row], writer: &mut Writer<Vec<u8>>) {
    let mut section = writer.section("jobs", 3).unwrap();
    section.table(row_count(rows.len()), 6).unwrap();
    let people = rows.iter().map(|row| row.0);
    section.column("jobs.person", people).unwrap();
    let establishments = rows.iter().map(|row| row.1);
    section
        .column("jobs.establishment", establishments)
        .unwrap();
    let posts = rows.iter().map(|row| row.2);
    section.column("jobs.post", posts).unwrap();
    let terms = rows.iter().map(|row| row.3);
    section.column("jobs.term", terms).unwrap();
    let minutes = rows.iter().map(|row| row.4);
    section.column("jobs.minutes", minutes).unwrap();
    let called = rows.iter().map(|row| row.5);
    section.column("jobs.called", called).unwrap();
    section.finish().unwrap();
}

/// The small town of the fixtures with a household of eight, of whom the last has died, and four
/// establishments at which some of them have jobs.
fn some_jobs() -> Run {
    let mut run = town_run();
    let household = run.population.add_household(Standing::Ordinary {
        class: 0,
        grade: None,
    });
    let people = [(); 8].map(|()| {
        let relation = match run.population.person_count() {
            0 => Relation::Head,
            _ => Relation::Dependant,
        };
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
    run.population.remove_person(people[7]).unwrap();
    let ground = features_in_order(&run.place.physical.cadastre.parcels)[0];
    let [bakery, bathhouse, _, drapery] = [0, 1, 2, 5].map(|kind| {
        run.establishments.add(EstablishmentRow {
            feature: None,
            kind,
            premises: Premises::Parcel(ground),
            operator: None,
        })
    });
    let jobs = [
        (drapery, 1, 1, Position::new(10), 600, NEXT_DAY),
        (bakery, 4, 0, None, 1440, 0),
        (bathhouse, 2, 0, Position::new(5), 0, 1),
        (bakery, 0, 0, None, 0, 0),
    ];
    for (establishment, person, post, term, minutes, called) in jobs {
        let person = people[person];
        let household = run.population.household_of(person).unwrap();
        run.jobs.add(
            establishment,
            JobRow {
                person,
                post,
                term,
                minutes,
                called,
                household,
            },
        );
    }
    run
}

/// Loads jobs from a file of their table, into what `run` has besides them.
fn load(file: &[u8], run: &Run) -> Result<Jobs, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let jobs = Jobs::load(
        &mut reader,
        &run.ruleset,
        &run.population,
        &run.establishments,
        NEXT_DAY,
    )?;
    reader.end()?;
    Ok(jobs)
}

#[test]
fn jobs_have_the_rows_that_are_specified_and_come_back() {
    let run = some_jobs();
    let (population, establishments) = (&run.population, &run.establishments);
    let save =
        |jobs: &Jobs| file_of(|writer| jobs.save(population, establishments, writer).unwrap());
    let digest = |jobs: &Jobs| {
        let mut digest = Digest::default();
        jobs.add_to_digest(establishments, &mut digest);
        digest
    };
    let file = save(&run.jobs);
    assert_eq!(file, file_of(|writer| write(&rows(), writer)));

    let loaded = load(&file, &run).unwrap();
    assert_eq!(digest(&loaded), digest(&run.jobs));
    assert_eq!(save(&loaded), file);
    // Each person's workplace is right again.
    assert_eq!(loaded.len(), 4);
    assert_eq!(loaded.workplaces, run.jobs.workplaces);
}

/// One change to the rows.
type Change = fn(&mut Vec<Row>);

/// Reads the table with one change each, and checks where the error is and what it says.
#[test]
fn a_job_that_breaks_a_rule_is_refused() {
    let cases: [(Change, &str); 13] = [
        (
            |rows| rows.swap(1, 2),
            "column `jobs.person`, row 2: the identifier is not after that of the row before",
        ),
        (
            |rows| rows[1].0 = PERSON + 1,
            "column `jobs.person`, row 1: the identifier is not after that of the row before",
        ),
        (
            |rows| rows[3].0 = PERSON + 9,
            "column `jobs.person`, row 3: 0x2000000000009 is not a given Person identifier",
        ),
        (
            |rows| rows[3].0 = PERSON + 8,
            "column `jobs.person`, row 3: there is no row with the identifier",
        ),
        (
            |rows| rows[0].1 = 0,
            "column `jobs.establishment`, row 0: the value is missing",
        ),
        (
            |rows| rows[0].1 = ESTABLISHMENT + 5,
            "column `jobs.establishment`, row 0: 0x9000000000005 is not a given Establishment \
             identifier",
        ),
        (
            |rows| rows[0].2 = 0,
            "column `jobs.post`, row 0: the value is missing",
        ),
        (
            |rows| rows[0].2 = 2,
            "column `jobs.post`, row 0: there is no post 1",
        ),
        (
            |rows| rows[1].2 = 3,
            "column `jobs.post`, row 1: there is no post 2",
        ),
        (
            |rows| rows[1].3 = 12,
            "column `jobs.term`, row 1: there is no term of hire at position 11",
        ),
        (
            |rows| rows[0].3 = 1,
            "column `jobs.term`, row 0: there is no term of hire at position 0",
        ),
        (
            |rows| rows[3].4 = 1441,
            "column `jobs.minutes`, row 3: a day does not have 1441 minutes",
        ),
        (
            |rows| rows[1].5 = NEXT_DAY + 1,
            "column `jobs.called`, row 1: day 12 has not begun",
        ),
    ];
    let run = some_jobs();
    for (change, message) in cases {
        let mut rows = rows();
        change(&mut rows);
        let error = load(&file_of(|writer| write(&rows, writer)), &run);
        let error = error.err().expect(message).to_string();
        let message = format!("section `jobs`, {message} (written by version 1 of the game)");
        assert_eq!(error, message);
    }
}

#[test]
fn a_post_has_no_more_jobs_than_its_fixed_number_or_the_most_by_output() {
    let run = some_jobs();
    let load = |establishment, post, jobs| {
        let people = PERSON + 1..=PERSON + jobs;
        let rows: Vec<_> = people
            .map(|person| (person, establishment, post, 0, 0, 0))
            .collect();
        load(&file_of(|writer| write(&rows, writer)), &run)
    };
    let limits = [
        (BAKERY, 1, 3),
        (BATHHOUSE, 1, 4),
        (DRAPERY, 1, 1),
        (DRAPERY, 2, 6),
    ];
    for (establishment, post, most) in limits {
        assert!(load(establishment, post, most).is_ok());
        let error = load(establishment, post, most + 1).err().unwrap();
        assert_eq!(
            (error.column, error.row),
            (Some("jobs.post"), u32::try_from(most).ok())
        );
        let message = "the post has more jobs than it may have";
        assert_eq!(error.problem.to_string(), message);
    }
    assert_eq!(load(BREWHOUSE, 1, 7).unwrap().len(), 7);
}
