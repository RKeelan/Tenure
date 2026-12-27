//! Tests of the facilities that households use in snapshots.

use std::sync::Arc;

use serde_json::json;
use tenure_core::random::Seed;
use tenure_core::ruleset::mechanisms::Declarations;

use super::*;
use crate::digest::Digest;
use crate::fixtures::town_run;
use crate::population::Standing;
use crate::snapshot::tests::file_of;
use crate::step::Run;
use crate::travel::state::tests::town_with;

/// The number of the first identifier of a household, less one.
const HOUSEHOLD: u64 = 1 << 48;

/// A row of the table, right or wrong, as the specification has it: household, kind, water,
/// structure and metres.
type Row = (u64, u8, u32, u32, u16);

/// What [`some_uses`] is saved as. The kinds are well water, midwifery and baths. The waters of the
/// town are a pond, a leat, a river and two wells, and then the two that are added, and its
/// buildings are a guildhall and three others, and then the bathhouse.
fn rows() -> Vec<Row> {
    vec![
        (HOUSEHOLD + 1, 0, 6, 0, 65_534),
        (HOUSEHOLD + 1, 2, 0, 5, 120),
        (HOUSEHOLD + 3, 0, 0, 0, 0),
        (HOUSEHOLD + 4, 0, 4, 0, 35),
    ]
}

fn write(rows: &[Row], writer: &mut Writer<Vec<u8>>) {
    let mut section = writer.section("facility-uses", 1).unwrap();
    section.table(row_count(rows.len()), 5).unwrap();
    let households = rows.iter().map(|row| row.0);
    section.column("household", households).unwrap();
    let kinds = rows.iter().map(|row| row.1);
    section.column("kind", kinds).unwrap();
    let water = rows.iter().map(|row| row.2);
    section.column("facility-uses.water", water).unwrap();
    let structures = rows.iter().map(|row| row.3);
    section
        .column("facility-uses.structure", structures)
        .unwrap();
    let metres = rows.iter().map(|row| row.4);
    section.column("facility-uses.metres", metres).unwrap();
    section.finish().unwrap();
}

/// The small town of the fixtures with a fountain, a well that serves only the yard it stands in, a
/// bathhouse and four households, of which the
/// second has ended.
fn some_uses() -> Run {
    let fountain = r#"{"id":"z-fountain","status":"canon","kind":"fountain","at":[500,900]}"#;
    let well =
        r#"{"id":"z-yard-well","status":"canon","kind":"well","works":["well"],"at":[1350,1000]}"#;
    let bath = r#"{"id":"z-bath","status":"canon","parcel":"market-yard","kind":"bathhouse","height":500,"footprint":[[1310,610],[1400,610],[1400,700],[1310,700]]}"#;
    let place = town_with(&[
        ("authored/water.jsonl", fountain),
        ("authored/water.jsonl", well),
        ("authored/structures.jsonl", bath),
    ]);
    let mut ruleset = town_run().ruleset;
    let works = &mut Arc::make_mut(&mut ruleset).mechanisms.settlements.works;
    let mut changed: Vec<_> = works.iter().cloned().collect();
    let kept = changed.iter_mut().find(|work| work.id.as_str() == "well");
    kept.unwrap().keeper = serde_json::from_value(json!({ "kind": "holder" })).unwrap();
    *works = Declarations::new(changed).unwrap();
    let mut run = Run::new(place, ruleset, Seed(1)).unwrap();
    let households = [(); 4].map(|()| {
        let household = run
            .population
            .add_household(Standing::Institution { kind: 0 });
        let id = run.population.households().id(household);
        (*id.unwrap(), household)
    });
    let given = [
        (3, 0, 0, 35),
        (1, 0, 0, 35),
        (0, 2, 0, 120),
        (0, 0, 2, 65_534),
        (2, 0, OWN_WELL, 0),
    ];
    for (household, kind, facility, metres) in given {
        let uses = FacilityUse { facility, metres };
        run.facility_uses
            .set(households[household], kind, Some(uses));
    }
    run.population.remove_household(households[1].1).unwrap();
    run
}

/// Loads the table from a file of it, into what `run` has besides it.
fn load(file: &[u8], run: &Run) -> Result<FacilityUses, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let (kinds, city) = (run.facility_kinds(), &run.place.physical);
    let uses = FacilityUses::load(&mut reader, &run.population, kinds, city)?;
    reader.end()?;
    Ok(uses)
}

#[test]
fn facilities_in_use_have_the_rows_that_are_specified_and_come_back() {
    let run = some_uses();
    let (population, kinds) = (&run.population, run.facility_kinds());
    let city = &run.place.physical;
    let save =
        |uses: &FacilityUses| file_of(|writer| uses.save(population, kinds, city, writer).unwrap());
    let digest = |uses: &FacilityUses| {
        let mut digest = Digest::default();
        uses.add_to_digest(population, kinds, city, &mut digest);
        digest
    };
    let file = save(&run.facility_uses);
    assert!(file == file_of(|writer| write(&rows(), writer)));
    let loaded = load(&file, &run).unwrap();
    assert_eq!(digest(&loaded), digest(&run.facility_uses));
    assert_eq!(digest(&loaded).columns().count(), 3);
    assert!(save(&loaded) == file);
}

/// One change to the rows.
type Change = fn(&mut Vec<Row>);

/// Reads the table with one change each, and checks where the error is and what it says.
#[test]
fn a_facility_in_use_that_breaks_a_rule_is_refused() {
    let cases: [(Change, &str); 14] = [
        (
            |rows| rows.swap(0, 1),
            "column `household`, row 1: the row is not after the row before",
        ),
        (
            |rows| rows[1].1 = 0,
            "column `household`, row 1: the row is not after the row before",
        ),
        (
            |rows| rows[0].0 = 0,
            "column `household`, row 0: the value is missing",
        ),
        (
            |rows| rows[3].0 = HOUSEHOLD + 5,
            "column `household`, row 3: 0x1000000000005 is not a given Household identifier",
        ),
        (
            |rows| rows[2].0 = HOUSEHOLD + 2,
            "column `household`, row 2: there is no row with the identifier",
        ),
        (
            |rows| rows[3].1 = 3,
            "column `kind`, row 3: there is no kind of facility 3",
        ),
        (
            |rows| rows[0].2 = 8,
            "column `facility-uses.water`, row 0: the place has no feature 7",
        ),
        (
            |rows| rows[0].2 = 7,
            "column `facility-uses.water`, row 0: the feature is not a facility of kind 0",
        ),
        (
            |rows| rows[1].3 = 0,
            "column `facility-uses.water`, row 1: kind 2 has no wells that serve only their own \
             parcels",
        ),
        (
            |rows| rows[0].2 = 3,
            "column `facility-uses.water`, row 0: the feature is not a facility of kind 0",
        ),
        (
            |rows| rows[3].1 = 1,
            "column `facility-uses.water`, row 3: the feature is not a facility of kind 1",
        ),
        (
            |rows| rows[1].3 = 1,
            "column `facility-uses.structure`, row 1: the feature is not a facility of kind 2",
        ),
        (
            |rows| rows[1].2 = 4,
            "column `facility-uses.structure`, row 1: a facility is one feature",
        ),
        (
            |rows| rows[0].4 = 65_535,
            "column `facility-uses.metres`, row 0: the distance is more than 65534 m",
        ),
    ];
    let run = some_uses();
    for (change, message) in cases {
        let mut rows = rows();
        change(&mut rows);
        let error = load(&file_of(|writer| write(&rows, writer)), &run);
        let error = error.expect_err(message).to_string();
        let message =
            format!("section `facility-uses`, {message} (written by version 1 of the game)");
        assert_eq!(error, message);
    }
}
