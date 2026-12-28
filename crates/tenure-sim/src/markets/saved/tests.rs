//! Tests of markets in snapshots.

use super::*;
use crate::digest::Digest;
use crate::fixtures::town_run;
use crate::snapshot::tests::file_of;
use crate::step::Run;

/// The number of the first identifier of a market, less one.
const MARKET: u64 = 10 << 48;

/// A row of the table, right or wrong, as the specification has it: identifier, structure and form.
type Row = (u64, u32, u16);

/// What [`some_markets`] is saved as.
const ROWS: [Row; 2] = [(MARKET + 1, 4, 1), (MARKET + 2, 1, 3)];

fn write(rows: &[Row], writer: &mut Writer<Vec<u8>>) {
    let mut section = writer.section("markets", 1).unwrap();
    section.table(row_count(rows.len()), 3).unwrap();
    let ids = rows.iter().map(|row| row.0);
    section.column("markets.id", ids).unwrap();
    let structures = rows.iter().map(|row| row.1);
    section.column("markets.structure", structures).unwrap();
    let forms = rows.iter().map(|row| row.2);
    section.column("markets.form", forms).unwrap();
    section.finish().unwrap();
}

/// The small town of the fixtures with two markets.
fn some_markets() -> Run {
    let mut run = town_run();
    let structures = features_in_order(&run.place.physical.structures);
    for (at, form) in [(3, 0), (0, 2)] {
        let structure = structures[at];
        run.markets.add(MarketRow { structure, form });
    }
    run
}

/// Loads markets from a file of their table, into what `run` has besides them.
fn load(file: &[u8], run: &Run) -> Result<Markets, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let structures = &run.place.physical.structures;
    let ids = Identifiers::of(run);
    let markets = Markets::load(&mut reader, &ids, &run.ruleset, structures)?;
    reader.end()?;
    Ok(markets)
}

#[test]
fn markets_have_the_rows_that_are_specified_and_come_back() {
    let run = some_markets();
    let structures = &run.place.physical.structures;
    let save = |markets: &Markets| file_of(|writer| markets.save(structures, writer).unwrap());
    let digest = |markets: &Markets| {
        let mut digest = Digest::default();
        markets.add_to_digest(structures, &mut digest);
        digest
    };
    let file = save(&run.markets);
    assert_eq!(file, file_of(|writer| write(&ROWS, writer)));

    let mut loaded = load(&file, &run).unwrap();
    assert_eq!(digest(&loaded), digest(&run.markets));
    assert_ne!(digest(&loaded), digest(&Markets::default()));
    assert_eq!(save(&loaded), file);
    // What is added next gets the identifier that it would have had.
    let (_, last) = loaded.markets().index().iter().last().unwrap();
    let row = loaded.markets().table().get(last).unwrap();
    let next = loaded.add(row);
    assert_eq!(loaded.markets().id(next).unwrap().get(), MARKET + 3);
}

/// One change to the rows.
type Change = fn(&mut [Row; 2]);

/// Reads the table with one change each, and checks where the error is and what it says.
#[test]
fn a_market_that_breaks_a_rule_is_refused() {
    let cases: [(Change, &str); 6] = [
        (
            |rows| rows.swap(0, 1),
            "column `markets.id`, row 1: the identifier is not after that of the row before",
        ),
        (
            |rows| rows[0].1 = 0,
            "column `markets.structure`, row 0: the value is missing",
        ),
        (
            |rows| rows[1].1 = 5,
            "column `markets.structure`, row 1: the place has no feature 4",
        ),
        (
            |rows| rows[1].2 = 0,
            "column `markets.form`, row 1: the value is missing",
        ),
        (
            |rows| rows[0].2 = 4,
            "column `markets.form`, row 0: there is no form of market 3",
        ),
        (
            |rows| rows[0].2 = u16::MAX,
            "column `markets.form`, row 0: there is no form of market 65534",
        ),
    ];
    let run = some_markets();
    for (change, message) in cases {
        let mut rows = ROWS;
        change(&mut rows);
        let error = load(&file_of(|writer| write(&rows, writer)), &run);
        let error = error.err().expect(message).to_string();
        let message = format!("section `markets`, {message} (written by version 1 of the game)");
        assert_eq!(error, message);
    }
}
