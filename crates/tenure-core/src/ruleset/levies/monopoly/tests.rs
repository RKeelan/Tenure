use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with_more};
use crate::ruleset::levies::LeviesSection;

/// The fixture's files with `fields` merged into its monopoly `id`.
fn merged(id: &str, fields: Value) -> BTreeMap<String, Value> {
    let mut files = fixture();
    let monopoly = files.get_mut("levies.json").unwrap()["monopolies"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|monopoly| monopoly["id"] == id)
        .unwrap();
    for (key, value) in fields.as_object().unwrap() {
        monopoly[key] = value.clone();
    }
    files
}

/// Loads the fixture with `fields` merged into the crown's monopoly of herring.
fn herring(fields: Value) -> Result<(), String> {
    load(&merged("herring-staple", fields))
}

/// Loads the fixture with `fields` merged into the lordship's monopoly of ploughs.
fn plough(fields: Value) -> Result<(), String> {
    load(&merged("plough-forge", fields))
}

fn failure(id: &str, field: &str, message: &str) -> Result<(), String> {
    Err(format!("levies.json: monopolies[{id}].{field}: {message}"))
}

#[test]
fn a_monopoly_reads_and_writes_every_field() {
    let json = json!({"monopolies": [{
        "id": "salt",
        "actor_kind": "crown",
        "good": "salt",
        "supply": [
            {"kind": "producers", "compulsion": "salt-delivery"},
            {"kind": "establishments", "establishment_kind": "saltern"},
            {"kind": "imports", "share": 500},
        ],
        "channels": [
            {"kind": "shops", "establishment_kind": "salt-store"},
            {"kind": "merchants", "quantity": 1000, "claim": true},
            {"kind": "makers", "recipe": "cure-fish"},
            {"kind": "franchise", "tenure": "lease"},
        ],
        "set_purchase": "salt-quota",
        "leak": {"restriction": "salt-retail", "source": "held-back"},
    }]});
    let section: LeviesSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let salt = section.monopolies.get("salt").unwrap();
    assert_eq!(salt.leak.as_ref().unwrap().source, LeakSource::HeldBack);
    let merchants: MonopolyChannel =
        serde_json::from_value(json!({"kind": "merchants", "quantity": 1})).unwrap();
    assert_eq!(
        merchants,
        MonopolyChannel::Merchants {
            quantity: Number::new(1),
            claim: false
        }
    );
}

#[test]
fn the_actor_and_the_good_are_checked() {
    assert_eq!(
        plough(json!({"actor_kind": "nowhere"})),
        failure(
            "plough-forge",
            "actor_kind",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        plough(json!({"good": "well-water"})),
        failure(
            "plough-forge",
            "good",
            "`well-water` is a flow good, which is never carried or sold"
        )
    );
    assert_eq!(
        plough(json!({"good": "herring"})),
        failure(
            "plough-forge",
            "good",
            "`herring` is already the good of the monopoly `herring-staple`"
        )
    );
    assert_eq!(
        plough(json!({"good": "wine"})),
        failure(
            "plough-forge",
            "good",
            "`wine` is not priced by a posted rule, so the monopoly posts no price"
        )
    );
}

#[test]
fn the_supply_is_checked() {
    let supply = |supply: Value| herring(json!({"supply": supply}));
    let refused = |field: &str, message: &str| failure("herring-staple", field, message);
    assert_eq!(supply(json!([])), refused("supply", "it gives no supply"));
    assert_eq!(
        supply(json!([{"kind": "imports", "share": 5}, {"kind": "imports", "share": 5}])),
        refused("supply[1]", "it is given twice")
    );
    assert_eq!(
        supply(json!([{"kind": "producers", "compulsion": "nowhere"}])),
        refused(
            "supply[0].compulsion",
            "there is no compulsory purchase `nowhere`"
        )
    );
    assert_eq!(
        supply(json!([{"kind": "producers", "compulsion": "prise"}])),
        refused(
            "supply[0].compulsion",
            "`prise` is not a purchase of `herring` from its producers by `crown`"
        )
    );
    assert_eq!(
        supply(json!([{"kind": "establishments", "establishment_kind": "nowhere"}])),
        refused(
            "supply[0].establishment_kind",
            "there is no kind of establishment `nowhere`"
        )
    );
    assert_eq!(
        supply(json!([{"kind": "establishments", "establishment_kind": "smithy"}])),
        refused(
            "supply[0].establishment_kind",
            "no recipe worked at `smithy` yields `herring`"
        )
    );
    assert_eq!(
        supply(json!([{"kind": "imports", "share": 0}])),
        refused("supply[0].share", "a share of imports is at least 1")
    );
}

#[test]
fn the_channels_are_checked() {
    let channels = |channels: Value| herring(json!({"channels": channels}));
    let refused = |field: &str, message: &str| failure("herring-staple", field, message);
    assert_eq!(
        channels(json!([])),
        refused("channels", "it gives no channel")
    );
    let shop = json!({"kind": "shops", "establishment_kind": "market"});
    assert_eq!(
        channels(json!([shop, shop])),
        refused("channels[1]", "it is given twice")
    );
    assert_eq!(
        channels(json!([{"kind": "shops", "establishment_kind": "nowhere"}])),
        refused(
            "channels[0].establishment_kind",
            "there is no kind of establishment `nowhere`"
        )
    );
    assert_eq!(
        channels(json!([{"kind": "merchants", "quantity": 0}])),
        refused("channels[0].quantity", "a quantity is at least 1")
    );
    assert_eq!(
        channels(json!([{"kind": "makers", "recipe": "nowhere"}])),
        refused("channels[0].recipe", "there is no recipe `nowhere`")
    );
    assert_eq!(
        channels(json!([{"kind": "makers", "recipe": "brew-ale"}])),
        refused(
            "channels[0].recipe",
            "`brew-ale` takes no `herring`, so its makers need none of it"
        )
    );
    let mut files = merged(
        "herring-staple",
        json!({"channels": [{"kind": "makers", "recipe": "brew-ale"}]}),
    );
    files.get_mut("production.json").unwrap()["recipes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|recipe| recipe["id"] == "brew-ale")
        .unwrap()["inputs"]
        .as_array_mut()
        .unwrap()
        .push(json!({"good": "herring", "quantity": 1}));
    assert_eq!(load(&files), Ok(()));
    assert_eq!(
        channels(json!([{"kind": "franchise", "tenure": "nowhere"}])),
        refused("channels[0].tenure", "there is no tenure `nowhere`")
    );
    assert_eq!(
        channels(json!([{"kind": "franchise", "tenure": "tax-farm"}])),
        refused(
            "channels[0].tenure",
            "`tax-farm` holds no right to make and sell a good in one place, so no franchise is \
             let under it"
        )
    );
}

#[test]
fn the_set_purchase_and_the_leak_are_checked() {
    let refused = |field: &str, message: &str| failure("plough-forge", field, message);
    assert_eq!(
        plough(json!({"set_purchase": "nowhere"})),
        refused("set_purchase", "there is no compulsory sale `nowhere`")
    );
    assert_eq!(
        plough(json!({"set_purchase": "ale-quota"})),
        refused(
            "set_purchase",
            "`ale-quota` is not a sale of `plough` by `lordship`"
        )
    );
    let mut files = merged("plough-forge", json!({}));
    files.get_mut("levies.json").unwrap()["compulsions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|compulsion| compulsion["id"] == "plough-issue")
        .unwrap()["price"] = json!({"kind": "posted", "share": 900});
    assert_eq!(
        load(&files),
        refused("set_purchase", "`plough-issue` is not at the posted price")
    );
    let leak = |restriction: &str, source: &str| {
        plough(json!({"leak": {"restriction": restriction, "source": source}}))
    };
    assert_eq!(
        leak("nowhere", "outside"),
        refused("leak.restriction", "there is no restriction `nowhere`")
    );
    assert_eq!(
        leak("herring-retail", "outside"),
        refused(
            "leak.restriction",
            "`herring-retail` is not a restriction on selling `plough` at retail"
        )
    );
    let mut files = merged("plough-forge", json!({}));
    let restriction = files.get_mut("goods.json").unwrap()["restrictions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|restriction| restriction["id"] == "plough-retail")
        .unwrap()
        .as_object_mut()
        .unwrap();
    restriction.remove("compliance");
    restriction.remove("leak_factor");
    assert_eq!(
        load(&files),
        refused(
            "leak.restriction",
            "everyone complies with `plough-retail`, so nothing leaks"
        )
    );
    assert_eq!(
        leak("plough-retail", "held-back"),
        refused(
            "leak.source",
            "no producers are bound to deliver the good, so none hold any back"
        )
    );
    let mut files = merged("plough-forge", json!({}));
    let restriction = files.get_mut("goods.json").unwrap()["restrictions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|restriction| restriction["id"] == "plough-retail")
        .unwrap();
    restriction["place"] = json!({"kind": "jurisdiction", "actor_kind": "commune"});
    assert_eq!(
        load(&files),
        refused(
            "leak.restriction",
            "`plough-retail` does not apply in the jurisdiction of `lordship`, where the \
             monopoly holds"
        )
    );
}

#[test]
fn a_franchise_is_let_by_bid_for_a_term() {
    // The lordship's franchise of ploughs, with `change` made to its tenure.
    let franchised = |change: &dyn Fn(&mut serde_json::Map<String, Value>)| {
        let mut files = fixture();
        let tenure = files.get_mut("holdings.json").unwrap()["tenures"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|tenure| tenure["id"] == "plough-franchise")
            .unwrap();
        change(tenure.as_object_mut().unwrap());
        load(&files)
    };
    let refused = |problem: &str| {
        failure(
            "plough-forge",
            "channels[1].tenure",
            &format!("`plough-franchise` {problem}, so no franchise is let under it"),
        )
    };
    assert_eq!(
        franchised(&|tenure| {
            tenure.insert("superior".to_owned(), json!({"kind": "any"}));
        }),
        Ok(())
    );
    assert_eq!(
        franchised(&|tenure| {
            tenure.insert("term".to_owned(), json!({"kind": "lives", "lives": 1}));
        }),
        Ok(())
    );
    assert_eq!(
        franchised(&|tenure| {
            tenure.insert(
                "superior".to_owned(),
                json!({"kind": "actor", "actor_kind": "crown"}),
            );
        }),
        refused("is not held of any holder or of the monopoly's kind of actor, which lets it")
    );
    assert_eq!(
        franchised(&|tenure| {
            tenure.insert("term".to_owned(), json!({"kind": "will"}));
            tenure.remove("regrant");
        }),
        refused("is not for years or for lives, so a franchise under it has no term")
    );
    assert_eq!(
        franchised(&|tenure| {
            tenure.remove("regrant");
        }),
        refused("is not let to the highest bidder")
    );
}

#[test]
fn bound_producers_deliver_by_quota() {
    let mut files = fixture();
    files.get_mut("levies.json").unwrap()["compulsions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|compulsion| compulsion["id"] == "herring-delivery")
        .unwrap()["quantity"] = json!({"kind": "stock", "store_kind": "warehouse"});
    assert_eq!(
        load(&files),
        failure(
            "herring-staple",
            "supply[0].compulsion",
            "`herring-delivery` is not by quota, as bound producers deliver"
        )
    );
}

#[test]
fn a_posted_price_needs_a_monopoly() {
    let mut files = fixture();
    files.get_mut("levies.json").unwrap()["monopolies"]
        .as_array_mut()
        .unwrap()
        .retain(|monopoly| monopoly["id"] != "plough-forge");
    assert_eq!(
        load(&files),
        Err(
            "markets.json: prices[9].rule.kind: a posted price is set by the actor with a \
             monopoly of `plough`, and no monopoly of it is declared"
                .to_owned()
        )
    );
    assert_eq!(
        with_more(
            "levies.json",
            "/monopolies",
            json!({
                "id": "extra",
                "actor_kind": "lordship",
                "good": "plough",
                "supply": [{"kind": "imports", "share": 5}],
                "channels": [{"kind": "merchants", "quantity": 1}],
            })
        ),
        failure(
            "extra",
            "good",
            "`plough` is already the good of the monopoly `plough-forge`"
        )
    );
}
