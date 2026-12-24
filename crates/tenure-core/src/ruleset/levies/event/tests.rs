use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with_more};
use crate::ruleset::exemption::Exempted;
use crate::ruleset::levies::LeviesSection;

/// Loads the fixture with a levy on an event `extra` added, laid by the crown in money, with
/// `base` merged into its base, which is a customary sum of 5 on an estate passing, and `fields`
/// into the levy.
fn event(base: Value, fields: Value) -> Result<(), String> {
    let mut levy = json!({
        "id": "extra",
        "actor_kind": "crown",
        "base": {"kind": "event", "event": {"kind": "estate"}, "rate": {"kind": "sum", "amount": 5}},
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

/// A levy on an event `extra` at the event `occurrence`, a customary sum.
fn at(occurrence: Value) -> Result<(), String> {
    event(json!({"event": occurrence}), json!({}))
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
fn a_levy_on_an_event_reads_and_writes_every_field() {
    let json = json!({"levies": [{
        "id": "sale-tax",
        "actor_kind": "crown",
        "base": {
            "kind": "event",
            "event": {"kind": "sale", "tenures": ["censive"]},
            "rate": {"kind": "price", "rate": 50},
            "payer": "buyer",
        },
        "terms": {"denomination": {"kind": "money"}},
        "exemptions": [
            {"by": {"kind": "kin", "heir": "collateral"}},
            {"by": {"kind": "estate", "below": 100}, "rate": 500},
        ],
    }]});
    let section: LeviesSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let tax = section.levies.get("sale-tax").unwrap();
    assert_eq!(tax.event().unwrap().payer, Some(EventPayer::Buyer));
    assert!(tax.due().is_none() && tax.direct().is_none() && tax.apportioned().is_none());
    assert_eq!(
        tax.exemptions[0].by,
        Exempted::Kin {
            heir: HeirKin::Collateral
        }
    );
    for value in [
        json!({"kind": "person-sale", "bond": "slavery"}),
        json!({"kind": "transition", "transition": "manumission"}),
        json!({"kind": "marriage", "status": "serf"}),
        json!({"kind": "admission", "actor_kind": "bakers-guild"}),
        json!({"kind": "enrolment", "hire": "apprenticeship"}),
        json!({"kind": "office", "office": "bishop", "confirmation": true}),
        json!({"kind": "default"}),
        json!({"kind": "succession", "heir": "direct", "tenures": ["fief"]}),
        json!({"kind": "tenant"}),
        json!({"kind": "acquisition", "tenures": ["burgage"]}),
        json!({"kind": "estate"}),
        json!({"kind": "legacy"}),
    ] {
        let occurrence: LevyEvent = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(&occurrence).unwrap(), value);
    }
    for value in [
        json!({"kind": "sum", "amount": 3}),
        json!({"kind": "estate", "rate": 50}),
        json!({"kind": "due", "due": "cens", "rate": 2000}),
        json!({"kind": "revenue", "rate": 1000}),
        json!({"kind": "best-beast", "goods": ["ox"]}),
    ] {
        let rate: EventRate = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(&rate).unwrap(), value);
    }
}

#[test]
fn the_events_of_persons_are_checked() {
    assert_eq!(
        at(json!({"kind": "person-sale", "bond": "nowhere"})),
        failure("event.bond", "there is no bond `nowhere`")
    );
    let mut files = fixture();
    let slavery = &mut files.get_mut("society.json").unwrap()["bonds"][0];
    slavery["powers"] = json!(["bequeath"]);
    slavery["entry"]
        .as_array_mut()
        .unwrap()
        .retain(|entry| entry["kind"] != "sale");
    files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap()
        .retain(|levy| levy["id"] != "slave-sale-tax");
    files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "extra",
            "actor_kind": "crown",
            "base": {"kind": "event", "event": {"kind": "person-sale", "bond": "slavery"}, "rate": {"kind": "sum", "amount": 5}},
            "terms": {"denomination": {"kind": "money"}},
        }));
    assert_eq!(
        load(&files),
        failure(
            "event.bond",
            "no person under `slavery` is sold: its master may not sell, no household sells into \
             it, and the outside world does not buy"
        )
    );
    assert_eq!(
        at(json!({"kind": "transition", "transition": "nowhere"})),
        failure("event.transition", "there is no transition `nowhere`")
    );
    assert_eq!(
        at(json!({"kind": "marriage", "status": "nowhere"})),
        failure("event.status", "there is no status `nowhere`")
    );
    assert_eq!(
        at(json!({"kind": "admission", "actor_kind": "crown"})),
        failure(
            "event.actor_kind",
            "the kind of actor `crown` has no members, so it is not a body"
        )
    );
    assert_eq!(
        at(json!({"kind": "enrolment", "hire": "nowhere"})),
        failure("event.hire", "there is no term of hire `nowhere`")
    );
    assert_eq!(
        at(json!({"kind": "enrolment", "hire": "baker-by-the-day"})),
        failure(
            "event.hire",
            "`baker-by-the-day` gives no premium, so no apprentice is enrolled under it"
        )
    );
    assert_eq!(
        at(json!({"kind": "office", "office": "nowhere"})),
        failure("event.office", "there is no office `nowhere`")
    );
    assert_eq!(
        at(json!({"kind": "office", "office": "bishop", "confirmation": true})),
        failure(
            "event.confirmation",
            "`bishop` is not filled by inheritance with the heir confirmed, so no one is \
             confirmed in it"
        )
    );
    let mut files = fixture();
    let church = files.get_mut("actors.json").unwrap()["actors"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|kind| kind["id"] == "church")
        .unwrap();
    church["offices"][0]["filling"] = json!({"kind": "inheritance", "confirmed": true});
    church["offices"][0]
        .as_object_mut()
        .unwrap()
        .insert("term".to_owned(), json!({"kind": "life"}));
    files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "extra",
            "actor_kind": "church",
            "base": {"kind": "event", "event": {"kind": "office", "office": "bishop", "confirmation": true}, "rate": {"kind": "sum", "amount": 5}},
            "terms": {"denomination": {"kind": "money"}},
        }));
    let confirmed = load(&files);
    assert!(
        !confirmed
            .as_ref()
            .is_err_and(|error| error.contains("levies[extra]")),
        "{confirmed:?}"
    );
}

#[test]
fn the_events_of_holdings_are_checked() {
    assert_eq!(
        at(json!({"kind": "sale", "tenures": ["nowhere"]})),
        failure("event.tenures[0]", "there is no tenure `nowhere`")
    );
    assert_eq!(
        at(json!({"kind": "succession", "tenures": ["fief", "fief"]})),
        failure("event.tenures[1]", "`fief` is given twice")
    );
    assert_eq!(
        at(json!({"kind": "sale", "tenures": ["censive", "fief"]})),
        failure("event.tenures[1]", "`fief`: its holders may never sell")
    );
    assert_eq!(
        at(json!({"kind": "acquisition", "tenures": ["fief", "villeinage"]})),
        failure(
            "event.tenures[1]",
            "`villeinage`: no actor may hold under it"
        )
    );
    assert_eq!(at(json!({"kind": "tenant", "tenures": ["lease"]})), Ok(()));
    assert_eq!(
        at(json!({"kind": "tenant", "tenures": ["freehold"]})),
        failure(
            "event.tenures[0]",
            "`freehold`: its holdings are held of no one, so no one enters one as a tenant"
        )
    );
}

/// Loads the fixture with `change` applied to each tenure, the levies of the kind of event
/// `kind`, the holdings' first refusal and the sale of empty property removed, and a levy
/// `extra` at an event of the kind for any tenure added.
fn every_tenure(kind: &str, change: impl Fn(&mut Value)) -> Result<(), String> {
    let mut files = fixture();
    let holdings = files.get_mut("holdings.json").unwrap();
    for field in ["first_refusal", "empty_property"] {
        holdings.as_object_mut().unwrap().remove(field);
    }
    for tenure in holdings["tenures"].as_array_mut().unwrap() {
        change(tenure);
    }
    let levies = files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap();
    levies.retain(|levy| levy["base"]["event"]["kind"] != kind);
    levies.push(json!({
        "id": "extra",
        "actor_kind": "crown",
        "base": {"kind": "event", "event": {"kind": kind}, "rate": {"kind": "sum", "amount": 5}},
        "terms": {"denomination": {"kind": "money"}},
    }));
    load(&files)
}

#[test]
fn an_event_of_any_holding_needs_a_tenure_it_can_occur_under() {
    assert_eq!(at(json!({"kind": "sale"})), Ok(()));
    assert_eq!(at(json!({"kind": "acquisition"})), Ok(()));
    assert_eq!(at(json!({"kind": "tenant"})), Ok(()));
    assert_eq!(
        every_tenure("sale", |tenure| {
            let tenure = tenure.as_object_mut().unwrap();
            tenure.remove("sale");
            if let Some(rights) = tenure.get_mut("rights") {
                rights.as_object_mut().unwrap().remove("sell");
            }
        }),
        failure(
            "event.tenures",
            "no tenure's holders may sell, so the event never occurs and the levy is never laid"
        )
    );
    assert_eq!(
        every_tenure("acquisition", |tenure| {
            tenure["holders"] = json!([{"kind": "household"}]);
            tenure.as_object_mut().unwrap().remove("sale");
        }),
        failure(
            "event.tenures",
            "no tenure is open to actors, so the event never occurs and the levy is never laid"
        )
    );
    assert_eq!(
        event(
            json!({"event": {"kind": "succession"}, "payer": "seller"}),
            json!({})
        ),
        failure(
            "payer",
            "only a sale has a seller and a buyer to choose between"
        )
    );
    assert_eq!(
        event(
            json!({"event": {"kind": "person-sale", "bond": "slavery"}, "payer": "seller"}),
            json!({})
        ),
        Ok(())
    );
}

#[test]
fn the_rate_is_checked() {
    let estate = json!({"kind": "estate"});
    let sale = json!({"kind": "sale"});
    let person_sale = json!({"kind": "person-sale", "bond": "slavery"});
    assert_eq!(
        rated(estate.clone(), json!({"kind": "sum", "amount": 0}), false),
        failure("rate.amount", "an amount is at least 1")
    );
    let price = json!({"kind": "price", "rate": 50});
    assert_eq!(rated(person_sale.clone(), price.clone(), false), Ok(()));
    assert_eq!(
        rated(person_sale, price.clone(), true),
        failure(
            "rate",
            "a share of the price is in the unit of `slavery`'s price, and the terms are not"
        )
    );
    assert_eq!(
        rated(json!({"kind": "default"}), price.clone(), false),
        failure(
            "rate.kind",
            "only a sale, or a holding passing is charged at this rate, and the event is `default`"
        )
    );
    assert_eq!(
        rated(sale.clone(), json!({"kind": "price", "rate": 1001}), false),
        failure(
            "rate.rate",
            "1001 is too large for a share, which is at most 1000"
        )
    );
    assert_eq!(
        rated(sale.clone(), price.clone(), true),
        failure(
            "rate",
            "a share of a holding's value is in money, and the terms are not"
        )
    );
    let mut files = fixture();
    let holdings = files.get_mut("holdings.json").unwrap();
    for field in ["price", "empty_property"] {
        holdings.as_object_mut().unwrap().remove(field);
    }
    files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap()
        .retain(|levy| levy["base"]["rate"]["kind"] != "price");
    files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "extra",
            "actor_kind": "crown",
            "base": {"kind": "event", "event": {"kind": "tenant"}, "rate": price},
            "terms": {"denomination": {"kind": "money"}},
        }));
    assert_eq!(
        load(&files),
        failure(
            "rate",
            "no price rule gives a holding a value to take a share of"
        )
    );
    assert_eq!(
        rated(sale.clone(), json!({"kind": "estate", "rate": 50}), false),
        failure(
            "rate.kind",
            "only an estate or a legacy passing is charged at this rate, and the event is `sale`"
        )
    );
    assert_eq!(
        rated(
            json!({"kind": "legacy"}),
            json!({"kind": "estate", "rate": 50}),
            true
        ),
        failure(
            "rate",
            "a share of an estate's value is in money, and the terms are not"
        )
    );
    assert_eq!(
        rated(
            json!({"kind": "legacy"}),
            json!({"kind": "estate", "rate": 0}),
            false
        ),
        failure("rate.rate", "a share is at least 1")
    );
}

#[test]
fn a_rate_on_a_due_or_on_revenue_is_checked() {
    let entry = json!({"kind": "tenant", "tenures": ["censive"]});
    let due = |due: &str| json!({"kind": "due", "due": due, "rate": 1000});
    assert_eq!(rated(entry.clone(), due("cens"), false), Ok(()));
    assert_eq!(
        rated(json!({"kind": "estate"}), due("cens"), false),
        failure(
            "rate.kind",
            "only a holding passing is charged at this rate, and the event is `estate`"
        )
    );
    assert_eq!(
        rated(entry.clone(), due("nowhere"), false),
        failure("rate.due", "there is no levy `nowhere`")
    );
    assert_eq!(
        rated(entry.clone(), due("aid"), false),
        failure("rate.due", "`aid` is not a due, a levy on a holding")
    );
    assert_eq!(
        rated(json!({"kind": "tenant"}), due("cens"), false),
        failure(
            "rate.due",
            "`cens` is charged only on holdings of `censive`, and the event is not only of them"
        )
    );
    assert_eq!(
        rated(
            entry.clone(),
            json!({"kind": "due", "due": "cens", "rate": 1_000_001}),
            false
        ),
        failure(
            "rate.rate",
            "1000001 is too large for a rate, which is at most 1000000"
        )
    );
    assert_eq!(
        rated(entry.clone(), due("tithe"), false),
        failure(
            "rate",
            "a rate on `tithe` is in its unit, and `tithe` is not owed in the terms' \
             denomination on every kind of land"
        )
    );
    let mut files = fixture();
    let levies = files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap();
    levies.retain(|levy| !["lods", "entry-fine"].contains(&levy["id"].as_str().unwrap()));
    let cens = levies.iter_mut().find(|levy| levy["id"] == "cens").unwrap();
    cens["base"]["land_terms"] =
        json!([{"land": "arable", "terms": {"denomination": {"kind": "good", "good": "wheat"}}}]);
    levies.push(json!({
        "id": "extra",
        "actor_kind": "crown",
        "base": {"kind": "event", "event": entry.clone(), "rate": due("cens")},
        "terms": {"denomination": {"kind": "money"}},
    }));
    assert_eq!(
        load(&files),
        failure(
            "rate",
            "a rate on `cens` is in its unit, and `cens` is not owed in the terms' denomination \
             on every kind of land"
        )
    );
    let revenue = json!({"kind": "revenue", "rate": 1000});
    assert_eq!(
        rated(json!({"kind": "legacy"}), revenue.clone(), false),
        failure(
            "rate.kind",
            "only a holding passing is charged at this rate, and the event is `legacy`"
        )
    );
    assert_eq!(
        rated(entry.clone(), json!({"kind": "revenue", "rate": 0}), false),
        failure("rate.rate", "a rate is at least 1")
    );
    assert_eq!(
        rated(entry, revenue, true),
        failure(
            "rate",
            "a rate on a holding's revenue is in money, and the terms are not"
        )
    );
}

#[test]
fn a_best_beast_is_checked() {
    let succession = json!({"kind": "succession"});
    let beast = |goods: Value| json!({"kind": "best-beast", "goods": goods});
    assert_eq!(
        rated(json!({"kind": "sale"}), beast(json!(["ox"])), false),
        failure(
            "rate.kind",
            "only a succession or an estate passing is charged at this rate, and the event is \
             `sale`"
        )
    );
    assert_eq!(
        rated(succession.clone(), beast(json!([])), false),
        failure("rate.goods", "it gives no good")
    );
    assert_eq!(
        rated(succession.clone(), beast(json!(["ox", "ox"])), false),
        failure("rate.goods[1]", "`ox` is given twice")
    );
    assert_eq!(
        rated(succession.clone(), beast(json!(["nowhere"])), false),
        failure("rate.goods[0]", "there is no good `nowhere`")
    );
    assert_eq!(
        rated(succession.clone(), beast(json!(["wheat"])), false),
        failure("rate.goods[0]", "`wheat` is not livestock")
    );
    assert_eq!(
        rated(succession, beast(json!(["sheep"])), true),
        failure(
            "rate",
            "the value of a head is in money, and the terms are not"
        )
    );
}

#[test]
fn exemptions_by_kinship_and_estate_are_checked() {
    let kin = |heir: &str| json!({"by": {"kind": "kin", "heir": heir}});
    let exempt = |occurrence: Value, exemptions: Value| {
        event(
            json!({"event": occurrence}),
            json!({"exemptions": exemptions}),
        )
    };
    let only_passing = Err(
        "levies.json: levies[extra].exemptions[0].by.kind: only a levy on a succession or an \
         estate passing is charged on heirs and estates"
            .to_owned(),
    );
    assert_eq!(
        exempt(json!({"kind": "sale"}), json!([kin("direct")])),
        only_passing
    );
    assert_eq!(
        exempt(
            json!({"kind": "legacy"}),
            json!([{"by": {"kind": "estate", "below": 100}}])
        ),
        only_passing
    );
    assert_eq!(
        exempt(
            json!({"kind": "estate"}),
            json!([{"by": {"kind": "estate", "below": 0}}])
        ),
        Err(
            "levies.json: levies[extra].exemptions[0].by.below: an amount is at least 1".to_owned()
        )
    );
    assert_eq!(
        exempt(
            json!({"kind": "estate"}),
            json!([{"by": {"kind": "estate", "below": 100}}, {"by": {"kind": "estate", "below": 200}}])
        ),
        Err(
            "levies.json: levies[extra].exemptions[1].by: an earlier exemption applies to some \
             of the same persons"
                .to_owned()
        )
    );
    assert_eq!(
        exempt(
            json!({"kind": "succession", "heir": "collateral"}),
            json!([kin("collateral")])
        ),
        Ok(())
    );
    assert_eq!(
        exempt(
            json!({"kind": "succession", "heir": "collateral"}),
            json!([kin("direct")])
        ),
        Err(
            "levies.json: levies[extra].exemptions[0].by.heir: the levy is charged on other \
             heirs only, so the exemption applies to none"
                .to_owned()
        )
    );
    let mut files = fixture();
    let obligation = &mut files.get_mut("work.json").unwrap()["labour_obligations"][0];
    obligation["exemptions"] = json!([kin("direct")]);
    let refused = load(&files);
    assert!(
        refused.as_ref().is_err_and(|error| error
            .contains("exemptions[0].by.kind: only a levy on a succession or an estate passing")),
        "{refused:?}"
    );
}
