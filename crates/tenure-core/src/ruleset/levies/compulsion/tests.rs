use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with_more};
use crate::ruleset::levies::LeviesSection;

/// Loads the fixture with a compulsory purchase `extra` added, by which the crown buys a quota of
/// wheat from the rural units at half the market price, with `fields` merged into it.
fn extra(fields: Value) -> Result<(), String> {
    let mut compulsion = json!({
        "id": "extra",
        "actor_kind": "crown",
        "direction": "purchase",
        "good": "wheat",
        "parties": {"kind": "rural-units"},
        "quantity": {"kind": "quota", "amount": 1000},
        "price": {"kind": "market", "share": 500},
    });
    for (key, value) in fields.as_object().unwrap() {
        compulsion[key] = value.clone();
    }
    with_more("levies.json", "/compulsions", compulsion)
}

/// A sale `extra` by the commune of a quota of ale to every household at the market price, with
/// `fields` merged into it.
fn sale(fields: Value) -> Result<(), String> {
    let mut merged = json!({
        "actor_kind": "commune",
        "direction": "sale",
        "good": "ale",
        "parties": {"kind": "every-household"},
        "price": {"kind": "market", "share": 1000},
    });
    for (key, value) in fields.as_object().unwrap() {
        merged[key] = value.clone();
    }
    extra(merged)
}

/// Loads the fixture with `fields` merged into its compulsory purchase `hospital-rye`, which
/// meets the need of the hotel-dieu as hospitality.
fn hospitality(fields: Value) -> Result<(), String> {
    let mut files = fixture();
    let compulsion = files.get_mut("levies.json").unwrap()["compulsions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|compulsion| compulsion["id"] == "hospital-rye")
        .unwrap();
    for (key, value) in fields.as_object().unwrap() {
        compulsion[key] = value.clone();
    }
    load(&files)
}

fn failure(id: &str, field: &str, message: &str) -> Result<(), String> {
    Err(format!("levies.json: compulsions[{id}].{field}: {message}"))
}

fn refused(field: &str, message: &str) -> Result<(), String> {
    failure("extra", field, message)
}

#[test]
fn a_compulsion_reads_and_writes_every_field() {
    let json = json!({"compulsions": [{
        "id": "prise",
        "when": {"switch": "dearth", "values": ["declared"]},
        "actor_kind": "crown",
        "direction": "purchase",
        "good": "wine",
        "parties": {"kind": "stock", "place": {"kind": "store", "store_kind": "granary"}, "kilometres": 20},
        "quantity": {"kind": "stock", "store_kind": "warehouse"},
        "price": {"kind": "posted", "share": 900},
        "payment": {
            "timing": {"kind": "delay", "days": 30},
            "unpaid": 100,
            "medium": {"kind": "claim", "at": {"kind": "fund", "fund": "chamber"}, "good": "wheat"},
        },
        "delivery": {"place": {"kind": "gateway", "gateway_kind": "river-port"}, "carriage": "actor"},
        "during": {"kind": "institution", "institution_kind": "garrison"},
        "commutation": {"levy": "subsidy"},
    }]});
    let section: LeviesSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let prise = section.compulsions.get("prise").unwrap();
    assert_eq!(prise.direction, CompulsionDirection::Purchase);
    assert!(!prise.buys_from_importers_at(&[]));
    for value in [
        json!({"kind": "rural-units"}),
        json!({"kind": "households", "bands": ["lesser"]}),
        json!({"kind": "body", "actor_kind": "ward"}),
        json!({"kind": "producers"}),
        json!({"kind": "importers"}),
        json!({"kind": "every-household"}),
    ] {
        let party: CompulsoryParty = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(&party).unwrap(), value);
    }
}

#[test]
fn a_purchase_from_importers_covers_kinds_of_gateway() {
    let importers = |kinds: Value| -> Compulsion {
        serde_json::from_value(json!({
            "id": "prise",
            "actor_kind": "crown",
            "direction": "purchase",
            "good": "wine",
            "parties": {"kind": "importers", "gateway_kinds": kinds},
            "quantity": {"kind": "share", "share": 100},
            "price": {"kind": "market", "share": 900},
        }))
        .unwrap()
    };
    let port = [Id::new("river-port").unwrap()];
    assert!(importers(json!([])).buys_from_importers_at(&[]));
    assert!(importers(json!([])).buys_from_importers_at(&port));
    assert!(importers(json!(["river-port"])).buys_from_importers_at(&port));
    assert!(!importers(json!(["river-port"])).buys_from_importers_at(&[]));
    assert!(!importers(json!(["road-gate"])).buys_from_importers_at(&port));
}

#[test]
fn the_actor_and_the_good_are_checked() {
    assert_eq!(extra(json!({})), Ok(()));
    assert_eq!(
        extra(json!({"actor_kind": "nowhere"})),
        refused("actor_kind", "there is no kind of actor `nowhere`")
    );
    assert_eq!(
        extra(json!({"good": "nowhere"})),
        refused("good", "there is no good `nowhere`")
    );
    assert_eq!(
        extra(json!({"good": "well-water"})),
        refused(
            "good",
            "`well-water` is a flow good, which is never carried or sold"
        )
    );
    assert_eq!(
        extra(json!({"good": "silver"})),
        refused(
            "good",
            "`silver` is the money good, which is not bought or sold for money"
        )
    );
}

#[test]
fn the_parties_are_checked() {
    let parties = |party: Value| extra(json!({"parties": party}));
    let producers = |good: &str| {
        extra(json!({"good": good, "parties": {"kind": "producers"}, "price": {"kind": "posted"}}))
    };
    assert_eq!(producers("herring"), Ok(()));
    assert_eq!(
        producers("bacon"),
        refused(
            "parties.kind",
            "no recipe, crop or herd yields `bacon`, so it has no producers"
        )
    );
    assert_eq!(
        producers("wheat"),
        refused(
            "parties.kind",
            "`crown` has no monopoly of `wheat`, so no producer is bound to deliver it"
        )
    );
    assert_eq!(
        producers("plough"),
        refused(
            "parties.kind",
            "`crown` has no monopoly of `plough`, so no producer is bound to deliver it"
        )
    );
    assert_eq!(
        sale(json!({"parties": {"kind": "producers"}, "quantity": {"kind": "quota", "amount": 1}})),
        refused(
            "parties.kind",
            "the actor sells, and `producers` only supply the good it buys"
        )
    );
    assert_eq!(
        parties(json!({"kind": "every-household"})),
        refused(
            "parties.kind",
            "the actor buys, and every household is made only to buy a set quantity"
        )
    );
    assert_eq!(
        parties(json!({"kind": "stock", "place": {"kind": "institution"}, "kilometres": 5})),
        refused(
            "parties.place.kind",
            "goods are stocked at a store, a market or a gateway, not an institutional household"
        )
    );
    assert_eq!(
        parties(
            json!({"kind": "stock", "place": {"kind": "store", "store_kind": "nowhere"}, "kilometres": 5})
        ),
        refused(
            "parties.place.store_kind",
            "there is no kind of store `nowhere`"
        )
    );
    assert_eq!(
        parties(
            json!({"kind": "stock", "place": {"kind": "market", "form": "shop"}, "kilometres": 0})
        ),
        refused("parties.kilometres", "a distance is at least 1")
    );
    assert_eq!(
        parties(json!({"kind": "households", "bands": []})),
        refused("parties.bands", "it gives no band")
    );
    assert_eq!(
        parties(json!({"kind": "households", "bands": ["lesser", "lesser"]})),
        refused("parties.bands[1]", "`lesser` is given twice")
    );
    assert_eq!(
        parties(json!({"kind": "households", "bands": ["nowhere"]})),
        refused(
            "parties.bands[0]",
            "no scale of the assessment has a band `nowhere`"
        )
    );
    assert_eq!(
        parties(json!({"kind": "body", "actor_kind": "crown"})),
        refused(
            "parties.actor_kind",
            "the kind of actor `crown` has no members, so it is not a body"
        )
    );
    assert_eq!(
        parties(json!({"kind": "body", "actor_kind": "brewers-guild"})),
        refused(
            "parties.actor_kind",
            "`brewers-guild` has no head to act through"
        )
    );
    let importers = |kinds: Value| {
        extra(json!({
            "parties": {"kind": "importers", "gateway_kinds": kinds},
            "quantity": {"kind": "share", "share": 100},
        }))
    };
    assert_eq!(
        importers(json!(["river-port", "river-port"])),
        refused("parties.gateway_kinds[1]", "`river-port` is given twice")
    );
    assert_eq!(
        importers(json!(["nowhere"])),
        refused(
            "parties.gateway_kinds[0]",
            "there is no kind of gateway `nowhere`"
        )
    );
}

#[test]
fn the_quantity_is_checked() {
    let quantity = |quantity: Value| extra(json!({"quantity": quantity}));
    assert_eq!(
        sale(json!({"quantity": {"kind": "share", "share": 100}})),
        refused(
            "quantity.kind",
            "the actor sells a set quantity, so it is a quota"
        )
    );
    assert_eq!(
        quantity(json!({"kind": "share", "share": 100})),
        refused("quantity.kind", "the rural units deliver by quota")
    );
    assert_eq!(
        extra(json!({"parties": {"kind": "importers"}})),
        refused("quantity.kind", "importers give a share of each cargo")
    );
    assert_eq!(
        quantity(json!({"kind": "quota", "amount": 0})),
        refused("quantity.amount", "a quota is at least 1")
    );
    let producers = |quantity: Value| {
        extra(json!({
            "good": "herring",
            "parties": {"kind": "producers"},
            "quantity": quantity,
            "price": {"kind": "posted"},
        }))
    };
    assert_eq!(
        producers(json!({"kind": "need"})),
        refused(
            "quantity.kind",
            "no institutional household is supplied by `extra`, so there is no need for it to \
             meet"
        )
    );
    assert_eq!(
        producers(json!({"kind": "stock", "store_kind": "nowhere"})),
        refused("quantity.store_kind", "there is no kind of store `nowhere`")
    );
    assert_eq!(
        producers(json!({"kind": "share", "share": 1001})),
        refused(
            "quantity.share",
            "1001 is too large for a share, which is at most 1000"
        )
    );
}

#[test]
fn the_price_is_checked() {
    let price = |price: Value| extra(json!({"price": price}));
    assert_eq!(
        price(json!({"kind": "market", "share": 1001})),
        refused(
            "price.share",
            "1001 is too large for a share of the market price, which is at most 1000"
        )
    );
    assert_eq!(
        sale(
            json!({"quantity": {"kind": "quota", "amount": 1}, "price": {"kind": "market", "share": 1001}})
        ),
        Ok(())
    );
    assert_eq!(
        price(json!({"kind": "market", "share": 0})),
        refused("price.share", "a share of the market price is at least 1")
    );
    assert_eq!(
        price(json!({"kind": "table", "table": "nowhere"})),
        refused("price.table", "there is no rate table `nowhere`")
    );
    assert_eq!(
        price(json!({"kind": "table", "table": "assize"})),
        refused("price.table", "`assize` has no rate for `wheat`")
    );
    assert_eq!(
        price(json!({"kind": "posted"})),
        refused("price.kind", "`wheat` has no posted price")
    );
    assert_eq!(
        extra(json!({"good": "plough"})),
        refused(
            "price.kind",
            "`plough` has a posted price, which a monopoly sets, so it has no market price"
        )
    );
    assert_eq!(
        extra(json!({"good": "plough", "price": {"kind": "posted", "share": 1001}})),
        refused(
            "price.share",
            "1001 is too large for a share of the posted price, which is at most 1000"
        )
    );
    assert_eq!(
        sale(
            json!({"quantity": {"kind": "quota", "amount": 1}, "price": {"kind": "nothing", "persons": 1, "days": 1}})
        ),
        refused("price.kind", "the actor sells, so the taker pays a price")
    );
    assert_eq!(
        price(json!({"kind": "nothing", "persons": 1, "days": 1})),
        refused(
            "price.kind",
            "hospitality is owed in kind to an institutional household, so the quantity is its \
             need"
        )
    );
    assert_eq!(
        hospitality(json!({"price": {"kind": "nothing", "persons": 0, "days": 1}})),
        failure(
            "hospital-rye",
            "price.persons",
            "a number of persons is at least 1"
        )
    );
    assert_eq!(
        hospitality(json!({"price": {"kind": "nothing", "persons": 1, "days": 0}})),
        failure(
            "hospital-rye",
            "price.days",
            "a number of days is at least 1"
        )
    );
}

#[test]
fn the_payment_is_checked() {
    let payment = |payment: Value| extra(json!({"payment": payment}));
    let sold = |payment: Value| {
        sale(json!({"quantity": {"kind": "quota", "amount": 1}, "payment": payment}))
    };
    assert_eq!(
        hospitality(json!({"payment": {"timing": {"kind": "delivery"}}})),
        failure(
            "hospital-rye",
            "payment",
            "hospitality is owed at no price, so nothing is paid"
        )
    );
    assert_eq!(
        sold(json!({"timing": {"kind": "advance"}})),
        refused(
            "payment.timing.kind",
            "the taker pays on delivery or later, not in advance"
        )
    );
    assert_eq!(
        payment(json!({"timing": {"kind": "delay", "days": 0}})),
        refused("payment.timing.days", "a delay is at least 1")
    );
    assert_eq!(
        sold(json!({"unpaid": 100})),
        refused(
            "payment.unpaid",
            "the taker owes all of the price, which is collected as any debt is"
        )
    );
    assert_eq!(
        payment(json!({"unpaid": 0})),
        refused("payment.unpaid", "a share never paid is at least 1")
    );
    let claim = json!({"kind": "claim", "at": {"kind": "store", "store_kind": "granary"}});
    assert_eq!(
        sold(json!({"medium": claim})),
        refused(
            "payment.medium.kind",
            "the taker pays in money, and a claim is the actor's to give"
        )
    );
    assert_eq!(payment(json!({"medium": claim})), Ok(()));
    assert_eq!(
        payment(json!({"medium": {"kind": "claim", "at": {"kind": "fund", "fund": "chamber"}}})),
        refused(
            "payment.medium.at.fund",
            "the kind of actor `crown` has no fund `chamber`"
        )
    );
    assert_eq!(
        payment(
            json!({"medium": {"kind": "claim", "at": {"kind": "store", "store_kind": "nowhere"}}})
        ),
        refused(
            "payment.medium.at.store_kind",
            "there is no kind of store `nowhere`"
        )
    );
    assert_eq!(
        payment(
            json!({"medium": {"kind": "claim", "at": {"kind": "store", "store_kind": "granary"}, "good": "well-water"}})
        ),
        refused(
            "payment.medium.good",
            "`well-water` is a flow good, which is used the day it is taken, so nothing is paid \
             in it"
        )
    );
}

#[test]
fn the_delivery_period_and_commutation_are_checked() {
    assert_eq!(
        extra(json!({"delivery": {"place": {"kind": "institution"}, "carriage": "party"}})),
        refused(
            "delivery.place.kind",
            "only goods bought for an institutional household's need are delivered to it"
        )
    );
    assert_eq!(
        extra(
            json!({"delivery": {"place": {"kind": "market", "form": "nowhere"}, "carriage": "actor"}})
        ),
        refused(
            "delivery.place.form",
            "there is no form of market `nowhere`"
        )
    );
    assert_eq!(
        extra(json!({"during": {"kind": "institution", "institution_kind": "nowhere"}})),
        refused(
            "during.institution_kind",
            "there is no kind of institutional household `nowhere`"
        )
    );
    let commuted = |levy: &str| extra(json!({"commutation": {"levy": levy}}));
    assert_eq!(commuted("purveyance-composition"), Ok(()));
    assert_eq!(
        commuted("poll-tax"),
        refused(
            "commutation.levy",
            "`poll-tax` is laid on an occasion, not on dates, so it is no yearly or monthly sum"
        )
    );
    assert_eq!(
        commuted("nowhere"),
        refused("commutation.levy", "there is no levy `nowhere`")
    );
    assert_eq!(
        commuted("customs"),
        refused(
            "commutation.levy",
            "`customs` is neither a direct nor an apportioned levy, which a commutation is"
        )
    );
    assert_eq!(
        commuted("tallage"),
        refused(
            "commutation.levy",
            "`tallage` is not laid by `crown`, which commutes its own compulsion"
        )
    );
}

#[test]
fn a_further_share_at_a_crossing_is_checked() {
    let compulsion = |event: Value, actor_kind: &str, compulsion: &str| {
        with_more(
            "levies.json",
            "/levies",
            json!({
                "id": "extra",
                "actor_kind": actor_kind,
                "base": {
                    "kind": "event",
                    "event": event,
                    "rate": {"kind": "value", "rate": 50},
                    "compulsion": compulsion,
                },
                "terms": {"denomination": {"kind": "money"}},
            }),
        )
    };
    let port = json!({"kind": "crossing", "gateway_kinds": ["river-port"]});
    let levy = |message: &str| {
        Err(format!(
            "levies.json: levies[extra].base.compulsion: {message}"
        ))
    };
    assert_eq!(compulsion(port.clone(), "crown", "prise"), Ok(()));
    assert_eq!(
        compulsion(json!({"kind": "market-entry"}), "crown", "prise"),
        levy("only goods crossing a gateway give a further share of the cargo")
    );
    assert_eq!(
        compulsion(port.clone(), "crown", "nowhere"),
        levy("there is no compulsory purchase `nowhere`")
    );
    assert_eq!(
        compulsion(port.clone(), "commune", "prise"),
        levy("`prise` is made by `crown`, not by the kind of actor that lays the levy")
    );
    assert_eq!(
        compulsion(port, "crown", "purveyance"),
        levy(
            "`purveyance` is not a purchase from importers at every kind of gateway the levy is \
             charged at"
        )
    );
    assert_eq!(
        compulsion(json!({"kind": "crossing"}), "crown", "prise"),
        levy(
            "`prise` is not a purchase from importers at every kind of gateway the levy is \
             charged at"
        )
    );
    let crossing = |direction: &str| json!({"kind": "crossing", "gateway_kinds": ["river-port"], "direction": direction});
    assert_eq!(compulsion(crossing("inward"), "crown", "prise"), Ok(()));
    assert_eq!(
        compulsion(crossing("outward"), "crown", "prise"),
        levy(
            "the levy is charged on goods going out, and a further share is bought from importers"
        )
    );
}

#[test]
fn the_purchases_that_supply_rations_are_resolved() {
    // The garrison's rations are supplied by `purchase` in place of the purveyance, which then
    // buys a quota for no institutional household.
    let supplied = |purchase: &str| {
        let mut files = fixture();
        let garrison = files.get_mut("work.json").unwrap()["institutional_households"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|kind| kind["id"] == "garrison")
            .unwrap();
        garrison["support"]["supply"][1]["purchase"] = json!(purchase);
        let purveyance = files.get_mut("levies.json").unwrap()["compulsions"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|compulsion| compulsion["id"] == "purveyance")
            .unwrap();
        purveyance["quantity"] = json!({"kind": "quota", "amount": 1});
        purveyance.as_object_mut().unwrap().remove("delivery");
        load(&files)
    };
    let failure = |message: &str| {
        Err(format!(
            "work.json: institutional_households[garrison].support.supply[1].purchase: {message}"
        ))
    };
    assert_eq!(supplied("purveyance"), Ok(()));
    assert_eq!(
        supplied("nowhere"),
        failure("there is no compulsory purchase `nowhere`")
    );
    assert_eq!(
        supplied("ale-quota"),
        failure("`ale-quota` is a sale, and the rations are bought")
    );
    assert_eq!(
        supplied("hospital-rye"),
        failure("`hospital-rye` is not made by the keeper, `crown`, which supplies the rations")
    );
    assert_eq!(
        supplied("herring-delivery"),
        failure("`herring-delivery` buys `herring`, which is not in the rations")
    );
}
