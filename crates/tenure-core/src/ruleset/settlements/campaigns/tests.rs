use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load, with};

fn siege(field: &str, value: Value) -> String {
    with("settlements.json", &format!("/campaigns/0/{field}"), value).unwrap_err()
}

#[test]
fn a_campaign_needs_a_way_to_start_and_positive_days_and_bounds_its_losses() {
    let mut files = fixture();
    assert_eq!(load(&files), Ok(()));
    let campaign = &mut files.get_mut("settlements.json").unwrap()["campaigns"][0];
    campaign.as_object_mut().unwrap().remove("chance");
    campaign["command"] = json!(false);
    assert_eq!(
        load(&files),
        Err("settlements.json: campaigns[siege].dates: the campaign has no way to start".into())
    );
    for (pointer, value, field) in [
        ("season", json!("nowhere"), "season"),
        ("chance", json!(1001), "chance"),
        ("days", json!(0), "days"),
        ("captured", json!(1001), "captured"),
        (
            "defeat/death_multiplier",
            json!(999),
            "defeat.death_multiplier",
        ),
    ] {
        assert!(
            siege(pointer, value)
                .starts_with(&format!("settlements.json: campaigns[siege].{field}:"))
        );
    }
}

#[test]
fn a_campaign_checks_what_it_calls_on_and_returns() {
    for (pointer, value, field) in [
        (
            "service/0/obligation",
            json!("watch"),
            "service[0].obligation",
        ),
        ("service/0/group", json!("nowhere"), "service[0].group"),
        ("service/0/status", json!("nowhere"), "service[0].status"),
        ("service/0/share", json!(0), "service[0].share"),
        ("units/0", json!("nowhere"), "units[0]"),
        ("capital/0/good", json!("wheat"), "capital[0].good"),
        (
            "rations/0/source",
            json!({"kind": "pay", "after_days": 40}),
            "rations[0].source.after_days",
        ),
        (
            "rations/1/source/purchase",
            json!("ale-quota"),
            "rations[1].source.purchase",
        ),
        (
            "returns/captives/per_hundred",
            json!(0),
            "returns.captives.per_hundred",
        ),
        (
            "returns/actor_plunder/0/amount",
            json!(0),
            "returns.actor_plunder[0].amount",
        ),
        (
            "returns/transitions/0",
            json!("ennoblement"),
            "returns.transitions[0]",
        ),
        ("returns/grants/0", json!("nowhere"), "returns.grants[0]"),
    ] {
        assert!(
            siege(pointer, value)
                .starts_with(&format!("settlements.json: campaigns[siege].{field}:"))
        );
    }
    let mut files = fixture();
    files.get_mut("settlements.json").unwrap()["campaigns"][0]["returns"]["remittance"] =
        json!({"kind": "begin", "remittance": "host-service"});
    assert!(
        load(&files)
            .unwrap_err()
            .starts_with("settlements.json: campaigns[siege].returns.remittance.remittance:")
    );
}

#[test]
fn an_armed_service_duty_of_keep_loads_without_a_campaign_call() {
    let mut files = fixture();
    files.get_mut("work.json").unwrap()["labour_obligations"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "host-ox",
            "source": {"kind": "holding", "tenure": "fief"},
            "base": {"kind": "household"},
            "creditor": {"kind": "actor", "actor_kind": "crown"},
            "use": {"kind": "armed-service"},
            "keep": {"good": "ox", "heads": 1}
        }));
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn a_campaign_purchase_needs_an_institutional_supply_to_deliver_to_it() {
    let mut files = fixture();
    let purchase = files.get_mut("levies.json").unwrap()["compulsions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|purchase| purchase["id"] == "host-rye")
        .unwrap();
    purchase["delivery"] = json!({"place": {"kind": "institution"}, "carriage": "actor"});
    assert_eq!(
        load(&files),
        Err("levies.json: compulsions[host-rye].delivery.place.kind: only goods bought for an institutional household's need are delivered to it".into())
    );
}

#[test]
fn earlier_sections_resolve_campaign_periods_and_require_campaigns_for_service_and_returns() {
    assert_eq!(
        with(
            "levies.json",
            "/compulsions/5/during/campaign",
            json!("missing")
        ),
        Err(
            "levies.json: compulsions[ale-quota].during.campaign: there is no campaign `missing`"
                .into()
        )
    );
    assert_eq!(
        siege("service", json!([])),
        "work.json: labour_obligations[host].use: no campaign calls on this armed-service obligation"
    );
    assert_eq!(
        siege("returns/captives", Value::Null),
        "society.json: bonds[slavery].entry: no campaign returns captives under this bond"
    );
    assert_eq!(
        siege("returns/transitions", json!([])),
        "society.json: transitions[valour].prompt: no campaign gives this transition"
    );
    assert_eq!(
        siege(
            "rations",
            json!([{"good":"wheat","quantity":1000,"source":{"kind":"household"}}])
        ),
        "levies.json: compulsions[host-rye].quantity.kind: the campaign names no ration supplied by this purchase"
    );
    let mut files = fixture();
    files.get_mut("society.json").unwrap()["bonds"][0]["entry"]
        .as_array_mut()
        .unwrap()
        .pop();
    files.get_mut("settlements.json").unwrap()["campaigns"][0]["returns"]["captives"] = Value::Null;
    assert_eq!(
        load(&files),
        Err("society.json: transitions[valour].prompt.captives: no campaign giving this transition returns captives".into())
    );
}
