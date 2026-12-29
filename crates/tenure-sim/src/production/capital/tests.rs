//! Tests of the working capital in a run, against sums worked by hand.
//!
//! What the establishments start with is tested beside
//! [`populate`](crate::populate::populate), which adds up what a week costs with the same [`Week`].

use serde_json::json;

use super::*;
use crate::accounts::{Amount, Category};
use crate::debts::{Debt, DebtKey};
use crate::fixtures::change;
use crate::id::IdAllocator;
use crate::jobs::JobRow;
use crate::markets::MarketRow;
use crate::production::asked::tests::{GUILDHALL, HOUSE, Town, WEST_HOUSE};
use crate::production::day::tests::reference_runs;
use crate::production::plan::tests::{bakes, put_recipes, retain};
use crate::snapshot::features_in_order;

const WHEAT: Good = Good(0);

/// The terms of hire of the fixtures' ruleset that the tests use, after its one bond. The first pays
/// 2400 a day, the second 400 a day and the last 12,000 a piece. The servant lives in.
const BAKER_BY_THE_DAY: usize = 2;
const SERVANT_BY_YEAR: usize = 7;
const WEAVING: usize = 9;

/// The form of market of the fixtures' ruleset that sells grain.
const MARKET_PLACE: u8 = 0;

/// The small town with a market for the wheat that its bakeries mill. A kilogram costs 25.
///
/// A batch of bread makes a kilogram from 800 g of flour in 25 minutes, and a batch of flour makes
/// 800 g from a kilogram of wheat in 18.
fn town() -> Town {
    let mut town = Town::new();
    let structures = features_in_order(&town.run.place.physical.structures);
    town.run.markets.add(MarketRow {
        structure: structures[WEST_HOUSE],
        form: MARKET_PLACE,
    });
    town
}

/// The surplus of every establishment that somebody runs, each on its day of the first week, in the
/// order of their identifiers.
fn surpluses_of_week(run: &mut Run) -> BTreeMap<EstablishmentId, i64> {
    let mut all = BTreeMap::new();
    for day in 0..DAYS_IN_WEEK {
        for (id, surplus) in surpluses(run, day, &mut Rows::default()) {
            assert!(Span::Week.is_due(id, day));
            assert_eq!(all.insert(id, surplus.0), None);
        }
    }
    all
}

/// The same, without the identifiers.
fn amounts(town: &mut Town) -> Vec<i64> {
    surpluses_of_week(&mut town.run).into_values().collect()
}

/// Hires somebody at the bakery with this place among the establishments, for 600 minutes a day.
fn hire(town: &mut Town, bakery: usize, term: usize) {
    let establishments = town.run.establishments.establishments().table();
    let bakery = establishments.iter().nth(bakery).unwrap();
    let person = town.people.next_id();
    let job = JobRow {
        person,
        post: 0,
        term: Position::new(term),
        minutes: 600,
        called: 0,
        household: IdAllocator::default().next_id(),
    };
    town.run.jobs.add(bakery, job);
}

fn give(town: &mut Town, to: Account, amount: Amount) {
    let from = match amount {
        Amount::Money(_) => Account::Issue,
        Amount::Goods(..) => Account::Production,
    };
    let accounts = &mut town.run.accounts;
    accounts
        .transfer(from, to, amount, Category::Opening)
        .unwrap();
}

#[test]
fn what_is_in_store_comes_off_the_weeks_that_it_lasts() {
    let mut week = Week::default();
    week.add_input(WHEAT, 7, 1).unwrap();
    week.add_wage(Wage::Day(10), 0, 1).unwrap();
    // 7 batches among 3 hands, at 100 each, are 233⅓ for one of them.
    week.add_wage(Wage::Batch(100), 7, 3).unwrap();
    // A week takes 7 of the good, at half a base unit each. The cost of 3½ is rounded to 4.
    let price = |_| Price::from_ratio(Money(1), Quantity(2)).unwrap();
    let money = |stored| week.money(4, price, |_| stored).unwrap() - 4 * (70 + 234);
    // Of the 28 of four weeks, 26 are three weeks and 5, whose cost of 2½ is rounded to 2.
    let stored = [0, 2, 7, 21, 26, 28, 50];
    assert_eq!(stored.map(money), [16, 14, 12, 4, 1, 0, 0]);
}

#[test]
fn what_is_too_much_to_count_is_none() {
    let mut week = Week::default();
    assert_eq!(week.add_input(WHEAT, 2, u128::MAX), None);
    week.add_wage(Wage::Day(u128::MAX / 7), 0, 1).unwrap();
    assert_eq!(week.add_wage(Wage::Day(1), 0, 1), None);
    assert_eq!(week.money(2, |_| Price::ZERO, |_| 0), None);
    let mut week = Week::default();
    week.add_input(WHEAT, 1, 1 << 64).unwrap();
    assert_eq!(week.money(1, |_| Price::ZERO, |_| 0), None);
}

#[test]
fn a_bakery_keeps_the_wheat_for_its_share_of_two_weeks() {
    let mut town = town();
    let bakery = town.add_bakery(GUILDHALL, true, true);
    // 1000 a day. Seven batches of bread take seven of flour, and so 7 kg of wheat a week. The
    // flour that it has is of its own making.
    town.seek(0, [14_000, 0, 14_000, 0]);
    assert_eq!(amounts(&mut town), [-2 * 7 * 25]);
    give(&mut town, bakery, Amount::Goods(WHEAT, Quantity(4000)));
    give(&mut town, bakery, Amount::Money(Money(1000)));
    assert_eq!(amounts(&mut town), [1000 - 10 * 25]);
    // More than two weeks' wheat is worth no more to it.
    give(&mut town, bakery, Amount::Goods(WHEAT, Quantity(96_000)));
    assert_eq!(amounts(&mut town), [1000]);
}

#[test]
fn makers_share_the_usual_demand_as_far_as_their_time_goes() {
    let mut town = town();
    for building in [GUILDHALL, HOUSE] {
        town.add_bakery(building, true, true);
    }
    // Nobody runs this one, which keeps all that it has.
    town.add_bakery(HOUSE, false, true);
    town.seek(0, [14_000, 0, 14_000, 0]);
    // Three and a half batches each are four.
    assert_eq!(amounts(&mut town), [-2 * 4 * 25; 2]);
    // In 4200 minutes one baker mills and bakes 97.7 batches, at 43 minutes for both, and two
    // twice as many. The second lives in, and so is not paid.
    town.seek(0, [i64::MAX; 4]);
    hire(&mut town, 1, SERVANT_BY_YEAR);
    assert_eq!(amounts(&mut town), [-2 * 98 * 25, -2 * 196 * 25]);
}

#[test]
fn an_input_that_no_market_sells_is_not_counted() {
    // The shops sell no grain.
    let mut town = Town::new();
    town.add_bakery(GUILDHALL, true, true);
    town.seek(0, [14_000, 0, 14_000, 0]);
    assert_eq!(amounts(&mut town), [0]);
}

#[test]
fn everybody_hired_who_lives_out_is_paid_for_the_week_whatever_there_is_to_do() {
    let mut town = town();
    town.add_bakery(GUILDHALL, true, true);
    hire(&mut town, 0, BAKER_BY_THE_DAY);
    hire(&mut town, 0, SERVANT_BY_YEAR);
    assert_eq!(amounts(&mut town), [-2 * 7 * 2400]);
    let ruleset = Arc::make_mut(&mut town.run.ruleset);
    change(&mut ruleset.mechanisms.work.terms_of_hire, |term| {
        term.keep = None;
    });
    assert_eq!(amounts(&mut town), [-2 * 7 * (2400 + 400)]);
    // One paid by the piece has a part of the work: one of four hands, in 14 batches.
    hire(&mut town, 0, WEAVING);
    town.seek(0, [14_000, 0, 14_000, 0]);
    let by_the_piece = 14 * 12_000 / 4;
    let expected = -2 * (7 * 25 + 7 * (2400 + 400) + by_the_piece);
    assert_eq!(amounts(&mut town), [expected]);
    // One on a retainer is paid, and makes nothing. There are then three to share the pieces.
    retain(Arc::make_mut(&mut town.run.ruleset));
    let expected = -2 * (7 * 25 + 7 * (2400 + 400) + 14 * 12_000 / 3);
    assert_eq!(amounts(&mut town), [expected]);
}

#[test]
fn a_kind_without_recipes_keeps_only_wages() {
    let mut town = town();
    put_recipes(Arc::make_mut(&mut town.run.ruleset), json!([]));
    town.add_bakery(GUILDHALL, true, true);
    hire(&mut town, 0, BAKER_BY_THE_DAY);
    town.seek(0, [14_000, 0, 14_000, 0]);
    assert_eq!(amounts(&mut town), [-2 * 7 * 2400]);
}

#[test]
fn what_goods_make_from_one_another_is_cut_at_the_first() {
    let mut town = town();
    let recipes = json!([
        bakes("grind", ("wheat-bread", 100), ("wheat-flour", 800), 18),
        bakes("bake", ("wheat-flour", 800), ("wheat-bread", 1000), 25),
    ]);
    put_recipes(Arc::make_mut(&mut town.run.ruleset), recipes);
    let bakery = town.add_bakery(GUILDHALL, true, true);
    hire(&mut town, 0, WEAVING);
    give(&mut town, bakery, Amount::Money(Money(1_000_000)));
    town.seek(0, [14_000, 0, 14_000, 0]);
    // Seven batches of bread and seven of flour, half of them by the one who is paid. The bread that
    // the flour takes is left out, and neither is bought.
    assert_eq!(amounts(&mut town), [1_000_000 - 2 * 14 * 12_000 / 2]);
}

#[test]
fn wages_that_are_owed_in_money_come_off_first() {
    let mut town = town();
    let bakery = town.add_bakery(GUILDHALL, true, true);
    give(&mut town, bakery, Amount::Money(Money(10_000)));
    let establishments = town.run.establishments.establishments().index();
    let (&id, _) = establishments.iter().next().unwrap();
    let household = IdAllocator::default().next_id();
    let owed = |cause, asset, due, amount| Debt {
        key: DebtKey {
            debtor: Party::Holder(Owner::Establishment(id)),
            creditor: Party::Holder(Owner::Household(household)),
            cause,
            instance: 0,
            asset,
            due,
        },
        amount,
    };
    town.run.debts.enter([
        owed(Cause::Wage, Asset::Money, 0, 700),
        owed(Cause::Wage, Asset::Money, 6, 20),
        owed(Cause::Wage, Asset::Good(WHEAT), 0, 3000),
        owed(Cause::Rent, Asset::Money, 0, 5000),
    ]);
    assert_eq!(amounts(&mut town), [9280]);
}

/// The opening money goes by equal shares of what the town needs, and the capital of a run by what
/// is sought at the market of each establishment. So two of a kind may differ, but the kind together
/// needs little more than it started with.
#[test]
fn a_kind_of_establishment_starts_with_its_working_capital() {
    /// The most that a kind may lack: the inputs of one more batch of flour and one more of bread in
    /// each of two weeks. Two bakeries with unequal shares may make that much more between them than
    /// two with equal shares, since the batches of each are whole. Weaving shops lack less: some of
    /// them have no work, and the others can't use what those have in store.
    const LACKING: i64 = 3747;
    for (name, mut run) in reference_runs() {
        let surpluses = surpluses_of_week(&mut run);
        let establishments = run.establishments.establishments();
        let mut kinds: BTreeMap<_, (i64, i64)> = BTreeMap::new();
        for (id, surplus) in surpluses {
            let slot = establishments.handle(&id).unwrap().slot();
            let kind = establishments.table().columns().kind[slot];
            let account = run.accounts.holders().handle(&Owner::Establishment(id));
            let money = run.accounts.money(Account::Holder(account.unwrap()));
            let (of_kind, left) = kinds.entry(kind).or_default();
            *of_kind += money.unwrap().0;
            *left += surplus;
        }
        for (&kind, &(money, surplus)) in &kinds {
            let kinds = &run.ruleset.mechanisms.work.establishments;
            let kind = &kinds.iter().nth(kind.into()).unwrap().id;
            let has_enough = (-LACKING..=money).contains(&surplus);
            assert!(has_enough, "{name}, {kind}: {surplus} of {money}");
            // The opening and the run find the same work for a week of these.
            if ["banal-mill", "builders-yard", "fullery", "mill", "smithy"].contains(&kind.as_str())
            {
                assert_eq!(surplus, 0, "{name}, {kind}");
            }
        }
    }
}
