use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with_more};
use crate::ruleset::levies::{EventRate, LeviesSection};

/// Loads the fixture with a levy on an event `extra` added, laid by the commune in money, with
/// `base` merged into its base, which is a customary sum of 5 on goods passing a river, and
/// `fields` into the levy.
fn event(base: Value, fields: Value) -> Result<(), String> {
    let mut levy = json!({
        "id": "extra",
        "actor_kind": "commune",
        "base": {
            "kind": "event",
            "event": {"kind": "passage", "point": {"kind": "leg", "leg_kind": "river"}},
            "rate": {"kind": "sum", "amount": 5},
        },
        "terms": {"denomination": {"kind": "money"}},
    });
    for (key, value) in base.as_object().unwrap() {
        levy["base"][key] = value.clone();
    }
    for (key, value) in fields.as_object().unwrap() {
        levy[key] = value.clone();
    }
    with_more("levies.json", "/levies", levy)
}

/// A levy on an event `extra` with `base` merged into its base.
fn base(base: Value) -> Result<(), String> {
    event(base, json!({}))
}

/// A levy on an event `extra` at the event `occurrence`.
fn at(occurrence: Value) -> Result<(), String> {
    base(json!({"event": occurrence}))
}

/// A levy on an event `extra` at the event `occurrence`, at the rate `rate`, in goods if `goods`.
fn rated(occurrence: Value, rate: Value, goods: bool) -> Result<(), String> {
    let fields = if goods {
        json!({"terms": {"denomination": {"kind": "good", "good": "wheat"}}})
    } else {
        json!({})
    };
    event(json!({"event": occurrence, "rate": rate}), fields)
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "levies.json: levies[extra].base.{field}: {message}"
    ))
}

#[test]
fn a_levy_on_an_event_of_goods_reads_and_writes_every_field() {
    let json = json!({"levies": [{
        "id": "toll",
        "actor_kind": "commune",
        "base": {
            "kind": "event",
            "event": {"kind": "crossing", "gateway_kinds": ["river-port"], "direction": "outward"},
            "rate": {"kind": "load", "rates": [{"mode": "barge", "amount": 3}]},
            "payer": "carrier",
            "schedule": [{"goods": ["wine"], "direction": "inward", "statuses": ["burgess"], "factor": 0}],
            "stations": true,
            "binding": {"users": [{"kind": "establishment", "establishment_kind": "bakery"}], "compliance": 900},
            "grant": {"fund": "box"},
        },
        "terms": {"denomination": {"kind": "money"}},
    }]});
    let section: LeviesSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let toll = section.levies.get("toll").unwrap().event().unwrap();
    assert_eq!(toll.payer, Some(EventPayer::Carrier));
    assert_eq!(toll.schedule[0].direction, Some(Passage::Inward));
    for value in [
        json!({"kind": "passage", "point": {"kind": "work", "building_type": "bridge"}}),
        json!({"kind": "market-entry", "forms": ["shop"]}),
        json!({"kind": "market-sale"}),
        json!({"kind": "goods-sale", "sales": ["auction"]}),
        json!({"kind": "first-sale", "goods": ["silver"]}),
        json!({"kind": "facility", "recipe": "brew-for-customers"}),
    ] {
        let occurrence: LevyEvent = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(&occurrence).unwrap(), value);
    }
    for value in [
        json!({"kind": "quantity", "rates": [{"good": "wheat", "amount": 1}]}),
        json!({"kind": "value", "rate": 50}),
        json!({"kind": "share", "rate": 62}),
    ] {
        let rate: EventRate = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(&rate).unwrap(), value);
    }
}

#[test]
fn the_events_of_goods_are_checked() {
    assert_eq!(
        at(json!({"kind": "passage", "point": {"kind": "leg", "leg_kind": "nowhere"}})),
        failure("event.point.leg_kind", "there is no kind of leg `nowhere`")
    );
    assert_eq!(
        at(json!({"kind": "passage", "point": {"kind": "work", "building_type": "gate"}})),
        Ok(())
    );
    assert_eq!(
        at(json!({"kind": "market-entry", "forms": ["nowhere"]})),
        failure("event.forms[0]", "there is no form of market `nowhere`")
    );
    assert_eq!(
        at(json!({"kind": "market-sale", "forms": ["shop", "shop"]})),
        failure("event.forms[1]", "`shop` is given twice")
    );
    assert_eq!(
        at(json!({"kind": "goods-sale", "sales": ["retail", "retail"]})),
        failure("event.sales[1]", "it is given twice")
    );
    assert_eq!(
        at(json!({"kind": "crossing", "gateway_kinds": ["nowhere"]})),
        failure(
            "event.gateway_kinds[0]",
            "there is no kind of gateway `nowhere`"
        )
    );
    assert_eq!(
        at(json!({"kind": "first-sale", "goods": []})),
        failure("event.goods", "it gives no good")
    );
    assert_eq!(
        at(json!({"kind": "first-sale", "goods": ["well-water"]})),
        failure(
            "event.goods[0]",
            "`well-water` is a flow good, which is never carried or sold"
        )
    );
    assert_eq!(
        at(json!({"kind": "facility", "recipe": "nowhere"})),
        failure("event.recipe", "there is no recipe `nowhere`")
    );
    assert_eq!(
        at(json!({"kind": "facility", "recipe": "brew-ale"})),
        failure(
            "event.recipe",
            "`brew-ale` is not worked on a customer's goods, so no one uses a facility to have \
             it worked"
        )
    );
}

#[test]
fn a_rate_by_load_is_checked() {
    let river = json!({"kind": "passage", "point": {"kind": "leg", "leg_kind": "river"}});
    let load = |mode: &str, amount: i64| json!({"kind": "load", "rates": [{"mode": mode, "amount": amount}]});
    assert_eq!(
        rated(json!({"kind": "market-sale"}), load("barge", 1), false),
        failure(
            "rate.kind",
            "only goods passing a point, entering a market or crossing a gateway is charged at \
             this rate, and the event is `market-sale`"
        )
    );
    assert_eq!(
        rated(river.clone(), json!({"kind": "load", "rates": []}), false),
        failure("rate.rates", "it gives no rate")
    );
    assert_eq!(
        rated(river.clone(), load("nowhere", 1), false),
        failure(
            "rate.rates[0].mode",
            "there is no mode of carriage `nowhere`"
        )
    );
    assert_eq!(
        rated(river.clone(), load("ox-cart", 1), false),
        failure(
            "rate.rates[0].mode",
            "`ox-cart` does not use legs of the kind `river`"
        )
    );
    assert_eq!(
        rated(
            json!({"kind": "crossing", "gateway_kinds": ["river-port"]}),
            load("pack-horse", 1),
            false
        ),
        failure(
            "rate.rates[0].mode",
            "`pack-horse` reaches none of the kinds of gateway"
        )
    );
    assert_eq!(
        rated(
            json!({"kind": "market-entry"}),
            load("pack-horse", 1),
            false
        ),
        Ok(())
    );
    assert_eq!(
        rated(river.clone(), load("barge", 0), false),
        failure("rate.rates[0].amount", "an amount is at least 1")
    );
    assert_eq!(
        rated(
            river,
            json!({"kind": "load", "rates": [{"mode": "barge", "amount": 1}, {"mode": "barge", "amount": 2}]}),
            false
        ),
        failure("rate.rates[1].mode", "`barge` is given twice")
    );
}

#[test]
fn a_rate_by_quantity_value_or_share_is_checked() {
    let quantity = |good: &str, amount: i64| json!({"kind": "quantity", "rates": [{"good": good, "amount": amount}]});
    let sale = json!({"kind": "goods-sale"});
    assert_eq!(
        rated(json!({"kind": "estate"}), quantity("wheat", 1), false),
        failure(
            "rate.kind",
            "only an event of goods is charged at this rate, and the event is `estate`"
        )
    );
    assert_eq!(
        rated(
            sale.clone(),
            json!({"kind": "quantity", "rates": []}),
            false
        ),
        failure("rate.rates", "it gives no rate")
    );
    assert_eq!(
        rated(sale.clone(), quantity("well-water", 1), false),
        failure(
            "rate.rates[0].good",
            "`well-water` is a flow good, which is never carried or sold"
        )
    );
    assert_eq!(
        rated(
            sale.clone(),
            json!({"kind": "quantity", "rates": [{"good": "wine", "amount": 1}, {"good": "wine", "amount": 2}]}),
            false
        ),
        failure("rate.rates[1].good", "`wine` is given twice")
    );
    assert_eq!(
        rated(
            json!({"kind": "first-sale", "goods": ["silver"]}),
            quantity("wine", 1),
            false
        ),
        failure(
            "rate.rates[0].good",
            "`wine` is not one of the goods first sold"
        )
    );
    assert_eq!(
        rated(sale.clone(), quantity("wine", 0), false),
        failure("rate.rates[0].amount", "an amount is at least 1")
    );
    assert_eq!(
        rated(
            json!({"kind": "default"}),
            json!({"kind": "value", "rate": 5}),
            false
        ),
        failure(
            "rate.kind",
            "only an event of goods is charged at this rate, and the event is `default`"
        )
    );
    assert_eq!(
        rated(sale.clone(), json!({"kind": "value", "rate": 5}), true),
        failure(
            "rate",
            "a share of the goods' value is in money, and the terms are not"
        )
    );
    assert_eq!(
        rated(
            json!({"kind": "estate"}),
            json!({"kind": "share", "rate": 5}),
            false
        ),
        failure(
            "rate.kind",
            "only an event of goods is charged at this rate, and the event is `estate`"
        )
    );
    assert_eq!(
        rated(sale.clone(), json!({"kind": "share", "rate": 0}), false),
        failure("rate.rate", "a share is at least 1")
    );
    assert_eq!(
        rated(sale.clone(), json!({"kind": "share", "rate": 5}), true),
        failure(
            "rate",
            "a share of the goods, stated at their value, is in money, and the terms are not"
        )
    );
    assert_eq!(
        rated(sale, json!({"kind": "price", "rate": 5}), true),
        failure(
            "rate",
            "a share of the price of goods is in money, and the terms are not"
        )
    );
}

#[test]
fn the_payer_schedule_and_stations_are_checked() {
    assert_eq!(
        base(json!({"payer": "seller"})),
        failure(
            "payer",
            "only a sale has a seller and a buyer to choose between"
        )
    );
    assert_eq!(
        base(json!({"event": {"kind": "market-sale"}, "payer": "carrier"})),
        failure(
            "payer",
            "only goods passing a point, entering a market or crossing a gateway have a carrier"
        )
    );
    assert_eq!(
        base(json!({"event": {"kind": "first-sale", "goods": ["silver"]}, "payer": "buyer"})),
        Ok(())
    );
    let schedule =
        |occurrence: Value, entries: Value| base(json!({"event": occurrence, "schedule": entries}));
    let river = json!({"kind": "passage", "point": {"kind": "leg", "leg_kind": "river"}});
    assert_eq!(
        schedule(river.clone(), json!([{"factor": 500}])),
        failure(
            "schedule[0]",
            "it gives no condition, so it is the levy's own rate"
        )
    );
    assert_eq!(
        schedule(
            json!({"kind": "estate"}),
            json!([{"goods": ["wine"], "factor": 500}])
        ),
        failure(
            "schedule[0].goods",
            "only an event of goods is charged by good"
        )
    );
    assert_eq!(
        schedule(
            river.clone(),
            json!([{"goods": ["nowhere"], "factor": 500}])
        ),
        failure("schedule[0].goods[0]", "there is no good `nowhere`")
    );
    assert_eq!(
        schedule(
            river.clone(),
            json!([{"direction": "inward", "factor": 500}])
        ),
        failure(
            "schedule[0].direction",
            "only a crossing of a gateway either way is charged by direction"
        )
    );
    assert_eq!(
        schedule(
            json!({"kind": "crossing", "direction": "inward"}),
            json!([{"direction": "inward", "factor": 500}])
        ),
        failure(
            "schedule[0].direction",
            "only a crossing of a gateway either way is charged by direction"
        )
    );
    assert_eq!(
        schedule(
            json!({"kind": "estate"}),
            json!([{"statuses": ["noble", "noble"], "factor": 500}])
        ),
        failure("schedule[0].statuses[1]", "`noble` is given twice")
    );
    assert_eq!(
        schedule(
            river.clone(),
            json!([{"statuses": ["nowhere"], "factor": 500}])
        ),
        failure("schedule[0].statuses[0]", "there is no status `nowhere`")
    );
    assert_eq!(
        schedule(
            river.clone(),
            json!([{"statuses": ["noble"], "factor": 1_000_001}])
        ),
        failure(
            "schedule[0].factor",
            "1000001 is too large for a factor, which is at most 1000000"
        )
    );
    assert_eq!(
        schedule(
            river.clone(),
            json!([{"goods": ["wine"], "factor": 2000}, {"goods": ["wine"], "statuses": ["noble"], "factor": 0}])
        ),
        failure(
            "schedule[1]",
            "`schedule[0]` applies wherever this entry does, so this one never applies"
        )
    );
    assert_eq!(
        base(json!({"event": {"kind": "market-entry"}, "stations": true})),
        failure(
            "stations",
            "only a toll on goods passing a point is taken again along a route"
        )
    );
}

#[test]
fn the_binding_and_the_grant_are_checked() {
    let facility = json!({"kind": "facility", "recipe": "brew-for-customers"});
    let binding = |binding: Value| base(json!({"event": facility.clone(), "binding": binding}));
    assert_eq!(
        base(json!({"binding": {"users": [{"kind": "household"}]}})),
        failure(
            "binding",
            "only the use of a facility binds anyone to use it"
        )
    );
    assert_eq!(
        binding(json!({"users": []})),
        failure("binding.users", "it binds no one")
    );
    assert_eq!(
        binding(json!({"users": [{"kind": "household"}, {"kind": "household"}]})),
        failure("binding.users[1]", "it is given twice")
    );
    assert_eq!(
        binding(json!({"users": [{"kind": "establishment", "establishment_kind": "nowhere"}]})),
        failure(
            "binding.users[0].establishment_kind",
            "there is no kind of establishment `nowhere`"
        )
    );
    assert_eq!(
        binding(json!({"users": [{"kind": "household"}], "compliance": 0})),
        failure("binding.compliance", "a share that complies is at least 1")
    );
    let grant = |fund: &str| base(json!({"grant": {"fund": fund}}));
    assert_eq!(grant("box"), Ok(()));
    assert_eq!(
        grant("nowhere"),
        failure(
            "grant.fund",
            "the kind of actor `commune` has no fund `nowhere`"
        )
    );
    assert_eq!(
        grant("granary"),
        failure(
            "grant.fund",
            "`granary` is not restricted to a term and a work, so it holds no grant"
        )
    );
    assert_eq!(
        event(
            json!({"grant": {"fund": "box"}}),
            json!({"payee": {"kind": "household"}})
        ),
        failure(
            "grant",
            "a grant is paid into a fund of the actor that lays the levy, which has another payee"
        )
    );
}

#[test]
fn granted_levies_and_custom_recipes_are_resolved() {
    let mut files = fixture();
    let commune = files.get_mut("actors.json").unwrap()["actors"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|kind| kind["id"] == "commune")
        .unwrap();
    let granary = commune["funds"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|fund| fund["id"] == "granary")
        .unwrap();
    granary["revenues"]
        .as_array_mut()
        .unwrap()
        .push(json!({"kind": "levy", "levy": "pontage"}));
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[commune].funds[granary].revenues[2].levy: `pontage` is granted \
             to the fund `box`, which receives it whole"
                .to_owned()
        )
    );
    let granted = |share: Value| {
        let mut files = fixture();
        let commune = files.get_mut("actors.json").unwrap()["actors"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|kind| kind["id"] == "commune")
            .unwrap();
        let mut revenue = json!({"kind": "levy", "levy": "pontage"});
        if !share.is_null() {
            revenue["share"] = share;
        }
        commune["funds"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|fund| fund["id"] == "box")
            .unwrap()["revenues"]
            .as_array_mut()
            .unwrap()
            .push(revenue);
        load(&files)
    };
    assert_eq!(granted(Value::Null), Ok(()));
    assert_eq!(granted(json!(1000)), Ok(()));
    assert_eq!(
        granted(json!(500)),
        Err(
            "actors.json: actors[commune].funds[box].revenues[1].share: `pontage` is granted to \
             this fund, which receives it whole"
                .to_owned()
        )
    );
    let mut files = fixture();
    files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap()
        .retain(|levy| levy["id"] != "brewing-fee");
    assert_eq!(
        load(&files),
        Err(
            "production.json: recipes[brew-for-customers].custom: the recipe is worked on a \
             customer's goods for a fee, and no levy on the use of a facility that works it is \
             the fee"
                .to_owned()
        )
    );
}
