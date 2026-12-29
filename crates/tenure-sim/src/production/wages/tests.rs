//! Tests of the wages of a day's work.

use serde_json::json;
use tenure_core::fixed::Money;
use tenure_core::ruleset::calendar::{Anchor, Ordinal};
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::work::Period;

use super::*;
use crate::accounts::{Account, Amount, Asset, Category, Good};
use crate::debts::pay;
use crate::fixtures::{change, town_run};
use crate::production::day::tests::{
    PLOUGH, SERVANT_BY_YEAR, SMITH_BY_THE_DAY, SMITHY, WEAVING, Works,
};
use crate::production::plan::tests::retain;

/// Rye.
const RYE: Good = Good(1);

/// The day of the first Michaelmas of the runs, which is 29 September in the Julian calendar and
/// 12 October in the modern one, and that of the next.
const MICHAELMAS: [u32; 2] = [284, 649];

/// A Sunday, on which nobody works, and which begins a week of the establishment.
const SUNDAY: u32 = 10;

/// Changes the term of hire at a position in a run, in which one bond comes before them.
fn change_term(works: &mut Works, position: usize, to: impl Fn(&mut TermOfHire)) {
    let terms = &mut works.ruleset().mechanisms.work.terms_of_hire;
    let id = terms.iter().nth(position - 1).unwrap().id.clone();
    change(terms, |term| {
        if term.id == id {
            to(term);
        }
    });
}

/// The wages that are owed: the place of the household among the homes of the people, the amount
/// and the day on which it falls due.
fn owed(works: &Works) -> Vec<(usize, i64, u32)> {
    let debts = works.run.debts.iter().map(|debt| {
        assert_eq!(debt.key.cause, Cause::Wage);
        assert_eq!(debt.key.debtor.id(), works.id.get());
        let mut homes = works.homes.iter();
        let home = homes.position(|home| home.get() == debt.key.creditor.id());
        (home.unwrap(), debt.amount, debt.key.due)
    });
    debts.collect()
}

/// Has a day's work done for one plough more than there are.
fn make_a_plough(works: &mut Works, day: u32) {
    let [ploughs] = works.stock([PLOUGH]);
    works.paid_day(day, &[(PLOUGH, ploughs + 1)]);
}

/// Gives the establishment money from outside.
fn give(works: &mut Works, money: i64) {
    let amount = Amount::Money(Money(money));
    let to = Account::Holder(works.account);
    let given = &mut works.run.accounts;
    given
        .transfer(Account::Outside, to, amount, Category::Sale)
        .unwrap();
}

#[test]
fn a_day_called_is_paid_at_the_end_of_the_week() {
    // A plough takes the smith who runs the place and one of the two hired ones a whole day.
    let day = Some(SMITH_BY_THE_DAY);
    let mut works = Works::new(SMITHY, &[(None, 600), (day, 600), (day, 600)]);
    let homes = [1, 2].map(|home| {
        let account = works
            .run
            .accounts
            .open(Owner::Household(works.homes[home]))
            .unwrap();
        Account::Holder(account)
    });
    assert!(Span::Week.is_due(works.id, SUNDAY));
    let saturday = SUNDAY + 6;
    make_a_plough(&mut works, SUNDAY);
    assert!(owed(&works).is_empty());
    make_a_plough(&mut works, SUNDAY + 1);
    assert_eq!(owed(&works), [(1, 3000, saturday)]);
    for day in SUNDAY + 2..=saturday {
        make_a_plough(&mut works, day);
    }
    assert_eq!(works.stock([PLOUGH]), [6]);
    assert_eq!(owed(&works), [(1, 9000, saturday), (2, 9000, saturday)]);

    give(&mut works, 20_000);
    pay(&mut works.run, saturday, &mut Rows::default());
    assert!(owed(&works).is_empty());
    let money = |account| works.run.accounts.money(account).unwrap();
    assert_eq!(homes.map(money), [Money(9000); 2]);
    assert_eq!(money(Account::Holder(works.account)), Money(2000));

    // The next week has a day of pay of its own.
    make_a_plough(&mut works, SUNDAY + 8);
    assert_eq!(owed(&works), [(1, 3000, saturday + 7)]);
}

#[test]
fn nobody_is_called_while_wages_are_in_arrears() {
    let mut works = Works::new(SMITHY, &[(Some(SMITH_BY_THE_DAY), 1200)]);
    let home = Owner::Household(works.homes[0]);
    works.run.accounts.open(home).unwrap();
    let work = |works: &mut Works, days: std::ops::RangeInclusive<u32>| {
        for day in days {
            make_a_plough(works, day);
            pay(&mut works.run, day, &mut Rows::default());
        }
        works.stock([PLOUGH])
    };
    let first = SUNDAY + 6;
    assert_eq!(work(&mut works, SUNDAY..=first), [6]);
    // There is no money on the day of pay. When there is, the arrears wait for the first day of the
    // establishment's week.
    assert_eq!(work(&mut works, first + 1..=first + 3), [6]);
    give(&mut works, 100_000);
    assert_eq!(work(&mut works, first + 4..=first + 7), [6]);
    assert_eq!(owed(&works), [(0, 18_000, first)]);
    assert_eq!(work(&mut works, first + 8..=first + 8), [6]);
    assert!(owed(&works).is_empty());
    assert_eq!(work(&mut works, first + 9..=first + 9), [7]);
}

#[test]
fn the_pay_for_a_batch_is_divided_among_those_who_worked_on_the_day_it_was_finished() {
    let piece = Some(WEAVING);
    let hands = [(None, 400), (piece, 400), (piece, 400)];
    let mut works = Works::new(SMITHY, &hands).with_price(PLOUGH, 12_000);
    works.paid_day(SUNDAY + 1, &[(PLOUGH, 1)]);
    assert_eq!(works.stock([PLOUGH]), [1]);
    let saturday = SUNDAY + 6;
    assert_eq!(owed(&works), [(1, 4000, saturday), (2, 4000, saturday)]);

    // Two do most of a batch on one day, and one of them finishes it on the next.
    let hands = [(piece, 500), (piece, 500)];
    let mut works = Works::new(SMITHY, &hands).with_price(PLOUGH, 12_000);
    works.paid_day(SUNDAY + 1, &[(PLOUGH, 1)]);
    assert_eq!((works.stock([PLOUGH]), owed(&works)), ([0], Vec::new()));
    works.paid_day(SUNDAY + 2, &[(PLOUGH, 1)]);
    assert_eq!(works.stock([PLOUGH]), [1]);
    assert_eq!(owed(&works), [(0, 12_000, saturday)]);
}

#[test]
fn the_base_units_left_over_go_to_the_first_who_worked() {
    let earns = |finished, amount| {
        [0, 1, 2].map(|place| {
            let among = 3;
            let work = Work::Batches {
                finished,
                place,
                among,
            };
            work.earns(amount)
        })
    };
    assert_eq!(earns(2, 100), [67, 67, 66]);
    assert_eq!(earns(0, 100), [0; 3]);
    assert_eq!(earns(i128::MAX, i64::MAX), [i64::MAX; 3]);
    assert_eq!(Work::Day.earns(100), 100);
}

#[test]
fn a_term_is_paid_for_every_day_of_it() {
    let hands = [(Some(SERVANT_BY_YEAR), 600)];
    let at_home = |works: &mut Works| {
        change_term(works, SERVANT_BY_YEAR, |term| term.keep = None);
    };
    for is_retained in [false, true] {
        let mut works = Works::new(SMITHY, &hands);
        at_home(&mut works);
        if is_retained {
            retain(works.ruleset());
        }
        // Day 3 is a Sunday, and there is nothing to do on any of them.
        for day in 0..5 {
            works.paid_day(day, &[]);
        }
        assert_eq!(owed(&works), [(0, 2000, MICHAELMAS[0])]);
        // The work of the day itself is paid a year later.
        works.paid_day(MICHAELMAS[0] - 1, &[]);
        works.paid_day(MICHAELMAS[0], &[]);
        let days = [(0, 2400, MICHAELMAS[0]), (0, 400, MICHAELMAS[1])];
        assert_eq!(owed(&works), days);
    }

    // One who lives with the employer earns nothing that is entered, and nor does anybody where
    // nobody runs the establishment.
    let mut resident = Works::new(SMITHY, &hands);
    let mut without = Works::with_operator(SMITHY, &hands, false);
    at_home(&mut without);
    for works in [&mut resident, &mut without] {
        works.paid_day(0, &[]);
        assert!(owed(works).is_empty());
    }
}

#[test]
fn a_wage_is_owed_in_what_it_is_paid_in() {
    let denominate = |denomination: serde_json::Value| {
        let mut works = Works::new(SMITHY, &[(Some(SMITH_BY_THE_DAY), 1200)]);
        change_term(&mut works, SMITH_BY_THE_DAY, |term| {
            let pay = &mut term.pay.as_mut().unwrap().terms;
            pay.denomination = serde_json::from_value(denomination.clone()).unwrap();
        });
        works.paid_day(0, &[(PLOUGH, 1)]);
        assert_eq!(works.stock([PLOUGH]), [1]);
        let debts = works.run.debts.iter();
        let debts = debts.map(|debt| (debt.key.asset, debt.amount));
        debts.collect::<Vec<_>>()
    };
    let rye = json!({ "kind": "good", "good": "rye" });
    assert_eq!(denominate(rye), [(Asset::Good(RYE), 3000)]);
    let unit = json!({ "kind": "reckoning-unit", "unit": "koku" });
    assert!(denominate(unit).is_empty());
}

#[test]
fn a_term_without_days_of_pay_is_paid_at_its_end() {
    let michaelmas = Id::new("michaelmas").unwrap();
    let marks = Length::Marks {
        from: michaelmas.clone(),
        to: michaelmas,
    };
    let days = Length::Days {
        days: Number::new(10),
    };
    let years = |years| Length::Years {
        years: Number::new(years),
    };
    for (length, ends) in [
        (marks, [(0, 284), (283, 284), (284, 649)]),
        (days, [(0, 10), (9, 10), (10, 20)]),
        (years(1), [(0, 366), (365, 366), (366, 731)]),
        (years(4), [(0, 1461), (1460, 1461), (1461, 2922)]),
        (Length::Office {}, [(0, 366), (365, 366), (366, 731)]),
        (years(u32::MAX), [(0, u32::MAX); 3]),
    ] {
        let mut works = Works::new(SMITHY, &[]);
        change_term(&mut works, SERVANT_BY_YEAR, |term| {
            let length = length.clone();
            term.period = Period::Term { length };
            term.pay.as_mut().unwrap().paid = None;
        });
        let term = Position::new(SERVANT_BY_YEAR).unwrap();
        for (day, end) in ends {
            assert_eq!(next_pay_day(&works.run, term, day), end, "{length:?}");
        }
    }
}

#[test]
fn the_days_on_which_a_term_is_paid_have_to_be_known() {
    let mut ruleset = town_run().ruleset().clone();
    assert_eq!(undated_term(&ruleset, 0), None);
    change(&mut ruleset.mechanisms.time.calendar.marks, |mark| {
        if mark.id.as_str() == "michaelmas" {
            let anchor = Anchor::WinterSolstice;
            mark.date = DateExpr::Anchor { anchor };
        }
    });
    let undated = |ruleset: &Ruleset| undated_term(ruleset, 0).map(ToString::to_string);
    let servant = Some("servant-by-year".to_owned());
    assert_eq!(undated(&ruleset), servant);
    // So do the marks at which it ends, if they say when it is paid.
    let terms = &mut ruleset.mechanisms.work.terms_of_hire;
    change(terms, |term| {
        if let Some(pay) = &mut term.pay {
            pay.paid = None;
        }
    });
    assert_eq!(undated(&ruleset), servant);
    let terms = &mut ruleset.mechanisms.work.terms_of_hire;
    change(terms, |term| {
        let days = Number::new(364);
        let length = Length::Days { days };
        term.period = Period::Term { length };
    });
    assert_eq!(undated(&ruleset), None);
}

#[test]
fn the_days_on_which_a_term_is_paid_have_to_come_often_enough() {
    let every = |years, offset, month, day| DateExpr::Every {
        years: Number::new(years),
        offset: Some(Number::new(offset)),
        date: Box::new(DateExpr::Date {
            reckoning: None,
            month: Ordinal::Number(Number::new(month)),
            day: Number::new(day),
            leap: false,
        }),
    };
    for (paid, comes) in [
        (every(1, 0, 10, 12), true),
        (every(8, 0, 10, 12), true),
        (every(10, 0, 10, 12), false),
        // 29 February comes in every year that is a multiple of 4 but for most of the hundreds, and
        // never in the years between them.
        (every(4, 0, 2, 29), true),
        (every(5, 0, 2, 29), false),
        (every(4, 2, 2, 29), false),
        (DateExpr::Slot { default: None }, false),
    ] {
        let mut works = Works::new(SMITHY, &[]);
        change_term(&mut works, SERVANT_BY_YEAR, |term| {
            term.pay.as_mut().unwrap().paid = Some(paid.clone());
        });
        let undated = undated_term(works.run.ruleset(), works.run.first_day);
        let servant = (!comes).then_some("servant-by-year");
        assert_eq!(undated.map(Id::as_str), servant, "{paid:?}");
    }
}
