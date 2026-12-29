use tenure_core::fixed::Quantity;

use super::*;
use crate::accounts::{AccountKind, Amount, Category, Good, Owner};
use crate::actors::Fund;
use crate::establishments::Establishment;
use crate::fixtures::empty_run;
use crate::id::RunId;
use crate::population::Household;
use crate::rural::RuralUnit;

const MONEY: Asset = Asset::Money;
const GRAIN: Asset = Asset::Good(Good(0));

fn shop(number: u64) -> Party {
    let id = RunId::<Establishment>::from_number((9 << 48) + number);
    Party::Holder(Owner::Establishment(id))
}

fn home(number: u64) -> Party {
    let id = RunId::<Household>::from_number((1 << 48) + number);
    Party::Holder(Owner::Household(id))
}

fn fund() -> Party {
    let id = RunId::<Fund>::from_number((5 << 48) + 1);
    Party::Holder(Owner::Fund(id))
}

fn village() -> Party {
    let id = RunId::<RuralUnit>::from_number((7 << 48) + 1);
    Party::Holder(Owner::RuralUnit(id))
}

/// The first day from `after` on which a debtor pays what it has in arrears.
fn weekly_day(debtor: Party, after: u32) -> u32 {
    let mut days = after..after + 7;
    let is_it = |day: &u32| debtor.id() % 7 == u64::from(day % 7);
    days.find(is_it).unwrap()
}

/// A run in which these have so much money and so much grain.
fn run_with(holders: &[(Party, i64, i64)]) -> Run {
    let mut run = empty_run();
    for &(party, money, grain) in holders {
        let Party::Holder(owner) = party else {
            unreachable!()
        };
        let to = Account::Holder(run.accounts.open(owner).unwrap());
        for (from, asset, amount) in [
            (Account::Issue, MONEY, money),
            (Account::Production, GRAIN, grain),
        ] {
            let amount = asset.amount(amount);
            let given = run.accounts.transfer(from, to, amount, Category::Opening);
            given.unwrap();
        }
    }
    run
}

/// A debt of money, of the first item of the list that its cause names, or for a wage of the first
/// term of hire.
fn debt(debtor: Party, creditor: Party, cause: Cause, due: u32, amount: i64) -> Debt {
    let key = DebtKey {
        debtor,
        creditor,
        cause,
        instance: (cause == Cause::Wage).into(),
        asset: MONEY,
        due,
    };
    Debt { key, amount }
}

fn wage(debtor: Party, creditor: Party, due: u32, amount: i64) -> Debt {
    debt(debtor, creditor, Cause::Wage, due, amount)
}

/// Pays the debts of a day, and gives the number of those that are left.
fn pay_on(run: &mut Run, day: u32) -> usize {
    pay(run, day, &mut Rows::default());
    run.debts.iter().len()
}

/// How much of an asset everyone in a list has.
fn held_by<const N: usize>(run: &Run, holders: [Party; N], asset: Asset) -> [i128; N] {
    holders.map(|holder| held(&run.accounts, holder, asset))
}

#[test]
fn a_debt_is_paid_on_the_day_on_which_it_is_due() {
    let holders = [shop(1), home(1), home(2)];
    let mut run = run_with(&holders.map(|holder| (holder, 100, 0)));
    let later = wage(shop(1), home(1), 8, 5);
    run.debts.enter([
        wage(shop(1), home(1), 6, 30),
        wage(shop(1), home(2), 6, 50),
        later,
    ]);
    assert_eq!(pay_on(&mut run, 5), 3);
    assert_eq!(held_by(&run, holders, MONEY), [100, 100, 100]);

    assert_eq!(pay_on(&mut run, 6), 1);
    assert_eq!(held_by(&run, holders, MONEY), [20, 130, 150]);
    assert!(run.debts.iter().eq([&later]));
    let totals = run.accounts.totals();
    let paid = totals.paid(Category::Wage, AccountKind::Establishment, MONEY);
    let received = totals.received(Category::Wage, AccountKind::Household, MONEY);
    assert_eq!((paid, received), (80, 80));
}

#[test]
fn causes_are_paid_in_their_order_whatever_that_of_the_ledger() {
    let levies = empty_run().ruleset.mechanisms.levies.levies.clone();
    let heriot = levies.iter().position(|levy| levy.id.as_str() == "heriot");
    let mut on_event = debt(home(1), fund(), Cause::Levy, 3, 20);
    on_event.key.instance = u16::try_from(heriot.unwrap()).unwrap();
    let carriage = debt(home(1), Party::Outside, Cause::Carriage, 3, 10);
    let owed = [
        [carriage, on_event].to_vec(),
        vec![wage(home(1), home(2), 3, 30)],
        vec![debt(home(1), home(2), Cause::Rent, 3, 24)],
        vec![debt(home(1), fund(), Cause::Levy, 3, 10)],
        vec![debt(home(1), Party::Outside, Cause::OutsideTrade, 3, 40)],
    ];
    // Each time the money is enough for the causes up to one, and for half of what is owed for it.
    let mut before = 0;
    for (at, now) in owed.iter().enumerate() {
        let sum: i64 = now.iter().map(|debt| debt.amount).sum();
        let money = before + sum / 2;
        let mut run = run_with(&[(home(1), money, 0), (home(2), 0, 0), (fund(), 0, 0)]);
        run.debts.enter(owed.concat());
        pay_on(&mut run, 3);
        let left = now.iter().map(|debt| Debt {
            amount: debt.amount / 2,
            ..*debt
        });
        let mut left: Vec<_> = left.chain(owed[at + 1..].concat()).collect();
        left.sort_by_key(|debt| debt.key);
        assert!(run.debts.iter().eq(&left), "{at}: {:?}", run.debts);
        assert_eq!(held_by(&run, [home(1)], MONEY), [0]);
        before += sum;
    }
}

#[test]
fn the_earliest_is_paid_first_and_those_of_a_day_in_proportion() {
    let holders = [shop(1), home(1), home(2)];
    let mut run = run_with(&[(shop(1), 100, 0), (home(1), 0, 0), (home(2), 0, 0)]);
    let day = weekly_day(shop(1), 10);
    run.debts.enter([
        wage(shop(1), home(1), day, 30),
        wage(shop(1), home(2), day, 60),
        wage(shop(1), home(2), day - 3, 60),
    ]);
    // The 60 of three days ago, and then 40 for 90: 13⅓ for the first, and 26⅔ for the second.
    assert_eq!(pay_on(&mut run, day), 2);
    assert_eq!(held_by(&run, holders, MONEY), [0, 13, 87]);
    let left = [
        wage(shop(1), home(1), day, 17),
        wage(shop(1), home(2), day, 33),
    ];
    assert!(run.debts.iter().eq(&left));
}

#[test]
fn arrears_are_one_debt_and_are_tried_again_once_a_week() {
    let mut run = run_with(&[(shop(1), 0, 0), (home(1), 0, 0)]);
    let day = weekly_day(shop(1), 10);
    let first = wage(shop(1), home(1), day + 1, 10);
    let mut in_grain = wage(shop(1), home(1), day + 2, 4);
    in_grain.key.asset = GRAIN;
    let mut other_term = wage(shop(1), home(1), day + 2, 5);
    other_term.key.instance = 2;
    let to_come = wage(shop(1), home(1), day + 9, 7);
    run.debts.enter([
        first,
        wage(shop(1), home(1), day + 2, 20),
        wage(shop(1), home(1), day + 3, 40),
        in_grain,
        other_term,
        to_come,
    ]);
    assert_eq!(pay_on(&mut run, day + 1), 6);
    assert_eq!(pay_on(&mut run, day + 2), 5);
    assert_eq!(pay_on(&mut run, day + 3), 4);
    let joined = Debt {
        amount: 70,
        ..first
    };
    let mut left = [joined, in_grain, other_term, to_come];
    left.sort_by_key(|debt| debt.key);
    assert!(run.debts.iter().eq(&left));

    // Money that comes later waits for the day of the shop's weekly work.
    let to = account(&run.accounts, shop(1));
    let money = Amount::Money(Money(1000));
    let given = run
        .accounts
        .transfer(Account::Issue, to, money, Category::Opening);
    given.unwrap();
    for other in day + 4..day + 7 {
        assert_eq!(pay_on(&mut run, other), 4);
    }
    assert_eq!(pay_on(&mut run, day + 7), 2);
    let left = [to_come, in_grain];
    assert!(run.debts.iter().eq(&left));
    assert_eq!(held_by(&run, [home(1)], MONEY), [75]);
}

#[test]
fn nobody_pays_with_what_they_are_paid_on_the_same_day() {
    // The one in the middle comes before the others in the ledger, between them, or after them.
    for [first, middle, last] in [[2, 1, 3], [1, 2, 3], [1, 3, 2]] {
        let [first, middle, last] = [first, middle, last].map(home);
        let mut run = run_with(&[(first, 10, 0), (middle, 0, 0), (last, 0, 0)]);
        let rent = |debtor, creditor| debt(debtor, creditor, Cause::Rent, 4, 10);
        run.debts.enter([rent(first, middle), rent(middle, last)]);
        assert_eq!(pay_on(&mut run, 4), 1);
        let held = held_by(&run, [first, middle, last], MONEY);
        assert_eq!(held, [0, 10, 0]);
    }
}

#[test]
fn a_debt_in_a_good_is_paid_from_the_store() {
    let holders = [village(), home(1)];
    let mut run = run_with(&[(village(), 100, 3), (home(1), 0, 0)]);
    let mut in_grain = wage(village(), home(1), 4, 5);
    in_grain.key.asset = GRAIN;
    run.debts.enter([in_grain, wage(village(), home(1), 4, 20)]);
    assert_eq!(pay_on(&mut run, 4), 1);
    assert_eq!(held_by(&run, holders, GRAIN), [0, 3]);
    assert_eq!(held_by(&run, holders, MONEY), [80, 20]);
    let left = Debt {
        amount: 2,
        ..in_grain
    };
    assert!(run.debts.iter().eq([&left]));
}

#[test]
fn the_outside_world_pays_whatever_it_owes_and_is_paid() {
    let mut run = run_with(&[(fund(), 10, 0)]);
    let rent = |debtor, creditor| debt(debtor, creditor, Cause::Rent, 4, 10);
    let mut in_grain = rent(Party::Outside, fund());
    in_grain.key.asset = GRAIN;
    let owed = [rent(Party::Outside, fund()), in_grain];
    run.debts.enter(owed.into_iter().chain([Debt {
        key: rent(fund(), Party::Outside).key,
        amount: 7,
    }]));
    assert_eq!(pay_on(&mut run, 4), 0);
    assert_eq!(held_by(&run, [fund()], MONEY), [13]);
    assert_eq!(held_by(&run, [fund()], GRAIN), [10]);
    let outside = run.accounts.money(Account::Outside);
    assert_eq!(outside, Some(Money(-3)));
    let grain = run.accounts.stock(Account::Outside, Good(0));
    assert_eq!(grain, Some(Quantity(-10)));
}

#[test]
fn what_an_account_has_no_room_for_stays_owed() {
    let mut run = run_with(&[(home(1), 5, 0), (home(2), 0, 0)]);
    let full = account(&run.accounts, home(2));
    let money = Amount::Money(Money(i64::MAX));
    let sold = run
        .accounts
        .transfer(Account::Outside, full, money, Category::Sale);
    sold.unwrap();
    let owed = debt(home(1), home(2), Cause::Rent, 4, 5);
    run.debts.enter([owed]);
    assert_eq!(pay_on(&mut run, 4), 1);
    assert_eq!(held_by(&run, [home(1)], MONEY), [5]);
    assert!(run.debts.iter().eq([&owed]));
}
