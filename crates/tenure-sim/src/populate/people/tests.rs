use tenure_gen::reference_town::towns::CHECKED_IN;

use super::*;
use crate::populate::tests::{Town, id};
use crate::populate::{Plan, plan};
use crate::population::Standing;

/// The people of the households of a town, as they are planned.
fn people_of(town: &Town, seed: u64) -> People {
    let layers = town.layers();
    let start = town.start(&layers, seed);
    let plan = plan(start).unwrap();
    people(start, &plan.classes, &plan.planned).unwrap()
}

#[test]
fn a_reference_town_has_families_of_the_mean_size() {
    let births = CHECKED_IN.iter().map(|checked_in| {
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
            assert!(!members.is_empty());
            if !ordinary {
                continue;
            }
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
        let size = &filled.populated.size;
        let (least, most) = size.wanted.unwrap();
        let wanted = u64::from(least) * 1000..=u64::from(most) * 1000;
        assert!(wanted.contains(&size.mean), "{size:?}");
        (checked_in.name, size.births)
    });
    // These change only when the way that families are drawn does, or the towns do.
    let on_record = [("high-medieval-france", 1401), ("imperial-rome", 1418)];
    assert_eq!(births.collect::<Vec<_>>(), on_record);
}

#[test]
fn the_people_of_a_home_do_not_depend_on_the_other_homes() {
    let town = Town::named("imperial-rome");
    let layers = town.layers();
    let start = town.start(&layers, 1);
    let Plan {
        classes,
        mut planned,
        ..
    } = plan(start).unwrap();
    let mut all = people(start, &classes, &planned).unwrap();
    // One home is of another class, and another is gone.
    planned[3].options = Options::Classes(vec![0]);
    planned.remove(20);
    all.households.remove(20);
    let changed = people(start, &classes, &planned).unwrap();
    assert_eq!(all.households[..3], changed.households[..3]);
    assert_eq!(all.households[4..], changed.households[4..]);
    assert_ne!(
        people_of(&town, 1).households,
        people_of(&town, 2).households
    );
}

#[test]
fn everyone_whom_the_document_gives_is_there_and_as_it_says() {
    let mut town = Town::named("imperial-rome");
    let slave = r#""id":"house-slave","status":"canon","household":"first-magistrate-household""#;
    town.replace("persons", slave, &format!(r#"{slave},"born":60"#));
    let layers = town.layers();
    let society = &town.ruleset.mechanisms.society;
    let named = named(town.start(&layers, 1), society).unwrap();
    let household = layers
        .actors
        .households
        .handle(&id("first-magistrate-household"));
    let given = &named[&household.unwrap()];
    let relations: Vec<_> = given.iter().map(|person| person.relation).collect();
    assert_eq!(
        relations,
        [Relation::Head, Relation::Spouse, Relation::Dependant]
    );
    assert_eq!(given[2].age, Some(39));
    // Decurion is the fourth order, and slave the sixth legal status.
    assert_eq!(given[0].statuses[1], Some(3));
    assert_eq!(given[2].statuses[0], Some(5));

    let filled = town.fill(1).unwrap();
    let population = &filled.populated.population;
    let households = population.households().table().iter();
    let mut people = households.flat_map(|household| population.members(household));
    let slave = people
        .find(|(_, person)| person.statuses[0] == 5)
        .unwrap()
        .1;
    // Born in the year 60, 39 full years and part of another before the first day of 100.
    assert!((-14_609..=-14_245).contains(&slave.born), "{}", slave.born);
}

#[test]
fn institutional_households_have_their_members() {
    let members = |town: &Town, name: &str| {
        let filled = town.fill(1).unwrap();
        let population = &filled.populated.population;
        let kinds = &town.ruleset.mechanisms.work.institutional_households;
        let kind = kinds.iter().position(|kind| *kind.id.as_str() == *name);
        let kind = u8::try_from(kind.unwrap()).unwrap();
        let table = population.households().table();
        let is_it = |household: &_| {
            table.get(*household).unwrap().standing == Standing::Institution { kind }
        };
        let household = table.iter().find(is_it).unwrap();
        let members = population.members(household).map(|(_, person)| person);
        (members.collect::<Vec<_>>(), filled.populated.overfull)
    };
    let grown = |person: &PersonRow| person.born <= -days(15);

    // The prior, a cleric, heads the priory, and the others, all men, have the default statuses.
    let town = Town::named("high-medieval-france");
    let (priory, overfull) = members(&town, "priory-household");
    assert_eq!((priory.len(), overfull), (8, 0));
    assert_eq!(priory[0].relation, Relation::Head);
    assert_eq!(priory[0].statuses[..3], [0, 2, 0]);
    for person in &priory[1..] {
        assert_eq!(person.relation, Relation::Dependant);
        assert_eq!((person.sex, person.statuses[1]), (Sex::Male, 0));
        assert!(grown(person));
    }

    // The town's slaves have no head in the document, and one is drawn.
    let mut town = Town::named("imperial-rome");
    let (slaves, _) = members(&town, "public-slaves");
    assert_eq!(slaves.len(), 4);
    let heads = slaves
        .iter()
        .filter(|person| person.relation == Relation::Head);
    assert_eq!(heads.count(), 1);
    assert!(
        slaves
            .iter()
            .all(|person| person.statuses[0] == 5 && grown(person))
    );

    // Nobody whom the document gives is left out, and one of them is the head if nobody is drawn.
    town.replace("households", r#""size":4"#, r#""size":1"#);
    let (slaves, overfull) = members(&town, "public-slaves");
    assert_eq!((slaves.len(), overfull), (1, 0));
    assert_eq!(
        (slaves[0].relation, slaves[0].sex),
        (Relation::Head, Sex::Male)
    );
    let slave = r#"{"id":"water-slave""#;
    let other = r#"{"id":"street-slave","status":"canon","household":"town-slaves","sex":"male"}"#;
    town.replace("persons", slave, &format!("{other}\n{slave}"));
    let (slaves, overfull) = members(&town, "public-slaves");
    assert_eq!((slaves.len(), overfull), (2, 1));

    // Without a size, there are 4 for each thousand people, and so 1 or 2 of them.
    town.replace("persons", &format!("{other}\n"), "");
    town.replace("households", r#","size":1"#, "");
    assert!((1..=2).contains(&members(&town, "public-slaves").0.len()));
}

#[test]
fn every_named_spouse_keeps_their_place() {
    let life = LifeTable::new(&[], 1000);
    let town = Town::named("imperial-rome");
    let class = town
        .ruleset
        .mechanisms
        .society
        .classes
        .iter()
        .next()
        .unwrap();
    let rules = rules_of(&town.ruleset, class, &life);
    let person = |key, relation, sex| Named {
        relation,
        sex,
        age: None,
        key,
        statuses: [None; MAX_DIMENSIONS],
        bond: None,
    };
    let given = [
        person(1, Relation::Head, Sex::Male),
        person(2, Relation::Spouse, Sex::Male),
        person(3, Relation::Spouse, Sex::Female),
        person(4, Relation::Spouse, Sex::Female),
        person(5, Relation::Child, Sex::Male),
        // Validation finds a second head.
        person(6, Relation::Head, Sex::Male),
    ];
    let household = Household::draw(Seed(1), 7, &rules, &given, [0; MAX_DIMENSIONS]);
    let members = household.members.iter();
    let members: Vec<_> = members
        .map(|member| (member.birthday.0, member.relation))
        .collect();
    // The family is that of the first wife, so she comes next to the head.
    let [head, spouse, child, kin] = [
        Relation::Head,
        Relation::Spouse,
        Relation::Child,
        Relation::Kin,
    ];
    let expected = [
        (1, head),
        (3, spouse),
        (2, spouse),
        (4, spouse),
        (5, child),
        (6, kin),
    ];
    assert_eq!(members, expected);
    assert!(household.members[4].age < 28);
}

#[test]
fn dependants_are_no_more_than_the_share_of_their_status() {
    let slave = id("slave");
    let mut size = Size {
        members: 800,
        ..Size::default()
    };
    size.children.insert(1200, 100);
    size.dependants.insert(Some(&slave), 500);
    // A fifth of everyone, and so a quarter of the 800 others.
    let share = |status: &Id| (*status == slave).then_some(400);
    assert!((998..=1000).contains(&size.people(1199, share)));
    assert!((1123..=1125).contains(&size.people(1200, share)));
    assert_eq!(size.people(1000, |_| None), 1300);
    // Those whom the document gives count towards the share.
    size.members += 50;
    size.given.insert(Some(&slave), 50);
    assert!((998..=1000).contains(&size.people(1199, share)));
    size.dependants.insert(None, 10);
    assert!((1010..=1012).contains(&size.people(1000, share)));
}

#[test]
fn a_mean_size_out_of_reach_takes_the_factor_at_the_nearer_end() {
    let size = |least: u32, most: u32| {
        let mut town = Town::named("imperial-rome");
        for prior in &mut town.ruleset.mechanisms.generation.priors {
            let people = prior.people.as_mut();
            if let Some(size) = people.and_then(|people| people.household_size.as_mut()) {
                (size.least, size.most) = (least.into(), most.into());
            }
        }
        let size = town.fill(1).unwrap().populated.size;
        assert_eq!(size.wanted, Some((least, most)));
        size
    };
    let large = size(19, 20);
    assert_eq!(large.births, 2000);
    let small = size(1, 1);
    assert_eq!(small.births, 500);
    assert!((1001..large.mean).contains(&small.mean), "{small:?}");
    assert!(large.mean < 19_000, "{large:?}");
    // With any size allowed, births are as the ruleset has them.
    assert_eq!(size(1, 20).births, 1000);
}

#[test]
fn a_ruleset_or_person_that_no_run_can_start_with_is_refused() {
    let refusal = |change: &dyn Fn(&mut Town)| {
        let mut town = Town::named("imperial-rome");
        change(&mut town);
        town.fill(1).err().unwrap()
    };
    let error = refusal(&|town| {
        let rates = &mut town.ruleset.mechanisms.population.vital_rates;
        rates.household_formation = HouseholdFormation::UntilDivision;
    });
    assert_eq!(error, PopulateError::JoinsParents);
    assert!(error.to_string().contains("husband's parents"));

    // A run that starts on the first day of the year 100 has nobody born in it.
    let merchant = r#""id":"merchant","status":"canon""#;
    for born in [100, -11] {
        let given = format!(r#"{merchant},"born":{born}"#);
        let error = refusal(&|town| town.replace("persons", merchant, &given));
        let person = id("merchant");
        assert_eq!(error, PopulateError::NotLiving { person });
        assert!(error.to_string().contains("`merchant`"));
    }
}
