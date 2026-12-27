//! Tests of the rural units in snapshots.

use std::sync::Arc;

use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::population::FertilityBand;

use super::*;
use crate::digest::Digest;
use crate::fixtures::town_run;
use crate::holdings::{HoldingRow, Object};
use crate::population::Standing;
use crate::rural::PeopleRow;
use crate::snapshot::tests::file_of;
use crate::step::Run;

/// The numbers of the first identifiers of each kind, less one.
const HOUSEHOLD: u64 = 1 << 48;
const DWELLING: u64 = 3 << 48;
const HOLDING: u64 = 6 << 48;
const UNIT: u64 = 7 << 48;
const LAND_HOLDING: u64 = 8 << 48;

/// A row of `land`, right or wrong, as the specification has it.
struct SavedRow {
    id: u64,
    unit: u64,
    kind: u16,
    tenure: u16,
    superior: u64,
    holder: u64,
    class: u16,
    number: u32,
    area: u32,
}

/// A row of `rural-people`: the unit, the statuses, the bond, the band, and the numbers of women
/// and of men.
type PeopleOfBand = (u64, [u8; 6], u16, u8, u32, u32);

/// The rows of the five tables, right or wrong.
struct Tables {
    /// The identifier and the feature.
    units: Vec<(u64, u32)>,
    /// The unit, the kind and the area.
    land: Vec<(u64, u16, u64)>,
    /// The unit, the class and the number.
    households: Vec<(u64, u16, u32)>,
    people: Vec<PeopleOfBand>,
    holdings: Vec<SavedRow>,
}

/// What [`some_units`] is saved as.
fn tables() -> Tables {
    let (first, second) = (UNIT + 1, UNIT + 2);
    let serf = [1, 0, 0, 0, 0, 0];
    let slave = [2, 0, 0, 0, 0, 0];
    Tables {
        units: vec![(first, 2), (second, 1)],
        land: vec![(first, 1, 1 << 40), (first, 3, 900), (second, 4, 0)],
        households: vec![(first, 2, 3), (first, 6, 12), (second, 1, 0)],
        people: vec![
            (first, [0; 6], 0, 0, 4, 5),
            (first, serf, 0, 1, 0, 6),
            (first, serf, 0, 3, 7, 0),
            (first, serf, 1, 0, 1, 1),
            (second, slave, 1, 2, 8, 9),
        ],
        holdings: vec![
            SavedRow {
                id: LAND_HOLDING + 1,
                unit: second,
                kind: 3,
                tenure: 4,
                superior: LAND_HOLDING + 2,
                holder: HOUSEHOLD + 1,
                class: 0,
                number: 1,
                area: 500,
            },
            SavedRow {
                id: LAND_HOLDING + 2,
                unit: first,
                kind: 1,
                tenure: 5,
                superior: HOLDING + 1,
                holder: 0,
                class: 6,
                number: 8,
                area: 4000,
            },
            SavedRow {
                id: LAND_HOLDING + 3,
                unit: second,
                kind: 4,
                tenure: 1,
                superior: 0,
                holder: 0,
                class: 0,
                number: 2,
                area: 0,
            },
        ],
    }
}

/// Writes the people of the rural units.
fn write_people(rows: &[PeopleOfBand], writer: &mut Writer<Vec<u8>>) {
    let mut section = writer.section("rural-people", 1).unwrap();
    section.table(row_count(rows.len()), 6).unwrap();
    let units = rows.iter().map(|row| row.0);
    section.column("unit", units).unwrap();
    let statuses = rows.iter().map(|row| row.1);
    section.column("statuses", statuses).unwrap();
    let bonds = rows.iter().map(|row| row.2);
    section.column("bond", bonds).unwrap();
    let bands = rows.iter().map(|row| row.3);
    section.column("band", bands).unwrap();
    let women = rows.iter().map(|row| row.4);
    section.column("female", women).unwrap();
    let men = rows.iter().map(|row| row.5);
    section.column("male", men).unwrap();
    section.finish().unwrap();
}

/// Writes the holdings of land.
fn write_holdings(rows: &[SavedRow], writer: &mut Writer<Vec<u8>>) {
    let mut section = writer.section("land", 1).unwrap();
    section.table(row_count(rows.len()), 9).unwrap();
    let ids = rows.iter().map(|row| row.id);
    section.column("land.id", ids).unwrap();
    let units = rows.iter().map(|row| row.unit);
    section.column("land.unit", units).unwrap();
    let kinds = rows.iter().map(|row| row.kind);
    section.column("land.kind", kinds).unwrap();
    let tenures = rows.iter().map(|row| row.tenure);
    section.column("land.tenure", tenures).unwrap();
    let superiors = rows.iter().map(|row| row.superior);
    section.column("land.superior", superiors).unwrap();
    let holders = rows.iter().map(|row| row.holder);
    section.column("land.holder", holders).unwrap();
    let classes = rows.iter().map(|row| row.class);
    section.column("land.class", classes).unwrap();
    let numbers = rows.iter().map(|row| row.number);
    section.column("land.number", numbers).unwrap();
    let areas = rows.iter().map(|row| row.area);
    section.column("land.area", areas).unwrap();
    section.finish().unwrap();
}

fn write(tables: &Tables, writer: &mut Writer<Vec<u8>>) {
    let rows = &tables.units;
    let mut section = writer.section("rural-units", 1).unwrap();
    section.table(row_count(rows.len()), 2).unwrap();
    let ids = rows.iter().map(|row| row.0);
    section.column("rural-units.id", ids).unwrap();
    let features = rows.iter().map(|row| row.1);
    section.column("rural-units.feature", features).unwrap();
    section.finish().unwrap();

    let rows = &tables.land;
    let mut section = writer.section("rural-land", 1).unwrap();
    section.table(row_count(rows.len()), 3).unwrap();
    let units = rows.iter().map(|row| row.0);
    section.column("unit", units).unwrap();
    let kinds = rows.iter().map(|row| row.1);
    section.column("kind", kinds).unwrap();
    let areas = rows.iter().map(|row| row.2);
    section.column("area", areas).unwrap();
    section.finish().unwrap();

    let rows = &tables.households;
    let mut section = writer.section("rural-households", 1).unwrap();
    section.table(row_count(rows.len()), 3).unwrap();
    let units = rows.iter().map(|row| row.0);
    section.column("unit", units).unwrap();
    let classes = rows.iter().map(|row| row.1);
    section.column("class", classes).unwrap();
    let numbers = rows.iter().map(|row| row.2);
    section.column("number", numbers).unwrap();
    section.finish().unwrap();

    write_people(&tables.people, writer);
    write_holdings(&tables.holdings, writer);
}

/// The numbers in every band of age of `run`, given the band, the women and the men of those with
/// anybody in them.
fn bands(run: &Run, numbers: &[(usize, u32, u32)]) -> Vec<BandRow> {
    let count = AgeBands::read(&run.ruleset).starts().len();
    let mut bands = vec![BandRow { female: 0, male: 0 }; count];
    for &(band, female, male) in numbers {
        bands[band] = BandRow { female, male };
    }
    bands
}

/// The small town of the fixtures with two rural units, whose rows are added in another order than
/// that of the tables. One holding of land is held of a holding of land in the other unit, and that
/// of a holding of the whole of a unit.
fn some_units() -> Run {
    let mut run = town_run();
    let features = features_in_order(&run.place.region.rural_units);
    let standing = Standing::Ordinary {
        class: 0,
        grade: None,
    };
    let household = run.population.add_household(standing);
    let whole = run.holdings.add(HoldingRow {
        feature: None,
        object: Object::RuralUnit(features[1]),
        tenure: 1,
        superior: None,
        holder: None,
    });
    let land = |kind, area| LandRow { kind, area };
    let first = vec![land(2, 900), land(0, 1 << 40)];
    let first = run.rural.add(features[1], first);
    let second = run.rural.add(features[0], vec![land(3, 0)]);
    let class = |class, number| ClassRow { class, number };
    let rural = &mut run.rural;
    rural.add_households(first, vec![class(5, 12), class(1, 3)]);
    rural.add_households(second, vec![class(0, 0)]);

    let serf = [1, 0, 0, 0, 0, 0];
    let people = [
        (second, [2, 0, 0, 0, 0, 0], Some(0), vec![(2, 8, 9)]),
        (first, serf, Some(0), vec![(0, 1, 1)]),
        (first, serf, None, vec![(1, 0, 6), (3, 7, 0)]),
        // Nobody is left of these.
        (first, [0; 6], Some(0), vec![]),
        (first, [0; 6], None, vec![(0, 4, 5)]),
    ];
    for (unit, statuses, bond, numbers) in people {
        let bands = bands(&run, &numbers);
        run.rural.add_people(unit, statuses, bond, bands);
    }

    let holding = LandHoldingRow {
        kind: 2,
        tenure: 3,
        superior: None,
        holder: Some(LandHolder::One(Holder::Household(household))),
        number: 1,
        area: 500,
    };
    run.rural.add_holdings(second, vec![holding]);
    let holding = LandHoldingRow {
        kind: 0,
        tenure: 4,
        superior: Some(LandSuperior::Holding(whole)),
        holder: Some(LandHolder::Class(5)),
        number: 8,
        area: 4000,
    };
    let superior = run.rural.add_holdings(first, vec![holding])[0];
    let holding = LandHoldingRow {
        kind: 3,
        tenure: 0,
        superior: None,
        holder: None,
        number: 2,
        area: 0,
    };
    run.rural.add_holdings(second, vec![holding]);
    let superior = LandSuperior::Land(superior);
    run.rural.set_superior(second, 0, superior);
    run
}

/// Saves `rural` as the rural units of `run`.
fn save(rural: &RuralUnits, run: &Run, writer: &mut Writer<Vec<u8>>) -> io::Result<()> {
    let features = &run.place.region.rural_units;
    rural.save(
        features,
        &run.population,
        &run.actors,
        &run.holdings,
        writer,
    )
}

/// Loads rural units from a file of their tables, into what `run` has besides them.
fn load(file: &[u8], run: &Run) -> Result<RuralUnits, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let rural = RuralUnits::load(
        &mut reader,
        &Identifiers::of(run),
        &run.ruleset,
        &run.place.region.rural_units,
        &run.population,
        &run.actors,
        &run.holdings,
    )?;
    reader.end()?;
    Ok(rural)
}

#[test]
fn rural_units_have_the_rows_that_are_specified_and_come_back() {
    let run = some_units();
    let digest = |rural: &RuralUnits| {
        let features = &run.place.region.rural_units;
        let mut digest = Digest::default();
        let (population, actors) = (&run.population, &run.actors);
        rural.add_to_digest(features, population, actors, &run.holdings, &mut digest);
        digest
    };
    let file = file_of(|writer| save(&run.rural, &run, writer).unwrap());
    assert_eq!(file, file_of(|writer| write(&tables(), writer)));

    let mut loaded = load(&file, &run).unwrap();
    assert_eq!(digest(&loaded), digest(&run.rural));
    let again = file_of(|writer| save(&loaded, &run, writer).unwrap());
    assert_eq!(again, file);
    // What is added next gets the identifiers that it would have had.
    let (_, unit) = loaded.units().index().iter().last().unwrap();
    let (_, holding) = loaded.holdings_of(unit).last().unwrap();
    let added = loaded.add_holdings(unit, vec![holding]);
    assert_eq!(added[0].get(), LAND_HOLDING + 4);
    let feature = features_in_order(&run.place.region.rural_units)[0];
    let added = loaded.add(feature, Vec::new());
    assert_eq!(loaded.units().id(added).unwrap().get(), UNIT + 3);
}

/// One change to the rows.
type Change = fn(&mut Tables);

/// Reads the tables with one change each, and checks where the error is and what it says.
#[test]
fn a_rural_unit_that_breaks_a_rule_is_refused() {
    let cases: [(Change, &str); 32] = [
        (
            |tables| tables.units[1].0 = UNIT + 1,
            "`rural-units`, column `rural-units.id`, row 1: the identifier is not after that of \
             the row before",
        ),
        (
            |tables| tables.units[1].1 = 0,
            "`rural-units`, column `rural-units.feature`, row 1: the value is missing",
        ),
        (
            |tables| tables.units[1].1 = 3,
            "`rural-units`, column `rural-units.feature`, row 1: the place has no feature 2",
        ),
        (
            |tables| tables.land[0].0 = 0,
            "`rural-land`, column `unit`, row 0: the value is missing",
        ),
        (
            |tables| tables.land[2].0 = UNIT + 3,
            "`rural-land`, column `unit`, row 2: 0x7000000000003 is not a given RuralUnit \
             identifier",
        ),
        (
            |tables| tables.land[1].1 = 1,
            "`rural-land`, column `unit`, row 1: the row is not after the row before",
        ),
        (
            |tables| tables.land.swap(1, 2),
            "`rural-land`, column `unit`, row 2: the row is not after the row before",
        ),
        (
            |tables| tables.land[0].1 = 0,
            "`rural-land`, column `kind`, row 0: the value is missing",
        ),
        (
            |tables| tables.land[2].1 = 5,
            "`rural-land`, column `kind`, row 2: there is no kind of land 4",
        ),
        (
            |tables| tables.households[1].1 = 2,
            "`rural-households`, column `unit`, row 1: the row is not after the row before",
        ),
        (
            |tables| tables.households[0].1 = 0,
            "`rural-households`, column `class`, row 0: the value is missing",
        ),
        (
            |tables| tables.households[1].1 = 7,
            "`rural-households`, column `class`, row 1: there is no class 6",
        ),
        (
            |tables| tables.people[4].0 = UNIT + 3,
            "`rural-people`, column `unit`, row 4: 0x7000000000003 is not a given RuralUnit \
             identifier",
        ),
        (
            |tables| tables.people[2].3 = 1,
            "`rural-people`, column `unit`, row 2: the row is not after the row before",
        ),
        (
            |tables| tables.people.swap(2, 3),
            "`rural-people`, column `unit`, row 3: the row is not after the row before",
        ),
        (
            |tables| tables.people[0].1[5] = 1,
            "`rural-people`, column `statuses`, row 0: there is no status 1 in dimension 5",
        ),
        (
            |tables| tables.people[4].1[0] = 3,
            "`rural-people`, column `statuses`, row 4: there is no status 3 in dimension 0",
        ),
        (
            |tables| tables.people[3].2 = 2,
            "`rural-people`, column `bond`, row 3: there is no bond 1",
        ),
        (
            |tables| tables.people[2].3 = 200,
            "`rural-people`, column `band`, row 2: there is no band of age 200",
        ),
        (
            |tables| tables.people[2].4 = 0,
            "`rural-people`, column `female`, row 2: nobody is in the band",
        ),
        (
            |tables| tables.holdings[2].id = LAND_HOLDING + 2,
            "`land`, column `land.id`, row 2: the identifier is not after that of the row before",
        ),
        (
            |tables| tables.holdings[1].unit = 0,
            "`land`, column `land.unit`, row 1: the value is missing",
        ),
        (
            |tables| tables.holdings[1].kind = 5,
            "`land`, column `land.kind`, row 1: there is no kind of land 4",
        ),
        (
            |tables| tables.holdings[1].tenure = 0,
            "`land`, column `land.tenure`, row 1: the value is missing",
        ),
        (
            |tables| tables.holdings[1].tenure = 16,
            "`land`, column `land.tenure`, row 1: there is no tenure 15",
        ),
        (
            |tables| tables.holdings[1].superior = HOLDING + 2,
            "`land`, column `land.superior`, row 1: 0x6000000000002 is not a given Holding \
             identifier",
        ),
        (
            |tables| tables.holdings[1].superior = LAND_HOLDING + 2,
            "`land`, column `land.superior`, row 1: the holding is held of itself",
        ),
        (
            |tables| {
                tables.holdings.remove(1);
            },
            "`land`, column `land.superior`, row 0: there is no row with the identifier",
        ),
        (
            |tables| tables.holdings[2].superior = UNIT + 1,
            "`land`, column `land.superior`, row 2: 0x7000000000001 is not the identifier of a \
             holding",
        ),
        (
            |tables| tables.holdings[0].holder = DWELLING + 1,
            "`land`, column `land.holder`, row 0: 0x3000000000001 is not the identifier of a \
             household or an actor",
        ),
        (
            |tables| tables.holdings[1].class = 7,
            "`land`, column `land.class`, row 1: there is no class 6",
        ),
        (
            |tables| tables.holdings[0].class = 1,
            "`land`, column `land.class`, row 0: a holding of land has one holder or a class, and \
             not both",
        ),
    ];
    let run = some_units();
    for (change, message) in cases {
        let mut tables = tables();
        change(&mut tables);
        let error = load(&file_of(|writer| write(&tables, writer)), &run);
        let error = error.err().expect(message).to_string();
        let expected = format!("section {message} (written by version 1 of the game)");
        assert_eq!(error, expected);
    }
}

/// Makes the ruleset of `run` have the bands of age that begin at each age below `count`, which
/// has to be above every other age in it.
fn with_bands(run: &mut Run, count: u32) {
    let ruleset = Arc::make_mut(&mut run.ruleset);
    let rates = &mut ruleset.mechanisms.population.vital_rates;
    let births = |age| FertilityBand {
        age: Number::new(age),
        births: Number::new(100),
    };
    rates.fertility.bands = (0..count).map(births).collect();
    assert_eq!(AgeBands::read(ruleset).starts().len(), count as usize);
}

/// The statuses of as many different sets of people, in order. Most are none of the ruleset's.
fn many_statuses(sets: u32) -> impl Iterator<Item = [u8; 6]> {
    (0..sets).map(|set| {
        let [a, b, c, d] = set.to_be_bytes();
        [0, 0, a, b, c, d]
    })
}

#[test]
fn people_who_would_take_too_much_room_are_refused() {
    let refused = |bands, sets| {
        let mut run = some_units();
        with_bands(&mut run, bands);
        let mut tables = tables();
        // There is no unit 0, which is found once the room has been checked.
        let rows = many_statuses(sets).map(|statuses| (0, statuses, 0, 0, 1, 0));
        tables.people = rows.collect();
        let file = file_of(|writer| write(&tables, writer));
        load(&file, &run).err().unwrap().to_string()
    };
    let error = |place: &str| {
        format!("section `rural-people`, column {place} (written by version 1 of the game)")
    };
    let most = 33_554_432 / 128;
    assert_eq!(
        refused(128, most),
        error("`unit`, row 0: the value is missing")
    );
    assert_eq!(
        refused(128, most + 1),
        error("`unit`, row 262144: the rural units have too many sets of people")
    );
    assert_eq!(
        refused(129, 1),
        error("`band`, row 0: the ruleset has too many bands of age")
    );
}

#[test]
fn people_whom_a_snapshot_would_not_take_are_not_saved() {
    let mut run = some_units();
    let numbers = bands(&run, &[(0, 1, 0)]);
    let count = u32::try_from(numbers.len()).unwrap();
    let rural = &mut run.rural;
    let mut shared = Group::default();
    rural.bands.extend(&mut shared, numbers);
    let (_, unit) = rural.units.index().iter().last().unwrap();
    // The sets are alike in their numbers, so they can share them.
    let sets = many_statuses(33_554_432 / count + 1);
    let sets = sets.map(|statuses| PeopleRow {
        statuses,
        bond: None,
        bands: shared,
    });
    let group = &mut rural.units.columns_mut().people[unit.slot()];
    *group = Group::default();
    rural.people.extend(group, sets.collect());
    let mut writer = Writer::start(Vec::new(), "1").unwrap();
    let error = save(&run.rural, &run, &mut writer).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}

#[test]
#[should_panic(expected = "a holding is not held of itself")]
fn a_holding_of_land_is_not_made_to_be_held_of_itself() {
    let mut run = some_units();
    let (_, unit) = run.rural.units().index().iter().next().unwrap();
    let (id, _) = run.rural.holdings_of(unit).next().unwrap();
    run.rural.set_superior(unit, 0, LandSuperior::Land(id));
}

#[test]
#[should_panic(expected = "a rural unit has two rows alike")]
fn a_kind_of_land_that_a_unit_has_twice_is_not_saved() {
    let mut run = town_run();
    let feature = features_in_order(&run.place.region.rural_units)[0];
    let land = LandRow { kind: 0, area: 1 };
    run.rural.add(feature, vec![land.clone(), land]);
    let _ = file_of(|writer| save(&run.rural, &run, writer).unwrap());
}
