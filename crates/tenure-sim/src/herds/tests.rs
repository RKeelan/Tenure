//! Tests of the herds of the rural units.

use std::sync::Arc;

use tenure_core::fixed::Quantity;
use tenure_core::ruleset::mechanisms::Declarations;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::production::Herd;
use tenure_core::ruleset::working_time::Latitude;

use super::*;
use crate::fixtures::{add_unit_of_turn, change, town_run};
use crate::rural::{AgeBands, BandRow, LandRow};
use crate::step::{Observer, System};

const DUNG: Good = Good(13);
const SHEEP: Good = Good(14);
const WOOL: Good = Good(15);

/// The kind of land that is pasture in the ruleset of the fixtures.
const PASTURE: u8 = 2;

/// A run with one village, which has so many square metres of pasture and so many boys, and whose
/// ruleset is changed. The monthly work of the village is on the days with the remainder `turn`
/// from 28.
///
/// A hectare of pasture carries four sheep. Ten of them take 18,000 minutes of a boy's work in a
/// year, and yield 12 kg of wool, 7 lambs and 3 t of dung.
fn village_on(turn: u64, area: u64, boys: u32, change: impl FnOnce(&mut Ruleset)) -> Run {
    let mut run = town_run();
    run.latitude = Latitude::from_tenths(489);
    change(Arc::make_mut(&mut run.ruleset));
    let land = LandRow {
        kind: PASTURE,
        area,
    };
    let unit = add_unit_of_turn(&mut run, turn, vec![land]);
    let bands = AgeBands::read(&run.ruleset);
    // The working ages of a boy are from 7 to 13.
    let is_first = |age: &u32| *age >= 7;
    let first = bands.starts().iter().position(is_first).unwrap();
    let mut people = vec![BandRow { female: 0, male: 0 }; bands.starts().len()];
    people[first].male = boys;
    // They are under a bond, so they work all of the land though there are no households.
    run.rural.add_people(unit, [0; 6], Some(0), people);
    run.herds = Herds::read(&run.ruleset, &run.rural, &run.holdings);
    run
}

/// A [village](village_on) with 100 hectares of pasture, which carry 400 sheep. Its monthly work is
/// on day 1 and every 28 days after it.
fn village(boys: u32, change: impl FnOnce(&mut Ruleset)) -> Run {
    village_on(1, 1_000_000, boys, change)
}

/// Runs the days up to and including `day`.
fn run_through(run: &mut Run, day: u32) {
    while run.events.next_day() <= day {
        run.step(&mut (), &mut ());
    }
}

/// How much of a good the village has.
fn stock(run: &Run, good: Good) -> i64 {
    let holder = run.accounts.holders().table().iter().next().unwrap();
    run.accounts.stock(Account::Holder(holder), good).unwrap().0
}

#[test]
fn the_herds_of_a_kind_of_land_have_equal_parts_of_it() {
    let head = |run: &Run| run.herds.0.iter().map(|row| row.head).collect::<Vec<_>>();
    assert_eq!(head(&village(0, |_| ())), [400]);
    let with_cattle = |ruleset: &mut Ruleset| {
        let herds = &mut ruleset.mechanisms.production.herds;
        let sheep = herds.iter().next().unwrap().clone();
        let mut cattle: Herd = sheep.clone();
        cattle.id = Id::new("cattle").unwrap();
        cattle.stocking.head = Number::new(3);
        cattle.stocking.hectares = Number::new(7);
        *herds = Declarations::new(vec![sheep, cattle]).unwrap();
    };
    // Fifty hectares carry 21.4 cattle.
    assert_eq!(head(&village(0, with_cattle)), [200, 21]);

    let half_grazed = |ruleset: &mut Ruleset| {
        let land_use = ruleset.mechanisms.production.land_use.as_mut().unwrap();
        change(&mut land_use.kinds, |kind| {
            if let Some(Course::Grazing { share }) = kind.courses.first_mut() {
                *share = Number::new(500);
            }
        });
    };
    assert_eq!(head(&village(0, half_grazed)), [200]);
    let none = |ruleset: &mut Ruleset| {
        ruleset.mechanisms.production.herds = Declarations::default();
    };
    assert!(head(&village(0, none)).is_empty());
}

#[test]
fn a_herd_yields_the_evening_before_the_monthly_work_for_the_days_since_the_last() {
    let mut run = village(100, |_| ());
    // The herd takes 720,000 minutes a year, or 1,971 on the first day, which are used up by then.
    run_through(&mut run, 0);
    assert_eq!(run.herds.0[0].minutes, 0);
    assert_eq!([WOOL, DUNG].map(|good| stock(&run, good)), [1314, 328_542]);
    assert!([0, 1].contains(&stock(&run, SHEEP)));
    run_through(&mut run, 1);
    assert_eq!(run.herds.0[0].minutes, 1971);

    run_through(&mut run, 27);
    assert_eq!(run.herds.0[0].minutes, 53_223);
    assert_eq!(stock(&run, WOOL), 1314);
    run_through(&mut run, 28);
    assert_eq!(run.herds.0[0].minutes, 0);
    let held = [WOOL, DUNG].map(|good| stock(&run, good));
    assert_eq!(held, [1314 + 36_796, 328_542 + 9_199_178]);
    // There are 0.77 lambs and then 21.46.
    assert!((21..=23).contains(&stock(&run, SHEEP)));
}

#[test]
fn a_herd_yields_nothing_for_the_days_before_the_run() {
    // The evening before the monthly work of day 0 is before the run starts.
    let mut run = village_on(0, 1_000_000, 100, |_| ());
    run_through(&mut run, 26);
    assert_eq!(stock(&run, WOOL), 0);
    run_through(&mut run, 27);
    assert_eq!(stock(&run, WOOL), 36_796);
    run_through(&mut run, 54);
    assert_eq!(stock(&run, WOOL), 36_796);
    run_through(&mut run, 55);
    assert_eq!(stock(&run, WOOL), 2 * 36_796);
}

#[test]
fn a_run_saved_between_the_yield_and_the_monthly_work_goes_on_alike() {
    let mut run = village(100, |_| ());
    run_through(&mut run, 28);
    assert_eq!(stock(&run, WOOL), 1314 + 36_796);
    assert!(Span::Month.is_due(run.herds.0[0].unit, 29));
    let file = run.save(Vec::new(), "1").unwrap();
    let mut loaded = Run::load(&file[..], u64::MAX).unwrap();
    for day in 29..60 {
        assert_eq!(loaded.digest(), run.digest(), "before day {day}");
        run_through(&mut run, day);
        run_through(&mut loaded, day);
    }
    assert_eq!(loaded.digest(), run.digest());
    assert_eq!(stock(&loaded, WOOL), 1314 + 2 * 36_796);
}

#[test]
fn a_herd_with_too_few_hands_yields_less() {
    let mut run = village(1, |_| ());
    let mut done = 0;
    // Day 3 is a Sunday, on which the animals need care as well.
    for day in 0..4 {
        run_through(&mut run, day);
        let half_a_day = u64::from(working_day(&run, day).minutes()) / 2;
        assert!((200..260).contains(&half_a_day), "{half_a_day}");
        if day == 0 {
            // The whole herd yields 1,314 g for 1,971 minutes, and what is done counts from there.
            let wool = u64::try_from(stock(&run, WOOL)).unwrap();
            assert_eq!(wool, 12_000 * 40 * 4 * half_a_day / (1461 * 1971));
        } else {
            done += half_a_day;
        }
        assert_eq!(run.herds.0[0].minutes, done, "day {day}");
    }

    let mut run = village(0, |_| ());
    run_through(&mut run, 28);
    assert_eq!(
        run.accounts
            .stocks(run.accounts.holders().table().iter().next().unwrap())
            .count(),
        0
    );
}

#[test]
fn a_small_herd_with_all_its_labour_yields_in_full() {
    // Three sheep yield 9.9 g of wool in a day and 275.97 g in 28 days.
    let mut run = village_on(1, 7500, 1, |_| ());
    assert_eq!(run.herds.0[0].head, 3);
    run_through(&mut run, 0);
    assert_eq!([WOOL, DUNG].map(|good| stock(&run, good)), [9, 2464]);
    run_through(&mut run, 28);
    let held = [WOOL, DUNG].map(|good| stock(&run, good));
    assert_eq!(held, [9 + 275, 2464 + 68_993]);

    // One animal takes no whole minute in a day, and 7.7 in 28 days.
    let mut run = village_on(1, 2500, 1, |ruleset| {
        change(&mut ruleset.mechanisms.production.herds, |herd| {
            herd.per = None;
            herd.labour[0].minutes = Number::new(100);
        });
    });
    assert_eq!(run.herds.0[0].head, 1);
    run_through(&mut run, 0);
    assert_eq!(stock(&run, WOOL), 32);
    run_through(&mut run, 27);
    assert_eq!(run.herds.0[0].minutes, 7);
    run_through(&mut run, 28);
    assert_eq!(stock(&run, WOOL), 32 + 919);
}

/// The rows that the monthly work and production touched.
#[derive(Default)]
struct Touched(Vec<(System, u64)>);

impl Observer for Touched {
    fn begin(&mut self, _: System) {}

    fn end(&mut self, system: System, rows: u64) {
        if matches!(system, System::Monthly | System::Production) {
            self.0.push((system, rows));
        }
    }
}

#[test]
fn the_rows_that_the_herds_touch_are_counted() {
    let mut run = village(1, |_| ());
    let bands = AgeBands::read(&run.ruleset).starts().len() as u64;
    run_through(&mut run, 1);
    // Every unit is read to find those whose monthly work is due, on a day when none is. Tending
    // reads the unit, the herd, the people and their bands of age.
    let mut touched = Touched::default();
    run.step(&mut touched, &mut ());
    let expected = [(System::Monthly, 1), (System::Production, 3 + bands)];
    assert_eq!(touched.0, expected);
}

#[test]
fn a_herd_that_takes_no_labour_yields_by_the_day() {
    let mut run = village(0, |ruleset| {
        let herds = &mut ruleset.mechanisms.production.herds;
        change(herds, |herd| herd.labour.clear());
    });
    run_through(&mut run, 0);
    assert_eq!(stock(&run, WOOL), 1314);
    run_through(&mut run, 28);
    assert_eq!(stock(&run, WOOL), 1314 + 36_796);
}

#[test]
fn what_an_account_cannot_hold_is_lost() {
    let mut run = village(100, |ruleset| {
        change(&mut ruleset.mechanisms.production.herds, |herd| {
            herd.outputs[0].quantity = Number::new(Quantity(i64::MAX));
        });
    });
    run_through(&mut run, 56);
    assert!(stock(&run, WOOL) > 0);
    assert!(stock(&run, SHEEP) > 0);
}
