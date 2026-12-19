use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load, with};

#[test]
fn fire_reads_the_field_buildings_marks_and_material_parts() {
    for (pointer, value, field, message) in [
        (
            "field",
            json!("missing"),
            "field",
            "there is no ground field `missing`",
        ),
        (
            "ignition_by/0/building",
            json!("causeway"),
            "ignition_by[0].building",
            "`causeway` is not a building type",
        ),
        (
            "ignition_by/0/season",
            json!("missing"),
            "ignition_by[0].season",
            "there is no mark `missing`",
        ),
        (
            "spread_by/0/roof",
            json!("stone"),
            "spread_by[0].roof",
            "`stone` is not a material for a roof",
        ),
        (
            "spread_by/0/wind",
            json!("missing"),
            "spread_by[0].wind",
            "there is no mark `missing`",
        ),
        (
            "spread_by/0/chance",
            json!(1001),
            "spread_by[0].chance",
            "1001 is too large for a chance, which is at most 1000",
        ),
        (
            "deaths",
            json!(1001),
            "deaths",
            "1001 is too large for a share, which is at most 1000",
        ),
    ] {
        assert_eq!(
            event(0, pointer, value),
            Err(format!(
                "settlements.json: hazards[fire].event.{field}: {message}"
            ))
        );
    }
}

#[test]
fn fire_response_resolves_its_sources_and_checks_its_method() {
    for (pointer, value, field, message) in [
        (
            "0/from/institution",
            json!("missing"),
            "response[0].from.institution",
            "missing",
        ),
        (
            "0/from/institution",
            json!("gathering"),
            "response[0].from.institution",
            "`gathering` has no work",
        ),
        (
            "1/from/obligation",
            json!("harvest-work"),
            "response[1].from.obligation",
            "does not owe hours for a duty post",
        ),
        (
            "2/from/rule",
            json!("lords-rule"),
            "response[2].from.rule",
            "requires no equipment",
        ),
        (
            "1/method/reach",
            json!(0),
            "response[1].method.reach",
            "a reach is at least 1",
        ),
        (
            "2/reduction",
            json!(0),
            "response[2].reduction",
            "a reduction is at least 1",
        ),
    ] {
        let error = event(0, &format!("response/{pointer}"), value).unwrap_err();
        assert!(
            error.starts_with(&format!("settlements.json: hazards[fire].event.{field}:")),
            "{error}"
        );
        assert!(error.contains(message), "{error}");
    }
}

#[test]
fn a_work_failure_reads_the_kind_of_work_and_its_keepers_remedies() {
    for (pointer, value, field, message) in [
        (
            "work",
            json!("missing"),
            "work",
            "there is no kind of work `missing`",
        ),
        (
            "work",
            json!("well"),
            "work",
            "`well` has no protection or flooding effect",
        ),
        (
            "remedies",
            json!("missing"),
            "remedies",
            "there is no rule of default `missing`",
        ),
        (
            "damage/land/years",
            json!(0),
            "damage.land.years",
            "years out of use is at least 1",
        ),
    ] {
        assert_eq!(
            event(2, pointer, value),
            Err(format!(
                "settlements.json: hazards[causeway-failure].event.{field}: {message}"
            ))
        );
    }
    assert_eq!(event(2, "damage/land", json!({"kind": "lost"})), Ok(()));
    assert_eq!(
        event(1, "chance", json!(1001)),
        Err("settlements.json: hazards[flood].event.chance: 1001 is too large for a chance, which is at most 1000".to_owned())
    );
}

#[test]
fn a_work_failure_requires_yearly_upkeep() {
    let mut files = fixture();
    let causeway = files.get_mut("settlements.json").unwrap()["works"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|work| work["id"] == "causeway")
        .unwrap();
    causeway.as_object_mut().unwrap().remove("upkeep");
    causeway["condition"]
        .as_object_mut()
        .unwrap()
        .remove("fall");
    assert_eq!(
        load(&files),
        Err("settlements.json: hazards[causeway-failure].event.work: `causeway` has no yearly upkeep".into())
    );
}

#[test]
fn damages_remedies_require_a_keeper() {
    let mut files = fixture();
    let causeway = files.get_mut("settlements.json").unwrap()["works"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|work| work["id"] == "causeway")
        .unwrap();
    causeway["keeper"] = json!({"kind": "none"});
    assert_eq!(
        load(&files),
        Err(
            "settlements.json: hazards[causeway-failure].event.remedies: the work has no keeper"
                .to_owned()
        )
    );
}

#[test]
fn damages_remedies_must_apply_to_a_one_off_unsecured_debt() {
    let cases = [
        (
            "after",
            json!({"kind": "terms", "terms": 1}),
            "counts terms left unpaid, and a damages debt is one sum",
        ),
        (
            "steps",
            json!([{"kind": "guarantors"}]),
            "calls on guarantors or keeps a pledge at `steps[0]`, and a damages debt has no security",
        ),
        (
            "steps",
            json!([{"kind": "keep"}]),
            "calls on guarantors or keeps a pledge at `steps[0]`, and a damages debt has no security",
        ),
        (
            "steps",
            json!([{"kind": "eviction"}]),
            "takes a person into service or evicts at `steps[0]`, and the keeper may be an actor and the debt is for damages",
        ),
        (
            "steps",
            json!([{"kind": "service", "bond": "slavery"}]),
            "takes a person into service or evicts at `steps[0]`, and the keeper may be an actor and the debt is for damages",
        ),
    ];
    for (field, value, message) in cases {
        assert_eq!(
            with("credit.json", &format!("/defaults/4/{field}"), value),
            Err(format!(
                "settlements.json: hazards[causeway-failure].event.remedies: `damages` {message}"
            ))
        );
    }
}

#[test]
fn a_hazards_scenario_dates_use_the_calendar() {
    let error = with("settlements.json", "/hazards/0/dates/0/day", json!(32)).unwrap_err();
    assert!(
        error.starts_with("settlements.json: hazards[fire].dates[0].day:"),
        "{error}"
    );
}

#[test]
fn a_trigger_names_a_declared_hazard() {
    assert_eq!(
        with("time.json", "/switches/6/triggers/0/condition/hazard", json!("missing")),
        Err("time.json: switches[rebuilding].triggers[great-fire].condition.hazard: there is no hazard `missing`".to_owned())
    );
}

fn event(at: usize, pointer: &str, value: Value) -> Result<(), String> {
    with(
        "settlements.json",
        &format!("/hazards/{at}/event/{pointer}"),
        value,
    )
}
