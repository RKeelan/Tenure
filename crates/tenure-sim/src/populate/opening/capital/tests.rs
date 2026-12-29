use tenure_core::layers::Layers;
use tenure_core::ruleset::mechanisms::Declarations;
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::obligation::Denomination;
use tenure_core::ruleset::switch::{BySwitch, SwitchCondition, Switched};
use tenure_core::ruleset::work::Period;

use super::*;
use crate::establishments::Establishments;
use crate::fixtures::change;
use crate::id::IdAllocator;
use crate::jobs::Jobs;
use crate::populate::tests::{Filled, Town, id};
use crate::population::Standing;

const FRANCE: &str = "high-medieval-france";
const ROME: &str = "imperial-rome";

/// The state that a town's establishments are given their working capital from.
fn owners_in<'a>(town: &'a Town, filled: &'a Filled) -> Owners<'a> {
    let populated = &filled.populated;
    Owners {
        population: &populated.population,
        actors: &populated.actors,
        establishments: &populated.establishments,
        jobs: &populated.jobs,
        markets: &populated.markets,
        rural: &populated.rural,
        holdings: &populated.holdings,
        first_day: populated.first_day,
        settlement_kind: town.start(&filled.layers, 1).settlement_kind,
        authored: Vec::new(),
    }
}

fn good_name(ruleset: &Ruleset, good: usize) -> &str {
    let good = ruleset.mechanisms.goods.goods.iter().nth(good);
    good.unwrap().id.as_str()
}

/// The working capital of an establishment.
#[derive(Debug, PartialEq, Eq)]
struct Holds {
    kind: String,
    money: i64,
    /// Its goods, by name.
    goods: BTreeMap<String, i64>,
}

/// The working capital of each establishment, by its identifier in the document.
fn capital(town: &Town, layers: &Layers, owners: &Owners<'_>) -> BTreeMap<String, Holds> {
    let mechanisms = &town.ruleset.mechanisms;
    let mut accounts = Accounts::new(mechanisms.goods.goods.len());
    open_establishments(&town.ruleset, owners, &mut accounts).unwrap();
    let establishments = owners.establishments.establishments();
    let held = establishments.index().iter().map(|(&id, establishment)| {
        let row = establishments.table().get(establishment).unwrap();
        let kind = mechanisms.work.establishments.iter().nth(row.kind.into());
        let holder = accounts.holders().handle(&Owner::Establishment(id));
        let holder = holder.unwrap();
        let goods = accounts.stocks(holder).map(|(good, quantity)| {
            let name = good_name(&town.ruleset, good.0.into());
            (name.to_owned(), quantity.0)
        });
        let holds = Holds {
            kind: kind.unwrap().id.to_string(),
            money: accounts.money(Account::Holder(holder)).unwrap().0,
            goods: goods.collect(),
        };
        let feature = layers.establishments.id(row.feature.unwrap()).unwrap();
        (feature.to_string(), holds)
    });
    held.collect()
}

/// The goods of the establishments of a kind.
fn goods_of<'a>(
    capital: &'a BTreeMap<String, Holds>,
    kind: &str,
) -> Vec<&'a BTreeMap<String, i64>> {
    let holds = capital.values().filter(|holds| holds.kind == kind);
    holds.map(|holds| &holds.goods).collect()
}

#[test]
fn a_mill_has_the_grain_for_the_bread_that_the_baker_has_time_for() {
    let town = Town::named(FRANCE);
    let filled = town.fill(1).unwrap();
    let capital = capital(&town, &filled.layers, &owners_in(&town, &filled));
    let [bakery] = goods_of(&capital, "bakery")[..] else {
        panic!("the town has one bakery")
    };
    let [mill] = goods_of(&capital, "mill")[..] else {
        panic!("the town has one mill")
    };
    let mut batches = 0;
    for (flour, grain) in [("wheat-flour", "wheat"), ("rye-flour", "rye")] {
        // The bakery uses 10 kg in a batch and rounds up its batches. A kilogram of grain gives
        // 850 g of flour.
        let (flour, grain) = (bakery[flour], mill[grain]);
        assert_eq!((flour % 10_000, grain % 1000), (0, 0));
        assert!(grain * 85 / 100 > flour - 10_000);
        assert!((grain - 1000) * 85 / 100 < flour);
        batches += flour / 10_000;
    }
    // The town needs more bread than one baker has time for, in 4620 minutes and batches of 95.
    assert!(batches * 95 >= 4620 && (batches - 2) * 95 < 4620);
    assert_eq!(bakery["firewood"], batches * 3800);
    // Water cannot be held, and there is nothing else.
    assert_eq!((bakery.len(), mill.len()), (3, 2));
    // These work their customers' goods.
    for kind in ["banal-mill", "banal-press", "bakehouse"] {
        let goods = goods_of(&capital, kind);
        assert!(!goods.is_empty() && goods.iter().all(|goods| goods.is_empty()));
    }
}

#[test]
fn makers_of_a_good_share_it_and_do_not_store_what_they_make_themselves() {
    let town = Town::named(ROME);
    let filled = town.fill(1).unwrap();
    let capital = capital(&town, &filled.layers, &owners_in(&town, &filled));
    let bakeries = goods_of(&capital, "bakery");
    let names: Vec<_> = bakeries[0].keys().collect();
    assert_eq!(names, ["firewood", "wheat"]);
    assert_eq!(bakeries, [bakeries[0]; 2]);
    // Those who hire people for something else have only money for their wages.
    let yard = capital.values().find(|holds| holds.kind == "builders-yard");
    let yard = yard.unwrap();
    assert!(yard.goods.is_empty() && yard.money > 0 && yard.money % (1800 * 7 * 4) == 0);
}

#[test]
fn an_establishment_that_nobody_runs_starts_with_nothing() {
    let town = Town::named(ROME);
    let filled = town.fill(1).unwrap();
    let own = owners_in(&town, &filled);
    let mut establishments = Establishments::default();
    let table = own.establishments.establishments();
    for (_, establishment) in table.index().iter() {
        let mut row = table.table().get(establishment).unwrap();
        row.operator = None;
        establishments.add(row);
    }
    let owners = Owners {
        establishments: &establishments,
        ..own
    };
    let capital = capital(&town, &filled.layers, &owners);
    assert_eq!(capital.len(), table.len());
    let mut held = capital.values();
    assert!(held.all(|holds| holds.money == 0 && holds.goods.is_empty()));
}

/// The inputs that are not followed, each after the good that is made from it.
fn not_followed(ruleset: &Ruleset) -> Vec<(&str, &str)> {
    let supply = Supply::read(ruleset);
    let mut recipes = recipes(ruleset, &supply);
    let order = order(supply.goods.len(), &mut recipes);
    assert_eq!(order.len(), supply.goods.len());
    let place = |good| order.iter().position(|&one| one == good).unwrap();
    let mut left = Vec::new();
    for recipe in &recipes {
        for input in &recipe.inputs {
            if input.followed {
                assert!(place(recipe.product) < place(input.good));
            } else {
                let names = [recipe.product, input.good].map(|good| good_name(ruleset, good));
                left.push((names[0], names[1]));
            }
        }
    }
    left
}

#[test]
fn a_circle_of_recipes_is_cut_where_the_order_of_the_ruleset_says() {
    let mut town = Town::named(FRANCE);
    for name in [FRANCE, ROME] {
        assert!(not_followed(&Town::named(name).ruleset).is_empty());
    }
    // Flour is made from wheat and a little bread, and bread from flour.
    change(&mut town.ruleset.mechanisms.production.recipes, |recipe| {
        if recipe.id.as_str() == "mill-wheat" {
            let mut bread = recipe.inputs[0].clone();
            bread.good = id("wheat-bread");
            recipe.inputs.push(bread);
        }
    });
    // Flour comes before bread in the ruleset, so it is followed first.
    let cut = [("wheat-bread", "wheat-flour")];
    assert_eq!(not_followed(&town.ruleset), cut);
    let mut reversed = town.ruleset.clone();
    let recipes = &mut reversed.mechanisms.production.recipes;
    *recipes = Declarations::new(recipes.iter().rev().cloned().collect()).unwrap();
    assert_eq!(not_followed(&reversed), cut);
    let goods = &mut reversed.mechanisms.goods.goods;
    *goods = Declarations::new(goods.iter().rev().cloned().collect()).unwrap();
    assert_eq!(not_followed(&reversed), [("wheat-flour", "wheat-bread")]);

    // The bakery still has flour, though the mill is asked for none of it.
    let filled = town.fill(1).unwrap();
    let own = owners_in(&town, &filled);
    let as_stored = capital(&town, &filled.layers, &own);
    assert!(goods_of(&as_stored, "bakery")[0]["wheat-flour"] > 0);
    assert_eq!(
        goods_of(&as_stored, "mill")[0].keys().collect::<Vec<_>>(),
        ["rye"]
    );

    // Establishments stored in another order start with the same.
    let mut establishments = Establishments::default();
    let mut jobs = Jobs::default();
    let table = own.establishments.establishments();
    let rows: Vec<_> = table.index().iter().map(|(_, row)| row).collect();
    for &establishment in rows.iter().rev() {
        let row = table.table().get(establishment).unwrap();
        let moved = establishments.add(row);
        for job in own.jobs.at(establishment) {
            jobs.add(moved, job);
        }
    }
    let owners = Owners {
        establishments: &establishments,
        jobs: &jobs,
        ..own
    };
    assert_eq!(capital(&town, &filled.layers, &owners), as_stored);
}

#[test]
fn a_chain_of_recipes_may_be_as_long_as_a_ruleset() {
    // A recipe takes more than 100 bytes of a ruleset, which has at most 4 MB.
    let count = 50_000;
    let kind = id("workshop");
    // Each good is made from the next, and the last from the first.
    let recipe = |product| Recipe {
        kind: &kind,
        product,
        output: 1,
        inputs: vec![Input {
            good: (product + 1) % count,
            quantity: 1,
            followed: true,
        }],
        labour: Vec::new(),
    };
    let mut recipes: Vec<_> = (0..count).map(recipe).collect();
    let order = order(count, &mut recipes);
    assert!(order.into_iter().eq(0..count));
    let cut = recipes.iter().filter(|recipe| !recipe.inputs[0].followed);
    let cut: Vec<_> = cut.map(|recipe| recipe.product).collect();
    assert_eq!(cut, [count - 1]);
}

/// An establishment of a kind with one post, where so many people work.
fn maker<'a>(ruleset: &'a Ruleset, recipes: &[Recipe<'_>], kind: &str, hands: u32) -> Maker<'a> {
    let kind = ruleset.mechanisms.work.establishments.get(kind).unwrap();
    let own = (0..).zip(recipes).filter(|(_, own)| *own.kind == kind.id);
    Maker {
        id: IdAllocator::default().next_id(),
        kind,
        hands: BTreeMap::from([(&kind.posts[0].occupation, hands)]),
        wages: Vec::new(),
        work: own.map(|(recipe, _)| Work { recipe, share: 0 }).collect(),
        scale: Scale::FULL,
    }
}

/// Goods by name, in the ruleset's order.
fn named(goods: &[(&str, i64)]) -> Vec<(String, i64)> {
    let goods = goods.iter();
    goods
        .map(|&(good, quantity)| (good.to_owned(), quantity))
        .collect()
}

/// The goods, by name, and the money that a maker starts with.
fn start(
    ruleset: &Ruleset,
    recipes: &[Recipe<'_>],
    maker: &Maker<'_>,
) -> (Vec<(String, i64)>, i64) {
    let share = maker.capital(recipes, &Supply::read(ruleset)).unwrap();
    let goods = share.goods.into_iter().map(|(good, quantity)| {
        let name = good_name(ruleset, good.0.into());
        (name.to_owned(), quantity.0)
    });
    (goods.collect(), share.money.0)
}

/// What a bakery starts with where so many bakers, each hired for the wage, are to make 40 batches
/// of wheat bread and 20 of rye bread in a week of 4620 minutes.
fn bakery(bakers: u32, wage: Wage) -> (Vec<(String, i64)>, i64) {
    let ruleset = Town::named(FRANCE).ruleset;
    let recipes = recipes(&ruleset, &Supply::read(&ruleset));
    let mut bakery = maker(&ruleset, &recipes, "bakery", bakers);
    let baker = &bakery.kind.posts[0].occupation;
    bakery.wages = vec![(baker, wage); bakers as usize];
    for (work, batches) in bakery.work.iter_mut().zip([40, 20]) {
        work.share = batches * BATCH;
    }
    bakery.scale = bakery.scale_for(&recipes, 4620).unwrap();
    start(&ruleset, &recipes, &bakery)
}

/// The goods that establishments of these kinds, each with so many people in weeks of 4620
/// minutes, start with where the households need `needed`.
fn shared_out(
    ruleset: &Ruleset,
    kinds: &[(&str, u32)],
    needed: &[(&str, u128)],
) -> Vec<Vec<(String, i64)>> {
    let supply = Supply::read(ruleset);
    let mut recipes = recipes(ruleset, &supply);
    let order = order(supply.goods.len(), &mut recipes);
    let makers = kinds.iter();
    let makers = makers.map(|&(kind, hands)| maker(ruleset, &recipes, kind, hands));
    let mut makers: Vec<_> = makers.collect();
    let quantity = |good| {
        let mut needed = needed.iter();
        let found = needed.find(|(name, _)| *name == good_name(ruleset, good));
        found.map_or(0, |&(_, quantity)| quantity)
    };
    let needed: Vec<_> = (0..supply.goods.len()).map(quantity).collect();
    share_out(&recipes, &order, &needed, 4620, &mut makers).unwrap();
    for maker in &makers {
        // The work takes no more time than there is, but for what rounding adds.
        let work = maker.work.iter().map(|work| {
            let minutes: u128 = recipes[work.recipe].labour.iter().map(|(_, own)| own).sum();
            maker.scale.of(work.share).unwrap().saturating_sub(1) * minutes
        });
        let hands: u32 = maker.hands.values().sum();
        assert!(work.sum::<u128>() <= u128::from(hands) * 4620 * BATCH);
    }
    let goods = makers.iter().map(|maker| start(ruleset, &recipes, maker).0);
    goods.collect()
}

/// The ruleset of High Medieval France with malt: the mill makes a kilogram of it from one of
/// barley, and the brewery uses it in place of barley.
fn with_malt() -> Ruleset {
    let mut ruleset = Town::named(FRANCE).ruleset;
    let mechanisms = &mut ruleset.mechanisms;
    let goods = &mut mechanisms.goods.goods;
    let mut malt = goods.get("barley").unwrap().clone();
    malt.id = id("malt");
    let all = goods.iter().cloned().chain([malt]).collect();
    *goods = Declarations::new(all).unwrap();
    let mut prices = mechanisms.markets.prices.iter();
    let barley = prices.find(|price| price.good == id("barley"));
    let mut price = barley.unwrap().clone();
    price.good = id("malt");
    mechanisms.markets.prices.push(price);
    let recipes = &mut mechanisms.production.recipes;
    change(recipes, |recipe| {
        if recipe.id == id("brew-ale") {
            recipe.inputs[0].good = id("malt");
        }
    });
    let mut malting = recipes.get("mill-rye").unwrap().clone();
    malting.id = id("malt-barley");
    malting.inputs[0].good = id("barley");
    malting.outputs[0].good = id("malt");
    malting.outputs[0].quantity = Number::new(Quantity(1000));
    let all = recipes.iter().cloned().chain([malting]).collect();
    *recipes = Declarations::new(all).unwrap();
    ruleset
}

#[test]
fn a_mill_has_grain_for_the_flour_that_the_baker_has_time_to_use() {
    let ruleset = Town::named(FRANCE).ruleset;
    // 13 t of wheat bread would take 11.8 t of wheat, and the miller has time for 2.3 t.
    let kinds = [("bakery", 1), ("mill", 1)];
    let goods = shared_out(&ruleset, &kinds, &[("wheat-bread", 13_000_000)]);
    // The baker has time for 48.63 batches, whose 486.3 kg of flour take 572.1 kg of wheat.
    let bakery = named(&[("wheat-flour", 490_000), ("firewood", 49 * 3800)]);
    assert_eq!(goods, [bakery, named(&[("wheat", 573_000)])]);
}

#[test]
fn a_supplier_makes_all_that_one_customer_needs_when_another_is_short_of_hands() {
    // The mill has no time for all the flour that the town needs, but has for what the baker uses.
    // 3000 L of ale are 150 batches of 125 minutes, for which five brewers have the time.
    let kinds = [("bakery", 1), ("mill", 1), ("brewery", 5)];
    let needed = [("wheat-bread", 13_000_000), ("ale", 3_000_000)];
    let goods = shared_out(&with_malt(), &kinds, &needed);
    assert_eq!(goods[1], named(&[("wheat", 573_000), ("barley", 825_000)]));
    // Malt is the last of the ruleset's goods.
    let brewery = named(&[("firewood", 465_000), ("malt", 825_000)]);
    assert_eq!(goods[2], brewery);
}

#[test]
fn a_bakery_mills_the_flour_for_its_own_bread_whatever_the_others_make() {
    let ruleset = Town::named(ROME).ruleset;
    // Each has 100 batches of bread to make. They take 1000 kg of flour, which is 128.2 batches of
    // milling, and 4808 minutes in all. One baker has time for 96.1 and 123.2 batches.
    let kinds = [("bakery", 1), ("bakery", 2)];
    let goods = shared_out(&ruleset, &kinds, &[("bread", 3_000_000)]);
    let one = named(&[("wheat", 1_240_000), ("firewood", 97 * 2100)]);
    let two = named(&[("wheat", 1_290_000), ("firewood", 100 * 2100)]);
    assert_eq!(goods, [one, two]);
}

#[test]
fn a_brewery_starts_with_the_ale_that_it_makes_ale_with() {
    let mut ruleset = Town::named(FRANCE).ruleset;
    change(&mut ruleset.mechanisms.production.recipes, |recipe| {
        if recipe.id == id("brew-ale") {
            let mut ale = recipe.inputs[0].clone();
            ale.good = id("ale");
            ale.quantity = Number::new(Quantity(500));
            recipe.inputs.push(ale);
        }
    });
    let goods = shared_out(&ruleset, &[("brewery", 1)], &[("ale", 200_000)]);
    let expected = named(&[("barley", 55_000), ("firewood", 31_000), ("ale", 5000)]);
    assert_eq!(goods, [expected]);
}

#[test]
fn establishments_that_supply_each_other_come_to_an_end() {
    // The mill uses rye bread for its malt, and the bakery flour from the mill for its bread.
    let mut ruleset = with_malt();
    change(&mut ruleset.mechanisms.production.recipes, |recipe| {
        if recipe.id == id("malt-barley") {
            let mut bread = recipe.inputs[0].clone();
            bread.good = id("rye-bread");
            bread.quantity = Number::new(Quantity(300));
            recipe.inputs.push(bread);
        }
    });
    assert!(not_followed(&ruleset).is_empty());
    // Both are short of hands.
    let needed = [("wheat-bread", 650_000), ("malt", 3_000_000)];
    let goods = shared_out(&ruleset, &[("bakery", 1), ("mill", 1)], &needed);
    let names = goods.iter().map(|goods| {
        let names = goods.iter().map(|(good, _)| good.as_str());
        names.collect::<Vec<_>>()
    });
    let names: Vec<_> = names.collect();
    assert_eq!(names[0], ["wheat-flour", "rye-flour", "firewood"]);
    assert_eq!(names[1], ["wheat", "rye", "barley", "rye-bread"]);
}

#[test]
fn short_hands_make_less_of_everything_and_then_round_up() {
    let goods = |wheat, rye, firewood| {
        named(&[
            ("wheat-flour", wheat),
            ("rye-flour", rye),
            ("firewood", firewood),
        ])
    };
    // 60 batches of 95 minutes are 5700, which two bakers have. Two of the three weeks are held as
    // money: 400 kg of wheat flour at 125, 200 kg of rye flour at 95 and 228 kg of firewood at 8.
    let (stored, money) = bakery(2, Wage::Day(800));
    assert_eq!(stored, goods(400_000, 200_000, 228_000));
    let inputs = 2 * (50_000 + 19_000 + 1824);
    assert_eq!(money, inputs + 2 * 800 * 21);
    // By the batch, each is paid for half of the 60.
    assert_eq!(bakery(2, Wage::Batch(5)).1, inputs + 2 * 5 * 30 * 3);

    // One baker has time for 32.4 batches of wheat bread and 16.2 of rye bread. Rounded up, they
    // take 4750 minutes, which is 130 more than there are.
    let (stored, money) = bakery(1, Wage::Batch(5));
    assert_eq!(stored, goods(330_000, 170_000, 190_000));
    let inputs = 2 * (41_250 + 16_150 + 1520);
    assert_eq!(money, inputs + 5 * 50 * 3);
}

#[test]
fn a_wage_is_the_first_rate_for_the_settlement_that_is_for_no_season() {
    let wage_of = |town: &Town, term: &str, settlement_kind: &str| {
        let mechanisms = &town.ruleset.mechanisms;
        let mut terms = mechanisms.work.terms_of_hire.iter();
        let term = terms.position(|one| one.id.as_str() == term).unwrap();
        let term = Position::new(mechanisms.society.bonds.len() + term);
        wage(&town.ruleset, &id(settlement_kind), term.unwrap())
    };
    let wage_in_commune = |town: &Town, term| wage_of(town, term, "commune");
    let mut town = Town::named(FRANCE);
    assert_eq!(wage_in_commune(&town, "baker-by-day"), Some(Wage::Day(800)));
    // The rates of a mason for the summer and the winter come first.
    assert_eq!(
        wage_in_commune(&town, "mason-by-day"),
        Some(Wage::Day(1200))
    );
    assert_eq!(
        wage_in_commune(&town, "watchman-by-year"),
        Some(Wage::Day(330))
    );
    // One who lives in is not paid what the term gives, and an apprentice's gives nothing.
    assert_eq!(wage_in_commune(&town, "resident-service"), None);
    assert_eq!(wage_in_commune(&town, "baker-apprenticeship"), None);
    change(
        &mut town.ruleset.mechanisms.work.terms_of_hire,
        |term| match term.id.as_str() {
            "mason-by-day" => term.period = Period::Piece {},
            "baker-by-day" => {
                let good = id("rye");
                term.pay.as_mut().unwrap().terms.denomination = Denomination::Good { good };
            }
            _ => {}
        },
    );
    assert_eq!(
        wage_in_commune(&town, "mason-by-day"),
        Some(Wage::Batch(1200))
    );
    assert_eq!(wage_in_commune(&town, "baker-by-day"), None);

    let town = Town::named(ROME);
    let clerk = wage_of(&town, "clerk-by-day", "other-settlement");
    assert_eq!(clerk, Some(Wage::Day(1800)));
    let there = wage_of(&town, "clerk-by-day", "rome");
    assert_eq!(there, Some(Wage::Day(2400)));
}

#[test]
fn a_need_falls_on_the_first_good_that_the_town_makes() {
    let town = Town::named(FRANCE);
    let filled = town.fill(1).unwrap();
    let owners = owners_in(&town, &filled);
    let supply = Supply::read(&town.ruleset);
    // What is needed in a week of wheat bread, of rye bread, and of everything.
    let needed = |made: &[&str]| {
        let is_made = |good: u8| made.contains(&good_name(&town.ruleset, good.into()));
        let needed = needed(&town.ruleset, &owners, &supply, is_made).unwrap();
        let [wheat, rye] = ["wheat-bread", "rye-bread"].map(|name| {
            let mut goods = town.ruleset.mechanisms.goods.goods.iter();
            needed[goods.position(|good| good.id.as_str() == name).unwrap()]
        });
        (wheat, rye, needed.iter().sum::<u128>())
    };
    // Nothing is asked of a town that makes none of the goods.
    assert_eq!(needed(&[]).2, 0);
    // Smallholders work their rye at home, and no other need is filled by it.
    assert_eq!(needed(&["rye"]).2, 0);
    let (wheat, rye, all) = needed(&["wheat-bread", "rye-bread"]);
    assert!(wheat > 0 && rye > 0 && all == wheat + rye);
    // Where only one kind of bread is made, everybody's need falls on it.
    let (only_wheat, none, _) = needed(&["wheat-bread"]);
    assert!(only_wheat > wheat && none == 0);
    let (none, only_rye, _) = needed(&["rye-bread"]);
    assert!(only_rye > rye && none == 0);
}

#[test]
fn recipes_and_hours_are_those_in_force_until_a_switch_is_set() {
    let mut town = Town::named(FRANCE);
    let count = |ruleset: &Ruleset| recipes(ruleset, &Supply::read(ruleset)).len();
    // Two of the mill, two of the bakery, the brewery's and two of the butchery. Those for a
    // customer or a season are left out.
    assert_eq!(count(&town.ruleset), 7);
    for (value, expected) in [("normal", 7), ("declared", 6)] {
        change(&mut town.ruleset.mechanisms.production.recipes, |recipe| {
            if recipe.id.as_str() == "brew-ale" {
                recipe.when = Some(SwitchCondition {
                    switch: id("grain-dearth"),
                    values: vec![id(value)],
                });
            }
        });
        assert_eq!(count(&town.ruleset), expected);
    }

    // Twelve hours of daylight, less an hour.
    assert_eq!(minutes_in_week(&town.ruleset), 7 * 660);
    let time = &mut town.ruleset.mechanisms.time.working_time;
    time.allowance = Some(Switched::BySwitch(BySwitch {
        switch: id("grain-dearth"),
        values: BTreeMap::from([(id("normal"), Number::new(120))]),
        default: Some(Number::new(30)),
    }));
    assert_eq!(minutes_in_week(&town.ruleset), 7 * 600);
    town.ruleset.mechanisms.time.working_time.allowance = None;
    assert_eq!(minutes_in_week(&town.ruleset), 7 * 720);
}

#[test]
fn a_shop_starts_with_the_inputs_of_what_households_buy_by_the_year() {
    let town = Town::named(ROME);
    let filled = town.fill(1).unwrap();
    let owners = owners_in(&town, &filled);
    // The pairs of shoes that a household of each class buys in a year.
    let mut pairs = 0;
    for household in owners.population.households().table().iter() {
        let row = owners.population.households().table().get(household);
        if let Standing::Ordinary { class, .. } = row.unwrap().standing {
            let mut classes = town.ruleset.mechanisms.society.classes.iter();
            pairs += match classes.nth(class.into()).unwrap().id.as_str() {
                "notables" | "rich-traders" => 8,
                "shopkeepers" | "smallholders" => 3,
                "labourers" => 2,
                _ => 0,
            };
        }
    }
    let week = (pairs * 7_u32).div_ceil(365);
    assert!(week > 0);
    let capital = capital(&town, &filled.layers, &owners);
    let shoemakers = goods_of(&capital, "shoemaker-shop");
    // A pair takes 800 g of leather and 270 minutes, for which each shoemaker has the time.
    let each = week.div_ceil(u32::try_from(shoemakers.len()).unwrap());
    assert!(each * 270 <= 4620);
    for goods in shoemakers {
        assert_eq!(
            goods,
            &BTreeMap::from([("leather".to_owned(), i64::from(each) * 800)])
        );
    }
}
