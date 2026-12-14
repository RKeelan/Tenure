use serde_json::{Value, json};

use super::super::tests::{check, error, error_of, full, section};
use super::*;

fn id(id: &str) -> Id {
    Id::try_from(id).unwrap()
}

/// The error from checking `full()` with its first kind of gateway changed by `change`.
fn gateway_error(change: &dyn Fn(&mut Value)) -> FieldError {
    let mut json = full();
    change(&mut json["gateways"][0]);
    error_of(&json)
}

/// The error from checking `full()` with its first outside market changed by `change`.
fn market_error(change: &dyn Fn(&mut Value)) -> FieldError {
    let mut json = full();
    change(&mut json["outside_markets"][0]);
    error_of(&json)
}

#[test]
fn kinds_of_gateway_and_outside_markets_are_read_and_found_by_identifier() {
    let json = full();
    check(&json).unwrap();
    let markets = section(&json);
    let port = markets
        .gateway_kind(&id("river-port"), "gateway_kind")
        .unwrap();
    assert_eq!(
        port.capacity[0].season.as_ref().unwrap().as_str(),
        "market-day"
    );
    assert_eq!(port.closures[0].direction, Some(Passage::Outward));
    assert_eq!(port.delays[0].days.get(), 40);
    assert_eq!(port.caps[0].money.get(), Money(1_000_000));
    let road = markets
        .gateway_kind(&id("road-gate"), "gateway_kind")
        .unwrap();
    assert!(road.inward.is_none() && road.capacity.is_empty());
    assert_eq!(
        markets
            .gateway_kind(&id("postern"), "gateway_kind")
            .unwrap_err(),
        error("gateway_kind", "there is no kind of gateway `postern`")
    );
    let rouen = markets
        .outside_market(&id("rouen"), "outside_market")
        .unwrap();
    assert!(matches!(
        &rouen.goods[1].sells.as_ref().unwrap().price,
        OutsidePrice::Dated { entries } if entries.len() == 2
    ));
    assert_eq!(
        markets
            .outside_market(&id("bruges"), "outside_market")
            .unwrap_err(),
        error("outside_market", "there is no outside market `bruges`")
    );
    assert!(markets.carriage_mode(&id("barge"), "mode").is_ok());
    assert_eq!(
        markets.carriage_mode(&id("galley"), "mode").unwrap_err(),
        error("mode", "there is no mode of carriage `galley`")
    );
}

#[test]
fn a_kind_of_gateway_is_reached_by_declared_modes() {
    assert_eq!(
        gateway_error(&|gateway| gateway["modes"] = json!([])),
        error(
            "gateways[river-port].modes",
            "no mode of carriage reaches the gateway"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["modes"] = json!(["cart", "cart"])),
        error("gateways[river-port].modes[1]", "`cart` is given twice")
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["modes"] = json!(["cart", "galley"])),
        error(
            "gateways[river-port].modes[1]",
            "there is no mode of carriage `galley`"
        )
    );
}

#[test]
fn a_capacity_is_tonnes_a_day_by_season() {
    assert_eq!(
        gateway_error(&|gateway| gateway["capacity"][0]["season"] = json!("lent")),
        error(
            "gateways[river-port].capacity[0].season",
            "there is no mark `lent`"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| {
            gateway["capacity"]
                .as_array_mut()
                .unwrap()
                .push(json!({"tonnes": 5}));
        }),
        error(
            "gateways[river-port].capacity[1]",
            "an entry without a season holds on every day, so it can only be the last"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["capacity"][1]["tonnes"] = json!(0)),
        error(
            "gateways[river-port].capacity[1].tonnes",
            "a capacity in tonnes is at least 1"
        )
    );
}

#[test]
fn the_goods_open_to_pass_are_declared_stocked_goods() {
    assert_eq!(
        gateway_error(&|gateway| gateway["inward"] = json!(["wheat", "wheat"])),
        error("gateways[river-port].inward[1]", "`wheat` is given twice")
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["outward"] = json!(["cheese"])),
        error(
            "gateways[river-port].outward[0]",
            "there is no good `cheese`"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["inward"] = json!(["well-water"])),
        error(
            "gateways[river-port].inward[0]",
            "`well-water` is a flow good, which is never carried through a gateway"
        )
    );
    // An empty list lets nothing pass that way, and is written back.
    let mut json = full();
    json["gateways"][1]["outward"] = json!([]);
    check(&json).unwrap();
    assert_eq!(serde_json::to_value(section(&json)).unwrap(), json);
}

#[test]
fn closures_delays_and_caps_name_switches_goods_and_outside_markets() {
    assert_eq!(
        gateway_error(&|gateway| gateway["closures"][0]["when"]["switch"] = json!("war")),
        error(
            "gateways[river-port].closures[0].when.switch",
            "there is no switch `war`"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["closures"][0]["goods"] = json!(["ale"])),
        error(
            "gateways[river-port].closures[0].goods[0]",
            "there is no good `ale`"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["closures"][0]["outside_market"] = json!("bruges")),
        error(
            "gateways[river-port].closures[0].outside_market",
            "there is no outside market `bruges`"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["delays"][0]["when"]["switch"] = json!("war")),
        error(
            "gateways[river-port].delays[0].when.switch",
            "there is no switch `war`"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["delays"][0]["outside_market"] = json!("bruges")),
        error(
            "gateways[river-port].delays[0].outside_market",
            "there is no outside market `bruges`"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["delays"][0]["days"] = json!(0)),
        error(
            "gateways[river-port].delays[0].days",
            "a delay in days is at least 1"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["caps"][0]["outside_market"] = json!("bruges")),
        error(
            "gateways[river-port].caps[0].outside_market",
            "there is no outside market `bruges`"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| {
            gateway["caps"]
                .as_array_mut()
                .unwrap()
                .push(json!({"outside_market": "rouen", "money": 5}));
        }),
        error(
            "gateways[river-port].caps[1].outside_market",
            "`rouen` has an earlier cap"
        )
    );
    assert_eq!(
        gateway_error(&|gateway| gateway["caps"][0]["money"] = json!(0)),
        error(
            "gateways[river-port].caps[0].money",
            "a cap on the value of trade is at least 1 base unit"
        )
    );
}

#[test]
fn an_outside_market_lies_in_a_region_and_trades_declared_goods_once() {
    assert_eq!(
        market_error(&|market| market["region"] = json!("rhine")),
        error(
            "outside_markets[rouen].region",
            "there is no weather region `rhine`"
        )
    );
    assert_eq!(
        market_error(&|market| market["goods"] = json!([])),
        error(
            "outside_markets[rouen].goods",
            "the market sells and buys no good"
        )
    );
    assert_eq!(
        market_error(&|market| market["goods"][0]["good"] = json!("cheese")),
        error(
            "outside_markets[rouen].goods[0].good",
            "there is no good `cheese`"
        )
    );
    assert_eq!(
        market_error(&|market| market["goods"][0]["good"] = json!("well-water")),
        error(
            "outside_markets[rouen].goods[0].good",
            "`well-water` is a flow good, which is never carried through a gateway"
        )
    );
    assert_eq!(
        market_error(&|market| market["goods"][1]["good"] = json!("wheat")),
        error(
            "outside_markets[rouen].goods[1].good",
            "`wheat` is given twice"
        )
    );
    assert_eq!(
        market_error(&|market| market["goods"][1] = json!({"good": "salt"})),
        error(
            "outside_markets[rouen].goods[1]",
            "the market neither sells nor buys `salt`"
        )
    );
}

#[test]
fn a_price_is_fixed_dated_or_read_from_the_harvest() {
    let price_error = |at: usize, key: &str, price: Value| {
        market_error(&|market| market["goods"][at][key]["price"] = price.clone())
    };
    assert_eq!(
        price_error(2, "sells", json!({"kind": "fixed", "price": 0})),
        error(
            "outside_markets[rouen].goods[2].sells.price.price.money",
            "0 is not a price, which is at least 1 base unit"
        )
    );
    // 11,000 for 2 is 5,500, below the 5,800 at which it sells; 5,801 is above it.
    assert_eq!(
        price_error(2, "buys", json!({"kind": "fixed", "price": 5801})),
        error(
            "outside_markets[rouen].goods[2].buys.price.price",
            "the market buys the good dearer than it sells it"
        )
    );
    assert_eq!(
        price_error(1, "sells", json!({"kind": "dated", "entries": []})),
        error(
            "outside_markets[rouen].goods[1].sells.price.entries",
            "the table has no price"
        )
    );
    let dated = |first: Value, second: Value| json!({"kind": "dated", "entries": [{"from": first, "price": 20}, {"from": second, "price": 0}]});
    let day = |year: i32| json!({"year": year, "month": 1, "day": 1});
    assert_eq!(
        price_error(
            1,
            "sells",
            dated(day(1250), json!({"year": 1251, "month": 2, "day": 30}))
        )
        .field,
        "outside_markets[rouen].goods[1].sells.price.entries[1].from.day"
    );
    assert_eq!(
        price_error(1, "sells", dated(day(1250), day(1250))),
        error(
            "outside_markets[rouen].goods[1].sells.price.entries[1].from",
            "the date is not after the date before it"
        )
    );
    assert_eq!(
        price_error(1, "sells", dated(day(1250), day(1260))),
        error(
            "outside_markets[rouen].goods[1].sells.price.entries[1].price.money",
            "0 is not a price, which is at least 1 base unit"
        )
    );
    let harvest = |group: &str, factor: u32, response: u32| json!({"kind": "harvest", "group": group, "factor": factor, "response": response});
    assert_eq!(
        price_error(2, "sells", harvest("grain", 1000, 1000)),
        error(
            "outside_markets[rouen].goods[2].sells.price",
            "`silver` is the money good, which has no reference price for a harvest price to \
             multiply"
        )
    );
    assert_eq!(
        price_error(0, "sells", harvest("pulses", 1000, 1000)),
        error(
            "outside_markets[rouen].goods[0].sells.price.group",
            "there is no crop group `pulses`"
        )
    );
    assert_eq!(
        price_error(0, "sells", harvest("grain", 0, 1000)),
        error(
            "outside_markets[rouen].goods[0].sells.price.factor",
            "a factor is at least 1"
        )
    );
    assert_eq!(
        price_error(0, "sells", harvest("grain", 1000, 1_000_001)),
        error(
            "outside_markets[rouen].goods[0].sells.price.response",
            "1000001 is too large for a response in thousandths, which is at most 1000000"
        )
    );
    let mut json = full();
    json["outside_markets"][0]
        .as_object_mut()
        .unwrap()
        .remove("region");
    assert_eq!(
        error_of(&json),
        error(
            "outside_markets[rouen].goods[0].sells.price",
            "a harvest price reads the harvest factor of the market's region, and the market has \
             none"
        )
    );
    assert_eq!(
        market_error(&|market| market["goods"][0]["sells"]["quantity"] = json!(0)),
        error(
            "outside_markets[rouen].goods[0].sells.quantity",
            "a yearly quantity is at least 1, not 0"
        )
    );
}

#[test]
fn the_terms_leave_part_of_the_price_due_later() {
    assert_eq!(
        market_error(&|market| market["terms"]["share"] = json!(1000)),
        error(
            "outside_markets[rouen].terms.share",
            "1000 is too large for the share paid on the day, which is at most 999: with the \
             whole price paid on the day, there are no terms"
        )
    );
    assert_eq!(
        market_error(&|market| market["terms"]["due"]["days"] = json!(0)),
        error(
            "outside_markets[rouen].terms.due.days",
            "the rest falls due after the day of the trade, so a due date counted from it is at \
             least 1 day"
        )
    );
    assert_eq!(
        market_error(&|market| market["terms"]["due"] = json!({"kind": "mark", "mark": "lent"})),
        error(
            "outside_markets[rouen].terms.due.mark",
            "there is no mark `lent`"
        )
    );
    let mut json = full();
    json["outside_markets"][0]["terms"] =
        json!({"share": 0, "due": {"kind": "mark", "mark": "market-day"}});
    check(&json).unwrap();
}

#[test]
fn the_dates_of_a_table_are_all_in_the_declared_year_or_none_is() {
    let calendar: Calendar = serde_json::from_value(json!({
        "year": {
            "kind": "declared",
            "months": [{"id": "first", "days": 180}, {"id": "second", "days": 185}],
            "first_year": 1519,
            "first_day": {"reckoning": "julian", "year": 1519, "month": 2, "day": 2},
        },
        "marks": [],
    }))
    .unwrap();
    let table = |second: Value| -> Vec<DatedPrice> {
        serde_json::from_value(json!([
            {"from": {"reckoning": "declared", "year": 1520, "month": "first", "day": 1}, "price": 1},
            {"from": second, "price": 1},
        ]))
        .unwrap()
    };
    check_dated(
        &table(json!({"reckoning": "declared", "year": 1520, "month": "second", "day": 1})),
        &calendar,
    )
    .unwrap();
    assert_eq!(
        check_dated(
            &table(json!({"reckoning": "modern", "year": 1521, "month": 1, "day": 1})),
            &calendar
        )
        .unwrap_err(),
        error(
            "entries[1].from",
            "the dates of a table are all in the declared year or none is"
        )
    );
}
