//! Tests of what households keep for their needs, against sums worked by hand.
//!
//! In the fixtures' ruleset an artisan needs 800 g of bread grain a day, first of wheat at 25 a
//! kilogram, and his ladder protects that and not the relish above it. A notable needs as much
//! bread, and 300 units of relish. His ladder protects nothing.

use std::sync::Arc;

use tenure_core::document::Id;
use tenure_core::layers::actors::Sex;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::society::Obliged;

use super::*;
use crate::accounts::{Amount, Category};
use crate::actors::Fund;
use crate::debts::{Cause, Debt, DebtKey, pay};
use crate::fixtures::{add_unit_of_turn, change, town_run};
use crate::holdings::Holder;
use crate::id::RunId;
use crate::markets::MarketRow;
use crate::needs::NeedRules;
use crate::population::{PersonRow, Relation};
use crate::rural::eating::Tillage;
use crate::rural::{LandHolder, LandHoldingRow, LandRow};
use crate::snapshot::features_in_order;
use crate::step::Rows;

const WHEAT: Good = Good(0);

const NOTABLE: u8 = 1;
const ARTISAN: u8 = 2;

/// The forms of market. The first sells grain and victuals, and the second no grain.
const MARKET_PLACE: u8 = 0;
const SHOP: u8 = 1;

/// What an artisan's bread costs a day, and that of 28 days.
const A_DAY: i64 = 20;
const A_MONTH: i64 = 28 * A_DAY;

/// The days of the first Sundays of a run.
const SUNDAYS: [u32; 3] = [3, 10, 17];

/// The small town with one market, which opens on the days of a mark or every day.
fn town(form: u8, days: Option<&str>) -> Run {
    let mut run = town_run();
    let ruleset = Arc::make_mut(&mut run.ruleset);
    change(&mut ruleset.mechanisms.markets.forms, |form| {
        form.days = days.map(|mark| Id::new(mark).unwrap());
    });
    let structure = features_in_order(&run.place.physical.structures)[0];
    run.markets.add(MarketRow { structure, form });
    run
}

/// Adds a man of 30 who lives by himself, with money and wheat.
fn add_man(run: &mut Run, class: u8, money: i64, wheat: i64) -> HouseholdId {
    add_man_born(run, -30 * 366, class, money, wheat)
}

/// Adds a man who was born on a day of the run and lives by himself, with money and wheat.
fn add_man_born(run: &mut Run, born: i32, class: u8, money: i64, wheat: i64) -> HouseholdId {
    let standing = Standing::Ordinary { class, grade: None };
    let household = run.population.add_household(standing);
    let man = PersonRow {
        born,
        sex: Sex::Male,
        relation: Relation::Head,
        statuses: [0; MAX_DIMENSIONS],
        occupation: None,
        kept_by: None,
    };
    run.population.add_person(household, man).unwrap();
    let id = *run.population.households().id(household).unwrap();
    open(run, Owner::Household(id), money, wheat);
    id
}

/// Opens an account with money and wheat.
fn open(run: &mut Run, owner: Owner, money: i64, wheat: i64) {
    let account = Account::Holder(run.accounts.open(owner).unwrap());
    for (from, amount) in [
        (Account::Issue, Amount::Money(Money(money))),
        (Account::Production, Amount::Goods(WHEAT, Quantity(wheat))),
    ] {
        let accounts = &mut run.accounts;
        accounts
            .transfer(from, account, amount, Category::Opening)
            .unwrap();
    }
}

/// A rent that is owed to the outside world.
fn rent(debtor: Owner, asset: Asset, due: u32, amount: i64) -> Debt {
    Debt {
        key: DebtKey {
            debtor: Party::Holder(debtor),
            creditor: Party::Outside,
            cause: Cause::Rent,
            instance: 0,
            asset,
            due,
        },
        amount,
    }
}

fn kept(run: &Run, id: HouseholdId, day: u32) -> i64 {
    let mut living = Living::read(run, day);
    living.kept_from_creditors(id, &Goods::new()).0
}

fn spare(run: &Run, id: HouseholdId, day: u32) -> i64 {
    Living::read(run, day).spare_of_household(id).0
}

/// The second day of the weekly work of a household.
fn weekly_day(id: HouseholdId) -> u32 {
    let mut days = 7..14;
    days.find(|&day| Span::Week.is_due(id, day)).unwrap()
}

#[test]
fn a_household_keeps_the_cost_of_what_it_buys_at_its_next_visit() {
    let mut run = town(MARKET_PLACE, None);
    let id = add_man(&mut run, ARTISAN, 0, 0);
    let day = weekly_day(id);
    // It has bought on the day itself, and buys again in 7 days and in 14.
    assert_eq!(kept(&run, id, day), 13 * A_DAY);
    assert_eq!(kept(&run, id, day - 1), 7 * A_DAY);
    // It goes to a Sunday market on Sundays, whatever the day of its weekly work.
    let mut run = town(MARKET_PLACE, Some("sunday"));
    let ids = [(); 2].map(|()| add_man(&mut run, ARTISAN, 0, 0));
    for id in ids {
        assert_eq!(kept(&run, id, SUNDAYS[0]), 13 * A_DAY);
        assert_eq!(kept(&run, id, SUNDAYS[1] - 1), 7 * A_DAY);
    }
    // A mark that a settlement of this kind does not have falls on no day.
    let mut run = town(MARKET_PLACE, Some("market-day"));
    let id = add_man(&mut run, ARTISAN, 0, 0);
    assert_eq!(kept(&run, id, weekly_day(id)), 13 * A_DAY);
}

#[test]
fn a_household_keeps_money_for_the_366_days_in_which_its_market_does_not_open() {
    let mut run = town(MARKET_PLACE, Some("ash-wednesday"));
    let id = add_man(&mut run, ARTISAN, 0, 0);
    // Ash Wednesday by the Julian reckoning of Easter is on 11 March 1970 and 3 March 1971.
    assert_eq!(kept(&run, id, 68), (426 - 69) * A_DAY);
    // The next are on 23 February 1972 and, 385 days later, on 14 March 1973.
    assert_eq!(kept(&run, id, 782), (1 + 366) * A_DAY);
    assert_eq!(kept(&run, id, 783), 366 * A_DAY);
}

#[test]
fn a_birthday_counts_from_the_next_monthly_work() {
    let mut run = town(MARKET_PLACE, None);
    // One who is 14 eats twice as much as a younger one. Each is 14 from day 40 on.
    let ids = [(); 28].map(|()| add_man_born(&mut run, 40 - 5114, ARTISAN, 1000, 0));
    for id in ids {
        let work = (40..68).find(|&day| Span::Month.is_due(id, day)).unwrap();
        assert_eq!(spare(&run, id, work - 1), 1000 - A_MONTH / 2);
        assert_eq!(spare(&run, id, work), 1000 - A_MONTH);
    }
}

#[test]
fn what_is_in_store_need_not_be_bought() {
    let mut run = town(MARKET_PLACE, None);
    // Ten days of wheat, and more than there is time to eat.
    let [some, enough] = [8000, 100_000].map(|wheat| add_man(&mut run, ARTISAN, 0, wheat));
    assert_eq!(kept(&run, some, weekly_day(some)), 3 * A_DAY);
    assert_eq!(kept(&run, enough, weekly_day(enough)), 0);
}

#[test]
fn a_need_that_is_not_protected_takes_its_part_of_the_store_in_its_turn() {
    let mut run = town(MARKET_PLACE, None);
    let ruleset = Arc::make_mut(&mut run.ruleset);
    // The relish is 200 g of wheat a day. The free must meet it before their bread.
    change(&mut ruleset.mechanisms.goods.needs, |need| {
        if need.id.as_str() == "relish" {
            need.members.truncate(1);
            need.members[0].good = Id::new("wheat").unwrap();
            need.members[0].quantity = Number::new(Quantity(1000));
        }
    });
    change(&mut ruleset.mechanisms.society.classes, |class| {
        if class.id.as_str() == "artisan" {
            change(&mut class.ladder.as_mut().unwrap().rungs, |rung| {
                if rung.id.as_str() == "relish" {
                    let status = Id::new("free").unwrap();
                    rung.obligatory = vec![Obliged::Status { status }];
                }
            });
        }
    });
    run.need_rules = NeedRules::read(&run.ruleset);
    let [without, with] = [0, 8000].map(|wheat| add_man(&mut run, ARTISAN, 0, wheat));
    // The relish of 13 days takes 2,600 g, and leaves 5,400 g for the bread, which is all that
    // money is kept for.
    assert_eq!(kept(&run, without, weekly_day(without)), 13 * A_DAY);
    assert_eq!(
        kept(&run, with, weekly_day(with)),
        13 * A_DAY - 5400 * 25 / 1000
    );
}

#[test]
fn only_a_ladder_that_protects_needs_keeps_money_from_creditors() {
    let mut run = town(MARKET_PLACE, None);
    let [artisan, notable] = [ARTISAN, NOTABLE].map(|class| add_man(&mut run, class, 300, 0));
    for id in [artisan, notable] {
        let day = weekly_day(id);
        let owed = rent(Owner::Household(id), Asset::Money, day, 280);
        run.debts.enter([owed]);
        pay(&mut run, day, &mut Rows::default());
    }
    // The one keeps 260 and pays 40, and the other pays all.
    let left = rent(
        Owner::Household(artisan),
        Asset::Money,
        weekly_day(artisan),
        240,
    );
    assert!(run.debts.iter().eq([&left]));
}

#[test]
fn a_debt_in_a_good_is_paid_with_what_is_kept_for_eating() {
    let mut run = town(MARKET_PLACE, None);
    let id = add_man(&mut run, ARTISAN, 300, 8000);
    let owed = rent(Owner::Household(id), Asset::Good(WHEAT), 4, 8000);
    run.debts.enter([owed]);
    pay(&mut run, 4, &mut Rows::default());
    assert_eq!(run.debts.iter().len(), 0);
}

#[test]
fn what_is_paid_in_goods_is_not_left_to_live_on() {
    // It pays all of its wheat and keeps the cost of 13 days, or half and keeps that of 8.
    for (wheat, days) in [(8000, 13), (4000, 8)] {
        let mut run = town(MARKET_PLACE, None);
        let id = add_man(&mut run, ARTISAN, 300, 8000);
        let (owner, day) = (Owner::Household(id), weekly_day(id));
        run.debts.enter([
            rent(owner, Asset::Good(WHEAT), day, wheat),
            rent(owner, Asset::Money, day, 280),
        ]);
        pay(&mut run, day, &mut Rows::default());
        let left = rent(owner, Asset::Money, day, 280 - (300 - days * A_DAY));
        assert!(run.debts.iter().eq([&left]), "{:?}", run.debts);
    }
}

#[test]
fn a_household_can_spare_what_it_has_beyond_debts_and_28_days_of_needs() {
    let mut run = town(MARKET_PLACE, None);
    let [artisan, stocked, poor] = [(1000, 0), (1000, 8000), (500, 0)]
        .map(|(money, wheat)| add_man(&mut run, ARTISAN, money, wheat));
    // Debts count whether they are due or not. Those in goods come off the store and not the money.
    let owner = Owner::Household(artisan);
    run.debts.enter([
        rent(owner, Asset::Money, 1, 60),
        rent(owner, Asset::Money, 900, 40),
        rent(owner, Asset::Good(WHEAT), 1, 1000),
    ]);
    assert_eq!(spare(&run, artisan, 5), 1000 - 100 - A_MONTH);
    assert_eq!(spare(&run, stocked, 5), 1000 - 18 * A_DAY);
    let grain = Asset::Good(WHEAT);
    let stocked_owes = |due, amount| rent(Owner::Household(stocked), grain, due, amount);
    run.debts
        .enter([stocked_owes(1, 1600), stocked_owes(900, 2400)]);
    assert_eq!(spare(&run, stocked, 5), 1000 - 23 * A_DAY);
    assert_eq!(spare(&run, poor, 5), 0);
    run.debts.enter([rent(owner, Asset::Money, 2, 2000)]);
    assert_eq!(spare(&run, artisan, 5), 0);
    // One without people needs nothing.
    let household = run.population.add_household(Standing::Ordinary {
        class: ARTISAN,
        grade: None,
    });
    let id = *run.population.households().id(household).unwrap();
    open(&mut run, Owner::Household(id), 70, 0);
    assert_eq!(spare(&run, id, 5), 70);
}

#[test]
fn a_ladder_that_protects_nothing_keeps_money_for_all_needs() {
    let mut run = town(MARKET_PLACE, None);
    let id = add_man(&mut run, NOTABLE, 10_000, 0);
    // 300 thousandths of relish a day are 1.2 herrings at 30, and 28 days take 34 of them.
    let relish = 34 * 30;
    assert_eq!(spare(&run, id, 0), 10_000 - A_MONTH - relish);
    // Nobody can buy grain in a town with nothing but a shop.
    let mut run = town(SHOP, None);
    let id = add_man(&mut run, NOTABLE, 10_000, 0);
    assert_eq!(spare(&run, id, 0), 10_000 - relish);
}

#[test]
fn a_need_costs_what_the_household_prefers_of_what_the_day_allows() {
    let mut run = town(MARKET_PLACE, None);
    let ruleset = Arc::make_mut(&mut run.ruleset);
    change(&mut ruleset.mechanisms.goods.needs, |need| {
        if need.id.as_str() == "relish" {
            // Bacon first, and none on Sundays.
            need.members.reverse();
            need.members[0].forbidden[0].mark = Id::new("sunday").unwrap();
        }
    });
    run.need_rules = NeedRules::read(&run.ruleset);
    let id = add_man(&mut run, NOTABLE, 10_000, 0);
    // 30 g of bacon at 200 a kilogram on 24 days, and 1.2 herrings on 4 Sundays.
    let relish = 24 * 30 * 200 / 1000 + 5 * 30;
    assert_eq!(spare(&run, id, 0), 10_000 - A_MONTH - relish);
}

#[test]
fn the_seed_of_the_next_sowing_is_not_food() {
    let mut run = town(MARKET_PLACE, None);
    // 1 October 1970, in the sowing season.
    run.first_day = 273;
    // The seed of the third of a hectare that has wheat, and two days of bread.
    let seed = 180_000 * 334 / 1000;
    let id = add_man(&mut run, ARTISAN, 1000, seed + 1600);
    assert_eq!(spare(&run, id, 0), 1000);
    let hectares = |hectares: u64| hectares * 10_000;
    let land = LandRow {
        kind: 0,
        area: hectares(10),
    };
    let unit = add_unit_of_turn(&mut run, 1, vec![land]);
    let household = run.population.households().handle(&id).unwrap();
    let holding = LandHoldingRow {
        kind: 0,
        tenure: 4,
        superior: None,
        holder: Some(LandHolder::One(Holder::Household(household))),
        number: 1,
        area: 10_000,
    };
    run.rural.add_holdings(unit, vec![holding]);
    run.tillage = Tillage::read(&run.rural, &run.holdings);
    assert_eq!(spare(&run, id, 0), 1000 - 26 * A_DAY);
}

#[test]
fn a_fund_can_spare_what_it_does_not_owe() {
    let mut run = town(MARKET_PLACE, None);
    let fund = RunId::<Fund>::from_number((5 << 48) + 1);
    open(&mut run, Owner::Fund(fund), 500, 0);
    let spare = |run: &Run| Living::read(run, 0).spare_of_fund(fund);
    assert_eq!(spare(&run), Money(500));
    let owed = |amount| rent(Owner::Fund(fund), Asset::Money, 90, amount);
    run.debts.enter([owed(200)]);
    assert_eq!(spare(&run), Money(300));
    run.debts.enter([owed(400)]);
    assert_eq!(spare(&run), Money::ZERO);
}
