//! Tests of what households need, against figures worked by hand from the two rulesets.

use tenure_core::ruleset::goods::Forbidden;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::society::Rung;
use tenure_gen::reference_town::towns::CHECKED_IN;

use super::*;
use crate::population::Relation;

const FRANCE: &str = "high-medieval-france";
const ROME: &str = "imperial-rome";

/// The statuses of a head who holds the first of every dimension.
const COMMON: [u8; MAX_DIMENSIONS] = [0; MAX_DIMENSIONS];

/// The days in ten years of 365 and a quarter days, but for the half.
const TEN_YEARS: i32 = 3652;

fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}

fn ruleset(name: &str) -> Ruleset {
    let town = CHECKED_IN.iter().find(|town| town.name == name).unwrap();
    Ruleset::read_dir(&town.ruleset()).unwrap()
}

fn index(position: usize) -> u8 {
    u8::try_from(position).unwrap()
}

fn class(ruleset: &Ruleset, name: &str) -> Standing {
    Standing::Ordinary {
        class: index(position(&ruleset.mechanisms.society.classes, &id(name))),
        grade: None,
    }
}

fn institution(ruleset: &Ruleset, name: &str) -> Standing {
    let kinds = &ruleset.mechanisms.work.institutional_households;
    Standing::Institution {
        kind: index(position(kinds, &id(name))),
    }
}

/// A person who has been `age` years old for a hundred days when the run starts.
fn person(sex: Sex, age: i32) -> PersonRow {
    PersonRow {
        born: -(age * 1461 / 4) - 100,
        sex,
        relation: Relation::Dependant,
        statuses: [0; MAX_DIMENSIONS],
        occupation: None,
        kept_by: None,
    }
}

fn man(age: i32) -> PersonRow {
    person(Sex::Male, age)
}

fn woman(age: i32) -> PersonRow {
    person(Sex::Female, age)
}

/// What a household needs in `days` days: each need by its identifier, with the first good that
/// fills it and the quantity of that good. A good of a ration has no need.
fn needs(
    ruleset: &Ruleset,
    standing: Standing,
    eaters: &[PersonRow],
    days: u32,
) -> Vec<(String, String, i64)> {
    let rules = NeedRules::read(ruleset);
    let mut needs = Vec::new();
    rules.of_household(standing, &COMMON, eaters.iter().cloned(), 0, &mut needs);
    let goods = &ruleset.mechanisms.goods;
    let named = needs.iter().map(|need| {
        let name = need.need.map(|at| goods.needs.iter().nth(at).unwrap());
        let first = &need.goods[0];
        (
            name.map_or(String::new(), |name| name.id.to_string()),
            good(ruleset, first),
            first.to_fill(need.amount.for_days(days)).0,
        )
    });
    named.collect()
}

fn good(ruleset: &Ruleset, filler: &Filler) -> String {
    let mut goods = ruleset.mechanisms.goods.goods.iter();
    goods.nth(filler.good.into()).unwrap().id.to_string()
}

/// The goods that fill the first need of a household of a class, in order, and what each takes in
/// a day.
fn first_need(ruleset: &Ruleset, standing: Standing, eaters: &[PersonRow]) -> Vec<(String, i64)> {
    let rules = NeedRules::read(ruleset);
    let mut needs = Vec::new();
    rules.of_household(standing, &COMMON, eaters.iter().cloned(), 0, &mut needs);
    let need = needs[0];
    let goods = need.goods.iter();
    goods
        .map(|filler| (good(ruleset, filler), filler.to_fill(need.amount).0))
        .collect()
}

fn expect<const N: usize>(rows: [(&str, &str, i64); N]) -> Vec<(String, String, i64)> {
    let rows = rows.into_iter();
    rows.map(|(need, good, quantity)| (need.to_owned(), good.to_owned(), quantity))
        .collect()
}

/// The statuses of a head who holds the status `name`, and the first of every other dimension.
fn head_with(society: &SocietySection, name: &str) -> [u8; MAX_DIMENSIONS] {
    let held = held(society, &id(name));
    let mut head = COMMON;
    head[held.dimension] = index(held.status);
    head
}

/// Changes the declaration `name` of a list.
fn change<T: Declared + Clone>(
    list: &mut Declarations<T>,
    name: &str,
    change: impl FnOnce(&mut T),
) {
    let mut items: Vec<T> = list.iter().cloned().collect();
    change(
        items
            .iter_mut()
            .find(|one| one.id().as_str() == name)
            .unwrap(),
    );
    *list = Declarations::new(items).unwrap();
}

/// A French couple with three children, one of them newly born, and a servant. By the French scale
/// they are 1000 + 800 + 650 + 350 + 350 + 800 thousandths, or 3.95 men.
fn french_family() -> [PersonRow; 6] {
    [
        man(40),
        woman(35),
        woman(8),
        man(2),
        PersonRow { born: 0, ..man(0) },
        woman(20),
    ]
}

#[test]
fn a_french_artisan_household_needs_what_its_ladder_gives_for_its_people() {
    let ruleset = ruleset(FRANCE);
    let artisans = class(&ruleset, "artisans");
    // For each man a day: 720 g of bread grain, of which a kilogram is 1.105 kg of bread; 1.2 kg
    // of firewood, 21 g of salt, 16 litres of water, 700 ml of drink and 90 g of relish.
    assert_eq!(
        needs(&ruleset, artisans, &french_family(), 1),
        expect([
            ("bread-grain", "wheat-bread", 3143),
            ("fuel", "firewood", 4740),
            ("salt", "salt", 83),
            ("water", "water", 63_200),
            ("drink", "wine", 2765),
            ("relish", "meat", 356),
        ])
    );
    // Four weeks take 28 times the exact amounts, and not 28 times the rounded ones.
    assert_eq!(
        needs(&ruleset, artisans, &french_family(), 28),
        expect([
            ("bread-grain", "wheat-bread", 87_994),
            ("fuel", "firewood", 132_720),
            ("salt", "salt", 2323),
            ("water", "water", 1_769_600),
            ("drink", "wine", 77_420),
            ("relish", "meat", 9954),
        ])
    );
}

#[test]
fn a_roman_smallholder_household_needs_what_its_ladder_gives_for_its_people() {
    let ruleset = ruleset(ROME);
    // By the Roman scale these are 1000, 750, 850, 750, 600, 400, 800, 600 and 1000 thousandths,
    // or 6.75 men. The last is a slave, who eats as the others do.
    let people = [
        man(40),
        woman(30),
        man(12),
        woman(12),
        man(7),
        woman(0),
        man(65),
        woman(60),
        man(25),
    ];
    // For each man a day: 650 g of staple, 10.5 litres of water, 750 g of fuel, 9 g of salt, 4 g
    // of cloth, 108 g of relish, 7 g of salt fish, 55 ml of oil and 410 ml of wine.
    assert_eq!(
        needs(&ruleset, class(&ruleset, "smallholders"), &people, 1),
        expect([
            ("home-staple", "wheat", 4388),
            ("water", "water", 70_875),
            ("fuel", "firewood", 5063),
            ("salt", "salt", 61),
            ("clothing", "cloth", 27),
            ("relish", "vegetables-and-fruit", 729),
            ("salt-fish", "salt-fish", 48),
            ("cooking-fat", "olive-oil", 372),
            ("drink", "wine", 2768),
        ])
    );
}

#[test]
fn the_goods_of_a_need_are_in_the_order_of_the_class_after_its_staple() {
    let of = |ruleset: &Ruleset, name: &str| {
        first_need(ruleset, class(ruleset, name), &[man(30)])
            .into_iter()
            .map(|(good, quantity)| format!("{good} {quantity}"))
            .collect::<Vec<_>>()
    };
    let france = ruleset(FRANCE);
    // 720 g of grain, or 795.6 g of bread.
    assert_eq!(
        of(&france, "artisans"),
        ["wheat-bread 796", "rye-bread 796"]
    );
    assert_eq!(
        of(&france, "labourers"),
        ["rye-bread 796", "wheat-bread 796"]
    );
    // Smallholders eat their own rye, and buy rye bread when they have no time to bake.
    assert_eq!(
        of(&france, "smallholders"),
        ["rye 720", "rye-bread 796", "wheat 720", "wheat-bread 796"]
    );
    let rome = ruleset(ROME);
    // 650 g of wheat, 760.5 g of bread or 682.5 g of pulses.
    assert_eq!(of(&rome, "labourers"), ["bread 761", "pulses 683"]);
    assert_eq!(
        of(&rome, "smallholders"),
        ["wheat 650", "bread 761", "pulses 683"]
    );
}

#[test]
fn the_members_of_an_institutional_household_need_their_rations() {
    let france = ruleset(FRANCE);
    let people = [man(50), man(30), woman(40), woman(10)];
    // 800 g for a man and 640 g for a woman. A child has no ration.
    assert_eq!(
        needs(
            &france,
            institution(&france, "hospital-household"),
            &people,
            1
        ),
        expect([("", "rye-bread", 2240)])
    );
    assert_eq!(
        needs(
            &france,
            institution(&france, "priory-household"),
            &people,
            7
        ),
        expect([("", "rye-bread", 11_200)])
    );
    let rome = ruleset(ROME);
    // A kilogram of bread and 20 ml of oil for a man, and 750 g and 15 ml for a woman.
    assert_eq!(
        needs(&rome, institution(&rome, "public-slaves"), &people, 1),
        expect([("", "bread", 2750), ("", "olive-oil", 55)])
    );
    // The assize brings its own food.
    let assize = institution(&rome, "governors-assize");
    assert_eq!(needs(&rome, assize, &people, 1), expect([]));
}

#[test]
fn a_ration_by_rank_is_had_only_where_the_group_has_no_other() {
    let mut rome = ruleset(ROME);
    let slaves = institution(&rome, "public-slaves");
    let kinds = &mut rome.mechanisms.work.institutional_households;
    change(kinds, "public-slaves", |kind| {
        let rations = &mut kind.support.as_mut().unwrap().rations;
        let mut clerk = rations[0].clone();
        clerk.occupation = Some(id("clerk"));
        clerk.goods.truncate(1);
        clerk.goods[0].quantity = Number::new(1500);
        rations.insert(0, clerk);
        rations[2].occupation = Some(id("servant"));
    });
    assert_eq!(
        needs(&rome, slaves, &[man(30), woman(30)], 1),
        expect([("", "bread", 1750), ("", "olive-oil", 35)])
    );
}

#[test]
fn a_household_needs_nothing_when_nobody_eats_in_it() {
    let ruleset = ruleset(FRANCE);
    for standing in [
        class(&ruleset, "notables"),
        institution(&ruleset, "priory-household"),
    ] {
        assert_eq!(needs(&ruleset, standing, &[], 1), expect([]));
    }
}

#[test]
fn a_grade_with_a_ladder_needs_what_it_gives_in_place_of_the_class() {
    let mut rome = ruleset(ROME);
    let classes = &mut rome.mechanisms.society.classes;
    let position = position(classes, &id("notables"));
    let only = |ladder: &Ladder, need: &str| {
        let rungs = ladder.rungs.iter().filter(|rung| rung.id.as_str() == need);
        let rungs = Declarations::new(rungs.cloned().collect()).unwrap();
        Some(Ladder {
            rungs,
            protected: None,
            ..ladder.clone()
        })
    };
    let first = |rome: &Ruleset, grade| {
        let standing = Standing::Ordinary {
            class: index(position),
            grade,
        };
        needs(rome, standing, &[man(30)], 1).remove(0).0
    };
    change(classes, "notables", |class| {
        let ladder = class.ladder.clone().unwrap();
        change(&mut class.grades, "senatorial", |grade| {
            grade.ladder = only(&ladder, "drink");
        });
        change(&mut class.grades, "untitled", |grade| {
            grade.ladder = only(&ladder, "salt");
        });
    });
    assert_eq!(first(&rome, None), "staple");
    assert_eq!(first(&rome, Some(1)), "drink");
    assert_eq!(first(&rome, Some(2)), "staple");
    assert_eq!(first(&rome, Some(4)), "salt");

    // Without a ladder of the class, a household that has no grade yet is taken to be in the last.
    change(&mut rome.mechanisms.society.classes, "notables", |class| {
        class.ladder = None;
    });
    assert_eq!(first(&rome, None), "salt");
    assert_eq!(first(&rome, Some(1)), "drink");
}

#[test]
fn a_household_meets_the_rungs_that_oblige_it_before_any_other() {
    let mut rome = ruleset(ROME);
    let by_status = |status: &str| Obliged::Status { status: id(status) };
    let by_grade = |grade: &str| Obliged::Grade { grade: id(grade) };
    change(&mut rome.mechanisms.society.classes, "notables", |class| {
        let ladder = class.ladder.as_mut().unwrap();
        change(&mut ladder.rungs, "fuel", |rung| {
            rung.obligatory = vec![by_status("senatorial"), by_grade("untitled")];
        });
        change(&mut ladder.rungs, "clothing", |rung| {
            rung.obligatory = vec![by_status("senatorial")];
        });
        change(&mut ladder.rungs, "drink", |rung| {
            rung.obligatory = vec![by_grade("decurion")];
        });
    });
    let order = |rome: &Ruleset, head: &str, grade: Option<u8>| {
        let Standing::Ordinary { class, .. } = class(rome, "notables") else {
            unreachable!("notables are a class");
        };
        let head = head_with(&rome.mechanisms.society, head);
        let rules = NeedRules::read(rome);
        let mut needs = Vec::new();
        let standing = Standing::Ordinary { class, grade };
        rules.of_household(standing, &head, [man(30)], 0, &mut needs);
        let declared = &rome.mechanisms.goods.needs;
        let names = needs.iter().map(|need| {
            let need = declared.iter().nth(need.need.unwrap());
            need.unwrap().id.to_string()
        });
        names.collect::<Vec<_>>().join(" ")
    };
    let usual = "staple water fuel salt clothing relish salt-fish cooking-fat drink";
    assert_eq!(order(&rome, "equestrian", None), usual);
    assert_eq!(order(&rome, "equestrian", Some(2)), usual);
    // Those of a senator are in the order of the ladder among themselves.
    assert_eq!(
        order(&rome, "senatorial", Some(1)),
        "fuel clothing staple water salt relish salt-fish cooking-fat drink"
    );
    assert_eq!(
        order(&rome, "equestrian", Some(3)),
        "drink staple water fuel salt clothing relish salt-fish cooking-fat"
    );
    // One without a grade is taken to be in the last where only the grades have ladders.
    change(&mut rome.mechanisms.society.classes, "notables", |class| {
        let ladder = class.ladder.take();
        change(&mut class.grades, "untitled", |grade| grade.ladder = ladder);
    });
    assert_eq!(
        order(&rome, "equestrian", None),
        "fuel staple water salt clothing relish salt-fish cooking-fat drink"
    );
}

#[test]
fn a_need_at_two_rungs_is_two_needs_and_one_on_a_mark_applies_on_its_days() {
    let mut france = ruleset(FRANCE);
    let labourers = class(&france, "labourers");
    let marks = &france.mechanisms.time.calendar.marks;
    let christmas = position(marks, &id("christmas"));
    change(
        &mut france.mechanisms.society.classes,
        "labourers",
        |class| {
            let ladder = class.ladder.as_mut().unwrap();
            let mut rungs: Vec<Rung> = ladder.rungs.iter().cloned().collect();
            let feast = rungs.iter().find(|rung| rung.id.as_str() == "relish");
            let mut feast = feast.unwrap().clone();
            feast.id = id("feast");
            feast.marks = vec![id("christmas")];
            rungs.push(feast);
            ladder.rungs = Declarations::new(rungs).unwrap();
        },
    );
    let rules = NeedRules::read(&france);
    let mut needs = Vec::new();
    rules.of_household(labourers, &COMMON, [man(30)], 0, &mut needs);
    let [.., usual, feast] = needs[..] else {
        panic!("there are two needs at least");
    };
    assert_eq!((usual.need, usual.amount), (feast.need, Amount(60_000)));
    assert_eq!(feast.amount, Amount(60_000));
    assert!(usual.applies(|_| false));
    assert!(!feast.applies(|_| false));
    assert!(feast.applies(|mark| mark == christmas));
}

#[test]
fn a_good_is_forbidden_on_its_marks_to_those_whose_status_the_ruleset_gives() {
    let mut france = ruleset(FRANCE);
    let marks = &france.mechanisms.time.calendar.marks;
    let [friday, lent, sunday] =
        ["friday", "lent", "sunday"].map(|mark| position(marks, &id(mark)));
    let society = &france.mechanisms.society;
    let [noble, commoner] = ["noble", "commoner"].map(|status| head_with(society, status));
    change(&mut france.mechanisms.goods.needs, "relish", |need| {
        let garden = need.members.last_mut().unwrap();
        garden.forbidden.push(Forbidden {
            mark: id("sunday"),
            statuses: vec![id("noble")],
        });
    });
    let rules = NeedRules::read(&france);
    let mut needs = Vec::new();
    rules.of_household(class(&france, "great"), &COMMON, [man(30)], 0, &mut needs);
    let relish = needs.last().unwrap().goods;
    let [meat, .., garden] = relish else {
        panic!("relish has several goods");
    };
    let cheese = relish
        .iter()
        .find(|filler| good(&france, filler) == "cheese");
    let cheese = cheese.unwrap();
    // Nobody eats meat on a Friday or cheese in Lent.
    assert!(!meat.is_allowed(&commoner, |mark| mark == friday));
    assert!(meat.is_allowed(&commoner, |mark| mark == sunday));
    assert!(cheese.is_allowed(&commoner, |mark| mark == friday));
    assert!(!cheese.is_allowed(&commoner, |mark| mark == lent));
    assert!(!garden.is_allowed(&noble, |mark| mark == sunday));
    assert!(garden.is_allowed(&commoner, |mark| mark == sunday));
}

#[test]
fn a_person_passes_from_one_band_of_the_scale_to_the_next_on_a_birthday() {
    let ruleset = ruleset(FRANCE);
    let rules = NeedRules::read(&ruleset);
    let labourers = class(&ruleset, "labourers");
    // Ten years have passed since the day after the birth on day 1, and fifteen 1,826 days later.
    let boy = PersonRow {
        born: -TEN_YEARS,
        ..man(0)
    };
    assert_eq!([0, 1].map(|day| boy.age_on(day)), [9, 10]);
    assert_eq!([1826, 1827].map(|day| boy.age_on(day)), [14, 15]);
    let salt = |day: u32| {
        let mut needs = Vec::new();
        rules.of_household(labourers, &COMMON, [boy.clone()], day, &mut needs);
        needs[2].amount
    };
    // 21 g for a man, and 650 thousandths of it for a child from five to fourteen.
    assert_eq!([1826, 1827].map(salt), [Amount(13_650), Amount(21_000)]);
    // One who is born later is taken to be newly born.
    let unborn = PersonRow { born: 90, ..man(0) };
    assert_eq!(unborn.age_on(0), 0);
}

#[test]
fn a_person_who_starts_the_run_at_an_age_is_of_that_age_whatever_the_birthday() {
    for age in 0..110 {
        for birthday in 0..365 {
            let person = PersonRow {
                born: -(age * 1461 / 4) - 1 - birthday,
                ..man(0)
            };
            assert_eq!(i32::try_from(person.age_on(0)), Ok(age), "{birthday}");
        }
    }
}

#[test]
fn the_list_is_used_again_for_the_next_household() {
    let ruleset = ruleset(FRANCE);
    let rules = NeedRules::read(&ruleset);
    let mut needs = Vec::new();
    rules.of_household(
        class(&ruleset, "artisans"),
        &COMMON,
        [man(30)],
        0,
        &mut needs,
    );
    assert_eq!(needs.len(), 6);
    let priory = institution(&ruleset, "priory-household");
    rules.of_household(priory, &COMMON, [man(30)], 0, &mut needs);
    assert_eq!(needs.len(), 1);
    assert_eq!(needs[0].need, None);
}

#[test]
fn an_amount_too_great_to_count_is_the_greatest() {
    let filler = Filler {
        good: 0,
        per_unit: Quantity(i64::MAX),
        forbidden: Vec::new(),
    };
    let most = Amount(u64::MAX);
    assert_eq!(most.for_days(2), most);
    assert_eq!(filler.to_fill(most), Quantity::MAX);
}
