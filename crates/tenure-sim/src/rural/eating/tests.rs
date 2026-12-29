//! Tests of the eating of a village, with the ruleset of the fixtures.
//!
//! A smallholder there needs 900 g of bread grain a day, first of wheat and then of rye, and
//! nothing else that he eats. A sheep needs 1.5 kg of hay a day, or 700 g of oats for each kilogram
//! of hay, from 12 November to 22 April in the Julian calendar.

use std::sync::Arc;

use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::society::MAX_DIMENSIONS;
use tenure_core::ruleset::working_time::Latitude;

use super::*;
use crate::accounts::owners;
use crate::fixtures::{add_unit_of_turn, change, town_run};
use crate::herds::Herds;
use crate::rural::{AgeBands, BandRow, ClassRow, LandRow};
use crate::step::{Observer, System};

const WHEAT: Good = Good(0);
const RYE: Good = Good(1);
const OATS: Good = Good(2);
const HAY: Good = Good(3);
const STRAW: Good = Good(12);

const ARABLE: u8 = 0;
const PASTURE: u8 = 2;
const SMALLHOLDER: u8 = 3;

/// 1 January, 30 June, 1 October and 15 November 1970.
const WINTER: i64 = 0;
const SUMMER: i64 = 180;
const OCTOBER: i64 = 273;
const NOVEMBER: i64 = 318;

/// What the ten men of the village eat in a day, in grams of wheat.
const A_DAY: i64 = 9000;

/// The seed of the 33.4 hectares of wheat in the village, in grams. It is sown until 24 November.
const WHEAT_SEED: i64 = 6_012_000;

/// The seed of the 33.3 hectares of oats in the village, in grams.
const OAT_SEED: i64 = 6_660_000;

/// A run with one village, which has these goods and so many hectares of pasture. It has 100
/// hectares of arable land and ten smallholders. Its monthly work is on the days with the remainder
/// `turn` from 28, and day 0 is the date `first_day`.
///
/// A hectare of pasture carries four sheep.
fn village_of_turn(
    turn: u64,
    first_day: i64,
    pasture: u64,
    goods: &[(Good, i64)],
    change: impl FnOnce(&mut Ruleset),
) -> Run {
    let mut run = town_run();
    run.first_day = first_day;
    run.latitude = Latitude::from_tenths(489);
    change(Arc::make_mut(&mut run.ruleset));
    run.need_rules = crate::needs::NeedRules::read(&run.ruleset);
    let land = [(ARABLE, 100), (PASTURE, pasture)];
    let land = land.map(|(kind, hectares)| LandRow {
        kind,
        area: hectares * 10_000,
    });
    let unit = add_unit_of_turn(&mut run, turn, land.to_vec());
    let class = ClassRow {
        class: SMALLHOLDER,
        number: 10,
    };
    run.rural.add_households(unit, vec![class]);
    let bands = AgeBands::read(&run.ruleset);
    let mut people = vec![BandRow { female: 0, male: 0 }; bands.starts().len()];
    let grown = bands.starts().iter().rposition(|&start| start <= 30);
    people[grown.unwrap()].male = 10;
    run.rural
        .add_people(unit, [0; MAX_DIMENSIONS], None, people);
    let account = run.accounts.holders().table().iter().next().unwrap();
    for &(good, quantity) in goods {
        let amount = Amount::Goods(good, Quantity(quantity));
        let (from, to) = (Account::Production, Account::Holder(account));
        let given = run.accounts.transfer(from, to, amount, Category::Opening);
        given.unwrap();
    }
    run.herds = Herds::read(&run.ruleset, &run.rural, &run.holdings);
    run.tillage = Tillage::read(&run.rural, &run.holdings);
    run
}

/// A [village](village_of_turn) whose monthly work is on day 1 and every 28 days after it.
fn village(
    first_day: i64,
    pasture: u64,
    goods: &[(Good, i64)],
    change: impl FnOnce(&mut Ruleset),
) -> Run {
    village_of_turn(1, first_day, pasture, goods, change)
}

/// Runs the days up to and including `day`, and checks the accounts after each.
fn run_through(run: &mut Run, day: u32) {
    while run.events.next_day() <= day {
        run.step(&mut (), &mut ());
        let owners = owners(
            &run.population,
            &run.actors,
            &run.rural,
            &run.establishments,
        );
        assert_eq!(run.accounts.check(owners), Ok(()));
    }
}

/// How much of a good the village has.
fn stock(run: &Run, good: Good) -> i64 {
    let holder = run.accounts.holders().table().iter().next().unwrap();
    run.accounts.stock(Account::Holder(holder), good).unwrap().0
}

#[test]
fn a_unit_eats_on_day_0_and_then_once_in_28_days() {
    let start = 100 * A_DAY;
    let mut run = village(SUMMER, 0, &[(WHEAT, start)], |_| ());
    // The first time is for the day before its first monthly work.
    for (day, eaten) in [(0, 1), (1, 29), (28, 29), (29, 57), (56, 57), (57, 85)] {
        run_through(&mut run, day);
        assert_eq!(stock(&run, WHEAT), start - eaten * A_DAY, "day {day}");
    }
    let consumed = run.accounts.stock(Account::Consumption, WHEAT).unwrap();
    assert_eq!(consumed.0, 85 * A_DAY);
}

#[test]
fn a_unit_eats_what_there_is_when_it_is_too_little() {
    // The wheat lasts for 10 of the 28 days, and the rye, which takes 1,050 g for a kilogram of
    // wheat, for 4 more.
    let rye = 4 * A_DAY * 1050 / 1000;
    let goods = [(WHEAT, 11 * A_DAY), (RYE, rye)];
    let mut run = village(SUMMER, 0, &goods, |_| ());
    run_through(&mut run, 0);
    let held = |run: &Run| [WHEAT, RYE].map(|good| stock(run, good));
    assert_eq!(held(&run), [10 * A_DAY, rye]);
    run_through(&mut run, 1);
    assert_eq!(held(&run), [0, 0]);
    run_through(&mut run, 30);
    assert_eq!(held(&run), [0, 0]);
}

#[test]
fn people_eat_the_seed_when_they_have_nothing_else() {
    // They would sooner eat wheat than rye, of which a kilogram fills as much as 952 g of wheat.
    let rye = A_DAY * 1050 / 1000;
    let goods = [(WHEAT, WHEAT_SEED + 11 * A_DAY), (RYE, 20 * rye)];
    let mut run = village(OCTOBER, 0, &goods, |_| ());
    let held = |run: &Run| [WHEAT, RYE].map(|good| stock(run, good));
    run_through(&mut run, 0);
    assert_eq!(held(&run), [WHEAT_SEED + 10 * A_DAY, 20 * rye]);
    run_through(&mut run, 1);
    assert_eq!(held(&run), [WHEAT_SEED, 2 * rye]);
    run_through(&mut run, 29);
    assert_eq!(held(&run), [WHEAT_SEED - 26 * A_DAY, 0]);
}

#[test]
fn what_the_herds_yield_is_there_for_the_next_monthly_work() {
    // The sheep take no labour, and ten of them yield this much wheat a year. 400 of them yield
    // what the village eats, and 2 g more in 28 days.
    let wheat = 82_182;
    let give_wheat = |ruleset: &mut Ruleset| {
        let good = ruleset.mechanisms.goods.goods.iter().next().unwrap();
        let good = good.id.clone();
        change(&mut ruleset.mechanisms.production.herds, |herd| {
            herd.labour.clear();
            herd.outputs.truncate(1);
            herd.outputs[0].good = good.clone();
            herd.outputs[0].quantity = Number::new(Quantity(wheat));
        });
    };
    // Its first monthly work may be on day 0, on the day after, or later.
    for turn in [0, 1, 5] {
        let start = [(WHEAT, 28 * A_DAY)];
        let mut run = village_of_turn(turn, SUMMER, 100, &start, give_wheat);
        for month in 0..4 {
            let day = u32::try_from(turn).unwrap() + 28 * month;
            run_through(&mut run, day);
            let eaten = run.accounts.stock(Account::Consumption, WHEAT).unwrap();
            assert_eq!(eaten.0, i64::from(day + 28) * A_DAY, "day {day}");
        }
    }
}

#[test]
fn animals_eat_fodder_outside_the_season_of_grazing() {
    let start = 100_000_000;
    // The 400 sheep eat 600 kg a day.
    let eaten = |first_day, through| {
        let mut run = village(first_day, 100, &[(HAY, start)], |_| ());
        run_through(&mut run, through);
        start - stock(&run, HAY)
    };
    assert_eq!(eaten(WINTER, 0), 600_000);
    assert_eq!(eaten(WINTER, 1), 29 * 600_000);
    assert_eq!(eaten(SUMMER, 1), 0);
    // They graze up to 24 November, which is day 9, and the village eats for the days to day 28.
    assert_eq!(eaten(NOVEMBER, 0), 0);
    assert_eq!(eaten(NOVEMBER, 1), 19 * 600_000);
}

#[test]
fn a_herd_with_no_season_of_grazing_grazes_all_year() {
    let mut run = village(WINTER, 100, &[(HAY, 1_000_000)], |ruleset| {
        change(&mut ruleset.mechanisms.production.herds, |herd| {
            herd.grazing = None;
        });
    });
    run_through(&mut run, 1);
    assert_eq!(stock(&run, HAY), 1_000_000);
}

#[test]
fn animals_leave_the_seed_of_the_next_sowing() {
    let goods = [(HAY, 1_000_000), (OATS, OAT_SEED + 300_000)];
    let mut run = village(WINTER, 100, &goods, |_| ());
    let held = |run: &Run| [HAY, OATS].map(|good| stock(run, good));
    run_through(&mut run, 0);
    assert_eq!(held(&run), [400_000, OAT_SEED + 300_000]);
    // The hay that is left lasts for less than a day, and the oats that they may have for less
    // than another.
    run_through(&mut run, 1);
    assert_eq!(held(&run), [0, OAT_SEED]);
    run_through(&mut run, 29);
    assert_eq!(held(&run), [0, OAT_SEED]);
}

#[test]
fn seed_that_can_still_be_threshed_is_not_kept_of_the_grain() {
    // A kilogram of straw makes 800 g of oats here.
    let thresh = |ruleset: &mut Ruleset| {
        let [straw, oats] = [STRAW, OATS].map(|good| {
            let mut goods = ruleset.mechanisms.goods.goods.iter();
            goods.nth(good.0.into()).unwrap().id.clone()
        });
        change(&mut ruleset.mechanisms.production.recipes, |recipe| {
            if recipe.id.as_str() == "mill-wheat" {
                recipe.inputs[0].good = straw.clone();
                recipe.outputs[0].good = oats.clone();
            }
        });
    };
    let goods = [(STRAW, 1_000_000), (OATS, OAT_SEED)];
    let mut run = village(WINTER, 100, &goods, thresh);
    run_through(&mut run, 1);
    assert_eq!(stock(&run, OATS), OAT_SEED - 800_000);
    assert_eq!(stock(&run, STRAW), 1_000_000);
}

#[test]
fn people_eat_before_the_animals_and_may_eat_the_seed() {
    let eat_oats = |ruleset: &mut Ruleset| {
        let oats = ruleset.mechanisms.goods.goods.iter().nth(OATS.0.into());
        let oats = oats.unwrap().id.clone();
        change(&mut ruleset.mechanisms.goods.needs, |need| {
            if need.id.as_str() == "bread-grain" {
                need.members[0].good = oats.clone();
            }
        });
    };
    let spare = A_DAY + 100_000;
    let mut run = village(WINTER, 100, &[(OATS, OAT_SEED + spare)], eat_oats);
    run_through(&mut run, 0);
    assert_eq!(stock(&run, OATS), OAT_SEED);
    run_through(&mut run, 1);
    assert_eq!(stock(&run, OATS), OAT_SEED - 28 * A_DAY);
}

/// The rows that the monthly work touched each day.
#[derive(Default)]
struct Touched(Vec<u64>);

impl Observer for Touched {
    fn begin(&mut self, _: System) {}

    fn end(&mut self, system: System, rows: u64) {
        if system == System::Monthly {
            self.0.push(rows);
        }
    }
}

#[test]
fn the_rows_that_eating_touches_are_counted() {
    let goods = [(WHEAT, 1000 * A_DAY), (HAY, 1_000_000_000)];
    let mut run = village(WINTER, 100, &goods, |_| ());
    let bands = AgeBands::read(&run.ruleset).starts().len() as u64;
    let mut touched = Touched::default();
    for _ in 0..3 {
        run.step(&mut touched, &mut ());
    }
    // The unit, and if it eats its one class, its people with their bands of age, its two goods
    // and its herd.
    let eating = 1 + 1 + (1 + bands) + 2 + 1;
    assert_eq!(touched.0, [eating, eating, 1]);
}
