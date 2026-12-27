//! Tests of actors and funds in snapshots.

use super::*;
use crate::digest::Digest;
use crate::fixtures::town_run;
use crate::snapshot::tests::file_of;
use crate::step::Run;

/// The numbers of the first identifiers of actors and funds, less one.
const ACTOR: u64 = 4 << 48;
const FUND: u64 = 5 << 48;

/// The rows of the two tables, right or wrong, as the specification has them.
struct Tables {
    /// Identifier, feature and kind.
    actors: Vec<(u64, u32, u16)>,
    /// Identifier, actor and position.
    funds: Vec<(u64, u64, u16)>,
}

impl Tables {
    /// What [`some_actors`] is saved as.
    fn of_some_actors() -> Self {
        Self {
            actors: vec![(ACTOR + 1, 4, 6), (ACTOR + 2, 2, 4), (ACTOR + 3, 1, 1)],
            funds: vec![
                (FUND + 1, ACTOR + 1, 1),
                (FUND + 2, ACTOR + 1, 2),
                (FUND + 3, ACTOR + 1, 3),
                (FUND + 4, ACTOR + 2, 1),
            ],
        }
    }

    fn write(&self, writer: &mut Writer<Vec<u8>>) {
        let rows = &self.actors;
        let mut section = writer.section("actors", 1).unwrap();
        section.table(row_count(rows.len()), 3).unwrap();
        let ids = rows.iter().map(|row| row.0);
        section.column("actors.id", ids).unwrap();
        let features = rows.iter().map(|row| row.1);
        section.column("actors.feature", features).unwrap();
        let kinds = rows.iter().map(|row| row.2);
        section.column("actors.kind", kinds).unwrap();
        section.finish().unwrap();

        let rows = &self.funds;
        let mut section = writer.section("funds", 1).unwrap();
        section.table(row_count(rows.len()), 3).unwrap();
        let ids = rows.iter().map(|row| row.0);
        section.column("funds.id", ids).unwrap();
        let actors = rows.iter().map(|row| row.1);
        section.column("funds.actor", actors).unwrap();
        let positions = rows.iter().map(|row| row.2);
        section.column("funds.position", positions).unwrap();
        section.finish().unwrap();
    }
}

/// The small town of the fixtures with three of its actors: a commune with three funds, an abbey
/// with one, and the crown, which has none.
fn some_actors() -> Run {
    let mut run = town_run();
    let features = features_in_order(&run.place.actors.actors);
    assert_eq!(features.len(), 6);
    run.actors.add(features[3], 5, 0..3);
    run.actors.add(features[1], 3, 0..1);
    run.actors.add(features[0], 0, []);
    run
}

/// Loads actors from a file of the two tables, into what `run` has besides them.
fn load(file: &[u8], run: &Run) -> Result<Actors, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let identifiers = Identifiers::of(run);
    let features = &run.place.actors.actors;
    let actors = Actors::load(&mut reader, &identifiers, &run.ruleset, features)?;
    reader.end()?;
    Ok(actors)
}

#[test]
fn actors_have_the_rows_that_are_specified_and_come_back() {
    let run = some_actors();
    let features = &run.place.actors.actors;
    let save = |actors: &Actors| file_of(|writer| actors.save(features, writer).unwrap());
    let digest = |actors: &Actors| {
        let mut digest = Digest::default();
        actors.add_to_digest(features, &mut digest);
        digest
    };
    let file = save(&run.actors);
    let tables = Tables::of_some_actors();
    assert_eq!(file, file_of(|writer| tables.write(writer)));

    let mut loaded = load(&file, &run).unwrap();
    assert_eq!(digest(&loaded), digest(&run.actors));
    assert_eq!(save(&loaded), file);
    // Each actor has its own funds again, in their order.
    let funds = loaded.actors().index().iter().map(|(_, actor)| {
        let funds = loaded.funds_of(actor);
        let ids = funds.map(|fund| loaded.funds().id(fund).unwrap().get() - FUND);
        ids.collect::<Vec<_>>()
    });
    assert_eq!(funds.collect::<Vec<_>>(), [vec![1, 2, 3], vec![4], vec![]]);
    // What is added next gets the identifiers that it would have had.
    let next = loaded.add(features_in_order(features)[4], 5, [0]);
    assert_eq!(loaded.actors().id(next).unwrap().get(), ACTOR + 4);
    let fund = loaded.funds_of(next).next().unwrap();
    assert_eq!(loaded.funds().id(fund).unwrap().get(), FUND + 5);
}

/// One change to the tables.
type Change = fn(&mut Tables);

/// Reads the tables with one change each, and checks where the error is and what it says.
#[test]
fn an_actor_or_a_fund_that_breaks_a_rule_is_refused() {
    let cases: [(Change, &str); 11] = [
        (
            |tables| tables.actors.swap(0, 1),
            "section `actors`, column `actors.id`, row 1: the identifier is not after that of the \
             row before",
        ),
        (
            |tables| tables.actors[0].1 = 0,
            "section `actors`, column `actors.feature`, row 0: the value is missing",
        ),
        (
            |tables| tables.actors[0].1 = 7,
            "section `actors`, column `actors.feature`, row 0: the place has no feature 6",
        ),
        (
            |tables| tables.actors[2].2 = 0,
            "section `actors`, column `actors.kind`, row 2: the value is missing",
        ),
        (
            |tables| tables.actors[2].2 = 17,
            "section `actors`, column `actors.kind`, row 2: there is no kind of actor 16",
        ),
        (
            |tables| tables.funds[3].0 = FUND + 5,
            "section `funds`, column `funds.id`, row 3: 0x5000000000005 is not a given Fund \
             identifier",
        ),
        (
            |tables| tables.funds[0].1 = 0,
            "section `funds`, column `funds.actor`, row 0: the value is missing",
        ),
        (
            |tables| {
                tables.actors.remove(1);
            },
            "section `funds`, column `funds.actor`, row 3: there is no row with the identifier",
        ),
        (
            |tables| tables.funds[3].2 = 0,
            "section `funds`, column `funds.position`, row 3: the value is missing",
        ),
        (
            |tables| tables.funds[3].2 = 2,
            "section `funds`, column `funds.position`, row 3: there is no fund 1",
        ),
        (
            |tables| tables.funds[2].2 = 1,
            "section `funds`, column `funds.position`, row 2: the actor has another fund with the \
             position",
        ),
    ];
    let run = some_actors();
    for (change, message) in cases {
        let mut tables = Tables::of_some_actors();
        change(&mut tables);
        let error = load(&file_of(|writer| tables.write(writer)), &run);
        let error = error.err().expect(message).to_string();
        assert_eq!(
            error,
            format!("{message} (written by version 1 of the game)")
        );
    }
}
