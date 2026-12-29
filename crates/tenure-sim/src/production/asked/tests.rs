//! Tests of what the establishments are asked to make, against sums worked by hand.

use std::sync::Arc;

use tenure_core::fixed::Quantity;
use tenure_core::layers::establishments::Premises;

use super::*;
use crate::accounts::{Account, Amount, Category, Owner};
use crate::establishments::EstablishmentRow;
use crate::fixtures::town_run;
use crate::holdings::Holder;
use crate::id::IdAllocator;
use crate::jobs::JobRow;
use crate::markets::MarketRow;
use crate::markets::demand::{MarketDemand, Sought};
use crate::population::{Person, Position, Standing};
use crate::production::plan::tests::{bake_and_mill, put_recipes, retain};
use crate::production::work;
use crate::snapshot::features_in_order;

/// The kind of establishment and the goods of the fixtures' ruleset that the tests use.
pub(in crate::production) const BAKERY: u8 = 0;
const FLOUR: Good = Good(19);
pub(in crate::production) const BREAD: Good = Good(20);

/// Its term of hire for a servant by the year.
const SERVANT_BY_YEAR: usize = 7;

/// The form of its shops, which are open every day and sell bread but no grain.
const SHOP: u8 = 1;

/// The buildings of the small town, by the order of their identifiers. The first two are near each
/// other, and the last is far from both.
pub(in crate::production) const GUILDHALL: usize = 0;
pub(in crate::production) const HOUSE: usize = 1;
pub(in crate::production) const WEST_HOUSE: usize = 3;

/// The small town with a shop in the guildhall and one in the west, and bakeries that mill what
/// they bake.
pub(in crate::production) struct Town {
    pub(in crate::production) run: Run,
    pub(in crate::production) people: IdAllocator<Person>,
}

impl Town {
    pub(in crate::production) fn new() -> Self {
        let mut run = town_run();
        put_recipes(Arc::make_mut(&mut run.ruleset), bake_and_mill());
        let structures = features_in_order(&run.place.physical.structures);
        for at in [GUILDHALL, WEST_HOUSE] {
            let structure = structures[at];
            run.markets.add(MarketRow {
                structure,
                form: SHOP,
            });
        }
        Self {
            run,
            people: IdAllocator::default(),
        }
    }

    /// Adds a bakery in a building, with flour for ten batches, and gives its account.
    pub(in crate::production) fn add_bakery(
        &mut self,
        building: usize,
        is_run: bool,
        has_baker: bool,
    ) -> Account {
        let run = &mut self.run;
        let household = run.population.add_household(Standing::Ordinary {
            class: 0,
            grade: None,
        });
        let structures = features_in_order(&run.place.physical.structures);
        let bakery = run.establishments.add(EstablishmentRow {
            feature: None,
            kind: BAKERY,
            premises: Premises::Structure(structures[building]),
            operator: is_run.then_some(Holder::Household(household)),
        });
        if has_baker {
            let household = *run.population.households().id(household).unwrap();
            let job = JobRow {
                person: self.people.next_id(),
                post: 0,
                term: None,
                minutes: 600,
                called: 0,
                household,
            };
            run.jobs.add(bakery, job);
        }
        let id = *run.establishments.establishments().id(bakery).unwrap();
        let account = run.accounts.open(Owner::Establishment(id)).unwrap();
        let account = Account::Holder(account);
        let flour = Amount::Goods(FLOUR, Quantity(8000));
        let given = &mut run.accounts;
        given
            .transfer(Account::Production, account, flour, Category::Opening)
            .unwrap();
        account
    }

    /// Records that so much bread was sought at the market with this place among them, in each of
    /// the weeks before.
    pub(in crate::production) fn seek(&mut self, market: usize, before: [i64; 4]) {
        let markets = self.run.markets.markets().index();
        let (&market, _) = markets.iter().nth(market).unwrap();
        let sought = Sought {
            week: Quantity::ZERO,
            before: before.map(Quantity),
        };
        self.run.market_demand.set(market, BREAD, sought);
    }

    fn bread(&self, bakeries: &[Account]) -> Vec<i64> {
        let bread = bakeries.iter().map(|&bakery| {
            let stock = self.run.accounts.stock(bakery, BREAD);
            stock.unwrap().0
        });
        bread.collect()
    }
}

#[test]
fn makers_who_sell_at_a_market_share_its_level_equally() {
    let mut town = Town::new();
    // Nobody runs the third, and nobody works at the fourth. The last sells in the west.
    let bakeries = [
        (GUILDHALL, true, true),
        (HOUSE, true, true),
        (HOUSE, false, true),
        (HOUSE, true, false),
        (WEST_HOUSE, true, true),
    ];
    let mut bakeries = bakeries
        .map(|(building, is_run, has_baker)| town.add_bakery(building, is_run, has_baker))
        .to_vec();
    // 100 a day in one market and 10 a day in the other, for the 30 days of the ruleset, are 3000
    // and 300. A batch makes 1000.
    town.seek(0, [1000, 0, 1800, 0]);
    town.seek(1, [280, 0, 0, 0]);
    work(&mut town.run, 0, &mut Rows::default());
    assert_eq!(town.bread(&bakeries), [2000, 2000, 0, 0, 1000]);
    // They have their shares, and make no more.
    work(&mut town.run, 1, &mut Rows::default());
    assert_eq!(town.bread(&bakeries), [2000, 2000, 0, 0, 1000]);

    // One that opens later has a share of 1000 with the two that have more than theirs.
    bakeries.push(town.add_bakery(GUILDHALL, true, true));
    work(&mut town.run, 2, &mut Rows::default());
    assert_eq!(town.bread(&bakeries), [2000, 2000, 0, 0, 1000, 1000]);
}

#[test]
fn nobody_makes_what_is_not_sought_or_what_no_market_sells() {
    let mut town = Town::new();
    let bakery = [town.add_bakery(GUILDHALL, true, true)];
    work(&mut town.run, 0, &mut Rows::default());
    assert_eq!(town.bread(&bakery), [0]);

    let mut town = Town::new();
    town.run.markets = crate::markets::Markets::default();
    let bakery = [town.add_bakery(GUILDHALL, true, true)];
    work(&mut town.run, 0, &mut Rows::default());
    assert_eq!(town.run.market_demand, MarketDemand::default());
    assert_eq!(town.bread(&bakery), [0]);
}

#[test]
fn a_level_of_any_size_is_shared() {
    let mut town = Town::new();
    let bakery = [town.add_bakery(GUILDHALL, true, true)];
    town.seek(0, [i64::MAX; 4]);
    work(&mut town.run, 0, &mut Rows::default());
    // All the flour that there is makes ten batches.
    assert_eq!(town.bread(&bakery), [10_000]);
}

#[test]
fn a_place_with_nobody_but_people_on_a_retainer_has_no_share() {
    for (is_retained, bread) in [(false, [2000, 2000]), (true, [3000, 0])] {
        let mut town = Town::new();
        if is_retained {
            retain(Arc::make_mut(&mut town.run.ruleset));
        }
        let bakeries = [true, false].map(|has_baker| town.add_bakery(GUILDHALL, true, has_baker));
        let establishments = town.run.establishments.establishments().table();
        let hired = JobRow {
            person: town.people.next_id(),
            post: 0,
            term: Position::new(SERVANT_BY_YEAR),
            minutes: 600,
            called: 0,
            household: IdAllocator::default().next_id(),
        };
        let last = establishments.iter().last().unwrap();
        town.run.jobs.add(last, hired);
        // 100 a day for 30 days.
        town.seek(0, [1000, 0, 1800, 0]);
        work(&mut town.run, 0, &mut Rows::default());
        assert_eq!(town.bread(&bakeries), bread);
    }
}
