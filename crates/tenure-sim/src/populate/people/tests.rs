use tenure_gen::reference_town::towns::CHECKED_IN;

use super::*;
use crate::populate::plan;
use crate::populate::tests::{Town, id};
use crate::population::Standing;

/// The families of a town's ordinary households, with room for all, once `change` has been made to
/// what is planned.
fn families_of(
    town: &Town,
    seed: u64,
    change: impl Fn(&mut Vec<Planned<'_>>),
) -> Vec<Option<Household>> {
    let layers = town.layers();
    let start = town.start(&layers, seed);
    let mut plan = plan(start).unwrap();
    change(&mut plan.planned);
    let rulebook = Rulebook::read(start).unwrap();
    let mut named = named(start).unwrap();
    families(start, &rulebook, &plan.homes, &plan.planned, &mut named).0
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
    let on_record = [
        ("high-medieval-france", 1401),
        ("high-medieval-france-large", 1446),
        ("imperial-rome", 1441),
        ("imperial-rome-large", 1495),
    ];
    assert_eq!(births.collect::<Vec<_>>(), on_record);
}

#[test]
fn the_people_of_a_home_do_not_depend_on_the_other_homes() {
    let town = Town::named("imperial-rome");
    let mut all = families_of(&town, 1, |_| {});
    // One home is of another class, and another is gone.
    let changed = families_of(&town, 1, |planned| {
        planned[3].options = Options::Classes(vec![0]);
        planned.remove(20);
    });
    assert_ne!(all, families_of(&town, 2, |_| {}));
    all.remove(20);
    assert_eq!(all[..3], changed[..3]);
    assert_eq!(all[4..], changed[4..]);
}

#[test]
fn everyone_whom_the_document_gives_is_there_and_as_it_says() {
    let mut town = Town::named("imperial-rome");
    let slave = r#""id":"house-slave","status":"canon","household":"first-magistrate-household""#;
    town.replace("persons", slave, &format!(r#"{slave},"born":60"#));
    let magistrate = r#""id":"first-magistrate","status":"canon""#;
    let born = format!(r#"{magistrate},"born":40"#);
    town.replace("persons", magistrate, &born);
    let layers = town.layers();
    let named = named(town.start(&layers, 1)).unwrap();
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
    let mut households = households.map(|household| -> Vec<_> {
        let members = population.members(household);
        members.map(|(_, person)| person).collect()
    });
    // Born in the year 40, 59 full years and part of another before the first day of 100.
    let magistrates = households.find(|members| {
        let head = &members[0];
        head.statuses[1] == 3 && (-21_914..=-21_550).contains(&head.born)
    });
    let magistrates = magistrates.unwrap();
    let mut people = magistrates.iter();
    let slave = people.find(|person| person.relation == Relation::Dependant);
    let slave = slave.unwrap();
    // Born in the year 60.
    assert!((-14_609..=-14_245).contains(&slave.born), "{}", slave.born);
    assert_eq!((slave.sex, slave.statuses[0]), (Sex::Female, 5));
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
        (members.collect::<Vec<_>>(), filled.populated.fit.overfull)
    };
    let grown = |person: &PersonRow| person.born <= -days(15);

    // The prior heads the priory, and the others are men and clerics as well.
    let town = Town::named("high-medieval-france");
    let (priory, overfull) = members(&town, "priory-household");
    assert_eq!((priory.len(), overfull), (8, 0));
    assert_eq!(priory[0].relation, Relation::Head);
    assert_eq!(priory[0].statuses[..3], [0, 2, 0]);
    for person in &priory[1..] {
        assert_eq!(person.relation, Relation::Dependant);
        assert_eq!(
            (person.sex, &person.statuses[..3]),
            (Sex::Male, &[0, 2, 0][..])
        );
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
        occupation: None,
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
fn the_dependants_of_a_reference_town_are_those_its_classes_keep() {
    let of = |town: &Town| town.fill(1).unwrap().populated;
    // The great keep 6 servants, notables 2, and substantial peasants 2 to plough.
    let town = of(&Town::named("high-medieval-france"));
    let kept = town.dependants.iter();
    let kept: Vec<_> = kept
        .map(|count| (count.class.as_str(), count.wanted, count.kept))
        .collect();
    let expected = [
        ("great", 18, 18),
        ("notables", 24, 24),
        ("substantial-peasants", 10, 10),
    ];
    assert_eq!(kept, expected);

    // A fifth of the town's people may be slaves, fewer than its households would keep. One of
    // a household is named, and the town itself has four.
    let town = of(&Town::named("imperial-rome"));
    let people = town.population.person_count() as u64;
    let kept: u64 = town.dependants.iter().map(|count| count.kept).sum();
    assert_eq!(kept + 5, people / 5);
    assert_eq!(
        town.dependants
            .iter()
            .map(|count| count.wanted)
            .sum::<u64>(),
        160
    );
    for count in &town.dependants {
        let part = count.wanted as f64 * kept as f64 / 160.0;
        assert!((count.kept as f64 - part).abs() <= 1.0, "{count:?}");
    }
    // The mean that is reported is the mean that there is.
    let ordinary = people - 4;
    assert_eq!(town.size.mean, (1000 * ordinary + 53) / 107);
}

#[test]
fn a_household_is_brought_to_the_size_that_the_document_gives() {
    let household = |size: u32| {
        let mut town = Town::named("imperial-rome");
        let magistrates = r#""id":"second-magistrate-household""#;
        town.replace(
            "households",
            magistrates,
            &format!(r#"{magistrates},"size":{size}"#),
        );
        let filled = town.fill(1).unwrap().populated;
        let household = filled.population.households().table().iter().find(|own| {
            let mut members = filled.population.members(*own);
            let decurion = members
                .next()
                .is_some_and(|(_, head)| head.statuses[1] == 3);
            // The first magistrate, whose wife and slave are named, has neither 1 person nor many.
            decurion && filled.population.members(*own).count() == size as usize
        });
        let household = household.expect("a magistrate's household has the size");
        let members = filled.population.members(household);
        let slaves = members
            .filter(|(_, person)| person.statuses[0] == 5)
            .count();
        (slaves, filled.fit)
    };
    // Even one who is alone, so that a spouse who is drawn is left out.
    let (slaves, fit) = household(1);
    assert_eq!((slaves, fit.short), (0, 0));
    // A household of notables may keep up to 400 slaves.
    let (slaves, fit) = household(60);
    assert!(slaves > 40);
    assert_eq!((fit.short, fit.crowded), (0, 0));
    let (slaves, fit) = household(100);
    assert!(slaves > 80);
    assert_eq!((fit.short, fit.crowded), (0, 1));
}

#[test]
fn named_dependants_count_towards_those_that_the_class_keeps() {
    let town = Town::named("imperial-rome");
    let layers = town.layers();
    let rulebook = Rulebook::read(town.start(&layers, 1)).unwrap();
    let slave = held(&town.ruleset.mechanisms.society, &id("slave")).unwrap();
    let dependant = |bond| Named {
        relation: Relation::Dependant,
        sex: Sex::Male,
        age: None,
        key: 1,
        statuses: [None; MAX_DIMENSIONS],
        bond,
        occupation: None,
    };
    // Shopkeepers are the third class, and keep 1 slave and at most 3.
    let wants = |slaves: usize| {
        let mut named: Vec<_> = (0..slaves).map(|_| dependant(Some(slave))).collect();
        named.push(dependant(None));
        let wants = rulebook.wants(2, &named);
        (wants.len(), wants[0].number, wants[0].more)
    };
    assert_eq!(wants(0), (1, 1, Some(2)));
    assert_eq!(wants(1), (1, 0, Some(2)));
    assert_eq!(wants(2), (1, 0, Some(1)));
    assert_eq!(wants(9), (1, 0, Some(0)));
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

    // Ages are those of the first day of the year 100, when nobody has been born in it.
    let merchant = r#""id":"merchant","status":"canon""#;
    for born in [100, -11] {
        let given = format!(r#"{merchant},"born":{born}"#);
        let error = refusal(&|town| town.replace("persons", merchant, &given));
        let person = id("merchant");
        assert_eq!(error, PopulateError::NotLiving { person });
        assert!(error.to_string().contains("`merchant`"));
    }
}
