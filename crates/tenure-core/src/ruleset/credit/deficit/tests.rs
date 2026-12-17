use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with_more};

/// A deficit rule `extra` for the funds of the commune, with the steps `steps`.
fn extra(steps: Value) -> Result<(), String> {
    ruled("commune", steps)
}

/// A deficit rule `extra` for the funds of `actor_kind`, with the steps `steps`, followed by a
/// fund `extra` of `actor_kind` if it is declared.
fn ruled(actor_kind: &str, steps: Value) -> Result<(), String> {
    let mut files = fixture();
    files.get_mut("credit.json").unwrap()["deficits"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "extra", "actor_kind": actor_kind, "steps": steps}));
    let kinds = files.get_mut("actors.json").unwrap()["actors"]
        .as_array_mut()
        .unwrap();
    if let Some(kind) = kinds.iter_mut().find(|kind| kind["id"] == actor_kind) {
        kind["funds"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "extra", "deficit": "extra"}));
    }
    load(&files)
}

/// A deficit rule `extra` for the funds of the commune with the one step `step`.
fn one(step: Value) -> Result<(), String> {
    extra(json!([step]))
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("credit.json: deficits[extra].{field}: {message}"))
}

#[test]
fn a_rule_reads_and_writes_every_step() {
    let json = json!({
        "id": "every",
        "actor_kind": "commune",
        "steps": [
            {"kind": "reserve"},
            {"kind": "transfer", "fund": "granary"},
            {"kind": "charges"},
            {"kind": "places"},
            {"kind": "upkeep"},
            {"kind": "stock"},
            {"kind": "short"},
            {"kind": "purchases"},
            {"kind": "press", "default": "distraint"},
            {"kind": "officers"},
            {"kind": "rates", "tables": ["lords-rates"]},
            {"kind": "levy", "levies": ["subsidy"]},
            {"kind": "borrow", "loans": ["forced-loan"]},
            {"kind": "status", "status": "burgess", "yearly": 4},
            {"kind": "holdings"},
            {"kind": "arrears"},
            {"kind": "draw"},
            {"kind": "remit"},
        ],
    });
    let rule: DeficitRule = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&rule).unwrap(), json);
    let kinds: Vec<_> = rule.steps.iter().map(DeficitStep::kind).collect();
    assert_eq!(
        kinds,
        [
            "reserve",
            "transfer",
            "charges",
            "places",
            "upkeep",
            "stock",
            "short",
            "purchases",
            "press",
            "officers",
            "rates",
            "levy",
            "borrow",
            "status",
            "holdings",
            "arrears",
            "draw",
            "remit"
        ]
    );
    let id = |text: &str| Id::new(text).unwrap();
    assert!(rule.has_step("stock"));
    assert!(!rule.has_step("nowhere"));
    assert!(rule.borrows_under(&id("forced-loan")));
    assert!(!rule.borrows_under(&id("rente")));
    assert!(rule.lays(&id("subsidy")));
    assert!(!rule.lays(&id("tallage")));
    assert!(rule.raises(&id("lords-rates")));
    assert!(!rule.raises(&id("other")));
}

#[test]
fn the_fixture_rules_load() {
    let files = fixture();
    assert_eq!(
        files["credit.json"]["deficits"].as_array().unwrap().len(),
        5
    );
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn the_kind_of_actor_and_the_steps_are_checked() {
    assert_eq!(
        ruled("nowhere", json!([{"kind": "remit"}])),
        failure("actor_kind", "there is no kind of actor `nowhere`")
    );
    assert_eq!(extra(json!([])), failure("steps", "it gives no step"));
    assert_eq!(
        extra(json!([{"kind": "remit"}, {"kind": "draw"}, {"kind": "remit"}])),
        failure("steps[2]", "a `remit` step is given twice")
    );
    assert_eq!(
        extra(json!([
            {"kind": "reserve"},
            {"kind": "charges"},
            {"kind": "places"},
            {"kind": "upkeep"},
            {"kind": "short"},
            {"kind": "purchases"},
            {"kind": "officers"},
            {"kind": "holdings"},
            {"kind": "arrears"},
            {"kind": "draw"},
            {"kind": "remit"},
        ])),
        Ok(())
    );
}

#[test]
fn a_fund_borrows_from_its_own_actor_and_sells_its_own_stock() {
    assert_eq!(
        one(json!({"kind": "transfer", "fund": "nowhere"})),
        failure(
            "steps[0].fund",
            "the kind of actor `commune` has no fund `nowhere`"
        )
    );
    assert_eq!(one(json!({"kind": "transfer", "fund": "granary"})), Ok(()));
    assert_eq!(
        one(json!({"kind": "stock"})),
        failure(
            "steps[0]",
            "`extra` follows the rule and owns no stock under a rule that sells at recourse"
        )
    );
    // Each fund that follows a rule with a `stock` step owns stock, not just some fund of its
    // kind: the granary does, the chamber does not.
    let mut files = fixture();
    files.get_mut("credit.json").unwrap()["deficits"][0]["steps"]
        .as_array_mut()
        .unwrap()
        .push(json!({"kind": "stock"}));
    assert_eq!(
        load(&files),
        Err(
            "credit.json: deficits[town-recourse].steps[7]: `chamber` follows the rule and owns \
             no stock under a rule that sells at recourse"
                .to_owned()
        )
    );
}

#[test]
fn a_rule_is_followed_by_some_fund_and_not_one_it_transfers_from() {
    assert_eq!(
        with_more(
            "credit.json",
            "/deficits",
            json!({"id": "extra", "actor_kind": "commune", "steps": [{"kind": "remit"}]}),
        ),
        failure("id", "no fund of `commune` follows the rule")
    );
    // The granary would borrow from itself.
    let mut files = fixture();
    files.get_mut("credit.json").unwrap()["deficits"][4]["steps"]
        .as_array_mut()
        .unwrap()
        .push(json!({"kind": "transfer", "fund": "granary"}));
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[commune].funds[granary].deficit: `granary-recourse` has a \
             `transfer` step from the fund itself"
                .to_owned()
        )
    );
}

#[test]
fn a_fund_presses_under_a_rule_and_sells_a_status() {
    assert_eq!(
        one(json!({"kind": "press", "default": "nowhere"})),
        failure("steps[0].default", "there is no rule of default `nowhere`")
    );
    assert_eq!(
        one(json!({"kind": "status", "status": "nowhere", "yearly": 1})),
        failure("steps[0].status", "there is no status `nowhere`")
    );
    assert_eq!(
        one(json!({"kind": "status", "status": "burgess", "yearly": 0})),
        failure("steps[0].yearly", "a yearly number is at least 1")
    );
}

#[test]
fn rates_are_raised_only_on_the_poster_s_own_bounded_tables() {
    let raised = |actor_kind: &str, tables: Value| {
        ruled(actor_kind, json!([{"kind": "rates", "tables": tables}]))
    };
    assert_eq!(
        raised("lord", json!([])),
        failure("steps[0].tables", "it gives no rate table")
    );
    assert_eq!(
        raised("lord", json!(["lords-rates", "lords-rates"])),
        failure("steps[0].tables[1]", "`lords-rates` is given twice")
    );
    assert_eq!(
        raised("lord", json!(["nowhere"])),
        failure("steps[0].tables[0]", "there is no rate table `nowhere`")
    );
    assert_eq!(
        raised("commune", json!(["lords-rates"])),
        failure(
            "steps[0].tables[0]",
            "`lords-rates` is not posted by `commune`"
        )
    );
    assert_eq!(raised("lord", json!(["lords-rates"])), Ok(()));
    // Without bounds, the poster revises no rate.
    let mut files = fixture();
    files.get_mut("money.json").unwrap()["rate_tables"]["tables"][0]["entries"][0]
        .as_object_mut()
        .unwrap()
        .remove("bounds");
    assert_eq!(
        load(&files),
        Err(
            "credit.json: deficits[lord-recourse].steps[0].tables[0]: `lords-rates` has no entry \
             with bounds, so no rate is raised"
                .to_owned()
        )
    );
}

#[test]
fn levies_and_loans_are_the_actor_s_own_at_a_deficit() {
    assert_eq!(
        one(json!({"kind": "levy", "levies": []})),
        failure("steps[0].levies", "it gives no levy")
    );
    assert_eq!(
        one(json!({"kind": "levy", "levies": ["nowhere"]})),
        failure("steps[0].levies[0]", "there is no levy `nowhere`")
    );
    assert_eq!(
        one(json!({"kind": "levy", "levies": ["subsidy"]})),
        failure("steps[0].levies[0]", "`subsidy` is not laid by `commune`")
    );
    assert_eq!(
        one(json!({"kind": "levy", "levies": ["tallage"]})),
        failure(
            "steps[0].levies[0]",
            "`tallage` is not laid on the occasion of a deficit"
        )
    );
    // A levy paid to another goes nowhere near the fund.
    let mut files = fixture();
    let levies = files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap();
    let subsidy = levies
        .iter_mut()
        .find(|levy| levy["id"] == "subsidy")
        .unwrap();
    subsidy["payee"] = json!({"kind": "household"});
    assert_eq!(
        load(&files),
        Err(
            "credit.json: deficits[crown-recourse].steps[0].levies[0]: `subsidy` is paid to a \
             payee other than `crown`"
                .to_owned()
        )
    );
    assert_eq!(
        one(json!({"kind": "borrow", "loans": []})),
        failure("steps[0].loans", "it gives no kind of loan")
    );
    assert_eq!(
        one(json!({"kind": "borrow", "loans": ["nowhere"]})),
        failure("steps[0].loans[0]", "there is no kind of loan `nowhere`")
    );
    assert_eq!(
        one(json!({"kind": "borrow", "loans": ["rente"]})),
        failure(
            "steps[0].loans[0]",
            "`rente` is not borrowed by `commune` under a deficit rule"
        )
    );
    assert_eq!(
        one(json!({"kind": "borrow", "loans": ["forced-loan"]})),
        Ok(())
    );
}
