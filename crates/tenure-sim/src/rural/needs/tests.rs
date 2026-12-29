//! Tests of who eats alike in a rural unit, in the small town of the fixtures.
//!
//! Its ruleset has an infant consume 200 thousandths of what a man does, a child 500 and a woman
//! 800. Its classes are the great, notables, artisans, smallholders, labourers and the poor.

use super::*;
use crate::fixtures::town_run;
use crate::holdings::HoldingRow;
use crate::needs::DailyNeed;
use crate::population::{Household, PersonRow, Relation};
use crate::rural::{BandRow, ClassRow, LandHoldingRow, LandRow, LandSuperior};
use crate::snapshot::features_in_order;
use crate::step::Run;

const NOTABLE: u8 = 1;
const SMALLHOLDER: u8 = 3;
const LABOURER: u8 = 4;
const POOR: u8 = 5;

/// A run with a rural unit that has 90 hectares of its first kind of land and nobody in it.
fn run_with_unit() -> (Run, Handle<RuralUnit>) {
    let mut run = town_run();
    let feature = features_in_order(&run.place().region.rural_units)[0];
    let land = LandRow {
        kind: 0,
        area: 900_000,
    };
    let unit = run.rural.add(feature, vec![land]);
    (run, unit)
}

/// Adds people to a unit: so many infants, children, women and men.
fn add_people(run: &mut Run, unit: Handle<RuralUnit>, bond: Option<u8>, people: [u32; 4]) {
    let starts = AgeBands::read(run.ruleset());
    let starts = starts.starts();
    let mut bands = vec![BandRow { female: 0, male: 0 }; starts.len()];
    let [infants, children, women, men] = people;
    let at = |age: u32| starts.iter().rposition(|&start| start <= age).unwrap();
    bands[at(0)].male = infants;
    bands[at(5)].female = children;
    bands[at(30)] = BandRow {
        female: women,
        male: men,
    };
    run.rural.add_people(unit, [0; MAX_DIMENSIONS], bond, bands);
}

fn add_households(run: &mut Run, unit: Handle<RuralUnit>, classes: &[(u8, u32)]) {
    let rows = classes.iter();
    let rows = rows.map(|&(class, number)| ClassRow { class, number });
    run.rural.add_households(unit, rows.collect());
}

/// Adds a household of the city of a class, and of a grade in it, with a head who has some
/// statuses.
fn add_master(run: &mut Run, class: u8, grade: Option<u8>, statuses: [u8; 6]) -> Handle<Household> {
    let household = run
        .population
        .add_household(Standing::Ordinary { class, grade });
    let head = PersonRow {
        born: -20_000,
        sex: Sex::Male,
        relation: Relation::Head,
        statuses,
        occupation: None,
        kept_by: None,
    };
    run.population.add_person(household, head).unwrap();
    household
}

/// Adds a holding of so many square metres of a unit's land.
fn add_land(run: &mut Run, unit: Handle<RuralUnit>, holder: Option<LandHolder>, area: u32) {
    let holding = LandHoldingRow {
        kind: 0,
        tenure: 0,
        superior: None,
        holder,
        number: 1,
        area,
    };
    run.rural.add_holdings(unit, vec![holding]);
}

/// Adds a holding of the whole of a unit.
fn add_whole(
    run: &mut Run,
    unit: Handle<RuralUnit>,
    superior: Option<Handle<crate::holdings::Holding>>,
    holder: Option<Holder>,
) -> Handle<crate::holdings::Holding> {
    let feature = run.rural.units().table().get(unit).unwrap().feature;
    run.holdings.add(HoldingRow {
        feature: None,
        object: Object::RuralUnit(feature),
        tenure: 0,
        superior,
        holder,
    })
}

/// The class of each diet in a unit, and what those who have it consume.
fn eaters(run: &Run, unit: Handle<RuralUnit>) -> Vec<(u8, u64)> {
    let eaters = all_eaters(run, unit).into_iter();
    eaters
        .map(|eaters| (eaters.diet.class, eaters.equivalents))
        .collect()
}

fn all_eaters(run: &Run, unit: Handle<RuralUnit>) -> Vec<Eaters> {
    let diets = Diets::read(run.ruleset(), &NeedRules::read(run.ruleset()));
    let masters = Masters::read(&run.rural, &run.holdings);
    diets.of_unit(&run.rural, &run.population, &masters, unit)
}

#[test]
fn the_classes_of_a_unit_share_its_people_by_their_households() {
    let (mut run, unit) = run_with_unit();
    add_people(&mut run, unit, None, [3, 4, 7, 10]);
    assert_eq!(eaters(&run, unit), [(POOR, 18_200)]);
    add_households(&mut run, unit, &[(SMALLHOLDER, 3), (LABOURER, 4)]);
    // They consume 600, 2,000, 5,600 and 10,000. Three sevenths are 7,800.
    assert_eq!(
        eaters(&run, unit),
        [(SMALLHOLDER, 7800), (LABOURER, 10_400)]
    );

    // What does not divide is lost to nobody.
    add_households(&mut run, unit, &[(POOR, 4)]);
    let parts = eaters(&run, unit);
    assert_eq!(parts, [(SMALLHOLDER, 4963), (LABOURER, 6618), (POOR, 6619)]);
    assert_eq!(parts.iter().map(|&(_, part)| part).sum::<u64>(), 18_200);
}

#[test]
fn a_unit_without_people_has_nobody_who_eats() {
    let (mut run, unit) = run_with_unit();
    assert!(eaters(&run, unit).is_empty());
    add_households(&mut run, unit, &[(SMALLHOLDER, 3)]);
    assert!(eaters(&run, unit).is_empty());
}

#[test]
fn people_under_a_bond_eat_as_the_household_that_holds_the_unit_does() {
    let (mut run, unit) = run_with_unit();
    add_people(&mut run, unit, Some(0), [0, 0, 0, 10]);
    let statuses = [1, 0, 0, 0, 0, 0];
    let master = add_master(&mut run, 0, Some(1), statuses);
    let lord = add_whole(&mut run, unit, None, None);
    // Nobody is their master.
    assert_eq!(eaters(&run, unit), [(POOR, 10_000)]);
    // The master is the one with nothing held of them.
    let holder = Some(Holder::Household(master));
    add_whole(&mut run, unit, Some(lord), holder);
    let expected = Eaters {
        diet: Diet {
            class: 0,
            grade: Some(1),
            head: statuses,
        },
        equivalents: 10_000,
    };
    assert_eq!(all_eaters(&run, unit), [expected]);

    // A tenant of the estate's land is no master of theirs.
    let tenant = add_master(&mut run, NOTABLE, None, [0; 6]);
    let tenant = LandHolder::One(Holder::Household(tenant));
    add_land(&mut run, unit, Some(tenant), 300_000);
    assert_eq!(all_eaters(&run, unit), [expected]);
}

#[test]
fn people_under_a_bond_are_divided_among_those_who_hold_the_land() {
    let (mut run, unit) = run_with_unit();
    add_people(&mut run, unit, Some(0), [0, 0, 0, 10]);
    add_people(&mut run, unit, None, [0, 0, 0, 4]);
    add_households(&mut run, unit, &[(SMALLHOLDER, 1)]);
    let master = add_master(&mut run, NOTABLE, None, [0; 6]);
    let master = LandHolder::One(Holder::Household(master));
    add_land(&mut run, unit, Some(master), 400_000);
    add_land(
        &mut run,
        unit,
        Some(LandHolder::Class(SMALLHOLDER)),
        200_000,
    );
    // The land that nobody holds is not counted, and that in a holding without a holder is.
    let parts = [(NOTABLE, 6666), (SMALLHOLDER, 4000 + 3334)];
    assert_eq!(eaters(&run, unit), parts);
    add_land(&mut run, unit, None, 200_000);
    let parts = [(NOTABLE, 5000), (SMALLHOLDER, 4000 + 2500), (POOR, 2500)];
    assert_eq!(eaters(&run, unit), parts);
}

#[test]
fn a_master_counts_by_the_land_that_is_worked_for_them() {
    let (mut run, unit) = run_with_unit();
    add_people(&mut run, unit, Some(0), [0, 0, 0, 9]);
    let owner = add_master(&mut run, NOTABLE, None, [0; 6]);
    let owner = LandHolder::One(Holder::Household(owner));
    add_land(&mut run, unit, Some(owner), 300_000);
    let (owned, _) = run.rural.holdings_of(unit).next().unwrap();
    let tenant = add_master(&mut run, LABOURER, None, [0; 6]);
    let tenant = LandHoldingRow {
        kind: 0,
        tenure: 0,
        superior: Some(LandSuperior::Land(owned)),
        holder: Some(LandHolder::One(Holder::Household(tenant))),
        number: 1,
        area: 100_000,
    };
    run.rural.add_holdings(unit, vec![tenant]);
    assert_eq!(eaters(&run, unit), [(NOTABLE, 6000), (LABOURER, 3000)]);
}

#[test]
fn the_people_of_a_unit_need_what_a_household_that_consumes_as_much_does() {
    let (mut run, unit) = run_with_unit();
    add_people(&mut run, unit, None, [0, 0, 5, 6]);
    add_households(&mut run, unit, &[(LABOURER, 2)]);
    let rules = NeedRules::read(run.ruleset());
    let [Eaters { diet, equivalents }] = all_eaters(&run, unit)[..] else {
        panic!("they all eat alike");
    };
    let mut needs = Vec::new();
    rules.of_diet(&diet, equivalents, &mut needs);
    let adult = |sex| PersonRow {
        born: -10_958,
        sex,
        relation: Relation::Dependant,
        statuses: [0; 6],
        occupation: None,
        kept_by: None,
    };
    let people = [vec![adult(Sex::Female); 5], vec![adult(Sex::Male); 6]].concat();
    let standing = Standing::Ordinary {
        class: LABOURER,
        grade: None,
    };
    let mut expected: Vec<DailyNeed<'_>> = Vec::new();
    rules.of_household(standing, &diet.head, people, 0, &mut expected);
    assert!(!needs.is_empty());
    assert_eq!(needs, expected);
}
