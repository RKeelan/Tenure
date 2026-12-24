//! Tests of households and people.

use std::collections::BTreeSet;

use tenure_core::random::{Purpose, Seed, Stream};

use super::*;

const LABOURERS: Standing = Standing::Ordinary {
    class: 3,
    grade: None,
};

fn person(born: i32, sex: Sex, relation: Relation) -> PersonRow {
    PersonRow {
        born,
        sex,
        relation,
        statuses: [1, 0, 2, 0, 0, 0],
        occupation: None,
        kept_by: None,
    }
}

/// A couple with two children and a servant, and their identifiers.
fn family(population: &mut Population) -> (Handle<Household>, [PersonId; 5]) {
    let household = population.add_household(LABOURERS);
    let people = [
        person(-14_000, Sex::Male, Relation::Head),
        person(-12_000, Sex::Female, Relation::Spouse),
        person(-3_000, Sex::Female, Relation::Child),
        person(-900, Sex::Male, Relation::Child),
        person(-6_000, Sex::Female, Relation::Dependant),
    ]
    .map(|person| population.add_person(household, person).unwrap());
    (household, people)
}

fn ids(population: &Population, household: Handle<Household>) -> Vec<PersonId> {
    population.members(household).map(|(id, _)| id).collect()
}

fn total(population: &Population) -> u64 {
    let mut digest = Digest::default();
    population.add_to_digest(&Dwellings::default(), &mut digest);
    digest.total()
}

/// Checks that every household's first person, and nobody else, is its head, and that every person
/// is where their address says.
fn check(population: &Population) {
    let mut seen = 0;
    for household in population.households.table().iter() {
        for (position, (id, row)) in population.members(household).enumerate() {
            assert_eq!(row.relation == Relation::Head, position == 0);
            assert_eq!(
                population.address(id),
                Some(PersonAddress {
                    household,
                    position
                })
            );
            seen += 1;
        }
    }
    assert_eq!(seen, population.person_count());
}

#[test]
fn people_are_found_by_household_and_by_identifier() {
    let mut population = Population::default();
    let (household, people) = family(&mut population);
    let (_, neighbours) = family(&mut population);
    assert_eq!(ids(&population, household), people);
    assert_eq!(population.person(people[3]).unwrap().born, -900);
    assert_eq!(population.address(neighbours[1]).unwrap().position, 1);
    assert_eq!(population.households().len(), 2);
    check(&population);
}

#[test]
fn a_position_or_none_takes_a_byte() {
    assert_eq!(size_of::<Option<Position>>(), 1);
    for at in [0, 1, Position::MOST - 1] {
        assert_eq!(Position::new(at).map(Position::get), Some(at));
    }
    for at in [Position::MOST, 256, 511, usize::MAX] {
        assert_eq!(Position::new(at), None);
    }
}

#[test]
fn a_person_takes_up_an_occupation_and_leaves_it() {
    let mut population = Population::default();
    let (household, people) = family(&mut population);
    let weaver = Position::new(4);
    population.set_occupation(people[1], weaver).unwrap();
    let followed = |population: &Population| -> Vec<_> {
        let members = population.members(household);
        members.map(|(_, row)| row.occupation).collect()
    };
    assert_eq!(followed(&population), [None, weaver, None, None, None]);
    population.set_occupation(people[1], None).unwrap();
    assert_eq!(followed(&population), [None; 5]);
    population.remove_person(people[4]).unwrap();
    let refused = population.set_occupation(people[4], weaver);
    assert_eq!(refused, Err(PopulationError::NoPerson));
}

#[test]
fn a_household_splits_and_its_people_stay_who_they_were() {
    let mut population = Population::default();
    let (parents, people) = family(&mut population);
    let daughter = population.person(people[2]).unwrap();
    let new = population.add_household(LABOURERS);
    population
        .move_person(people[2], new, Relation::Head)
        .unwrap();
    population
        .move_person(people[3], new, Relation::Kin)
        .unwrap();
    assert_eq!(ids(&population, new), [people[2], people[3]]);
    assert_eq!(ids(&population, parents), [people[0], people[1], people[4]]);
    assert_eq!(
        population.person(people[2]),
        Some(PersonRow {
            relation: Relation::Head,
            ..daughter
        })
    );
    check(&population);
}

#[test]
fn a_head_is_succeeded_before_leaving() {
    let mut population = Population::default();
    let (household, people) = family(&mut population);
    assert_eq!(
        population.remove_person(people[0]),
        Err(PopulationError::HeadOfOthers)
    );
    population.make_head(people[1], Relation::Spouse).unwrap();
    check(&population);
    let husband = population.remove_person(people[0]).unwrap();
    assert_eq!(husband.relation, Relation::Spouse);
    assert_eq!(population.person(people[0]), None);
    assert_eq!(population.address(people[1]).unwrap().position, 0);
    assert_eq!(population.members(household).count(), 4);
    check(&population);
}

#[test]
fn a_widow_is_no_longer_a_spouse_when_her_child_is_the_head() {
    let mut population = Population::default();
    let (household, people) = family(&mut population);
    let [father, mother, daughter, son, servant] = people;
    population.make_head(daughter, Relation::Kin).unwrap();
    population.remove_person(father).unwrap();
    population.set_relation(mother, Relation::Kin).unwrap();
    population.set_relation(son, Relation::Kin).unwrap();
    let relations: BTreeMap<PersonId, Relation> = population
        .members(household)
        .map(|(id, row)| (id, row.relation))
        .collect();
    assert_eq!(
        relations,
        BTreeMap::from([
            (mother, Relation::Kin),
            (daughter, Relation::Head),
            (son, Relation::Kin),
            (servant, Relation::Dependant),
        ])
    );
    check(&population);
}

#[test]
fn making_the_head_the_head_changes_nothing() {
    let mut population = Population::default();
    let (_, people) = family(&mut population);
    let before = total(&population);
    population.make_head(people[0], Relation::Kin).unwrap();
    assert_eq!(total(&population), before);
}

#[test]
fn a_household_ends_when_its_last_person_is_gone() {
    let mut population = Population::default();
    let household = population.add_household(LABOURERS);
    let last = population
        .add_person(household, person(-20_000, Sex::Male, Relation::Head))
        .unwrap();
    assert_eq!(
        population.remove_household(household),
        Err(PopulationError::HasPeople)
    );
    population.remove_person(last).unwrap();
    let id = population.remove_household(household).unwrap();
    assert_eq!(population.households().handle(&id), None);
    assert_eq!(
        population.remove_household(household),
        Err(PopulationError::NoHousehold)
    );
    // The next household takes the same slot and another identifier.
    let next = population.add_household(LABOURERS);
    assert_eq!(next.slot(), household.slot());
    assert_ne!(population.households().id(next), Some(&id));
    assert_eq!(population.members(household).count(), 0);
}

#[test]
fn a_change_that_is_refused_changes_nothing() {
    use PopulationError::*;

    let mut population = Population::default();
    let (household, people) = family(&mut population);
    let empty = population.add_household(Standing::Institution { kind: 0 });
    let ended = population.add_household(LABOURERS);
    population.remove_household(ended).unwrap();
    let gone = population
        .add_person(household, person(0, Sex::Male, Relation::Child))
        .unwrap();
    population.remove_person(gone).unwrap();
    let before = total(&population);

    let refused = |change: Result<(), PopulationError>, reason| {
        assert_eq!(change, Err(reason));
    };
    let child = person(0, Sex::Male, Relation::Child);
    let head = person(0, Sex::Male, Relation::Head);
    let mut add = |household, row| population.add_person(household, row).map(drop);
    refused(add(ended, head.clone()), NoHousehold);
    refused(add(empty, child), HeadComesFirst);
    refused(add(household, head), HeadComesFirst);
    let mut go = |person, to, relation| population.move_person(person, to, relation);
    refused(go(gone, empty, Relation::Head), NoPerson);
    refused(go(people[0], empty, Relation::Head), HeadOfOthers);
    refused(go(people[1], household, Relation::Kin), AlreadyThere);
    refused(go(people[1], ended, Relation::Head), NoHousehold);
    refused(go(people[1], empty, Relation::Kin), HeadComesFirst);
    refused(population.remove_person(gone).map(drop), NoPerson);
    refused(population.make_head(gone, Relation::Kin), NoPerson);
    refused(
        population.make_head(people[1], Relation::Head),
        HeadComesFirst,
    );
    refused(population.set_relation(gone, Relation::Kin), NoPerson);
    refused(
        population.set_relation(people[0], Relation::Kin),
        HeadComesFirst,
    );
    refused(
        population.set_relation(people[1], Relation::Head),
        HeadComesFirst,
    );

    assert_eq!(total(&population), before);
    check(&population);
    assert_eq!(HasPeople.to_string(), "the household still has people");
}

#[test]
fn the_digest_does_not_depend_on_where_rows_are_stored() {
    let build = |end_early: bool| {
        let mut population = Population::default();
        let (family_home, people) = family(&mut population);
        let ending = population.add_household(LABOURERS);
        if end_early {
            population.remove_household(ending).unwrap();
        }
        let (kept, _) = family(&mut population);
        if !end_early {
            population.remove_household(ending).unwrap();
        }
        // Leaving in either order puts the others in different positions.
        let leaving = if end_early { [1, 2] } else { [2, 1] };
        for index in leaving {
            population.remove_person(people[index]).unwrap();
        }
        let order = ids(&population, family_home);
        (kept.slot(), order, total(&population))
    };
    let (early_slot, early_order, early) = build(true);
    let (late_slot, late_order, late) = build(false);
    assert_ne!(early_slot, late_slot);
    assert_ne!(early_order, late_order);
    assert_eq!(early, late);
}

#[test]
fn every_value_counts_in_the_digest() {
    // Two households, each with a head, and one more person in the first or the second.
    let build = |standing, first_head: &PersonRow, relation, in_second: bool| {
        let mut population = Population::default();
        let homes = [standing, LABOURERS].map(|standing| population.add_household(standing));
        let second_head = person(-8_000, Sex::Male, Relation::Head);
        for (home, head) in homes.into_iter().zip([first_head.clone(), second_head]) {
            population.add_person(home, head).unwrap();
        }
        let other = person(-500, Sex::Male, relation);
        population
            .add_person(homes[usize::from(in_second)], other)
            .unwrap();
        total(&population)
    };
    let head = person(-9_000, Sex::Female, Relation::Head);
    let mut other_status = head.clone();
    other_status.statuses[5] = 1;
    let first = Position::new(0);
    let with_occupation = |occupation| PersonRow {
        occupation,
        ..head.clone()
    };
    let kept_by = |kept_by| PersonRow {
        kept_by,
        ..head.clone()
    };
    let with_standing = |standing| build(standing, &head, Relation::Child, false);
    let with_head = |head: &PersonRow| build(LABOURERS, head, Relation::Child, false);
    let totals = [
        with_standing(LABOURERS),
        with_standing(Standing::Ordinary {
            class: 4,
            grade: None,
        }),
        with_standing(Standing::Ordinary {
            class: 3,
            grade: Some(0),
        }),
        with_standing(Standing::Institution { kind: 3 }),
        with_head(&person(-9_001, Sex::Female, Relation::Head)),
        with_head(&person(-9_000, Sex::Male, Relation::Head)),
        with_head(&other_status),
        with_head(&with_occupation(first)),
        with_head(&with_occupation(Position::new(1))),
        with_head(&kept_by(first)),
        with_head(&kept_by(Position::new(1))),
        build(LABOURERS, &head, Relation::Kin, false),
        build(LABOURERS, &head, Relation::Child, true),
    ];
    assert_eq!(totals.iter().collect::<BTreeSet<_>>().len(), totals.len());
}

/// The digest of a population with a value other than the default in every column. It changes only
/// if the hash, the name of a column or the way a value is written does, any of which would give
/// every saved run another digest.
#[test]
fn the_digest_of_a_fixed_population_is_on_record() {
    let mut population = Population::default();
    family(&mut population);
    for standing in [
        Standing::Ordinary {
            class: 0,
            grade: Some(1),
        },
        Standing::Institution { kind: 2 },
    ] {
        let household = population.add_household(standing);
        population
            .add_person(household, person(-10_000, Sex::Male, Relation::Head))
            .unwrap();
    }
    let mut digest = Digest::default();
    population.add_to_digest(&Dwellings::default(), &mut digest);
    assert_eq!(digest.columns().count(), 12);
    assert_eq!(digest.total(), 1_583_577_550_319_446_107);
}

/// Random births, deaths, moves, new households and ended ones keep every address right and give
/// the same digest each time, and the tables stop growing.
#[test]
fn a_changing_population_stays_consistent() {
    let run = || {
        let mut draws = Stream::new(Seed(11), 0, 0, Purpose(0));
        let mut population = Population::default();
        let mut homes: Vec<Handle<Household>> = Vec::new();
        let mut slots_halfway = 0;
        for step in 0..20_000 {
            let chosen = draws.below(100) as usize;
            let row = person(step, Sex::Female, Relation::Child);
            let Some(&home) = homes.get(chosen) else {
                let home = population.add_household(LABOURERS);
                let head = PersonRow {
                    relation: Relation::Head,
                    ..row
                };
                population.add_person(home, head).unwrap();
                homes.push(home);
                continue;
            };
            let members = ids(&population, home);
            let someone = members[draws.below(members.len() as u64) as usize];
            match draws.below(8) {
                0..3 if members.len() < 8 => {
                    population.add_person(home, row).unwrap();
                }
                3 => {
                    let to = homes[draws.below(homes.len() as u64) as usize];
                    // Refused for a head with others and for the person's own household.
                    let _ = population.move_person(someone, to, Relation::Kin);
                }
                4 => population.make_head(someone, Relation::Kin).unwrap(),
                _ => {
                    if members.len() > 1 && someone == members[0] {
                        population.make_head(members[1], Relation::Kin).unwrap();
                    }
                    population.remove_person(someone).unwrap();
                }
            }
            if population.members(home).next().is_none() {
                population.remove_household(home).unwrap();
                homes.swap_remove(chosen);
            }
            if step % 1_000 == 0 {
                check(&population);
            }
            if step == 10_000 {
                slots_halfway = population.people.slot_count();
            }
        }
        check(&population);
        assert!(population.people.slot_count() <= slots_halfway * 5 / 4);
        assert!(population.households.table().slot_count() <= 100);
        total(&population)
    };
    assert_eq!(run(), run());
}
