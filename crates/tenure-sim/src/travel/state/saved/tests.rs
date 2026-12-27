//! Tests of the travel of a run in snapshots.

use super::*;
use crate::digest::Digest;
use crate::fixtures::{full_run, town_run};
use crate::snapshot::tests::file_of;
use crate::step::Run;
use crate::travel::state::tests::town_with;

/// The rows of the two sections: the bounds and whether the tables are current, and the network, the
/// grouping and the side of each network.
#[derive(Clone)]
struct RowsOf {
    travel: Vec<([i32; 4], u8)>,
    networks: Vec<(u8, u8, u32)>,
}

/// What the travel of [`full_run`] is saved as. The bounds of its town are 200 m across, and it
/// has a grouping of every kind.
fn rows() -> RowsOf {
    RowsOf {
        travel: vec![([0, 0, 2000, 2000], 1)],
        networks: vec![(1, 2, 8), (2, 1, 0), (3, 3, 200)],
    }
}

fn write(rows: &RowsOf, writer: &mut Writer<Vec<u8>>) {
    let RowsOf { travel, networks } = rows;
    let mut section = writer.section("travel", 1).unwrap();
    section.table(row_count(travel.len()), 5).unwrap();
    let names = ["travel.west", "travel.south", "travel.east", "travel.north"];
    for (at, name) in names.into_iter().enumerate() {
        let bounds = travel.iter().map(|row| row.0[at]);
        section.column(name, bounds).unwrap();
    }
    let current = travel.iter().map(|row| row.1);
    section.column("travel.current", current).unwrap();
    section.finish().unwrap();

    let mut section = writer.section("travel-networks", 1).unwrap();
    section.table(row_count(networks.len()), 3).unwrap();
    let numbers = networks.iter().map(|row| row.0);
    section.column("travel-networks.network", numbers).unwrap();
    let kinds = networks.iter().map(|row| row.1);
    section.column("travel-networks.grouping", kinds).unwrap();
    let sides = networks.iter().map(|row| row.2);
    section.column("travel-networks.side", sides).unwrap();
    section.finish().unwrap();
}

fn load(file: &[u8], run: &Run) -> Result<TravelState, SnapshotError> {
    load_in(file, run, &run.place)
}

/// The same for a run whose city is `place`.
fn load_in(file: &[u8], run: &Run, place: &Layers) -> Result<TravelState, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let travel = TravelState::load(&mut reader, &run.ruleset, place)?;
    reader.end()?;
    Ok(travel)
}

#[test]
fn travel_has_the_rows_that_are_specified_and_comes_back() {
    let run = full_run();
    let travel = &run.travel;
    let digest = |travel: &TravelState| {
        let mut digest = Digest::default();
        travel.add_to_digest(&mut digest);
        digest
    };
    let file = file_of(|writer| travel.save(writer).unwrap());
    assert!(file == file_of(|writer| write(&rows(), writer)));
    let loaded = load(&file, &run).unwrap();
    assert_eq!(digest(&loaded), digest(travel));
    assert_eq!(loaded.plane, travel.plane);
    assert_eq!(loaded.ground, travel.ground);
    assert!(loaded.tables.is_none());
    assert!(file_of(|writer| loaded.save(writer).unwrap()) == file);
}

#[test]
fn a_run_that_has_not_begun_has_no_groupings() {
    let run = town_run();
    let file = file_of(|writer| run.travel.save(writer).unwrap());
    let loaded = load(&file, &run).unwrap();
    assert_eq!(loaded.groupings, Groupings::default());
    assert!(!loaded.is_current);
}

#[test]
fn a_city_with_more_facilities_than_can_be_numbered_is_refused() {
    let run = town_run();
    let wells = |count: usize| {
        let wells = (0..count).map(|n| {
            format!(r#"{{"id":"z-{n:05}","status":"canon","kind":"well","at":[1100,900]}}"#)
        });
        town_with(&[(
            "authored/water.jsonl",
            &wells.collect::<Vec<_>>().join("\n"),
        )])
    };
    let file = file_of(|writer| run.travel.save(writer).unwrap());
    // The town has two wells of its own.
    let most = wells(65_533);
    assert!(TravelState::new(&most, &run.ruleset).is_ok());
    assert!(load_in(&file, &run, &most).is_ok());

    let too_many = wells(65_534);
    let message = "the city has 65536 facilities that provide `well-water`, and a run has room for \
                   65535";
    let error = TravelState::new(&too_many, &run.ruleset).err().unwrap();
    assert_eq!(error.to_string(), message);
    let error = load_in(&file, &run, &too_many).err().unwrap();
    assert!(error.to_string().contains(message), "{error}");
}

/// One change to the rows.
type Change = fn(&mut RowsOf);

/// Reads the sections with one change each, and checks where the error is and what it says.
#[test]
fn travel_that_breaks_a_rule_is_refused() {
    let cases: [(Change, &str); 17] = [
        (|rows| rows.travel.clear(), "`travel`: there is one row"),
        (
            |rows| rows.travel.push(rows.travel[0]),
            "`travel`: there is one row",
        ),
        (
            |rows| rows.travel[0].0[2] = i32::MIN,
            "`travel`, column `travel.east`, row 0: -2147483648 is beyond the coordinate limit",
        ),
        (
            |rows| rows.travel[0].0[0] = 2040,
            "`travel`, column `travel.west`, row 0: the bounds end before they begin",
        ),
        (
            |rows| rows.travel[0].0[1] = 2040,
            "`travel`, column `travel.south`, row 0: the bounds end before they begin",
        ),
        (
            |rows| rows.travel[0].0[3] = 1999,
            "`travel`, column `travel.west`, row 0: the bounds are not whole cells",
        ),
        (
            |rows| rows.travel[0].0[2] = 163_880,
            "`travel`, column `travel.west`, row 0: the plane needs 4097 by 50 cells, more than \
             4096 on a side",
        ),
        (
            |rows| rows.travel[0].1 = 2,
            "`travel`, column `travel.current`, row 0: 2 is not 0 or 1",
        ),
        // The terrain of the town is not on this plane.
        (
            |rows| rows.travel[0].0 = [100_000, 0, 102_000, 2000],
            "`travel`: ",
        ),
        (
            |rows| rows.networks[1] = rows.networks[0],
            "`travel-networks`, column `travel-networks.network`, row 1: the row is not after the \
             row before",
        ),
        (
            |rows| rows.networks[0].0 = 0,
            "`travel-networks`, column `travel-networks.network`, row 0: there is no network 0",
        ),
        (
            |rows| rows.networks[2].0 = 4,
            "`travel-networks`, column `travel-networks.network`, row 2: there is no network 4",
        ),
        (
            |rows| rows.networks[0].1 = 0,
            "`travel-networks`, column `travel-networks.grouping`, row 0: there is no kind of \
             grouping 0",
        ),
        (
            |rows| rows.networks[0].2 = 0,
            "`travel-networks`, column `travel-networks.side`, row 0: the cells cannot have a side \
             of 0 m",
        ),
        (
            |rows| rows.networks[1].2 = 8,
            "`travel-networks`, column `travel-networks.side`, row 1: the cells cannot have a side \
             of 8 m",
        ),
        (
            |rows| rows.networks[2].2 = GREATEST_SIDE + 1,
            "`travel-networks`, column `travel-networks.side`, row 2: the cells cannot have a side \
             of 3355445 m",
        ),
        (
            |rows| _ = rows.networks.remove(0),
            "`travel-networks`: the foot network has no grouping",
        ),
    ];
    let run = full_run();
    for (change, message) in cases {
        let mut rows = rows();
        change(&mut rows);
        let error = load(&file_of(|writer| write(&rows, writer)), &run);
        let error = error.err().expect(message).to_string();
        let expected = format!("section {message}");
        assert!(error.starts_with(&expected), "{error}\n{expected}");
    }
}

#[test]
fn the_largest_cells_are_loaded() {
    let mut rows = rows();
    rows.networks[2].2 = GREATEST_SIDE;
    let file = file_of(|writer| write(&rows, writer));
    let travel = load(&file, &full_run()).unwrap();
    let water = travel.groupings.water;
    assert_eq!(water, Some(Grouping::Undivided(GREATEST_SIDE)));
}

#[test]
fn a_street_of_a_kind_that_the_ruleset_lacks_is_refused() {
    let mut run = full_run();
    let file = file_of(|writer| run.travel.save(writer).unwrap());
    std::sync::Arc::make_mut(&mut run.ruleset)
        .mechanisms
        .markets
        .legs = None;
    let error = load(&file, &run).err().unwrap().to_string();
    let expected =
        "section `travel`: the street segment `back-lane`: there is no kind of leg `road`";
    assert!(error.starts_with(expected), "{error}");
}
