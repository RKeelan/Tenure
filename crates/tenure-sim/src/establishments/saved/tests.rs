//! Tests of establishments in snapshots.

use super::*;
use crate::digest::Digest;
use crate::fixtures::town_run;
use crate::population::Standing;
use crate::snapshot::tests::file_of;
use crate::step::Run;

/// The numbers of the first identifiers of each kind, less one.
const HOUSEHOLD: u64 = 1 << 48;
const DWELLING: u64 = 3 << 48;
const ACTOR: u64 = 4 << 48;
const ESTABLISHMENT: u64 = 9 << 48;

/// A row of the table, right or wrong, as the specification has it: identifier, feature, kind,
/// structure, parcel and operator.
type Row = (u64, u32, u16, u32, u32, u64);

/// What [`some_establishments`] is saved as.
fn rows() -> Vec<Row> {
    vec![
        (ESTABLISHMENT + 1, 4, 8, 4, 0, HOUSEHOLD + 1),
        (ESTABLISHMENT + 2, 0, 7, 0, 3, ACTOR + 1),
        (ESTABLISHMENT + 3, 1, 3, 1, 0, 0),
    ]
}

fn write(rows: &[Row], writer: &mut Writer<Vec<u8>>) {
    let mut section = writer.section("establishments", 1).unwrap();
    section.table(row_count(rows.len()), 6).unwrap();
    let ids = rows.iter().map(|row| row.0);
    section.column("establishments.id", ids).unwrap();
    let features = rows.iter().map(|row| row.1);
    section.column("establishments.feature", features).unwrap();
    let kinds = rows.iter().map(|row| row.2);
    section.column("establishments.kind", kinds).unwrap();
    let structures = rows.iter().map(|row| row.3);
    let name = "establishments.structure";
    section.column(name, structures).unwrap();
    let parcels = rows.iter().map(|row| row.4);
    section.column("establishments.parcel", parcels).unwrap();
    let operators = rows.iter().map(|row| row.5);
    let name = "establishments.operator";
    section.column(name, operators).unwrap();
    section.finish().unwrap();
}

/// The small town of the fixtures with an establishment that a household runs in a building, one
/// that an actor runs on a lot, and one that nobody runs.
fn some_establishments() -> Run {
    let mut run = town_run();
    let place = &run.place;
    let features = features_in_order(&place.establishments);
    let structures = features_in_order(&place.physical.structures);
    let parcels = features_in_order(&place.physical.cadastre.parcels);
    let counts = (features.len(), structures.len(), parcels.len());
    assert_eq!(counts, (4, 4, 4));
    let actor = features_in_order(&place.actors.actors)[0];
    let actor = run.actors.add(actor, 0, []);
    let standing = Standing::Ordinary {
        class: 0,
        grade: None,
    };
    let household = run.population.add_household(standing);
    let rows = [
        EstablishmentRow {
            feature: Some(features[3]),
            kind: 7,
            premises: Premises::Structure(structures[3]),
            operator: Some(Holder::Household(household)),
        },
        EstablishmentRow {
            feature: None,
            kind: 6,
            premises: Premises::Parcel(parcels[2]),
            operator: Some(Holder::Actor(actor)),
        },
        EstablishmentRow {
            feature: Some(features[0]),
            kind: 2,
            premises: Premises::Structure(structures[0]),
            operator: None,
        },
    ];
    for row in rows {
        run.establishments.add(row);
    }
    run
}

/// Loads establishments from a file of their table, into what `run` has besides them.
fn load(file: &[u8], run: &Run) -> Result<Establishments, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let establishments = Establishments::load(
        &mut reader,
        &Identifiers::of(run),
        &run.ruleset,
        &run.place,
        &run.population,
        &run.actors,
    )?;
    reader.end()?;
    Ok(establishments)
}

#[test]
fn establishments_have_the_rows_that_are_specified_and_come_back() {
    let run = some_establishments();
    let (place, population, actors) = (&run.place, &run.population, &run.actors);
    let save = |establishments: &Establishments| {
        file_of(|writer| {
            let saved = establishments.save(place, population, actors, writer);
            saved.unwrap();
        })
    };
    let digest = |establishments: &Establishments| {
        let mut digest = Digest::default();
        establishments.add_to_digest(place, population, actors, &mut digest);
        digest
    };
    let file = save(&run.establishments);
    assert_eq!(file, file_of(|writer| write(&rows(), writer)));

    let mut loaded = load(&file, &run).unwrap();
    assert_eq!(digest(&loaded), digest(&run.establishments));
    assert_eq!(save(&loaded), file);
    // What is added next gets the identifier that it would have had.
    let (_, last) = loaded.establishments().index().iter().last().unwrap();
    let row = loaded.establishments().table().get(last).unwrap();
    let next = loaded.add(row);
    let id = loaded.establishments().id(next).unwrap().get();
    assert_eq!(id, ESTABLISHMENT + 4);
}

/// One change to the rows.
type Change = fn(&mut Vec<Row>);

/// Reads the table with one change each, and checks where the error is and what it says.
#[test]
fn an_establishment_that_breaks_a_rule_is_refused() {
    let premises = "column `establishments.structure`, row 0: an establishment is in one structure \
                    or on one parcel";
    let cases: [(Change, &str); 9] = [
        (
            |rows| rows.swap(0, 1),
            "column `establishments.id`, row 1: the identifier is not after that of the row before",
        ),
        (
            |rows| rows[0].1 = 5,
            "column `establishments.feature`, row 0: the place has no feature 4",
        ),
        (
            |rows| rows[2].2 = 0,
            "column `establishments.kind`, row 2: the value is missing",
        ),
        (
            |rows| rows[2].2 = 12,
            "column `establishments.kind`, row 2: there is no kind of establishment 11",
        ),
        (
            |rows| rows[2].3 = 5,
            "column `establishments.structure`, row 2: the place has no feature 4",
        ),
        (
            |rows| rows[1].4 = 5,
            "column `establishments.parcel`, row 1: the place has no feature 4",
        ),
        (|rows| rows[0].3 = 0, premises),
        (|rows| rows[0].4 = 1, premises),
        (
            |rows| rows[1].5 = DWELLING + 1,
            "column `establishments.operator`, row 1: 0x3000000000001 is not the identifier of a \
             household or an actor",
        ),
    ];
    let run = some_establishments();
    for (change, message) in cases {
        let mut rows = rows();
        change(&mut rows);
        let error = load(&file_of(|writer| write(&rows, writer)), &run);
        let error = error.err().expect(message).to_string();
        let section = "section `establishments`";
        let message = format!("{section}, {message} (written by version 1 of the game)");
        assert_eq!(error, message);
    }
}
