//! Tests of what the establishments go by on a day.

use serde_json::{Value, json};
use tenure_core::ruleset::mechanisms::Declarations;

use super::*;
use crate::fixtures::{change, town_run};
use crate::production::reference_prices;

/// The bakery among the kinds of establishment of the fixtures' ruleset.
const BAKERY: usize = 0;

/// Its goods that the tests use.
const STRAW: Good = Good(12);
const FLOUR: Good = Good(19);
const BREAD: Good = Good(20);

/// Its terms of hire, after its one bond.
const PORTERAGE: usize = 6;
const SERVANT_BY_YEAR: usize = 7;
const WEAVING: usize = 9;

/// The dates of a day in January and one in June.
const WINTER: i64 = 0;
const SUMMER: i64 = 180;

fn ruleset() -> Ruleset {
    town_run().ruleset().clone()
}

/// Puts these recipes in the place of the ruleset's.
pub(in crate::production) fn put_recipes(ruleset: &mut Ruleset, recipes: Value) {
    let recipes = serde_json::from_value(recipes).unwrap();
    ruleset.mechanisms.production.recipes = Declarations::new(recipes).unwrap();
}

/// Has those who are hired for a term come only on a summons.
pub(in crate::production) fn retain(ruleset: &mut Ruleset) {
    change(&mut ruleset.mechanisms.work.terms_of_hire, |term| {
        if let Period::Term { length } = &term.period {
            let length = length.clone();
            term.period = Period::Retained { length };
        }
    });
}

/// The plan of a day at the reference prices.
fn plan(ruleset: &Ruleset, date: i64) -> Plan<'_> {
    Plan::read(ruleset, None, None, date, &reference_prices(ruleset))
}

/// A recipe of a bakery for one good from another, which takes so many minutes of a baker.
pub(in crate::production) fn bakes(
    id: &str,
    from: (&str, i64),
    to: (&str, i64),
    minutes: u32,
) -> Value {
    json!({
        "id": id,
        "venue": { "kind": "establishment", "establishment_kind": "bakery" },
        "inputs": [{ "good": from.0, "quantity": from.1 }],
        "labour": [{ "occupation": "baker", "minutes": minutes }],
        "outputs": [{ "good": to.0, "quantity": to.1 }],
    })
}

/// Baking, and the milling for it after it in the ruleset.
pub(in crate::production) fn bake_and_mill() -> Value {
    json!([
        bakes("bake", ("wheat-flour", 800), ("wheat-bread", 1000), 25),
        bakes("mill", ("wheat", 1000), ("wheat-flour", 800), 18),
    ])
}

#[test]
fn a_good_is_worth_its_reference_price_and_the_money_good_its_par() {
    let prices = reference_prices(&ruleset());
    // A kilogram of wheat, and one of silver at 22 a gram. Water from a well has no price.
    let [wheat, silver, water] = [0, 6, 16].map(Good);
    let worth = [wheat, silver, water].map(|good| worth(&prices, good, 1000).0);
    assert_eq!(worth, [25, 22_000, 0]);
}

#[test]
fn a_recipe_is_read_with_its_goods_but_the_flow_goods() {
    let mut ruleset = ruleset();
    let mut recipe = bakes("bake", ("wheat-flour", 800), ("wheat-bread", 1000), 25);
    recipe["season"] = json!("winter");
    let water = json!({ "good": "well-water", "quantity": 500 });
    recipe["inputs"].as_array_mut().unwrap().push(water);
    let straw = json!({ "good": "straw", "quantity": 4000 });
    recipe["outputs"].as_array_mut().unwrap().push(straw);
    // One for customers, and one for a good that is not kept in a store.
    let mut custom = bakes("custom", ("wheat", 1), ("wheat-bread", 1), 1);
    custom["custom"] = json!(true);
    let bath = bakes("bath", ("wheat", 1), ("bath", 1), 1);
    put_recipes(&mut ruleset, json!([bath, custom, recipe]));
    let winter = plan(&ruleset, WINTER);
    let bakery = &winter.kinds[BAKERY];
    assert_eq!(bakery.id.as_str(), "bakery");
    assert_eq!((&bakery.posts[..], bakery.occupations.len()), (&[0][..], 1));
    let [recipe] = &bakery.recipes[..] else {
        panic!("{} recipes", bakery.recipes.len());
    };
    assert_eq!((recipe.number, recipe.product), (2, (BREAD, 1000)));
    assert_eq!(recipe.inputs, [(FLOUR, 800)]);
    assert_eq!(recipe.outputs, [(BREAD, 1000), (STRAW, 4000)]);
    assert_eq!(recipe.labour, [(0, 25)]);
    // Bread for 50 and straw for 1, less 32 for flour at 40 a kilogram.
    assert_eq!(recipe.gain, 19);
    assert_eq!(
        recipe.most(|good| if good == 19 { 2399 } else { 0 }),
        Some(2)
    );
    assert!(plan(&ruleset, SUMMER).kinds[BAKERY].recipes.is_empty());
}

#[test]
fn recipes_are_worked_after_those_that_make_their_inputs() {
    let numbers = |recipes: Value| {
        let mut ruleset = ruleset();
        put_recipes(&mut ruleset, recipes);
        let plan = plan(&ruleset, WINTER);
        let recipes = plan.kinds[BAKERY].recipes.iter();
        recipes.map(|recipe| recipe.number).collect::<Vec<_>>()
    };
    assert_eq!(numbers(bake_and_mill()), [1, 0]);
    // In a circle the first of the ruleset goes first, and what only uses its goods goes after it.
    let back = bakes("grind", ("wheat-bread", 1), ("wheat-flour", 1), 1);
    let bake = bakes("bake", ("wheat-flour", 1), ("wheat-bread", 1), 1);
    let slice = bakes("slice", ("wheat-bread", 1), ("bacon", 1), 1);
    assert_eq!(numbers(json!([slice, back, bake])), [1, 2, 0]);
    assert_eq!(numbers(json!([back, bake, slice])), [0, 1, 2]);
    // So does another circle that uses them.
    let drip = bakes("drip", ("bacon", 1), ("ale", 1), 1);
    let mut soak = bakes("soak", ("ale", 1), ("bacon", 1), 1);
    let bread = json!({ "good": "wheat-bread", "quantity": 1 });
    soak["inputs"].as_array_mut().unwrap().push(bread);
    assert_eq!(numbers(json!([drip, soak, back, bake])), [2, 3, 0, 1]);
}

#[test]
fn a_hand_costs_the_rate_of_the_day() {
    let mut ruleset = ruleset();
    let terms = &mut ruleset.mechanisms.work.terms_of_hire;
    change(terms, |term| {
        if term.id.as_str() == "porterage" {
            term.pay.as_mut().unwrap().rates[0].season = Some(Id::new("winter").unwrap());
        }
    });
    let winter = plan(&ruleset, WINTER);
    assert_eq!((winter.hires[0], winter.pays[0]), (None, None));
    let asset = Asset::Money;
    let pay = |amount| Some(Pay { asset, amount });
    assert_eq!(winter.pays[PORTERAGE], pay(3000));
    assert_eq!(winter.pays[WEAVING], pay(12_000));
    // The servant lives with the employer.
    assert_eq!(winter.pays[SERVANT_BY_YEAR], None);
    let winter = winter.hires;
    assert_eq!(winter[PORTERAGE], Some(Hire::Day(3000)));
    assert_eq!(winter[SERVANT_BY_YEAR], Some(Hire::Term));
    assert_eq!(winter[WEAVING], Some(Hire::Piece(12_000)));
    let summer = plan(&ruleset, SUMMER).hires;
    assert_eq!(summer[PORTERAGE], Some(Hire::Day(2400)));

    // Pay of 2.4 kg of wheat is worth its price, and what a reckoning unit is worth is not worked
    // out.
    for (denomination, pay) in [
        (json!({ "kind": "good", "good": "wheat" }), 60),
        (json!({ "kind": "reckoning-unit", "unit": "koku" }), 0),
    ] {
        let denomination: Denomination = serde_json::from_value(denomination).unwrap();
        let terms = &mut ruleset.mechanisms.work.terms_of_hire;
        change(terms, |term| {
            if let Some(pay) = &mut term.pay {
                pay.terms.denomination = denomination.clone();
            }
        });
        let summer = plan(&ruleset, SUMMER).hires;
        assert_eq!(summer[PORTERAGE], Some(Hire::Day(pay)));
    }
    retain(&mut ruleset);
    let hires = plan(&ruleset, SUMMER).hires;
    assert_eq!(hires[SERVANT_BY_YEAR], Some(Hire::Retained));
}
