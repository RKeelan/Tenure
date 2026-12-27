//! Tests of households, dwellings and people in snapshots.

use tenure_core::table::Handle;

use super::*;
use crate::digest::Digest;
use crate::fixtures::town_run;
use crate::population::{Dwelling, Household, PersonId};
use crate::snapshot::tests::file_of;
use crate::step::Run;

/// The numbers of the first identifiers of households, people and dwellings, less one.
const HOUSEHOLD: u64 = 1 << 48;
const PERSON: u64 = 2 << 48;
const DWELLING: u64 = 3 << 48;

/// The rows of the three tables, right or wrong, as the specification has them.
struct Tables {
    /// Identifier, class, grade and kind of institutional household.
    households: Vec<(u64, u16, u16, u16)>,
    /// Identifier, feature and household.
    dwellings: Vec<(u64, u32, u64)>,
    people: Vec<SavedPerson>,
}

#[derive(Default)]
struct SavedPerson {
    id: u64,
    household: u64,
    born: i32,
    sex: u8,
    relation: u8,
    statuses: [u8; 6],
    occupation: u16,
    kept_by: u16,
}

impl Tables {
    /// What [`small_town`] is saved as.
    fn of_small_town() -> Self {
        let person = |id, household, born, sex, relation| SavedPerson {
            id: PERSON + id,
            household: HOUSEHOLD + household,
            born,
            sex,
            relation,
            ..SavedPerson::default()
        };
        Self {
            households: vec![
                (HOUSEHOLD + 1, 1, 2, 0),
                (HOUSEHOLD + 3, 0, 0, 3),
                (HOUSEHOLD + 4, 2, 0, 0),
            ],
            dwellings: vec![
                (DWELLING + 1, 4, HOUSEHOLD + 1),
                (DWELLING + 2, 1, 0),
                (DWELLING + 3, 2, HOUSEHOLD + 4),
            ],
            people: vec![
                person(4, 1, -900, 1, 0),
                person(2, 1, -12_000, 0, 1),
                SavedPerson {
                    statuses: [2, 0, 1, 0, 0, 0],
                    occupation: 23,
                    kept_by: 11,
                    ..person(3, 1, 5, 0, 4)
                },
                person(5, 3, i32::MIN, 1, 0),
                person(6, 3, 100, 0, 4),
            ],
        }
    }

    fn write(&self, writer: &mut Writer<Vec<u8>>) {
        let rows = &self.households;
        let mut section = writer.section("households", 1).unwrap();
        section.table(row_count(rows.len()), 4).unwrap();
        let ids = rows.iter().map(|row| row.0);
        section.column("households.id", ids).unwrap();
        let classes = rows.iter().map(|row| row.1);
        section.column("households.class", classes).unwrap();
        let grades = rows.iter().map(|row| row.2);
        section.column("households.grade", grades).unwrap();
        let kinds = rows.iter().map(|row| row.3);
        section.column("households.institution", kinds).unwrap();
        section.finish().unwrap();

        let rows = &self.dwellings;
        let mut section = writer.section("dwellings", 1).unwrap();
        section.table(row_count(rows.len()), 3).unwrap();
        let ids = rows.iter().map(|row| row.0);
        section.column("dwellings.id", ids).unwrap();
        let features = rows.iter().map(|row| row.1);
        section.column("dwellings.feature", features).unwrap();
        let households = rows.iter().map(|row| row.2);
        section.column("dwellings.household", households).unwrap();
        section.finish().unwrap();

        let rows = &self.people;
        let mut section = writer.section("people", 1).unwrap();
        section.table(row_count(rows.len()), 8).unwrap();
        let ids = rows.iter().map(|row| row.id);
        section.column("people.id", ids).unwrap();
        let households = rows.iter().map(|row| row.household);
        section.column("people.household", households).unwrap();
        let born = rows.iter().map(|row| row.born);
        section.column("people.born", born).unwrap();
        let sexes = rows.iter().map(|row| row.sex);
        section.column("people.sex", sexes).unwrap();
        let relations = rows.iter().map(|row| row.relation);
        section.column("people.relation", relations).unwrap();
        let statuses = rows.iter().map(|row| row.statuses);
        section.column("people.statuses", statuses).unwrap();
        let occupations = rows.iter().map(|row| row.occupation);
        section.column("people.occupation", occupations).unwrap();
        let kept_by = rows.iter().map(|row| row.kept_by);
        section.column("people.kept-by", kept_by).unwrap();
        section.finish().unwrap();
    }
}

/// The small town of the fixtures after a few changes, so that the slots and the order in groups
/// are not those of the identifiers: a household has ended, another has taken its slot, a son has
/// succeeded his father, and a daughter has moved to another household.
fn small_town() -> Run {
    let mut run = town_run();
    let features: Vec<_> = features_in_order(&run.place.dwellings);
    assert_eq!(features.len(), 4);
    let population = &mut run.population;
    let person = |born, sex, relation| PersonRow {
        born,
        sex,
        relation,
        statuses: [0; MAX_DIMENSIONS],
        occupation: None,
        kept_by: None,
    };
    let ordinary = |class, grade| Standing::Ordinary { class, grade };

    let [family, ending, chapter] = [
        ordinary(0, Some(1)),
        ordinary(4, None),
        Standing::Institution { kind: 2 },
    ]
    .map(|standing| population.add_household(standing));
    let add = |population: &mut Population, household, person| -> PersonId {
        population.add_person(household, person).unwrap()
    };
    let father = add(
        population,
        family,
        person(-20_000, Sex::Male, Relation::Head),
    );
    add(
        population,
        family,
        person(-12_000, Sex::Female, Relation::Spouse),
    );
    let servant = PersonRow {
        statuses: [2, 0, 1, 0, 0, 0],
        occupation: Position::new(22),
        kept_by: Position::new(10),
        ..person(5, Sex::Female, Relation::Dependant)
    };
    add(population, family, servant);
    let son = add(population, family, person(-900, Sex::Male, Relation::Child));
    population.make_head(son, Relation::Kin).unwrap();
    population.remove_person(father).unwrap();
    add(
        population,
        chapter,
        person(i32::MIN, Sex::Male, Relation::Head),
    );
    let daughter = add(
        population,
        family,
        person(100, Sex::Female, Relation::Child),
    );
    let moved = population.move_person(daughter, chapter, Relation::Dependant);
    moved.unwrap();

    let homes: [Handle<Dwelling>; 3] =
        [3, 0, 1].map(|feature: usize| population.add_dwelling(features[feature]));
    population.set_home(family, Some(homes[0])).unwrap();
    population.set_home(ending, Some(homes[2])).unwrap();
    population.remove_household(ending).unwrap();
    let new: Handle<Household> = population.add_household(ordinary(1, None));
    assert_eq!(new.slot(), ending.slot());
    population.set_home(new, Some(homes[2])).unwrap();
    run
}

/// Loads a population from a file of its three tables, into what `run` has besides it.
fn load(file: &[u8], run: &Run) -> Result<Population, SnapshotError> {
    let mut reader = Reader::open(file, u64::MAX)?;
    let identifiers = Identifiers::of(run);
    let features = &run.place.dwellings;
    let population = Population::load(&mut reader, &identifiers, &run.ruleset, features)?;
    reader.end()?;
    Ok(population)
}

fn digest(population: &Population, run: &Run) -> Digest {
    let mut digest = Digest::default();
    population.add_to_digest(&run.place.dwellings, &mut digest);
    digest
}

#[test]
fn a_population_has_the_rows_that_are_specified_and_comes_back() {
    let run = small_town();
    let save = |population: &Population| {
        file_of(|writer| population.save(&run.place.dwellings, writer).unwrap())
    };
    let file = save(&run.population);
    let tables = Tables::of_small_town();
    assert_eq!(file, file_of(|writer| tables.write(writer)));

    let mut loaded = load(&file, &run).unwrap();
    assert_eq!(digest(&loaded, &run), digest(&run.population, &run));
    assert_eq!(save(&loaded), file);
    // Each person's address and each household's home are right again.
    for (id, household) in loaded.households().index().iter() {
        for (position, (person, _)) in loaded.members(household).enumerate() {
            let address = loaded.address(person).unwrap();
            assert_eq!((address.household, address.position), (household, position));
        }
        let old = run.population.households();
        let home = |population: &Population, household| {
            let home = population.households().table().get(household).unwrap().home;
            home.map(|home| population.dwellings().id(home).copied().unwrap())
        };
        let old_home = home(&run.population, old.handle(id).unwrap());
        assert_eq!(home(&loaded, household), old_home);
    }
    // What is added next gets the identifier that it would have had.
    let next = loaded.add_household(Standing::Institution { kind: 0 });
    assert_eq!(loaded.households().id(next).unwrap().get(), HOUSEHOLD + 5);
}

#[test]
fn a_population_with_nobody_in_it_comes_back() {
    let run = town_run();
    let file = file_of(|writer| {
        let population = Population::default();
        population.save(&run.place.dwellings, writer).unwrap();
    });
    let loaded = load(&file, &run).unwrap();
    assert!(loaded.households().is_empty());
    assert_eq!(loaded.person_count(), 0);
}

/// One change to the tables.
type Change = fn(&mut Tables);

/// Reads the tables of the small town with one change each, and checks where the error is and what
/// it says.
fn check_refused(cases: &[(Change, &str)]) {
    let run = small_town();
    for (change, message) in cases {
        let mut tables = Tables::of_small_town();
        change(&mut tables);
        let error = load(&file_of(|writer| tables.write(writer)), &run);
        let error = error.err().expect(message).to_string();
        assert_eq!(
            error,
            format!("{message} (written by version 1 of the game)")
        );
    }
}

#[test]
fn a_household_that_breaks_a_rule_is_refused() {
    check_refused(&[
        (
            |tables| tables.households[0].0 = PERSON + 1,
            "section `households`, column `households.id`, row 0: 0x2000000000001 is not a given \
             Household identifier",
        ),
        (
            |tables| tables.households[2].0 = HOUSEHOLD + 5,
            "section `households`, column `households.id`, row 2: 0x1000000000005 is not a given \
             Household identifier",
        ),
        (
            |tables| tables.households[1].0 = HOUSEHOLD + 1,
            "section `households`, column `households.id`, row 1: the identifier is not after that \
             of the row before",
        ),
        (
            |tables| tables.households.swap(0, 1),
            "section `households`, column `households.id`, row 1: the identifier is not after that \
             of the row before",
        ),
        (
            |tables| tables.households[2].1 = 7,
            "section `households`, column `households.class`, row 2: there is no class 6",
        ),
        (
            |tables| tables.households[0].2 = 4,
            "section `households`, column `households.grade`, row 0: there is no grade 3",
        ),
        (
            |tables| tables.households[1].3 = u16::MAX,
            "section `households`, column `households.institution`, row 1: there is no kind of \
             institutional household 65534",
        ),
        (
            |tables| tables.households[1].1 = 1,
            "section `households`, column `households.class`, row 1: a household has either a \
             class or a kind of institutional household",
        ),
        (
            |tables| tables.households[2].1 = 0,
            "section `households`, column `households.class`, row 2: a household has either a \
             class or a kind of institutional household",
        ),
        (
            |tables| tables.households[1].2 = 1,
            "section `households`, column `households.grade`, row 1: an institutional household \
             has no grade",
        ),
    ]);
}

#[test]
fn a_dwelling_that_breaks_a_rule_is_refused() {
    check_refused(&[
        (
            |tables| tables.dwellings[1].0 = DWELLING + 3,
            "section `dwellings`, column `dwellings.id`, row 2: the identifier is not after that \
             of the row before",
        ),
        (
            |tables| tables.dwellings[1].1 = 0,
            "section `dwellings`, column `dwellings.feature`, row 1: the value is missing",
        ),
        (
            |tables| tables.dwellings[0].1 = 5,
            "section `dwellings`, column `dwellings.feature`, row 0: the place has no feature 4",
        ),
        (
            |tables| tables.dwellings[1].2 = HOUSEHOLD + 2,
            "section `dwellings`, column `dwellings.household`, row 1: there is no row with the \
             identifier",
        ),
        (
            |tables| tables.dwellings[1].2 = DWELLING + 1,
            "section `dwellings`, column `dwellings.household`, row 1: 0x3000000000001 is not a \
             given Household identifier",
        ),
        (
            |tables| tables.dwellings[1].2 = HOUSEHOLD + 1,
            "section `dwellings`, column `dwellings.household`, row 1: the household has another \
             home",
        ),
    ]);
}

#[test]
fn a_person_who_breaks_a_rule_is_refused() {
    check_refused(&[
        (
            |tables| tables.people[3].id = PERSON + 7,
            "section `people`, column `people.id`, row 3: 0x2000000000007 is not a given Person \
             identifier",
        ),
        (
            |tables| tables.people[3].id = PERSON + 2,
            "section `people`, column `people.id`, row 3: the person is there twice",
        ),
        (
            |tables| tables.people[1].id = PERSON + 4,
            "section `people`, column `people.id`, row 1: the person is there twice",
        ),
        (
            |tables| tables.people.swap(1, 2),
            "section `people`, column `people.id`, row 2: the identifier is not after that of the \
             row before",
        ),
        (
            |tables| tables.people.swap(0, 3),
            "section `people`, column `people.household`, row 1: the household is before that of \
             the row before",
        ),
        (
            |tables| tables.people[0].household = 0,
            "section `people`, column `people.household`, row 0: the value is missing",
        ),
        (
            |tables| tables.people[3].household = HOUSEHOLD + 2,
            "section `people`, column `people.household`, row 3: there is no row with the \
             identifier",
        ),
        (
            |tables| tables.people[0].relation = 3,
            "section `people`, column `people.relation`, row 0: the first person of a household is \
             its head, and nobody else is",
        ),
        (
            |tables| tables.people[2].relation = 0,
            "section `people`, column `people.relation`, row 2: the first person of a household is \
             its head, and nobody else is",
        ),
        (
            |tables| tables.people[1].relation = 5,
            "section `people`, column `people.relation`, row 1: a relation is from 0 to 4",
        ),
        (
            |tables| tables.people[1].sex = 2,
            "section `people`, column `people.sex`, row 1: a sex is 0 or 1",
        ),
        (
            |tables| tables.people[1].statuses[2] = 2,
            "section `people`, column `people.statuses`, row 1: there is no status 2 in dimension \
             2",
        ),
        (
            |tables| tables.people[1].statuses[3] = 1,
            "section `people`, column `people.statuses`, row 1: there is no status 1 in dimension \
             3",
        ),
        (
            |tables| tables.people[1].occupation = 24,
            "section `people`, column `people.occupation`, row 1: there is no occupation 23",
        ),
        (
            |tables| tables.people[1].kept_by = 12,
            "section `people`, column `people.kept-by`, row 1: there is no bond or term of hire 11",
        ),
    ]);
}
