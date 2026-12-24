use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::population::BySex;

use super::*;

fn by_sex(female: u32, male: u32) -> BySex {
    BySex {
        female: Number::new(female),
        male: Number::new(male),
    }
}

/// The life table of the ruleset for imperial Rome, with every rate times `factor` thousandths.
fn life(factor: u32) -> LifeTable {
    let bands = [
        (0, 300, 300),
        (1, 34, 34),
        (10, 11, 12),
        (40, 23, 24),
        (60, 138, 138),
    ];
    let bands = bands.map(|(age, female, male)| MortalityBand {
        age: Number::new(age),
        deaths: by_sex(female, male),
    });
    LifeTable::new(&bands, factor)
}

fn rules<'a>(life: &'a LifeTable, births: &'a [FertilityBand]) -> Rules<'a> {
    Rules {
        life,
        marriage: [18, 28],
        never: 0,
        births,
        leaving: [None, None],
    }
}

fn births() -> [FertilityBand; 2] {
    [(18, 220), (43, 0)].map(|(age, births)| FertilityBand {
        age: Number::new(age),
        births: Number::new(births),
    })
}

fn partner(sex: Sex, age: Option<u32>) -> Option<Partner> {
    Some(Partner { sex, age })
}

#[test]
fn a_life_table_multiplies_the_chances_of_each_year() {
    let table = life(1000);
    let share = |chance: u64| chance * 1000 / ONE;
    assert_eq!(share(table.lives(Sex::Female, 0, 1)), 699);
    assert_eq!(share(table.lives(Sex::Male, 20, 0)), 1000);
    assert!(table.lives(Sex::Male, 20, 30) < table.lives(Sex::Female, 20, 30));
    assert_eq!(table.lives(Sex::Male, 20, OLDEST), 0);
    // A factor cannot make more people die than there are.
    assert_eq!(life(5000).lives(Sex::Male, 0, 1), 0);
}

/// The family of a household with the key `key`, and its drawn children.
fn drawn(
    rules: &Rules<'_>,
    key: u64,
    couple: [Option<Partner>; 2],
    named: &[Option<u32>],
) -> (Family, Vec<Child>) {
    let draws = draws(Seed(1), key);
    let family = family(rules, &draws, couple[0], couple[1], named);
    let children = family.children(rules, &draws, &BTreeSet::new());
    (family, children)
}

#[test]
fn a_family_is_of_a_couple_or_a_survivor_with_the_children_born_while_both_lived() {
    let (life, births) = (life(1000), births());
    let rules = rules(&life, &births);
    let families: Vec<_> = (0..1000)
        .map(|key| drawn(&rules, key, [None, None], &[]))
        .collect();
    for (family, children) in &families {
        let (sex, age) = family.head;
        assert_eq!(age, rules.married_age(sex, family.years));
        assert_eq!(family.widowed, family.spouse.is_none());
        assert_eq!(family.widowed, family.together < family.years);
        if let Some(spouse) = family.spouse {
            assert_eq!(sex, Sex::Male);
            assert_eq!(spouse, (Sex::Female, 18 + family.years));
        }
        assert!(children.windows(2).all(|pair| pair[0].age > pair[1].age));
        for child in children {
            // The last band of births starts 25 years after the wife's marriage.
            assert!(child.year < family.together.min(25));
            assert_eq!(child.year + child.age + 1, family.years);
            assert!(child.age < rules.married_age(child.sex, 0));
            assert!((1..=MOST_BIRTHS).contains(&child.births));
        }
    }
    // With no remarriage, a survivor heads about two households in five.
    let widowed = families.iter().filter(|(family, _)| family.widowed).count();
    assert!((380..500).contains(&widowed), "{widowed}");
    // About half of the children that twice the births would give are there at the ruleset's.
    let children = || families.iter().flat_map(|(_, children)| children);
    let usual = children().filter(|child| child.births <= 1000).count();
    let usual = usual * 1000 / children().count();
    assert!((450..550).contains(&usual), "{usual}");
}

#[test]
fn those_whom_the_document_names_are_living_and_of_their_age() {
    let (life, births) = (life(1000), births());
    let rules = rules(&life, &births);
    let mut widowers = 0;
    for key in 0..200 {
        let of = |head, spouse| drawn(&rules, key, [head, spouse], &[]);
        let husband = partner(Sex::Male, None);
        let wife = partner(Sex::Female, None);
        assert_eq!(of(husband, wife).0.spouse.unwrap().0, Sex::Female);
        // Whoever is named as a spouse has a head, of the other sex.
        assert_eq!(of(None, wife).0.head.0, Sex::Male);
        let alone = of(husband, None).0;
        assert_eq!(alone.head.0, Sex::Male);
        widowers += u32::from(alone.widowed);

        // The later of the two marriages is the couple's: here the wife's, 12 years ago.
        let couple = of(partner(Sex::Male, Some(50)), partner(Sex::Female, Some(30))).0;
        assert_eq!((couple.years, couple.head), (12, (Sex::Male, 50)));
        assert_eq!(couple.spouse, Some((Sex::Female, 30)));
        // One too young to marry has not, unless the document gives a spouse.
        let boy = partner(Sex::Male, Some(12));
        let (single, children) = of(boy, None);
        assert_eq!((single.head, single.widowed), ((Sex::Male, 12), false));
        assert_eq!((single.spouse, children), (None, vec![]));
        assert_eq!(of(boy, wife).0.spouse, Some((Sex::Female, 18)));

        // A spouse of the head's sex has the age for that sex, and the couple no children.
        let (couple, children) = of(husband, husband);
        assert_eq!(couple.spouse, Some((Sex::Male, 28 + couple.years)));
        assert_eq!(children, []);
    }
    assert!((1..200).contains(&widowers));
}

#[test]
fn children_whom_the_document_names_were_born_in_the_marriage() {
    let (life, births) = (life(1000), births());
    let mut rules = rules(&life, &births);
    // The head of a household with a child has married, even if nobody else does.
    rules.never = 1000;
    let man = |age| partner(Sex::Male, age);
    for key in 0..200 {
        let ages = [Some(20), None, Some(6)];
        let (family, _) = drawn(&rules, key, [man(None), None], &ages);
        assert!(family.years > 20);
        // Both lived until the youngest was born.
        assert!(family.together >= family.years - 6);
        // The child of no given age was born while both lived, and is too young to marry.
        for sex in [Sex::Female, Sex::Male] {
            let mut stream = draws(Seed(1), key)(purpose::NAMED_AGE, 0);
            let age = rules.child_age(&mut stream, sex, &family);
            assert!(age < rules.married_age(sex, 0));
            assert!(family.born_in(age).unwrap() < family.together);
        }

        // The father's age would settle the marriage at 7 years, and the child's makes it 21.
        let (family, _) = drawn(&rules, key, [man(Some(35)), None], &ages);
        assert_eq!((family.years, family.head.1), (21, 35));
        // A child alone settles nothing but that there is a marriage of a year or more.
        assert!(drawn(&rules, key, [None, None], &[None]).0.years > 0);
        // No child is drawn for a year in which one whom the document gives was born.
        let taken = BTreeSet::from([2, 5]);
        let children = family.children(&rules, draws(Seed(1), key), &taken);
        assert!(children.iter().all(|child| !taken.contains(&child.year)));
    }
}

#[test]
fn a_life_table_that_leaves_nobody_alive_still_gives_a_family() {
    let (life, births) = (life(5000), births());
    let mut rules = rules(&life, &births);
    let wife = partner(Sex::Female, None);
    for marriage in [[18, 28], [OLDEST, OLDEST]] {
        rules.marriage = marriage;
        for key in 0..50 {
            for (couple, named) in [
                ([None, None], vec![]),
                ([wife, None], vec![Some(30)]),
                ([None, wife], vec![Some(OLDEST - 1), None]),
                ([None, None], vec![Some(3)]),
            ] {
                let (family, _) = drawn(&rules, key, couple, &named);
                let people = [Some(family.head), family.spouse];
                assert!(people.into_iter().flatten().all(|(_, age)| age < OLDEST));
            }
        }
    }
}

#[test]
fn children_of_an_age_are_between_two_birthdays() {
    let life = life(1000);
    // Three in ten die in the first year, and half of those before the middle of it.
    assert_eq!(life.child_lives(Sex::Female, 0) * 1000 / ONE, 849);
}

#[test]
fn some_never_marry_and_some_of_the_young_leave_for_service() {
    let (life, births) = (life(1000), births());
    let mut rules = rules(&life, &births);
    let all = |rules: &Rules<'_>| -> Vec<_> {
        let family = |key| drawn(rules, key, [None, None], &[]);
        (0..400).map(family).collect()
    };
    let daughters = |families: &[(Family, Vec<Child>)]| {
        let children = families.iter().flat_map(|(_, children)| children);
        let older = children.filter(|child| child.sex == Sex::Female && child.age >= 12);
        older.count()
    };
    let before = daughters(&all(&rules));
    rules.leaving[0] = Some((1000, 12));
    assert!(before > 0);
    assert_eq!(daughters(&all(&rules)), 0);

    rules.never = 250;
    let families = all(&rules);
    let families = families.iter().map(|(family, _)| family);
    let single = families.filter(|family| family.spouse.is_none() && !family.widowed);
    let heads: Vec<_> = single.map(|family| family.head).collect();
    assert!((70..130).contains(&heads.len()), "{}", heads.len());
    let grown = |&(sex, age): &(Sex, u32)| age >= rules.married_age(sex, 0);
    assert!(heads.iter().all(grown));
}
