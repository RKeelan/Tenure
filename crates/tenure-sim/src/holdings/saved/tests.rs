//! Tests of holdings in snapshots.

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
const HOLDING: u64 = 6 << 48;

/// A row of the table, right or wrong, as the specification has it.
struct SavedHolding {
    id: u64,
    feature: u32,
    parcel: u32,
    dwelling: u64,
    rural_unit: u32,
    tenure: u16,
    superior: u64,
    holder: u64,
}

/// What [`some_holdings`] is saved as.
fn rows() -> Vec<SavedHolding> {
    vec![
        SavedHolding {
            id: HOLDING + 1,
            feature: 7,
            parcel: 0,
            dwelling: DWELLING + 1,
            rural_unit: 0,
            tenure: 9,
            superior: HOLDING + 2,
            holder: HOUSEHOLD + 1,
        },
        SavedHolding {
            id: HOLDING + 2,
            feature: 0,
            parcel: 3,
            dwelling: 0,
            rural_unit: 0,
            tenure: 6,
            superior: HOLDING + 1,
            holder: ACTOR + 1,
        },
        SavedHolding {
            id: HOLDING + 3,
            feature: 1,
            parcel: 0,
            dwelling: 0,
            rural_unit: 2,
            tenure: 2,
            superior: 0,
            holder: 0,
        },
    ]
}

fn write(rows: &[SavedHolding], writer: &mut Writer<Vec<u8>>) {
    let mut section = writer.section("holdings", 1).unwrap();
    section.table(row_count(rows.len()), 8).unwrap();
    let ids = rows.iter().map(|row| row.id);
    section.column("holdings.id", ids).unwrap();
    let features = rows.iter().map(|row| row.feature);
    section.column("holdings.feature", features).unwrap();
    let parcels = rows.iter().map(|row| row.parcel);
    section.column("holdings.parcel", parcels).unwrap();
    let dwellings = rows.iter().map(|row| row.dwelling);
    section.column("holdings.dwelling", dwellings).unwrap();
    let units = rows.iter().map(|row| row.rural_unit);
    section.column("holdings.rural-unit", units).unwrap();
    let tenures = rows.iter().map(|row| row.tenure);
    section.column("holdings.tenure", tenures).unwrap();
    let superiors = rows.iter().map(|row| row.superior);
    section.column("holdings.superior", superiors).unwrap();
    let holders = rows.iter().map(|row| row.holder);
    section.column("holdings.holder", holders).unwrap();
    section.finish().unwrap();
}

/// The small town of the fixtures with a dwelling that a household holds and a lot that an actor
/// holds, each held of the other, and a rural unit that nobody holds.
fn some_holdings() -> Run {
    let mut run = town_run();
    let place = &run.place;
    let features = features_in_order(&place.holdings);
    let parcels = features_in_order(&place.physical.cadastre.parcels);
    let units = features_in_order(&place.region.rural_units);
    assert_eq!((features.len(), parcels.len(), units.len()), (7, 4, 2));
    let dwelling = features_in_order(&place.dwellings)[0];
    let dwelling = run.population.add_dwelling(dwelling);
    let standing = Standing::Ordinary {
        class: 0,
        grade: None,
    };
    let household = run.population.add_household(standing);
    let actor = features_in_order(&place.actors.actors)[0];
    let actor = run.actors.add(actor, 0, []);
    let first = run.holdings.add(HoldingRow {
        feature: Some(features[6]),
        object: Object::Dwelling(dwelling),
        tenure: 8,
        superior: None,
        holder: Some(Holder::Household(household)),
    });
    let second = run.holdings.add(HoldingRow {
        feature: None,
        object: Object::Parcel(parcels[2]),
        tenure: 5,
        superior: Some(first),
        holder: Some(Holder::Actor(actor)),
    });
    run.holdings.set_superior(first, second);
    run.holdings.add(HoldingRow {
        feature: Some(features[0]),
        object: Object::RuralUnit(units[1]),
        tenure: 1,
        superior: None,
        holder: None,
    });
    run
}

/// Loads holdings from a file of their table, into what `run` has besides them.
fn load(file: &[u8], run: &Run) -> Result<Holdings, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let holdings = Holdings::load(
        &mut reader,
        &Identifiers::of(run),
        &run.ruleset,
        &run.place,
        &run.population,
        &run.actors,
    )?;
    reader.end()?;
    Ok(holdings)
}

#[test]
fn holdings_have_the_rows_that_are_specified_and_come_back() {
    let run = some_holdings();
    let (place, population, actors) = (&run.place, &run.population, &run.actors);
    let save = |holdings: &Holdings| {
        file_of(|writer| holdings.save(place, population, actors, writer).unwrap())
    };
    let digest = |holdings: &Holdings| {
        let mut digest = Digest::default();
        holdings.add_to_digest(place, population, actors, &mut digest);
        digest
    };
    let file = save(&run.holdings);
    assert_eq!(file, file_of(|writer| write(&rows(), writer)));

    let mut loaded = load(&file, &run).unwrap();
    assert_eq!(digest(&loaded), digest(&run.holdings));
    assert_eq!(save(&loaded), file);
    // What is added next gets the identifier that it would have had.
    let (_, last) = loaded.holdings().index().iter().last().unwrap();
    let row = loaded.holdings().table().get(last).unwrap();
    let next = loaded.add(row);
    assert_eq!(loaded.holdings().id(next).unwrap().get(), HOLDING + 4);
}

/// One change to the rows.
type Change = fn(&mut Vec<SavedHolding>);

/// Reads the table with one change each, and checks where the error is and what it says.
#[test]
fn a_holding_that_breaks_a_rule_is_refused() {
    let one_object = "column `holdings.parcel`, row 0: a holding is of one parcel, one dwelling or \
                      one rural unit";
    let cases: [(Change, &str); 14] = [
        (
            |rows| rows[2].id = HOLDING + 2,
            "column `holdings.id`, row 2: the identifier is not after that of the row before",
        ),
        (
            |rows| rows[1].feature = 8,
            "column `holdings.feature`, row 1: the place has no feature 7",
        ),
        (
            |rows| rows[1].parcel = 5,
            "column `holdings.parcel`, row 1: the place has no feature 4",
        ),
        (
            |rows| rows[0].dwelling = HOUSEHOLD + 1,
            "column `holdings.dwelling`, row 0: 0x1000000000001 is not a given Dwelling identifier",
        ),
        (
            |rows| rows[2].rural_unit = 3,
            "column `holdings.rural-unit`, row 2: the place has no feature 2",
        ),
        (|rows| rows[0].dwelling = 0, one_object),
        (|rows| rows[0].parcel = 1, one_object),
        (|rows| rows[0].rural_unit = 1, one_object),
        (
            |rows| rows[1].tenure = 0,
            "column `holdings.tenure`, row 1: the value is missing",
        ),
        (
            |rows| rows[1].tenure = 16,
            "column `holdings.tenure`, row 1: there is no tenure 15",
        ),
        (
            |rows| rows[2].superior = HOLDING + 3,
            "column `holdings.superior`, row 2: the holding is held of itself",
        ),
        (
            |rows| rows[2].superior = HOLDING + 4,
            "column `holdings.superior`, row 2: 0x6000000000004 is not a given Holding identifier",
        ),
        (
            |rows| rows[0].holder = DWELLING + 1,
            "column `holdings.holder`, row 0: 0x3000000000001 is not the identifier of a household \
             or an actor",
        ),
        (
            |rows| rows[1].holder = ACTOR + 2,
            "column `holdings.holder`, row 1: 0x4000000000002 is not a given Actor identifier",
        ),
    ];
    let run = some_holdings();
    for (change, message) in cases {
        let mut rows = rows();
        change(&mut rows);
        let error = load(&file_of(|writer| write(&rows, writer)), &run);
        let error = error.err().expect(message).to_string();
        let message = format!("section `holdings`, {message} (written by version 1 of the game)");
        assert_eq!(error, message);
    }
}
