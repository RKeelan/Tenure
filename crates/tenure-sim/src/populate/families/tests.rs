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

/// The family of a household with the key `key`, and its children.
fn drawn(rules: &Rules<'_>, key: u64) -> (Family, Vec<Child>) {
    let draws = draws(Seed(1), key);
    let family = family(rules, &draws);
    let children = family.children(rules, &draws);
    (family, children)
}

#[test]
fn a_family_is_of_a_couple_or_a_survivor_with_the_children_born_while_both_lived() {
    let (life, births) = (life(1000), births());
    let rules = rules(&life, &births);
    let families: Vec<_> = (0..1000).map(|key| drawn(&rules, key)).collect();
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
        }
    }
    // With no remarriage, a survivor heads about two households in five.
    let widowed = families.iter().filter(|(family, _)| family.widowed).count();
    assert!((380..500).contains(&widowed), "{widowed}");
}

#[test]
fn a_life_table_that_leaves_nobody_alive_still_gives_a_family() {
    let (life, births) = (life(5000), births());
    let mut rules = rules(&life, &births);
    for marriage in [[18, 28], [OLDEST, OLDEST]] {
        rules.marriage = marriage;
        for key in 0..50 {
            let (family, _) = drawn(&rules, key);
            let people = [Some(family.head), family.spouse];
            assert!(people.into_iter().flatten().all(|(_, age)| age < OLDEST));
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
    let all = |rules: &Rules<'_>| -> Vec<_> { (0..400).map(|key| drawn(rules, key)).collect() };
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
