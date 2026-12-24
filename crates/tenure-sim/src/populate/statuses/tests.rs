use tenure_core::ruleset::mechanisms::Declarations;
use tenure_core::ruleset::society::ClassTest;

use super::*;
use crate::populate::families::OLDEST;
use crate::populate::people::defaults;
use crate::populate::tests::{Town, id};
use crate::population::Standing;

/// A person of whom the document gives nothing, with the default statuses.
fn person(relation: Relation, sex: Sex, age: u32) -> Member {
    Member {
        relation,
        sex,
        age,
        birthday: (0, 0),
        statuses: [0; MAX_DIMENSIONS],
        given: [false; MAX_DIMENSIONS],
        occupation: None,
        kept_by: None,
    }
}

/// A couple of 40 with a child of each age.
fn family(children: &[u32]) -> Vec<Member> {
    let mut members = vec![
        person(Relation::Head, Sex::Male, 40),
        person(Relation::Spouse, Sex::Female, 40),
    ];
    let children = children.iter();
    members.extend(children.map(|&age| person(Relation::Child, Sex::Male, age)));
    members
}

/// The positions of the members' statuses in a dimension.
fn statuses(members: &[Member], dimension: usize) -> Vec<u8> {
    let members = members.iter();
    members.map(|member| member.statuses[dimension]).collect()
}

fn class<'a>(town: &'a Town, name: &str) -> &'a Class {
    town.ruleset.mechanisms.society.classes.get(name).unwrap()
}

#[test]
fn a_reference_town_has_no_more_of_a_status_than_its_share() {
    let counts = |town: &Town, name: &str| {
        let filled = town.fill(1).unwrap().populated;
        let population = &filled.population;
        let (dimension, position) = held(&town.ruleset.mechanisms.society, &id(name)).unwrap();
        let table = population.households().table();
        let mut holders = 0;
        let mut heads = Vec::new();
        for household in table.iter() {
            let members = population.members(household).map(|(_, person)| person);
            let of = members.filter(|person| person.statuses[dimension] == position);
            for person in of {
                holders += 1;
                if person.relation == Relation::Head {
                    heads.push((table.get(household).unwrap().standing, person));
                }
            }
        }
        let count = filled
            .statuses
            .iter()
            .find(|count| count.status == id(name));
        let count = count.unwrap().clone();
        assert_eq!(count.holders, holders);
        (count, population.person_count() as u64, heads)
    };

    // The midpoint for a commune is half its residents. The great, who are nobles, are not
    // burgesses, and nor are clerics.
    let town = Town::named("high-medieval-france");
    let (burgesses, people, heads) = counts(&town, "burgess");
    assert_eq!(burgesses.wanted, people / 2);
    assert!(burgesses.holders <= burgesses.wanted);
    assert!(
        burgesses.holders * 10 >= burgesses.wanted * 8,
        "{burgesses:?}"
    );
    for (standing, head) in heads {
        assert_ne!(
            standing,
            Standing::Ordinary {
                class: 0,
                grade: None
            }
        );
        assert_eq!(head.statuses[..2], [0, 0]);
    }

    // Freedmen are an eighth, among all the classes but the notables, who are citizens or
    // foreigners.
    let town = Town::named("imperial-rome");
    let (freedmen, people, heads) = counts(&town, "freedman");
    assert_eq!(freedmen.wanted, people / 8);
    assert!((freedmen.wanted - 1..=freedmen.wanted).contains(&freedmen.holders));
    let classes: std::collections::BTreeSet<_> = heads
        .iter()
        .filter_map(|(standing, _)| match standing {
            Standing::Ordinary { class, .. } => Some(*class),
            Standing::Institution { .. } => None,
        })
        .collect();
    assert!(!classes.contains(&0) && classes.len() >= 3, "{classes:?}");
    let (slaves, people, _) = counts(&town, "slave");
    assert_eq!((slaves.wanted, slaves.holders), (people / 5, people / 5));
}

#[test]
fn households_have_turns_until_a_share_is_reached() {
    let mut town = Town::named("high-medieval-france");
    let at = |town: &Town| {
        let mut statuses = town.ruleset.mechanisms.society.statuses.iter();
        let at = statuses.position(|status| status.id == id("burgess"));
        u32::try_from(at.unwrap()).unwrap()
    };
    // Six people, of whom half may be burgesses: a couple with a servant, a couple, and a single
    // head, who have their turns in that order.
    let households = |keys: [u64; 3]| {
        let mut first = family(&[]);
        first.push(person(Relation::Dependant, Sex::Female, 20));
        let single = vec![person(Relation::Head, Sex::Male, 40)];
        let members = [first, family(&[]), single];
        let mut keys = keys.into_iter();
        members.map(|members| Household::of(keys.next().unwrap(), members))
    };
    let order = turns(Seed(1), at(&town), &households([0, 1, 2]));
    let keys = [0, 1, 2].map(|turn| order[turn] as u64);
    let settled = |town: &Town| {
        let layers = town.layers();
        let start = town.start(&layers, 1);
        let mut households = households(keys);
        // They are of notables, artisans and labourers.
        let classes = [Some(1), Some(3), Some(5)];
        let counts = settle(start, &classes, &mut households, [0; MAX_DIMENSIONS]).unwrap();
        assert_eq!((counts.len(), counts[0].wanted), (1, 3));
        let towns = households.map(|household| statuses(&household.members, 2));
        (counts[0].holders, towns)
    };
    // One more is wanted after the first couple, so the second is passed over.
    let expected = [vec![1, 1, 0], vec![0, 0], vec![1]];
    assert_eq!(settled(&town), (3, expected));

    // If every test of a class asks for a status that the head would lose, it is closed.
    let mut with_tests = |statuses: &[&str]| {
        let society = &mut town.ruleset.mechanisms.society;
        let mut classes: Vec<_> = society.classes.iter().cloned().collect();
        classes[5].tests = vec![ClassTest {
            statuses: statuses.iter().map(|status| id(status)).collect(),
            ..ClassTest::default()
        }];
        society.classes = Declarations::new(classes).unwrap();
        settled(&town).0
    };
    assert_eq!(with_tests(&["inhabitant"]), 2);
    assert_eq!(with_tests(&["inhabitant", "commoner"]), 3);
}

#[test]
fn a_head_has_the_statuses_that_the_class_needs() {
    let town = Town::named("high-medieval-france");
    let society = &town.ruleset.mechanisms.society;
    let qualified = |society, class: &Class, mut head: Member| {
        qualify(society, class, &mut head).unwrap();
        head.statuses
    };
    let head = person(Relation::Head, Sex::Male, 40);
    // Each great household is noble. Notables may be so by an occupation.
    let great = class(&town, "great");
    assert_eq!(qualified(society, great, head)[..3], [0, 1, 0]);
    let notables = class(&town, "notables");
    assert_eq!(qualified(society, notables, head)[..3], [0, 0, 0]);
    // What the document gives stays.
    let mut commoner = head;
    commoner.given[1] = true;
    assert_eq!(qualified(society, great, commoner)[..3], [0, 0, 0]);

    // Where a class sits within some statuses, the head has the first unless it holds one.
    let town = Town::named("imperial-rome");
    let society = &town.ruleset.mechanisms.society;
    let mut notables = class(&town, "notables").clone();
    assert_eq!(qualified(society, &notables, head)[..2], [0, 0]);
    notables.statuses = vec![id("peregrine"), id("junian-latin")];
    assert_eq!(qualified(society, &notables, head)[..2], [3, 0]);
    let mut latin = head;
    latin.statuses[0] = 2;
    assert_eq!(qualified(society, &notables, latin)[..2], [2, 0]);
}

#[test]
fn children_have_the_status_of_the_parent_that_the_ruleset_names() {
    let town = Town::named("imperial-rome");
    let society = &town.ruleset.mechanisms.society;
    let of_children = |dimension, members: &[Member]| {
        let mut members = members.to_vec();
        inherit(society, dimension, 0, &mut members);
        let first = members
            .iter()
            .position(|member| member.relation == Relation::Child);
        statuses(&members[first.unwrap()..], dimension)
    };
    let mut members = family(&[5, 20]);
    // A legal status is the mother's: here peregrine, and the father is a slave.
    members[0].statuses[0] = 5;
    members[1].statuses[0] = 3;
    assert_eq!(of_children(0, &members), [3, 3]);
    // One that ends with its holder does not pass, as a freedwoman's does not.
    members[1].statuses[0] = 1;
    assert_eq!(of_children(0, &members), [0, 0]);
    // A people is the father's, and soil is that of the household, and so of its head.
    members[0].statuses[2] = 1;
    members[0].statuses[3] = 1;
    assert_eq!(of_children(2, &members), [1, 1]);
    assert_eq!(of_children(3, &members), [1, 1]);
    // Without a mother there, it is the father's.
    members.remove(1);
    members[0].statuses[0] = 3;
    assert_eq!(of_children(0, &members), [3, 3]);
    // A wife who is the head is the mother.
    let mut members = family(&[5]);
    members[0].sex = Sex::Female;
    members[1].sex = Sex::Male;
    members[0].statuses[0] = 3;
    assert_eq!(of_children(0, &members), [3]);
    // What the document gives stays.
    members[2].given[0] = true;
    assert_eq!(of_children(0, &members), [0]);
}

#[test]
fn a_household_takes_a_status_together() {
    let taken = |town: &Town, name: &str, members: &[Member]| {
        let layers = town.layers();
        let start = town.start(&layers, 1);
        let society = &town.ruleset.mechanisms.society;
        let status = society.statuses.get(name).unwrap();
        let shared = Shared::read(start, status, defaults(society).unwrap()).unwrap();
        statuses(&shared.taken_by(members), shared.held.0)
    };
    let mut members = family(&[14, 15]);
    members.push(person(Relation::Kin, Sex::Female, 60));
    members.push(person(Relation::Dependant, Sex::Female, 30));
    // Burgesses are 15 or over, and a son who is grown may be one by living in the town.
    let town = Town::named("high-medieval-france");
    assert_eq!(taken(&town, "burgess", &members), [1, 1, 0, 1, 1, 0]);
    // A wife whom the document gives another status keeps it.
    members[1].given[2] = true;
    assert_eq!(taken(&town, "burgess", &members), [1, 0, 0, 1, 1, 0]);
    // The head of a noble household cannot be one, so nobody of it is.
    members[0].statuses[1] = 1;
    assert_eq!(taken(&town, "burgess", &members), [0; 6]);
    // One who is a cleric is passed over in a household of a burgess.
    members[0].statuses[1] = 0;
    members[4].statuses[1] = 2;
    assert_eq!(taken(&town, "burgess", &members), [1, 0, 0, 1, 0, 0]);

    // Nobody frees a son who was born free. He is born to the status if it passes to children.
    let members = family(&[5, 20]);
    let town = Town::named("imperial-rome");
    assert_eq!(taken(&town, "freedman", &members), [1, 1, 0, 0]);
    assert_eq!(taken(&town, "jewish", &members), [1, 1, 1, 1]);
    assert_eq!(taken(&town, "peregrine", &members), [3, 3, 3, 3]);
}

#[test]
fn a_status_is_open_to_the_classes_whose_heads_may_hold_it() {
    let open = |town: &Town, name: &str| -> Vec<_> {
        let layers = town.layers();
        let society = &town.ruleset.mechanisms.society;
        let status = society.statuses.get(name).unwrap();
        let defaults = defaults(society).unwrap();
        let shared = Shared::read(town.start(&layers, 1), status, defaults).unwrap();
        let classes = society.classes.iter();
        classes.map(|class| shared.is_open_to(class)).collect()
    };
    let town = Town::named("imperial-rome");
    assert_eq!(open(&town, "jewish"), [true; 6]);
    assert_eq!(
        open(&town, "freedman"),
        [false, true, true, true, true, true]
    );
    // The rank of a decurion makes a household one of the notables.
    let notables = [true, false, false, false, false, false];
    assert_eq!(open(&town, "decurion"), notables);
}

#[test]
fn households_take_a_status_in_turns_of_their_own() {
    let households = |keys: std::ops::Range<u64>| -> Vec<_> {
        let single = || person(Relation::Head, Sex::Male, OLDEST - 1);
        keys.map(|key| Household::of(key, vec![single()])).collect()
    };
    let all = turns(Seed(1), 4, &households(0..50));
    assert_ne!(all, turns(Seed(1), 5, &households(0..50)));
    assert_ne!(all, turns(Seed(2), 4, &households(0..50)));
    // Without some of the households, the others are in the same order.
    let without: Vec<_> = all.into_iter().filter(|at| *at < 40).collect();
    assert_eq!(turns(Seed(1), 4, &households(0..40)), without);
}

#[test]
fn a_status_drawn_at_birth_is_refused() {
    let mut town = Town::named("imperial-rome");
    let society = &mut town.ruleset.mechanisms.society;
    let mut dimensions: Vec<_> = society.dimensions.iter().cloned().collect();
    dimensions[2].birth = Birth::Drawn {
        shares: vec![],
        age: None,
        sex: None,
    };
    society.dimensions = Declarations::new(dimensions).unwrap();
    let error = town.fill(1).err().unwrap();
    let dimension = id("people");
    assert_eq!(error, PopulateError::DrawnAtBirth { dimension });
    assert!(error.to_string().contains("`people` drawn at birth"));
}
