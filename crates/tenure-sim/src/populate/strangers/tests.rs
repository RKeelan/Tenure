use tenure_core::random::Seed;

use super::*;
use crate::populate::families::draws;
use crate::populate::tests::{Town, id};

/// The members of a kind of institutional household of a town's ruleset, and its places.
fn read<'a>(town: &'a Town, kind: &str) -> Institution<'a> {
    let kinds = &town.ruleset.mechanisms.work.institutional_households;
    let kind = kinds.get(kind).unwrap();
    Institution::read(&town.ruleset, kind, [0; MAX_DIMENSIONS]).unwrap()
}

#[test]
fn members_are_of_the_sexes_and_ages_that_their_labour_groups_admit() {
    let town = Town::named("imperial-rome");
    let life = LifeTable::new(&[], 1000);
    let drawn = |kind: &str| -> Vec<_> {
        let institution = read(&town, kind);
        let draw = |at| institution.ages.draw(&life, draws(Seed(1), 7), at);
        (0..400).map(draw).collect()
    };
    let soldiers = drawn("praetorian-cohorts");
    assert!(soldiers.iter().all(|(sex, _)| *sex == Sex::Male));
    // The public slaves may be of any labour group, and so men or women.
    let slaves = drawn("public-slaves");
    let women = slaves.iter().filter(|(sex, _)| *sex == Sex::Female);
    assert!((150..250).contains(&women.count()));
    for (_, age) in soldiers.iter().chain(&slaves) {
        assert!((15..OLDEST).contains(age));
    }
    // With no deaths before the last year of the life table, every age is as likely.
    assert!(slaves.iter().any(|(_, age)| *age > 95));

    // A person whom the document gives may be of a sex that the kind does not admit.
    let institution = read(&town, "praetorian-cohorts");
    let mut stream = draws(Seed(1), 7)(purpose::NAMED_AGE, 0);
    let age = institution.ages.draw_age(&life, &mut stream, Sex::Female);
    assert!((15..OLDEST).contains(&age));
}

#[test]
fn members_have_the_status_of_their_bond_or_one_that_their_kind_names() {
    let town = Town::named("imperial-rome");
    let status = |town: &Town, kind| read(town, kind).statuses[0];
    // Slave is the sixth legal status, freedman the second and peregrine the fourth.
    assert_eq!(status(&town, "public-slaves"), 5);
    assert_eq!(status(&town, "vigiles"), 1);
    assert_eq!(status(&town, "auxiliary-cohort"), 3);
    // Praetorians are citizens, which is the default.
    assert_eq!(status(&town, "praetorian-cohorts"), 0);
}

#[test]
fn places_are_fixed_or_follow_the_people_or_the_establishments() {
    let town = Town::named("imperial-rome");
    let layers = town.layers();
    let start = town.start(&layers, 1);
    let mut institution = read(&town, "public-slaves");
    assert_eq!(institution.places(start, 10_000), 40);
    assert_eq!(institution.places(start, 10), 1);
    let served = Places::PerEstablishment {
        count: 3.into(),
        establishment_kind: id("bakery"),
    };
    institution.places = &served;
    // The town has two bakeries.
    assert_eq!(institution.places(start, 10_000), 6);
    // The places of the emperor's staff depend on a switch, which has its default value.
    let staff = read(&town, "state-staff").places(start, 10_000);
    assert!(staff > 0);
}
