use tenure_gen::reference_town::towns::CHECKED_IN;

use super::*;
use crate::populate::plan;
use crate::populate::tests::Town;
use crate::population::Standing;

/// The people of the households of a town, as they are planned.
fn people_of(town: &Town, seed: u64) -> People {
    let layers = town.layers();
    let start = town.start(&layers, seed);
    let plan = plan(start).unwrap();
    people(start, &plan.planned).unwrap()
}

#[test]
fn every_ordinary_household_of_a_reference_town_has_a_family() {
    for checked_in in CHECKED_IN {
        let town = Town::new(checked_in);
        let filled = town.fill(1).unwrap();
        let population = &filled.populated.population;
        let table = population.households().table();
        let mut spouses = 0;
        for household in table.iter() {
            let ordinary = matches!(
                table.get(household).unwrap().standing,
                Standing::Ordinary { .. }
            );
            let members: Vec<_> = population.members(household).map(|(_, row)| row).collect();
            assert_eq!(members.is_empty(), !ordinary);
            assert!(members.iter().all(|person| person.born < 0));
            let spouse = |person: &&PersonRow| person.relation == Relation::Spouse;
            let count = members.iter().filter(spouse).count();
            assert!(count <= 1);
            spouses += count;
        }
        // Everyone who heads a household has married.
        let ordinary = checked_in.dwellings;
        assert_eq!(spouses + filled.populated.widowed, ordinary);
        assert!(filled.populated.widowed * 5 > ordinary);
        assert!(filled.populated.widowed * 5 < ordinary * 3);
    }
}

#[test]
fn the_people_of_a_home_do_not_depend_on_the_other_homes() {
    let town = Town::named("imperial-rome");
    let layers = town.layers();
    let start = town.start(&layers, 1);
    let mut planned = plan(start).unwrap().planned;
    let mut all = people(start, &planned).unwrap();
    // One home is of another class, and another is gone.
    planned[3].options = Options::Classes(vec![0]);
    planned.remove(20);
    all.households.remove(20);
    let changed = people(start, &planned).unwrap();
    assert_eq!(all.households[..3], changed.households[..3]);
    assert_eq!(all.households[4..], changed.households[4..]);
    assert_ne!(
        people_of(&town, 1).households,
        people_of(&town, 2).households
    );
}

#[test]
fn a_ruleset_whose_couples_join_the_husbands_parents_is_refused() {
    let mut town = Town::named("imperial-rome");
    let rates = &mut town.ruleset.mechanisms.population.vital_rates;
    rates.household_formation = HouseholdFormation::UntilDivision;
    let error = town.fill(1).err().unwrap();
    assert_eq!(error, PopulateError::JoinsParents);
    assert!(error.to_string().contains("husband's parents"));
}
