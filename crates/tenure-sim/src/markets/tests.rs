//! Tests of where the markets are, and whose market is whose.

use std::sync::Arc;

use tenure_core::document::{Id, ParsedDocument};
use tenure_core::layers::establishments::Premises;
use tenure_core::layers::{LAYERS, Layers};
use tenure_core::ruleset::markets::Form;
use tenure_gen::reference_town::towns::CHECKED_IN;

use super::*;
use crate::accounts::Good;
use crate::actors::Actors;
use crate::fixtures::{change, town_run};
use crate::production::maker_kind;
use crate::snapshot::features_in_order;
use crate::step::Run;

/// The number of the first identifier of a market, less one.
const MARKET: u64 = 10 << 48;

/// The forms of the fixtures' ruleset. The market place sells grain, victuals and what the country
/// makes, the shop sells victuals and wares, and the tavern sells victuals. Within the jurisdiction
/// of a commune, wheat and rye are sold only at market places.
const MARKET_PLACE: u8 = 0;
const SHOP: u8 = 1;
const TAVERN: u8 = 2;

const WHEAT: Good = Good(0);
const OATS: Good = Good(2);
const ALE: Good = Good(5);
const SILVER: Good = Good(6);
const WELL_WATER: Good = Good(16);

/// The buildings of the small town, by the order of their identifiers. The middle of the guildhall
/// is at 1150, 750, that of the house beside it at 1100, 980, and that of the house in the west at
/// 450, 950.
const GUILDHALL: usize = 0;
const HOUSE: usize = 1;
const WEST_HOUSE: usize = 3;

/// The positions of the town's commune and of its guild among its actors, and those of their kinds
/// among the ruleset's. The jurisdiction of the commune has the whole town, and that of the guild
/// has the east of it, from 1000 on.
const COMMUNE: (usize, u8) = (3, 5);
const GUILD: (usize, u8) = (4, 14);

/// Changes the forms of market of the ruleset of `run`.
fn change_forms(run: &mut Run, alter: impl Fn(&mut Form)) {
    let mut ruleset = Ruleset::clone(&run.ruleset);
    change(&mut ruleset.mechanisms.markets.forms, alter);
    run.ruleset = Arc::new(ruleset);
}

/// The small town with a market of a form at each of some buildings.
fn town_with(markets: &[(usize, u8)]) -> Run {
    let mut run = town_run();
    let structures = features_in_order(&run.place.physical.structures);
    for &(at, form) in markets {
        let structure = structures[at];
        run.markets.add(MarketRow { structure, form });
    }
    run
}

fn building(run: &Run, at: usize) -> Premises {
    Premises::Structure(features_in_order(&run.place.physical.structures)[at])
}

/// The market at which somebody at `premises` buys a good and the one at which they sell it, each
/// as its place among the markets, from 1.
fn markets_of(run: &Run, premises: Premises, good: Good) -> [Option<u64>; 2] {
    let finder = MarketFinder::new(&run.ruleset, &run.place, &run.actors, &run.markets);
    let site = finder.site(premises).unwrap();
    let markets = [finder.buys_at(site, good), finder.sells_at(site, good)];
    markets.map(|market| market.map(|id| id.get() - MARKET))
}

#[test]
fn every_building_and_ground_of_a_form_is_a_market_when_the_run_starts() {
    let mut run = town_run();
    change_forms(&mut run, |form| {
        let places: &[&str] = match form.id.as_str() {
            "market-place" => &["guildhall"],
            "shop" => &["cottage", "house"],
            // A run holds no market of a form without places.
            _ => return form.places = None,
        };
        let places = places.iter().map(|place| Id::new(place).unwrap());
        form.places = Some(places.collect());
    });
    let structures = &run.place.physical.structures;
    let markets = Markets::of_city(&run.ruleset, structures);
    let table = markets.markets();
    let rows = table.index().iter().map(|(id, market)| {
        let row = table.table().get(market).unwrap();
        let structure = structures.id(row.structure).unwrap().as_str();
        (id.get() - MARKET, structure, row.form)
    });
    let expected = [
        (1, "guildhall-hall", MARKET_PLACE),
        (2, "market-1-g2-1", SHOP),
        (3, "west-1-g1-1", SHOP),
    ];
    assert_eq!(rows.collect::<Vec<_>>(), expected);
}

#[test]
fn a_good_is_bought_at_the_nearest_market_that_sells_its_group() {
    let run = town_with(&[
        (WEST_HOUSE, SHOP),
        (HOUSE, MARKET_PLACE),
        (GUILDHALL, TAVERN),
        (WEST_HOUSE, SHOP),
    ]);
    let bought = |premises, good| markets_of(&run, premises, good)[0];
    let guildhall = building(&run, GUILDHALL);
    assert_eq!(bought(guildhall, ALE), Some(3));
    assert_eq!(bought(guildhall, WHEAT), Some(2));
    // Both shops are as near, since they are in one house.
    assert_eq!(bought(guildhall, SILVER), Some(1));
    assert_eq!(bought(building(&run, WEST_HOUSE), ALE), Some(1));
    // The middle of the lot of the house is at 1170, 980, so the market place is nearer than the
    // tavern.
    let lots = features_in_order(&run.place.physical.cadastre.parcels);
    assert_eq!(bought(Premises::Parcel(lots[1]), ALE), Some(2));
    // Water flows, and is sold at no market.
    assert_eq!(bought(guildhall, WELL_WATER), None);
}

#[test]
fn a_good_that_no_market_sells_is_neither_bought_nor_sold() {
    let run = town_with(&[(HOUSE, TAVERN)]);
    let guildhall = building(&run, GUILDHALL);
    assert_eq!(markets_of(&run, guildhall, ALE), [Some(1); 2]);
    assert_eq!(markets_of(&run, guildhall, WHEAT), [None; 2]);
    assert_eq!(markets_of(&town_run(), guildhall, ALE), [None; 2]);
}

/// A town in which the shop in the west sells grain too, with an actor that has a jurisdiction. The
/// market place is in the east.
fn town_with_an_actor((feature, kind): (usize, u8)) -> Run {
    let mut run = town_with(&[(WEST_HOUSE, SHOP), (HOUSE, MARKET_PLACE)]);
    change_forms(&mut run, |form| {
        if form.id.as_str() == "shop" {
            form.groups.push(Id::new("grain").unwrap());
        }
    });
    let feature = features_in_order(&run.place.actors.actors)[feature];
    run.actors.add(feature, kind, []);
    run
}

#[test]
fn a_good_with_a_sale_only_rule_is_sold_at_a_market_of_its_form() {
    let run = town_with_an_actor(COMMUNE);
    let west = building(&run, WEST_HOUSE);
    assert_eq!(markets_of(&run, west, WHEAT), [Some(1), Some(2)]);
    // The rule names wheat and rye.
    assert_eq!(markets_of(&run, west, OATS), [Some(1); 2]);

    // With no goods named, it holds for all that the form sells.
    let mut run = run;
    change_forms(&mut run, |form| {
        if let Some(rule) = &mut form.sale_only {
            rule.goods.clear();
        }
    });
    assert_eq!(markets_of(&run, west, OATS), [Some(1), Some(2)]);
    assert_eq!(markets_of(&run, west, ALE), [Some(1), Some(2)]);
    assert_eq!(markets_of(&run, west, SILVER), [Some(1); 2]);

    // Where there is no market of the form, it cannot be sold.
    run.markets = town_with(&[(WEST_HOUSE, SHOP)]).markets;
    assert_eq!(markets_of(&run, west, OATS), [Some(1), None]);
}

#[test]
fn a_sale_only_rule_holds_in_the_jurisdiction_of_the_actors_of_its_kind() {
    // The guild makes no such rule until the ruleset says that its kind does.
    let mut run = town_with_an_actor(GUILD);
    let (west, guildhall) = (building(&run, WEST_HOUSE), building(&run, GUILDHALL));
    assert_eq!(markets_of(&run, west, WHEAT), [Some(1); 2]);
    change_forms(&mut run, |form| {
        if let Some(rule) = &mut form.sale_only {
            rule.actor_kind = Id::new("guild").unwrap();
        }
    });
    assert_eq!(markets_of(&run, west, WHEAT), [Some(1); 2]);
    // The shop comes to the guildhall, but the market place keeps the wheat of the east.
    let shop = town_with(&[(GUILDHALL, SHOP), (HOUSE, MARKET_PLACE)]);
    run.markets = shop.markets;
    assert_eq!(markets_of(&run, guildhall, WHEAT), [Some(1), Some(2)]);
}

#[test]
fn a_reference_town_has_a_market_for_every_good_that_its_establishments_make() {
    for town in CHECKED_IN {
        let mut document =
            ParsedDocument::from_files((town.town)().build().unwrap(), &LAYERS).unwrap();
        let layers = Layers::load(&mut document).unwrap();
        let ruleset = Ruleset::read_dir(&town.ruleset()).unwrap();
        let markets = Markets::of_city(&ruleset, &layers.physical.structures);
        let mechanisms = &ruleset.mechanisms;
        let goods = &mechanisms.goods.goods;
        let finder = MarketFinder::new(&ruleset, &layers, &Actors::default(), &markets);
        let mut sold = 0;
        for establishment in layers.establishments.iter() {
            let (_, row) = layers.establishments.get(establishment).unwrap();
            let site = finder.site(row.premises).unwrap();
            let recipes = mechanisms.production.recipes.iter();
            let recipes = recipes.filter(|recipe| {
                maker_kind(recipe).is_some_and(|kind| kind.as_str() == row.kind.as_str())
            });
            for output in recipes.flat_map(|recipe| &recipe.outputs) {
                let made = goods.iter().zip(0..=u8::MAX);
                let mut made = made.filter(|(good, _)| good.id == output.good);
                let (good, at) = made.next().unwrap();
                if !good.is_flow() {
                    let market = finder.sells_at(site, Good(at));
                    assert!(market.is_some(), "{}: {}", town.name, good.id);
                    sold += 1;
                }
            }
        }
        assert_ne!(sold, 0, "{}", town.name);
    }
}
