//! Tests of a day's work at the establishments.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde_json::{Value, json};
use tenure_core::document::{Id, ParsedDocument};
use tenure_core::fixed::{Money, Price};
use tenure_core::layers::establishments::Premises;
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::random::Seed;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::working_time::Latitude;
use tenure_gen::reference_town::towns::CHECKED_IN;

use super::*;
use crate::accounts::owners;
use crate::establishments::{EstablishmentRow, Establishments};
use crate::fixtures::{change, town_run};
use crate::holdings::Holder as Operator;
use crate::id::IdAllocator;
use crate::jobs::JobRow;
use crate::populate::{Start, populate};
use crate::population::{HouseholdId, Person, Position, Standing};
use crate::production::asked::{Asked, Selling};
use crate::production::plan::tests::{bake_and_mill, bakes, put_recipes, retain};
use crate::production::{Batch, plan_of, reference_prices, wages};
use crate::snapshot::features_in_order;

/// The kinds of establishment of the fixtures' ruleset that the tests use.
const BAKERY: u8 = 0;
const BATHHOUSE: u8 = 1;
const BREWHOUSE: u8 = 2;
pub(in crate::production) const SMITHY: u8 = 9;

/// Its goods.
const WHEAT: u8 = 0;
const OATS: u8 = 2;
const ALE: u8 = 5;
const BACON: u8 = 7;
pub(in crate::production) const PLOUGH: u8 = 10;
const STRAW: u8 = 12;
const BATH: u8 = 18;
const FLOUR: u8 = 19;
const BREAD: u8 = 20;

/// Its terms of hire, after its one bond.
const BAKER_BY_THE_DAY: usize = 2;
const BREWER_BY_THE_DAY: usize = 4;
pub(in crate::production) const SERVANT_BY_YEAR: usize = 7;
pub(in crate::production) const SMITH_BY_THE_DAY: usize = 8;
pub(in crate::production) const WEAVING: usize = 9;

/// A day in January and one in June, counted from the first day of the runs.
const WINTER: i64 = 0;
const SUMMER: i64 = 180;

/// The standing of the households.
const ORDINARY: Standing = Standing::Ordinary {
    class: 0,
    grade: None,
};

/// Adds a household.
fn add_home(run: &mut Run) -> HouseholdId {
    let household = run.population.add_household(ORDINARY);
    *run.population.households().id(household).unwrap()
}

/// An establishment by itself, in the small town of the fixtures. Its day 3 is a Sunday, on which
/// nobody works.
pub(in crate::production) struct Works {
    pub(in crate::production) run: Run,
    pub(in crate::production) id: EstablishmentId,
    pub(in crate::production) account: Handle<Holder>,
    /// The home of each of the people. Everybody who is hired has their own.
    pub(in crate::production) homes: Vec<HouseholdId>,
    prices: Vec<Price>,
    people: IdAllocator<Person>,
}

impl Works {
    /// One of a kind, with people in its first post, each on a term of hire or on none and with so
    /// many minutes a day.
    pub(in crate::production) fn new(kind: u8, hands: &[(Option<usize>, u16)]) -> Self {
        Self::with_operator(kind, hands, true)
    }

    /// One as [`new`](Self::new) gives, which somebody runs or nobody does.
    pub(in crate::production) fn with_operator(
        kind: u8,
        hands: &[(Option<usize>, u16)],
        is_run: bool,
    ) -> Self {
        let mut run = town_run();
        let household = run.population.add_household(ORDINARY);
        let ground = features_in_order(&run.place.physical.cadastre.parcels)[0];
        let establishment = run.establishments.add(EstablishmentRow {
            feature: None,
            kind,
            premises: Premises::Parcel(ground),
            operator: is_run.then_some(Operator::Household(household)),
        });
        let household = *run.population.households().id(household).unwrap();
        let mut people = IdAllocator::default();
        let mut homes = Vec::new();
        for &(term, minutes) in hands {
            let home = term.map_or(household, |_| add_home(&mut run));
            homes.push(home);
            let job = JobRow {
                person: people.next_id(),
                post: 0,
                term: term.and_then(Position::new),
                minutes,
                called: 0,
                household: home,
            };
            run.jobs.add(establishment, job);
        }
        let id = *run
            .establishments
            .establishments()
            .id(establishment)
            .unwrap();
        let account = run.accounts.open(Owner::Establishment(id)).unwrap();
        let prices = reference_prices(&run.ruleset);
        Self {
            run,
            id,
            account,
            homes,
            prices,
            people,
        }
    }

    pub(in crate::production) fn ruleset(&mut self) -> &mut Ruleset {
        Arc::make_mut(&mut self.run.ruleset)
    }

    /// Puts these recipes in the place of the ruleset's.
    fn with_recipes(mut self, recipes: Value) -> Self {
        put_recipes(self.ruleset(), recipes);
        self
    }

    /// Adds a post for another occupation, with people in it as in the first.
    fn with_post(mut self, occupation: &str, hands: &[(Option<usize>, u16)]) -> Self {
        let establishments = self.run.establishments.establishments();
        let establishment = establishments.handle(&self.id).unwrap();
        for &(term, minutes) in hands {
            let home = add_home(&mut self.run);
            self.homes.push(home);
            let job = JobRow {
                person: self.people.next_id(),
                post: 1,
                term: term.and_then(Position::new),
                minutes,
                called: 0,
                household: home,
            };
            self.run.jobs.add(establishment, job);
        }
        change(&mut self.ruleset().mechanisms.work.establishments, |kind| {
            let mut post = kind.posts[0].clone();
            post.occupation = Id::new(occupation).unwrap();
            kind.posts.push(post);
        });
        self
    }

    pub(in crate::production) fn with_stock(mut self, good: u8, quantity: i64) -> Self {
        let amount = Amount::Goods(Good(good), Quantity(quantity));
        let store = Account::Holder(self.account);
        let given =
            (self.run.accounts).transfer(Account::Production, store, amount, Category::Opening);
        given.unwrap();
        self
    }

    pub(in crate::production) fn with_price(mut self, good: u8, money: i64) -> Self {
        self.prices[usize::from(good)] = Price::from_money(Money(money)).unwrap();
        self
    }

    /// Has a day's work done, for so much of each good to be in the store.
    pub(in crate::production) fn day(&mut self, day: u32, wanted: &[(u8, i64)]) {
        self.calls(day, wanted);
    }

    /// Has a day's work done as [`day`](Self::day) does, and its wages entered.
    pub(in crate::production) fn paid_day(&mut self, day: u32, wanted: &[(u8, i64)]) {
        let calls = self.calls(day, wanted);
        let ruleset = Arc::clone(&self.run.ruleset);
        let plan = plan_of(&self.run, &ruleset, day, &self.prices);
        wages::enter(&mut self.run, day, &plan, &calls, &mut Rows::default());
    }

    fn calls(&mut self, day: u32, wanted: &[(u8, i64)]) -> Vec<Call> {
        let establishments = self.run.establishments.establishments();
        let own = establishments.handle(&self.id);
        let wanted = |establishment, good: Good| {
            assert_eq!(Some(establishment), own);
            let mut wanted = wanted.iter();
            Quantity(
                wanted
                    .find(|(at, _)| *at == good.0)
                    .map_or(0, |found| found.1),
            )
        };
        let ruleset = Arc::clone(&self.run.ruleset);
        let plan = plan_of(&self.run, &ruleset, day, &self.prices);
        let calls = make_goods(&mut self.run, day, &plan, wanted, &mut Rows::default());
        self.run.accounts.check(self.owners()).unwrap();
        calls
    }

    /// Everybody who has an account.
    fn owners(&self) -> Vec<Owner> {
        let accounts = self.run.accounts.holders().index().iter();
        accounts.map(|(&owner, _)| owner).collect()
    }

    /// How much there is of each of these goods.
    pub(in crate::production) fn stock<const N: usize>(&self, goods: [u8; N]) -> [i64; N] {
        let store = Account::Holder(self.account);
        goods.map(|good| self.run.accounts.stock(store, Good(good)).unwrap().0)
    }

    /// When each of the people was last called, as the run keeps it.
    fn called(&self) -> Vec<u32> {
        let establishments = self.run.establishments.establishments();
        let mut jobs: Vec<_> = self
            .run
            .jobs
            .at(establishments.handle(&self.id).unwrap())
            .collect();
        jobs.sort_unstable_by_key(|job| job.person);
        jobs.iter().map(|job| job.called).collect()
    }

    /// The millionths done of the batch in hand of a recipe.
    fn done(&self, recipe: u16) -> u32 {
        self.run.batches.done(self.id, recipe)
    }
}

#[test]
fn a_bakery_mills_what_it_bakes_the_same_day() {
    let works = Works::new(BAKERY, &[(None, 600)]).with_recipes(bake_and_mill());
    let mut works = works.with_stock(WHEAT, 10_000).with_stock(FLOUR, 1000);
    // Six bakings take 4,800 of flour, for which 3,800 more is milled, in five batches.
    works.day(0, &[(BREAD, 5500)]);
    assert_eq!(works.stock([WHEAT, FLOUR, BREAD]), [5000, 200, 6000]);
    assert_eq!(works.run.batches, Batches::default());
    // There is enough on the next day.
    works.day(1, &[(BREAD, 5500)]);
    assert_eq!(works.stock([WHEAT, FLOUR, BREAD]), [5000, 200, 6000]);
}

#[test]
fn too_little_time_gives_each_recipe_less_in_one_proportion() {
    let works = Works::new(BAKERY, &[(None, 120)]).with_recipes(bake_and_mill());
    let mut works = works.with_stock(WHEAT, 10_000).with_stock(FLOUR, 1000);
    // Five millings and six bakings take 240 minutes, so half of each is done: two millings and
    // half of a third, whose wheat is taken, and three bakings.
    works.day(0, &[(BREAD, 5500)]);
    assert_eq!(works.stock([WHEAT, FLOUR, BREAD]), [7000, 200, 3000]);
    assert_eq!([works.done(0), works.done(1)], [0, 500_000]);
    // Two and a half millings and three bakings take the 120 minutes.
    works.day(1, &[(BREAD, 5500)]);
    assert_eq!(works.stock([WHEAT, FLOUR, BREAD]), [5000, 200, 6000]);
    assert_eq!(works.run.batches, Batches::default());
}

#[test]
fn a_batch_that_takes_longer_than_a_day_goes_on_the_next() {
    // A plough takes 1,200 minutes.
    let mut works = Works::new(SMITHY, &[(None, 500)]);
    for (day, done, ploughs) in [(0, 416_667, 0), (1, 833_334, 0), (2, 0, 1)] {
        works.day(day, &[(PLOUGH, 1)]);
        assert_eq!((works.done(5), works.stock([PLOUGH])), (done, [ploughs]));
    }
    // What is begun waits if it is not wanted, and on a day without work.
    works.day(4, &[(PLOUGH, 2)]);
    for (day, wanted) in [(5, 1), (10, 2)] {
        works.day(day, &[(PLOUGH, wanted)]);
        assert_eq!(works.done(5), 416_667, "day {day}");
    }
}

#[test]
fn those_who_are_hired_by_the_day_come_last_and_take_turns() {
    let day = Some(SMITH_BY_THE_DAY);
    let hands = [(day, 600), (Some(SERVANT_BY_YEAR), 600), (None, 600)];
    let mut works = Works::new(SMITHY, &hands);
    works.day(0, &[(PLOUGH, 1)]);
    assert_eq!(works.stock([PLOUGH]), [1]);
    assert_eq!(works.called(), [0, 0, 0]);

    // One of the three is called each day but the Sunday, for half of a plough.
    let hands = [(None, 600), (day, 600), (day, 600), (day, 600)];
    let mut works = Works::new(SMITHY, &hands);
    for (day, wanted, made, called) in [
        (0, 1, 1, [0, 1, 0, 0]),
        (1, 2, 2, [0, 1, 2, 0]),
        (2, 3, 3, [0, 1, 2, 3]),
        (3, 4, 3, [0, 1, 2, 3]),
        (4, 4, 4, [0, 5, 2, 3]),
    ] {
        works.day(day, &[(PLOUGH, wanted)]);
        assert_eq!(works.stock([PLOUGH]), [made], "day {day}");
        assert_eq!(works.called(), called, "day {day}");
    }
}

#[test]
fn a_hand_is_called_only_if_what_they_would_make_is_worth_their_pay() {
    // The smith who is not hired does so much of the 1,200 minutes, and one paid 3,000 a day or
    // 12,000 a batch would do the rest.
    for (term, minutes, price, is_called) in [
        (SMITH_BY_THE_DAY, 600, 6000, true),
        (SMITH_BY_THE_DAY, 600, 5999, false),
        (SMITH_BY_THE_DAY, 1100, 36_000, true),
        (SMITH_BY_THE_DAY, 1100, 35_999, false),
        (WEAVING, 1100, 12_000, true),
        (WEAVING, 1100, 11_999, false),
    ] {
        let works = Works::new(SMITHY, &[(None, minutes), (Some(term), 600)]);
        let mut works = works.with_price(PLOUGH, price);
        works.day(0, &[(PLOUGH, 1)]);
        assert_eq!(works.called(), [0, u32::from(is_called)], "{price}");
        assert_eq!(works.stock([PLOUGH]), [i64::from(is_called)]);
    }
    // The inputs count too. The two brewings of a day make ale worth 2,000, and the hand who does
    // them is paid as much.
    for (oats, is_called) in [(1, false), (0, true)] {
        let hands = [(Some(BREWER_BY_THE_DAY), 600)];
        let mut works = Works::new(BREWHOUSE, &hands).with_stock(OATS, 110_000);
        let price = Price::from_ratio(Money(oats), Quantity(55_000));
        works.prices[usize::from(OATS)] = price.unwrap();
        let terms = &mut works.ruleset().mechanisms.work.terms_of_hire;
        change(terms, |term| {
            if let Some(pay) = &mut term.pay {
                pay.rates[0].amount = Number::new(2000);
            }
        });
        works.day(0, &[(ALE, 200_000)]);
        assert_eq!(works.called(), [u32::from(is_called)], "{oats}");
    }
}

#[test]
fn recipes_take_an_input_in_order_and_share_a_good_that_several_make() {
    let bread = bakes("bake", ("wheat-flour", 800), ("wheat-bread", 1000), 1);
    let bacon = bakes("smoke", ("wheat-flour", 800), ("bacon", 1000), 1);
    for (recipes, stock) in [
        (json!([bread, bacon]), [400, 2000, 0]),
        (json!([bacon, bread]), [400, 0, 2000]),
    ] {
        let works = Works::new(BAKERY, &[(None, 600)]).with_recipes(recipes);
        let mut works = works.with_stock(FLOUR, 2000);
        works.day(0, &[(BREAD, 2000), (BACON, 2000)]);
        assert_eq!(works.stock([FLOUR, BREAD, BACON]), stock);
    }

    let whole = bakes("bake-whole", ("wheat", 1000), ("wheat-bread", 1000), 1);
    for (wheat, left) in [(9000, [7000, 7400]), (0, [0, 5800])] {
        let works = Works::new(BAKERY, &[(None, 600)]);
        let works = works.with_recipes(json!([bread, whole]));
        let mut works = works.with_stock(FLOUR, 9000).with_stock(WHEAT, wheat);
        works.day(0, &[(BREAD, 4000)]);
        assert_eq!(works.stock([WHEAT, FLOUR, BREAD]), [left[0], left[1], 4000]);
    }
}

#[test]
fn a_recipe_is_worked_in_its_season_for_its_product_with_flow_goods_as_had() {
    let mut recipe = bakes("bake", ("wheat-flour", 800), ("wheat-bread", 1000), 25);
    recipe["season"] = json!("winter");
    let water = json!({ "good": "well-water", "quantity": 500 });
    recipe["inputs"].as_array_mut().unwrap().push(water);
    let straw = json!({ "good": "straw", "quantity": 30 });
    recipe["outputs"].as_array_mut().unwrap().push(straw);
    for (first_day, wanted, bread) in [
        (WINTER, BREAD, 1000),
        (SUMMER, BREAD, 0),
        (WINTER, STRAW, 0),
    ] {
        let works = Works::new(BAKERY, &[(None, 600)]).with_recipes(json!([recipe]));
        let mut works = works.with_stock(FLOUR, 800);
        works.run.first_day = first_day;
        works.day(0, &[(wanted, 10)]);
        let stock = [800 - bread * 4 / 5, bread, bread * 3 / 100];
        assert_eq!(works.stock([FLOUR, BREAD, STRAW]), stock);
    }
}

#[test]
fn an_establishment_makes_nothing_that_it_cannot_make_for_itself() {
    let brew = |works: Works| {
        let mut works = works.with_stock(OATS, 55_000);
        works.day(0, &[(ALE, 1), (BATH, 1)]);
        works.stock([OATS, ALE])
    };
    let works = || Works::new(BREWHOUSE, &[(None, 600)]);
    assert_eq!(brew(works()), [0, 100_000]);
    // Nobody runs it, or works there, or the oats and the ale are the customers'.
    let mut idle = works();
    let operators = idle.run.establishments.establishments();
    let row = EstablishmentRow {
        operator: None,
        ..operators
            .table()
            .get(operators.handle(&idle.id).unwrap())
            .unwrap()
    };
    idle.run.establishments = Establishments::default();
    idle.run.establishments.add(row);
    assert_eq!(brew(idle), [55_000, 0]);
    assert_eq!(brew(Works::new(BREWHOUSE, &[])), [55_000, 0]);
    let mut custom = works();
    change(
        &mut custom.ruleset().mechanisms.production.recipes,
        |recipe| recipe.custom = true,
    );
    assert_eq!(brew(custom), [55_000, 0]);
    // A bath is not kept in a store.
    assert_eq!(brew(Works::new(BATHHOUSE, &[(None, 600)])), [55_000, 0]);
}

#[test]
fn quantities_and_prices_of_any_size_are_worked_with() {
    const MOST: i64 = i64::MAX;
    for from in [1, MOST] {
        for to in [1, MOST] {
            for minutes in [1, u32::MAX] {
                for price in [1, i64::from(i32::MAX) - 1] {
                    let recipes = json!([
                        bakes("bake", ("wheat-flour", from), ("wheat-bread", to), minutes),
                        bakes("mill", ("wheat", to), ("wheat-flour", from), minutes),
                    ]);
                    let hands = [(None, 1440), (Some(SMITH_BY_THE_DAY), 1440)];
                    let works = Works::new(BAKERY, &hands).with_recipes(recipes);
                    let works = works.with_stock(WHEAT, MOST).with_price(BREAD, price);
                    let mut works = works;
                    for day in [0, 1, 2] {
                        works.day(day, &[(BREAD, MOST), (FLOUR, MOST), (WHEAT, MOST)]);
                        assert!(
                            works
                                .stock([WHEAT, FLOUR, BREAD])
                                .iter()
                                .all(|&stock| stock >= 0)
                        );
                    }
                }
            }
        }
    }
    // A store that is full takes no more.
    let works = Works::new(BAKERY, &[(None, 600)]).with_recipes(bake_and_mill());
    let mut works = works.with_stock(FLOUR, 800).with_stock(BREAD, MOST - 999);
    works.day(0, &[(BREAD, MOST)]);
    assert_eq!(works.stock([FLOUR, BREAD]), [0, MOST - 999]);
}

#[test]
fn nobody_is_called_for_work_that_others_cannot_keep_up_with() {
    // A batch of bread takes 600 minutes of a baker and as many of a smith, and each of them has
    // half of what it adds. The baker, who is paid 2,400 a day, has time for half of the batch. So
    // the smith would add no more than a quarter, for 3,000 a day.
    let mut recipe = bakes("bake", ("wheat", 1), ("wheat-bread", 1000), 600);
    let smith = json!({ "occupation": "smith", "minutes": 600 });
    recipe["labour"].as_array_mut().unwrap().push(smith);
    for (price, is_called, done) in [(10, 0, 0), (13, 1, 500_000)] {
        let works = Works::new(BAKERY, &[(Some(BAKER_BY_THE_DAY), 300)]);
        let works = works.with_post("smith", &[(Some(SMITH_BY_THE_DAY), 600)]);
        let works = works.with_recipes(json!([recipe])).with_stock(WHEAT, 1);
        let mut works = works.with_price(BREAD, price);
        works.day(0, &[(BREAD, 1)]);
        assert_eq!(works.called(), [is_called; 2], "{price}");
        assert_eq!(works.done(0), done, "{price}");
    }
}

#[test]
fn an_occupation_without_hands_stops_only_the_recipes_that_take_it() {
    let mut bread = bakes("bake", ("wheat-flour", 1000), ("wheat-bread", 1000), 100);
    let smith = json!({ "occupation": "smith", "minutes": 1 });
    bread["labour"].as_array_mut().unwrap().push(smith);
    let bacon = bakes("smoke", ("straw", 1000), ("bacon", 1000), 300);
    let mill = bakes("mill", ("wheat", 1000), ("wheat-flour", 1000), 100);
    for (smiths, stock) in [(0, [1000, 0, 0, 2000]), (600, [0, 0, 1000, 2000])] {
        let works = Works::new(BAKERY, &[(None, 800)]);
        let works = works.with_post("smith", &[(None, smiths)]);
        let works = works.with_recipes(json!([bread, bacon, mill]));
        let mut works = works.with_stock(WHEAT, 1000).with_stock(STRAW, 2000);
        works.day(0, &[(BREAD, 1000), (BACON, 2000)]);
        assert_eq!(works.stock([WHEAT, FLOUR, BREAD, BACON]), stock, "{smiths}");
    }
}

#[test]
fn a_recipe_that_cannot_begin_leaves_its_time_to_the_others() {
    let recipes = json!([
        bakes("bake", ("wheat-flour", 1), ("wheat-bread", 1), 1000),
        bakes("mill", ("wheat", 1), ("wheat-flour", 1), 1000),
    ]);
    let works = Works::new(BAKERY, &[(None, 500)]).with_recipes(recipes);
    let mut works = works.with_stock(WHEAT, 1);
    for (day, done, stock) in [
        (0, [0, 500_000], [0, 0, 0]),
        (1, [0, 0], [0, 1, 0]),
        (2, [500_000, 0], [0, 0, 0]),
        (4, [0, 0], [0, 0, 1]),
    ] {
        works.day(day, &[(BREAD, 1)]);
        assert_eq!([works.done(0), works.done(1)], done, "day {day}");
        assert_eq!(works.stock([WHEAT, FLOUR, BREAD]), stock, "day {day}");
    }
}

#[test]
fn no_more_of_an_input_is_made_than_the_others_allow() {
    let mut recipes = bake_and_mill();
    let fuel = json!({ "good": "straw", "quantity": 100 });
    recipes[0]["inputs"].as_array_mut().unwrap().push(fuel);
    let works = Works::new(BAKERY, &[(None, 600)]).with_recipes(recipes);
    let mut works = works.with_stock(WHEAT, 100_000).with_stock(STRAW, 199);
    // There is straw for one baking, which takes the flour of one milling.
    works.day(0, &[(BREAD, 50_000)]);
    let stock = works.stock([WHEAT, STRAW, FLOUR, BREAD]);
    assert_eq!(stock, [99_000, 99, 0, 1000]);
}

#[test]
fn somebody_on_a_retainer_makes_nothing() {
    for (is_retained, done) in [(false, 500_000), (true, 0)] {
        let mut works = Works::new(SMITHY, &[(Some(SERVANT_BY_YEAR), 600)]);
        if is_retained {
            retain(works.ruleset());
        }
        works.day(0, &[(PLOUGH, 1)]);
        assert_eq!(works.done(5), done);
    }
}

/// The goods in the store of each establishment and the batches that it has in hand.
type Stores = BTreeMap<EstablishmentId, (Vec<(Good, Quantity)>, Vec<Batch>)>;

fn stores(run: &Run) -> Stores {
    let establishments = run.establishments.establishments().index().iter();
    let stores = establishments.map(|(&id, _)| {
        let account = run.accounts.holders().handle(&Owner::Establishment(id));
        let goods = run.accounts.stocks(account.unwrap()).collect();
        let batches = run.batches.iter();
        let batches = batches.filter(|batch| batch.establishment == id);
        (id, (goods, batches.copied().collect()))
    });
    stores.collect()
}

/// The kinds of establishment of which one made nothing on `day`, though it lacked something
/// asked of it, had the inputs of a recipe for it and had people with time. `before` is what
/// each had when the day began.
fn idle_kinds(run: &Run, before: &Stores, day: u32) -> BTreeSet<String> {
    let plan = plan_of(run, &run.ruleset, day, &reference_prices(&run.ruleset));
    let selling = Selling::read(run);
    let asked = Asked::read(run, &selling, &plan, day, &mut Rows::default());
    let after = stores(run);
    let establishments = run.establishments.establishments();
    let columns = establishments.table().columns();
    let idle = establishments
        .index()
        .iter()
        .filter_map(|(id, establishment)| {
            let (goods, batches) = &after[id];
            let slot = establishment.slot();
            let kind = &plan.kinds[usize::from(columns.kind[slot])];
            let stock = |good| {
                let held = goods.iter().find(|(held, _)| *held == good);
                held.map_or(0, |(_, stock)| stock.0)
            };
            let has_time = |&(occupation, _): &(usize, u32)| {
                let mut jobs = run.jobs.at(establishment);
                jobs.any(|job| {
                    let left =
                        (plan.working_day).left(job.minutes, kind.id, kind.occupations[occupation]);
                    let hire = job.term.and_then(|term| plan.hires[term.get()]);
                    kind.posts[usize::from(job.post)] == occupation
                        && hire != Some(Hire::Retained)
                        && left > 0
                })
            };
            let could_work = kind.recipes.iter().any(|recipe| {
                let good = recipe.product.0;
                let mut inputs = recipe.inputs.iter();
                stock(good) < asked.of(establishment, good).0
                    && recipe.labour.iter().all(has_time)
                    && (batches.iter().any(|batch| batch.recipe == recipe.number)
                        || inputs.all(|&(good, quantity)| stock(good) >= quantity))
            });
            let is_idle = columns.operator[slot].is_some() && before[id] == after[id] && could_work;
            is_idle.then(|| kind.id.as_str().to_owned())
        });
    idle.collect()
}

/// The kinds of establishment that somebody runs and that have a recipe to work on `day`, and those
/// of them of which one has more of what a recipe is for than `before`.
fn kinds_at_work(run: &Run, before: &Stores, day: u32) -> [BTreeSet<String>; 2] {
    let plan = plan_of(run, &run.ruleset, day, &reference_prices(&run.ruleset));
    let after = stores(run);
    let establishments = run.establishments.establishments();
    let columns = establishments.table().columns();
    let mut kinds = [BTreeSet::new(), BTreeSet::new()];
    for (id, establishment) in establishments.index().iter() {
        let slot = establishment.slot();
        let kind = &plan.kinds[usize::from(columns.kind[slot])];
        if columns.operator[slot].is_none() {
            continue;
        }
        for recipe in &kind.recipes {
            let stock = |stores: &Stores| {
                let mut goods = stores[id].0.iter();
                let held = goods.find(|(held, _)| *held == recipe.product.0);
                held.map_or(0, |(_, stock)| stock.0)
            };
            kinds[0].insert(kind.id.as_str().to_owned());
            if stock(&after) > stock(before) {
                kinds[1].insert(kind.id.as_str().to_owned());
            }
        }
    }
    kinds
}

/// The reference towns, with a run of each on its first day.
pub(in crate::production) fn reference_runs() -> impl Iterator<Item = (&'static str, Run)> {
    let small = [
        ("high-medieval-france", "commune", 489),
        ("imperial-rome", "other-settlement", 407),
    ];
    small.into_iter().map(|(name, kind, latitude)| {
        let town = CHECKED_IN.iter().find(|town| town.name == name).unwrap();
        let files = (town.town)().build().unwrap();
        let mut document = ParsedDocument::from_files(files, &LAYERS).unwrap();
        let layers = Layers::load(&mut document).unwrap();
        let ruleset = Ruleset::read_dir(&town.ruleset()).unwrap();
        let populated = populate(Start {
            layers: &layers,
            ruleset: &ruleset,
            settlement_kind: &Id::new(kind).unwrap(),
            year: 100,
            latitude: Latitude::from_tenths(latitude),
            outside_routes: &[],
            seed: Seed(1),
        });
        let run = Run::filled(layers, Arc::new(ruleset), populated.unwrap());
        (name, run.unwrap())
    })
}

#[test]
fn reference_towns_make_goods_the_same_way_every_time_and_after_loading() {
    for (name, mut run) in reference_runs() {
        let work = |run: &mut Run, days: std::ops::Range<u32>| {
            let mut kinds = [BTreeSet::new(), BTreeSet::new()];
            for day in days {
                let before = stores(run);
                run.step(&mut (), &mut ());
                let idle = idle_kinds(run, &before, day);
                assert_eq!(idle, BTreeSet::new(), "{name}, day {day}");
                for (kinds, of_day) in kinds.iter_mut().zip(kinds_at_work(run, &before, day)) {
                    kinds.extend(of_day);
                }
            }
            let owners = owners(
                &run.population,
                &run.actors,
                &run.rural,
                &run.establishments,
            );
            run.accounts.check(owners).unwrap();
            kinds
        };
        let before = stores(&run);
        // The first day leaves batches in hand in both towns, which the file has to keep.
        let [mut kinds, mut at_work] = work(&mut run, 0..1);
        assert_ne!(stores(&run), before, "{name}");
        let made = run.digest();
        let mut establishments = run.establishments.establishments().table().iter();
        let is_any_called = establishments.any(|at| run.jobs.at(at).any(|job| job.called > 0));
        // In the Roman town only the builders' yard has hired hands, and it makes nothing to sell.
        assert_eq!(is_any_called, name == "high-medieval-france", "{name}");
        assert!(run.batches.iter().len() > 0, "{name}");
        let file = run.save(Vec::new(), "1").unwrap();
        let mut loaded = Run::load(&file[..], file.len() as u64).unwrap();
        assert_eq!(loaded.digest(), made);
        for run in [&run, &loaded] {
            run.jobs.check_households(&run.population);
        }
        let [more, more_at_work] = work(&mut run, 1..9);
        kinds.extend(more);
        at_work.extend(more_at_work);
        // Every household of the French town prefers wine to ale, which nobody seeks until the wine of a
        // market runs out. So its brewery has nothing to do.
        if name == "high-medieval-france" {
            assert!(kinds.remove("brewery"));
        }
        assert_eq!(at_work, kinds, "{name}");
        work(&mut loaded, 1..9);
        assert_eq!(loaded.digest(), run.digest());
        assert_ne!(run.digest(), made);
        assert_eq!(run.debts.arrears(9), BTreeMap::new(), "{name}");
    }
}
