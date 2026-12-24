//! The ruleset of a synthetic city: it loads, has as many goods as a ruleset may, and leaves no
//! good without a source or a use and no class without a home.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use tenure_core::random::{Seed, fnv1a_64};
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::goods::MAX_GOODS;
use tenure_gen::synthetic::{Files, SETTLEMENT_KIND, ruleset};

const SEEDS: u64 = 20;

/// A section of the ruleset, as JSON.
fn section(files: &Files, name: &str) -> Value {
    serde_json::from_slice(&files[&format!("{name}.json")]).unwrap()
}

fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

/// The goods of a list of amounts.
fn goods_of(amounts: &Value) -> impl Iterator<Item = &str> {
    items(amounts).iter().map(|amount| text(&amount["good"]))
}

#[test]
fn it_loads_for_any_seed_with_as_many_goods_as_a_ruleset_may_have() {
    for seed in 0..SEEDS {
        let loaded = Ruleset::from_files(ruleset(Seed(seed)));
        let mechanisms = loaded.unwrap_or_else(|error| panic!("{error}")).mechanisms;
        assert_eq!(mechanisms.goods.goods.len(), MAX_GOODS);
        assert_eq!(mechanisms.work.establishments.len(), 21);
        assert_eq!(mechanisms.society.classes.len(), 6);
        let kinds = &mechanisms.settlements.settlement_kinds;
        assert!(kinds.get(SETTLEMENT_KIND).is_some());
    }
}

#[test]
fn the_seed_decides_every_byte_and_changes_only_production_and_markets() {
    let files = ruleset(Seed(1));
    assert_eq!(files, ruleset(Seed(1)));
    let other = ruleset(Seed(2));
    assert!(files.keys().eq(other.keys()));
    let changed: Vec<&str> = files
        .iter()
        .filter(|(name, bytes)| other[*name] != **bytes)
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(changed, ["markets.json", "production.json"]);
}

/// The hash of the files for one seed, which is the same on every platform. Change it only with a
/// change that is meant to alter every ruleset made, since measurements from before and after one
/// can't be compared.
#[test]
fn the_files_for_a_seed_are_the_ones_expected() {
    let mut bytes = Vec::new();
    for (name, contents) in ruleset(Seed(1)) {
        bytes.extend(name.into_bytes());
        bytes.push(0);
        bytes.extend(contents);
        bytes.push(0);
    }
    assert_eq!(format!("{:016x}", fnv1a_64(&bytes)), "cddc16928967d973");
}

#[test]
fn every_good_has_a_source_and_a_use() {
    let files = ruleset(Seed(1));
    let (goods, production) = (section(&files, "goods"), section(&files, "production"));
    let markets = section(&files, "markets");
    let mut had = BTreeSet::new();
    let mut used = BTreeSet::new();
    for recipe in items(&production["recipes"]) {
        used.extend(goods_of(&recipe["inputs"]));
        had.extend(goods_of(&recipe["outputs"]));
    }
    for crop in items(&production["crops"]) {
        had.extend(goods_of(&crop["outputs"]));
    }
    for market in items(&markets["outside_markets"]) {
        let sold = items(&market["goods"]).iter();
        let sold = sold.filter(|traded| traded.get("sells").is_some());
        had.extend(sold.map(|traded| text(&traded["good"])));
    }
    for need in items(&goods["needs"]) {
        used.extend(goods_of(&need["members"]));
    }
    for good in items(&goods["goods"]) {
        let id = text(&good["id"]);
        // Water is drawn from the wells of the city.
        assert!(had.contains(id) || good.get("flow").is_some(), "{id}");
        assert!(used.contains(id), "{id}");
    }
}

#[test]
fn no_recipe_is_worked_at_a_loss() {
    for seed in 0..SEEDS {
        let files = ruleset(Seed(seed));
        let (goods, markets) = (section(&files, "goods"), section(&files, "markets"));
        let by_piece: BTreeSet<&str> = items(&goods["goods"])
            .iter()
            .filter(|good| good["unit"].is_object())
            .map(|good| text(&good["id"]))
            .collect();
        let prices: BTreeMap<&str, u64> = items(&markets["prices"])
            .iter()
            .map(|price| (text(&price["good"]), price["reference"].as_u64().unwrap()))
            .collect();
        // In thousandths of the base unit: goods by weight are priced by the kilogram.
        let worth = |amounts: &Value| -> u64 {
            let worths = items(amounts).iter().map(|amount| {
                let good = text(&amount["good"]);
                let scale = if by_piece.contains(good) { 1000 } else { 1 };
                prices[good] * amount["quantity"].as_u64().unwrap() * scale
            });
            worths.sum()
        };
        for recipe in items(&section(&files, "production")["recipes"]) {
            let wages = 240 * 1000;
            let (cost, sold) = (worth(&recipe["inputs"]) + wages, worth(&recipe["outputs"]));
            assert!(sold > cost, "seed {seed}, {}: {sold}, {cost}", recipe["id"]);
        }
    }
}

#[test]
fn the_priors_give_each_class_exactly_its_share() {
    let files = ruleset(Seed(1));
    let generation = section(&files, "generation");
    let priors = items(&generation["priors"]);
    assert_eq!(priors.len(), 1);
    assert_eq!(priors[0]["settlement_kind"], SETTLEMENT_KIND);
    let shares: Vec<(&str, u64)> = items(&priors[0]["people"]["classes"])
        .iter()
        .map(|class| {
            let range = &class["range"];
            assert_eq!(range["least"], range["most"], "{class}");
            (text(&class["id"]), range["least"].as_u64().unwrap())
        })
        .collect();
    let expected = [
        ("notable", 20),
        ("merchant", 80),
        ("craftsman", 300),
        ("journeyman", 200),
        ("labourer", 250),
        ("poor", 150),
    ];
    assert_eq!(shares, expected);
    assert_eq!(shares.iter().map(|(_, share)| share).sum::<u64>(), 1000);
}

#[test]
fn a_market_open_every_day_sells_every_good_but_water() {
    let loaded = Ruleset::from_files(ruleset(Seed(1))).unwrap_or_else(|error| panic!("{error}"));
    let markets = &loaded.mechanisms.markets;
    let form = markets.forms.get("market").unwrap();
    assert!(form.days.is_none());
    for good in &loaded.mechanisms.goods.goods {
        assert_eq!(markets.sells(form, &good.id), good.id.as_str() != "water");
    }
}

#[test]
fn the_last_class_takes_every_household_left() {
    let files = ruleset(Seed(1));
    let society = section(&files, "society");
    let last = items(&society["classes"]).last().unwrap();
    assert_eq!(last["id"], "poor");
    let bounds: Vec<&Value> = items(&last["tests"])
        .iter()
        .filter_map(|test| test.get("wealth"))
        .collect();
    assert_eq!(bounds, [&json!({"at_least": 0}), &json!({"below": 0})]);
}

#[test]
fn no_class_seeks_a_loft() {
    let files = ruleset(Seed(1));
    let society = section(&files, "society");
    let shares: Vec<&str> = items(&society["dwelling_shares"])
        .iter()
        .map(|share| text(&share["id"]))
        .collect();
    assert_eq!(shares, ["house", "loft"]);
    for class in items(&society["classes"]) {
        let homes = items(&class["dwellings"]);
        assert!(!homes.is_empty(), "{class}");
        assert!(homes.iter().all(|home| home["share"] == "house"), "{class}");
    }
}
