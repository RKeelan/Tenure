use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with_more};

/// A recourse list `extra` for the poor, with the steps `steps` and then arrears and leaving.
fn extra(steps: Value) -> Result<(), String> {
    let mut steps = steps.as_array().unwrap().clone();
    steps.push(json!({"kind": "arrears", "order": ["dues"]}));
    steps.push(json!({"kind": "leave"}));
    listed(json!(["poor"]), json!(steps))
}

/// A recourse list `extra` for the classes `classes`, with the steps `steps`.
fn listed(classes: Value, steps: Value) -> Result<(), String> {
    with_more(
        "credit.json",
        "/recourse",
        json!({"id": "extra", "classes": classes, "steps": steps}),
    )
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("credit.json: recourse[extra].{field}: {message}"))
}

#[test]
fn a_list_reads_and_writes_every_step() {
    let json = json!({
        "id": "every",
        "classes": ["smallholder"],
        "steps": [
            {"kind": "reserve", "threshold": {"kind": "food", "days": 60}},
            {"kind": "stock"},
            {"kind": "rungs"},
            {"kind": "borrow", "loans": ["seed-from-the-barn"]},
            {"kind": "pledge", "loans": ["seed-corn"]},
            {"kind": "hire", "term": "servant-by-year"},
            {"kind": "holding", "part": true},
            {"kind": "bind", "bonds": ["slavery"]},
            {"kind": "dwelling"},
            {"kind": "arrears", "order": ["dues", "levies", "loans", "labour"]},
            {"kind": "leave", "struck_out": 10, "threshold": {"kind": "arrears", "terms": 2}},
        ],
    });
    let list: Recourse = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&list).unwrap(), json);
    let kinds: Vec<_> = list.steps.iter().map(RecourseStep::kind).collect();
    assert_eq!(kinds, STEPS);
    let thresholds = list
        .steps
        .iter()
        .filter(|step| step.threshold().is_some())
        .count();
    assert_eq!(thresholds, 2);
    let id = |text: &str| Id::new(text).unwrap();
    assert!(list.has_step("bind"));
    assert!(list.borrows_under(&id("seed-corn")));
    assert!(list.borrows_under(&id("seed-from-the-barn")));
    assert!(!list.borrows_under(&id("rente")));
    assert!(list.binds_under(&id("slavery")));
    assert!(!list.binds_under(&id("serfdom")));
}

#[test]
fn the_fixture_lists_load() {
    let files = fixture();
    let lists = &files["credit.json"]["recourse"];
    assert_eq!(lists.as_array().unwrap().len(), 3);
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn the_classes_and_the_order_of_steps_are_checked() {
    assert_eq!(
        listed(json!([]), json!([])),
        failure("classes", "no class follows it")
    );
    assert_eq!(
        listed(json!(["poor", "poor"]), json!([])),
        failure("classes[1]", "`poor` is given twice")
    );
    assert_eq!(
        listed(json!(["nowhere"]), json!([])),
        failure("classes[0]", "there is no class `nowhere`")
    );
    let unended = "the steps do not end with `arrears` and then `leave`, the design's own sequence";
    assert_eq!(
        listed(json!(["poor"]), json!([])),
        failure("steps", unended)
    );
    assert_eq!(
        listed(
            json!(["poor"]),
            json!([{"kind": "leave"}, {"kind": "arrears", "order": ["dues"]}])
        ),
        failure("steps", unended)
    );
    assert_eq!(
        extra(json!([{"kind": "rungs"}, {"kind": "rungs"}])),
        failure("steps[1]", "a `rungs` step is given twice")
    );
    assert_eq!(
        extra(json!([{"kind": "rungs"}, {"kind": "dwelling"}])),
        Ok(())
    );
    // A class follows one list.
    assert_eq!(
        listed(
            json!(["poor", "labourer"]),
            json!([{"kind": "arrears", "order": ["dues"]}, {"kind": "leave"}])
        ),
        Err(
            "credit.json: recourse[extra].classes[1]: `labourer` follows the recourse list \
             `labourers` already"
                .to_owned()
        )
    );
}

#[test]
fn thresholds_and_the_steps_of_the_design_are_checked() {
    assert_eq!(
        extra(json!([{"kind": "rungs", "threshold": {"kind": "food", "days": 0}}])),
        failure("steps[0].threshold.days", "a number of days is at least 1")
    );
    assert_eq!(
        extra(json!([{"kind": "rungs", "threshold": {"kind": "arrears", "terms": 0}}])),
        failure(
            "steps[0].threshold.terms",
            "a number of terms is at least 1"
        )
    );
    let ended = |arrears: Value, leave: Value| listed(json!(["poor"]), json!([arrears, leave]));
    assert_eq!(
        ended(
            json!({"kind": "arrears", "order": []}),
            json!({"kind": "leave"})
        ),
        failure("steps[0].order", "it gives no kind of obligation")
    );
    assert_eq!(
        ended(
            json!({"kind": "arrears", "order": ["dues", "loans", "dues"]}),
            json!({"kind": "leave"})
        ),
        failure("steps[0].order[2]", "it is given twice")
    );
    assert_eq!(
        ended(
            json!({"kind": "arrears", "order": ["dues"]}),
            json!({"kind": "leave", "struck_out": 0})
        ),
        failure("steps[1].struck_out", "a number of years is at least 1")
    );
}

#[test]
fn stock_is_drawn_and_sold_only_under_the_class_s_rules() {
    assert_eq!(
        extra(json!([{"kind": "reserve"}])),
        failure(
            "steps[0].kind",
            "`poor` keeps no reserve under a stockholding rule"
        )
    );
    assert_eq!(
        extra(json!([{"kind": "stock"}])),
        failure(
            "steps[0].kind",
            "`poor` sells no stock at recourse under a stockholding rule"
        )
    );
}

#[test]
fn loans_are_borrowed_at_recourse_by_every_class_with_or_without_security() {
    let borrow = |kind: &str, loans: Value| extra(json!([{"kind": kind, "loans": loans}]));
    assert_eq!(
        borrow("borrow", json!([])),
        failure("steps[0].loans", "it gives no kind of loan")
    );
    assert_eq!(
        borrow("borrow", json!(["rente", "rente"])),
        failure("steps[0].loans[1]", "`rente` is given twice")
    );
    assert_eq!(
        borrow("borrow", json!(["nowhere"])),
        failure("steps[0].loans[0]", "there is no kind of loan `nowhere`")
    );
    assert_eq!(
        borrow("borrow", json!(["rente"])),
        failure(
            "steps[0].loans[0]",
            "`rente` is not borrowed by households at their recourse"
        )
    );
    assert_eq!(
        borrow("borrow", json!(["seed-from-the-barn"])),
        failure(
            "steps[0].loans[0]",
            "`poor` does not borrow under `seed-from-the-barn` at its recourse"
        )
    );
    // The poor borrow under the barn's seed and the seed corn too.
    let mut files = fixture();
    let credit = files.get_mut("credit.json").unwrap();
    for loan in credit["loans"].as_array_mut().unwrap() {
        if ["seed-from-the-barn", "seed-corn"].contains(&loan["id"].as_str().unwrap()) {
            loan["borrower"]["classes"]
                .as_array_mut()
                .unwrap()
                .push(json!("poor"));
        }
    }
    let poor = |steps: Value| {
        let mut files = files.clone();
        files.get_mut("credit.json").unwrap()["recourse"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "extra", "classes": ["poor"], "steps": steps}));
        load(&files)
    };
    let ended =
        |step: Value| json!([step, {"kind": "arrears", "order": ["dues"]}, {"kind": "leave"}]);
    assert_eq!(
        poor(ended(json!({"kind": "borrow", "loans": ["seed-corn"]}))),
        failure(
            "steps[0].loans[0]",
            "`seed-corn` is secured, so it is borrowed at the `pledge` step"
        )
    );
    assert_eq!(
        poor(ended(
            json!({"kind": "pledge", "loans": ["seed-from-the-barn"]})
        )),
        failure(
            "steps[0].loans[0]",
            "`seed-from-the-barn` has no security, so it is borrowed at the `borrow` step"
        )
    );
    // A class that borrows at its recourse names the kind of loan at a step.
    assert_eq!(
        poor(ended(json!({"kind": "pledge", "loans": ["seed-corn"]}))),
        Err(
            "credit.json: loans[seed-from-the-barn].borrower.classes[1]: the recourse of `poor` \
             has no `borrow` or `pledge` step that names `seed-from-the-barn`, so its households \
             never borrow under it"
                .to_owned()
        )
    );
    assert_eq!(
        poor(json!([
            {"kind": "borrow", "loans": ["seed-from-the-barn"]},
            {"kind": "pledge", "loans": ["seed-corn"]},
            {"kind": "arrears", "order": ["dues"]},
            {"kind": "leave"},
        ])),
        Ok(())
    );
}

#[test]
fn a_member_is_hired_out_or_bound_and_a_holding_sold_where_the_rules_allow() {
    assert_eq!(
        extra(json!([{"kind": "hire", "term": "nowhere"}])),
        failure("steps[0].term", "there is no term of hire `nowhere`")
    );
    assert_eq!(
        extra(json!([{"kind": "hire", "term": "porterage"}])),
        failure(
            "steps[0].term",
            "`porterage` pays no advance to the household that sends the worker"
        )
    );
    assert_eq!(
        extra(json!([{"kind": "hire", "term": "servant-by-year"}])),
        Ok(())
    );
    assert_eq!(
        extra(json!([{"kind": "bind", "bonds": []}])),
        failure("steps[0].bonds", "it gives no bond")
    );
    assert_eq!(
        extra(json!([{"kind": "bind", "bonds": ["slavery", "slavery"]}])),
        failure("steps[0].bonds[1]", "`slavery` is given twice")
    );
    assert_eq!(
        extra(json!([{"kind": "bind", "bonds": ["nowhere"]}])),
        failure("steps[0].bonds[0]", "there is no bond `nowhere`")
    );
    assert_eq!(
        extra(json!([{"kind": "holding"}, {"kind": "bind", "bonds": ["slavery"]}])),
        Ok(())
    );
    // Slavery is no longer entered by sale, so no household sells a person into it.
    let mut files = fixture();
    files.get_mut("society.json").unwrap()["bonds"][0]["entry"]
        .as_array_mut()
        .unwrap()
        .retain(|entry| entry["kind"] != "sale");
    assert_eq!(
        load(&files),
        Err(
            "credit.json: recourse[labourers].steps[1].bonds[0]: no one enters `slavery` by sale"
                .to_owned()
        )
    );
    // Without the right to sell, and so without first refusal or a fine on sales, neither a
    // holding nor a part of one is sold, except under a tenure that only actors hold.
    let mut files = fixture();
    for tenure in files.get_mut("holdings.json").unwrap()["tenures"]
        .as_array_mut()
        .unwrap()
    {
        if let Some(rights) = tenure.get_mut("rights") {
            rights.as_object_mut().unwrap().remove("sell");
        }
        if let Some(tenure) = tenure.as_object_mut() {
            tenure.remove("sale");
        }
    }
    files.get_mut("holdings.json").unwrap()["tenures"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "abbey-land",
            "holders": [{"kind": "actor"}],
            "objects": ["land"],
            "superior": {"kind": "none"},
            "term": {"kind": "heritable"},
            "rights": {"sell": true, "divide": {}},
        }));
    let holdings = files.get_mut("holdings.json").unwrap();
    for field in ["first_refusal", "empty_property"] {
        holdings.as_object_mut().unwrap().remove(field);
    }
    files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap()
        .retain(|levy| levy["id"] != "sale-fine");
    let field = "credit.json: recourse[smallholders].steps[6]";
    assert_eq!(
        load(&files),
        Err(format!(
            "{field}.part: no tenure that households may hold lets its holders sell and divide a \
             holding, so no part is sold"
        ))
    );
    files.get_mut("credit.json").unwrap()["recourse"][0]["steps"][6] = json!({"kind": "holding"});
    assert_eq!(
        load(&files),
        Err(format!(
            "{field}.kind: no tenure that households may hold lets its holders sell, so no holding \
             is sold"
        ))
    );
}
