use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with_more};

/// A rule of default `extra`, after `after`, with the steps `steps`.
fn extra(after: Value, steps: Value) -> Result<(), String> {
    with_more(
        "credit.json",
        "/defaults",
        json!({"id": "extra", "after": after, "steps": steps}),
    )
}

/// A rule of default `extra`, thirty days after, with the one step `step`.
fn one(step: Value) -> Result<(), String> {
    extra(json!({"kind": "days", "days": 30}), json!([step]))
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("credit.json: defaults[extra].{field}: {message}"))
}

#[test]
fn a_rule_reads_and_writes_every_step() {
    let json = json!({
        "id": "every",
        "after": {"kind": "terms", "terms": 2},
        "steps": [
            {"kind": "penalty", "share": 100},
            {"kind": "guarantors"},
            {"kind": "seizure", "holdings": true, "valuation": 800},
            {"kind": "keep", "excess": true},
            {"kind": "service", "bond": "slavery"},
            {"kind": "eviction"},
            {"kind": "nothing"},
        ],
    });
    let rule: DefaultRule = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&rule).unwrap(), json);
    let kinds: Vec<_> = rule.steps.iter().map(DefaultStep::kind).collect();
    assert_eq!(
        kinds,
        [
            "penalty",
            "guarantors",
            "seizure",
            "keep",
            "service",
            "eviction",
            "nothing"
        ]
    );
    let id = |text: &str| Id::new(text).unwrap();
    assert!(rule.seizes_holdings());
    assert!(rule.serves_under(&id("slavery")));
    assert!(!rule.serves_under(&id("serfdom")));
    assert_eq!(rule.step_of(&["keep", "eviction"]).unwrap().0, 3);
    assert!(rule.step_of(&["none"]).is_none());
    let days: DefaultAfter = serde_json::from_value(json!({"kind": "days", "days": 30})).unwrap();
    assert!(matches!(days, DefaultAfter::Days { days } if days.get() == 30));
}

#[test]
fn the_delay_and_the_steps_are_checked() {
    assert_eq!(
        extra(
            json!({"kind": "days", "days": 0}),
            json!([{"kind": "nothing"}])
        ),
        failure("after.days", "a number of days is at least 1")
    );
    assert_eq!(
        extra(
            json!({"kind": "terms", "terms": 0}),
            json!([{"kind": "nothing"}])
        ),
        failure("after.terms", "a number of terms is at least 1")
    );
    assert_eq!(
        extra(json!({"kind": "terms", "terms": 1}), json!([])),
        failure("steps", "it gives no step")
    );
    assert_eq!(
        extra(
            json!({"kind": "days", "days": 1}),
            json!([{"kind": "penalty", "share": 10}, {"kind": "penalty", "share": 20}])
        ),
        failure("steps[1]", "a `penalty` step is given twice")
    );
    // A debtor who cannot be compelled is subject to nothing else, before or after.
    let alone = failure(
        "steps[1]",
        "a debtor who cannot be compelled is subject to no other step",
    );
    assert_eq!(
        extra(
            json!({"kind": "days", "days": 1}),
            json!([{"kind": "guarantors"}, {"kind": "nothing"}])
        ),
        alone
    );
    assert_eq!(
        extra(
            json!({"kind": "days", "days": 1}),
            json!([{"kind": "nothing"}, {"kind": "guarantors"}])
        ),
        failure(
            "steps[0]",
            "a debtor who cannot be compelled is subject to no other step"
        )
    );
}

#[test]
fn each_step_is_checked() {
    assert_eq!(
        one(json!({"kind": "penalty", "share": 0})),
        failure("steps[0].share", "a share is at least 1")
    );
    assert_eq!(
        one(json!({"kind": "penalty", "share": 1001})),
        failure(
            "steps[0].share",
            "1001 is too large for a share, which is at most 1000"
        )
    );
    assert_eq!(
        one(json!({"kind": "seizure", "valuation": 0})),
        failure("steps[0].valuation", "a share is at least 1")
    );
    assert_eq!(
        one(json!({"kind": "service", "bond": "nowhere"})),
        failure("steps[0].bond", "there is no bond `nowhere`")
    );
    assert_eq!(one(json!({"kind": "eviction"})), Ok(()));
    // Slavery is no longer entered by default, so no one is taken into it for a debt.
    let mut files = fixture();
    files.get_mut("society.json").unwrap()["bonds"][0]["entry"]
        .as_array_mut()
        .unwrap()
        .retain(|entry| entry["kind"] != "default");
    assert_eq!(
        load(&files),
        Err(
            "credit.json: defaults[foreclosure].steps[3].bond: no one enters `slavery` by default"
                .to_owned()
        )
    );
    // Without a seizable tenure, no rule seizes a holding.
    let mut files = fixture();
    for tenure in files.get_mut("holdings.json").unwrap()["tenures"]
        .as_array_mut()
        .unwrap()
    {
        if let Some(rights) = tenure.get_mut("rights") {
            rights.as_object_mut().unwrap().remove("seizable");
        }
    }
    assert_eq!(
        load(&files),
        Err(
            "credit.json: defaults[distraint].steps[1].holdings: no tenure's holdings may be \
             seized, so no holding is seized"
                .to_owned()
        )
    );
}
