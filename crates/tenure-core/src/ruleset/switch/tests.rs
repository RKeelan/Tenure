use serde_json::{Value, json};

use super::*;

/// A switch with three values and a trigger of every kind of condition and end, written as it
/// serialises.
fn dearth() -> Value {
    json!({
        "id": "dearth",
        "values": ["normal", "watch", "declared"],
        "default": "normal",
        "scope": "jurisdiction",
        "set_by": ["scenario-start", "command", "player-command"],
        "triggers": [
            {
                "id": "grain-dear",
                "actor_kind": "commune",
                "condition": {"kind": "price", "good": "wheat", "multiple": {"above": 2000}, "days": 7},
                "ends": {"kind": "next-harvest"},
                "delay": 3,
                "value": "declared",
                "scenario": "raises-finding",
            },
            {
                "id": "grain-sum",
                "actor_kind": "commune",
                "when": {"switch": "charter", "values": ["granted"]},
                "condition": {"kind": "price", "good": "wheat", "amount": {"below": {"value": 40, "note": "a floor"}}},
                "ends": {"kind": "margin", "margin": 100},
                "value": "watch",
            },
            {
                "id": "stores",
                "actor_kind": "commune",
                "condition": {"kind": "supply", "good": "wheat", "days": {"below": 30}},
                "ends": {"kind": "term", "days": 90},
                "value": "watch",
            },
            {
                "id": "harvest",
                "actor_kind": "lord",
                "condition": {"kind": "harvest", "crop": "wheat", "factor": {"below": 700}},
                "ends": {"kind": "next-harvest"},
                "value": "declared",
            },
            {
                "id": "crowding",
                "actor_kind": "lord",
                "condition": {"kind": "households", "count": {"above": 500}},
                "ends": {"kind": "next-harvest"},
                "value": "watch",
            },
            {
                "id": "revenue",
                "actor_kind": "lord",
                "condition": {"kind": "revenue", "amount": {"below": 1000}},
                "ends": {"kind": "next-harvest"},
                "value": "watch",
            },
            {
                "id": "arrears",
                "actor_kind": "lord",
                "condition": {"kind": "arrears", "amount": {"above": 5000}},
                "ends": {"kind": "next-harvest"},
                "value": "watch",
            },
            {
                "id": "dyke",
                "actor_kind": "lord",
                "condition": {"kind": "work", "work_kind": "dyke", "condition": {"below": 500}},
                "ends": {"kind": "next-harvest"},
                "value": "watch",
            },
            {
                "id": "fire",
                "actor_kind": "lord",
                "condition": {"kind": "hazard", "hazard": "fire", "of": "buildings", "share": {"above": 100}},
                "ends": {"kind": "next-harvest"},
                "value": "declared",
            },
            {
                "id": "plague",
                "actor_kind": "lord",
                "condition": {"kind": "outbreak", "disease": "plague", "at": "behind-gateway"},
                "ends": {"kind": "term", "days": 40},
                "value": "watch",
            },
            {
                "id": "distress",
                "actor_kind": "lord",
                "condition": {"kind": "recourse", "step": "beggary", "households": {"above": 50}},
                "ends": {"kind": "next-harvest"},
                "value": "declared",
            },
        ],
    })
}

fn charter() -> Value {
    json!({"id": "charter", "values": ["none", "granted"], "default": "none", "set_by": ["scenario-schedule"]})
}

fn switches_from(list: &Value) -> Switches {
    serde_json::from_value(list.clone()).unwrap()
}

fn switches() -> Switches {
    switches_from(&json!([dearth(), charter()]))
}

/// The error from checking the switches `list`.
fn switch_error(list: &Value) -> FieldError {
    validate(&switches_from(list)).expect_err("the switches are refused")
}

fn error(field: &str, message: &str) -> FieldError {
    FieldError::new(field, message)
}

#[test]
fn switches_with_triggers_of_every_kind_are_read_and_written_back() {
    let list = json!([dearth(), charter()]);
    let switches = switches_from(&list);
    validate(&switches).unwrap();
    assert_eq!(serde_json::to_value(&switches).unwrap(), list);
    let dearth = switches.get("dearth").unwrap();
    assert_eq!(dearth.scope, Scope::Jurisdiction);
    assert_eq!(dearth.triggers.len(), 11);
    let trigger = dearth.triggers.get("grain-dear").unwrap();
    assert_eq!(trigger.scenario, ScenarioAction::RaisesFinding);
    let TriggerCondition::Price { multiple, .. } = &trigger.condition else {
        panic!("the condition is a price");
    };
    assert_eq!(multiple.as_ref().unwrap().number().get(), 2000);
    let charter = switches.get("charter").unwrap();
    assert_eq!(charter.scope, Scope::Run);
    assert_eq!(charter.set_by, [Setter::ScenarioSchedule]);
}

#[test]
fn a_switch_has_two_distinct_values_and_a_default_among_them() {
    let cases = [
        (
            json!({"values": ["only"], "default": "only"}),
            error("[s].values", "a switch has at least two values"),
        ),
        (
            json!({"values": ["a", "b", "a"], "default": "a"}),
            error("[s].values[2]", "`a` is given twice"),
        ),
        (
            json!({"values": ["a", "b"], "default": "c"}),
            error("[s].default", "`c` is not one of the switch's values"),
        ),
    ];
    for (fields, expected) in cases {
        let mut switch = json!({"id": "s", "set_by": ["command"]});
        switch
            .as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());
        assert_eq!(switch_error(&json!([switch])), expected, "{switch}");
    }
}

#[test]
fn something_must_be_able_to_set_a_switch_and_each_setter_is_given_once() {
    let mut switch = charter();
    switch["set_by"] = json!([]);
    assert_eq!(
        switch_error(&json!([switch.clone()])),
        error(
            "[charter].set_by",
            "nothing can set the switch: it has no setter and no trigger"
        )
    );
    switch["set_by"] = json!(["command", "command"]);
    assert_eq!(
        switch_error(&json!([switch])),
        error("[charter].set_by[1]", "it is given twice")
    );
    // A switch that only its triggers set needs no setter.
    let mut dearth = dearth();
    dearth.as_object_mut().unwrap().remove("set_by");
    dearth["triggers"][0]["scenario"] = json!("acts");
    validate(&switches_from(&json!([dearth, charter()]))).unwrap();
}

#[test]
fn a_switch_held_for_the_run_has_no_triggers() {
    let mut dearth = dearth();
    dearth["scope"] = json!("run");
    assert_eq!(
        switch_error(&json!([dearth, charter()])),
        error(
            "[dearth].triggers",
            "a switch whose scope is `run` has no triggers, since a trigger sets the value of an \
             actor's jurisdiction or of a place in it"
        )
    );
}

#[test]
fn a_trigger_on_a_switch_held_for_each_place_reads_a_condition_measured_in_a_place() {
    let place = |condition: Value| {
        json!([{
            "id": "charter",
            "values": ["none", "granted"],
            "default": "none",
            "scope": "place",
            "triggers": [{
                "id": "grown",
                "actor_kind": "crown",
                "condition": condition,
                "ends": {"kind": "term", "days": 365},
                "value": "granted",
            }],
        }])
    };
    for condition in [
        json!({"kind": "households", "count": {"above": 200}}),
        json!({"kind": "revenue", "amount": {"above": 1000}}),
        json!({"kind": "arrears", "amount": {"above": 1000}}),
        json!({"kind": "work", "work_kind": "town-wall", "condition": {"above": 600}}),
    ] {
        validate(&switches_from(&place(condition))).unwrap();
    }
    assert_eq!(
        switch_error(&place(
            json!({"kind": "price", "good": "wheat", "multiple": {"above": 2000}})
        )),
        error(
            "[charter].triggers[grown].condition",
            "the `price` condition is measured in the jurisdiction, not in a place, so it cannot \
             set a switch held for each place"
        )
    );
    assert_eq!(
        switch_error(&place(
            json!({"kind": "outbreak", "disease": "plague", "at": "here"})
        )),
        error(
            "[charter].triggers[grown].condition",
            "the `outbreak` condition is measured in the jurisdiction, not in a place, so it \
             cannot set a switch held for each place"
        )
    );
}

#[test]
fn a_trigger_raises_a_finding_only_for_a_switch_the_player_can_set() {
    let mut dearth = dearth();
    dearth["set_by"] = json!(["command"]);
    assert_eq!(
        switch_error(&json!([dearth.clone(), charter()])),
        error(
            "[dearth].triggers[grain-dear].scenario",
            "the trigger raises a finding for the player, but the switch `dearth` is not set by \
             `player-command`"
        )
    );
    dearth["triggers"][0]["scenario"] = json!("acts");
    validate(&switches_from(&json!([dearth, charter()]))).unwrap();
}

#[test]
fn only_a_condition_with_a_threshold_ends_by_a_margin() {
    let mut dearth = dearth();
    dearth["triggers"][9]["ends"] = json!({"kind": "margin", "margin": 100});
    assert_eq!(
        switch_error(&json!([dearth, charter()])),
        error(
            "[dearth].triggers[plague].ends",
            "the condition has no threshold, so it cannot end by a margin"
        )
    );
    // Every other kind of condition has a threshold.
    let switches = switches();
    let thresholds = switches
        .get("dearth")
        .unwrap()
        .triggers
        .iter()
        .filter(|trigger| trigger.condition.has_threshold())
        .count();
    assert_eq!(thresholds, 10);
}

#[test]
fn a_switch_declared_twice_is_refused() {
    let error = serde_json::from_value::<Switches>(json!([charter(), charter()])).unwrap_err();
    assert_eq!(error.to_string(), "`charter` is declared twice");
}

/// The error from checking the dearth switch with its first trigger's `field` set to `value`.
fn trigger_error(field: &str, value: Value) -> FieldError {
    let mut dearth = dearth();
    dearth["triggers"][0][field] = value;
    switch_error(&json!([dearth, charter()]))
}

#[test]
fn a_trigger_sets_a_value_of_its_switch() {
    assert_eq!(
        trigger_error("value", json!("famine")),
        error(
            "[dearth].triggers[grain-dear].value",
            "`famine` is not a value of the switch `dearth`"
        )
    );
}

#[test]
fn a_trigger_condition_keeps_its_bounds() {
    let field = "[dearth].triggers[grain-dear].condition";
    let cases = [
        (
            json!({"kind": "price", "good": "wheat", "multiple": {"above": 2000}, "amount": {"above": 3}}),
            error(
                &format!("{field}.amount"),
                "a price is a multiple or an amount, not both",
            ),
        ),
        (
            json!({"kind": "price", "good": "wheat"}),
            error(
                &format!("{field}.multiple"),
                "a price needs a `multiple` of the reference price or an `amount`",
            ),
        ),
        (
            json!({"kind": "price", "good": "wheat", "multiple": {"below": 0}}),
            error(
                &format!("{field}.multiple.below"),
                "a multiple of the reference price is at least 1",
            ),
        ),
        (
            json!({"kind": "price", "good": "wheat", "amount": {"below": 0}, "days": 0}),
            error(&format!("{field}.days"), "a run of days is at least 1"),
        ),
        (
            json!({"kind": "work", "work_kind": "dyke", "condition": {"above": 1001}}),
            error(
                &format!("{field}.condition.above"),
                "1001 is too large for a condition in thousandths, which is at most 1000",
            ),
        ),
        (
            json!({"kind": "hazard", "hazard": "fire", "of": "land", "share": {"below": 2000}}),
            error(
                &format!("{field}.share.below"),
                "2000 is too large for a share in thousandths, which is at most 1000",
            ),
        ),
    ];
    for (condition, expected) in cases {
        assert_eq!(
            trigger_error("condition", condition.clone()),
            expected,
            "{condition}"
        );
    }
}

#[test]
fn a_trigger_end_keeps_its_bounds() {
    assert_eq!(
        trigger_error("ends", json!({"kind": "margin", "margin": 1500})),
        error(
            "[dearth].triggers[grain-dear].ends.margin",
            "1500 is too large for a margin in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        trigger_error("ends", json!({"kind": "term", "days": 0})),
        error(
            "[dearth].triggers[grain-dear].ends.days",
            "a term is at least 1"
        )
    );
}

#[test]
fn a_trigger_may_be_conditioned_on_a_switch() {
    assert_eq!(
        trigger_error("when", json!({"switch": "charter", "values": ["revoked"]})),
        error(
            "[dearth].triggers[grain-dear].when.values[0]",
            "`revoked` is not a value of the switch `charter`"
        )
    );
}

#[test]
fn a_malformed_trigger_is_refused_when_read() {
    let cases = [
        (
            json!({"kind": "price", "good": "wheat", "multiple": {"over": 2}}),
            "unknown variant `over`",
        ),
        (json!({"kind": "rain"}), "unknown variant `rain`"),
        (
            json!({"kind": "households", "count": {"above": 1}, "place": "here"}),
            "unknown field `place`",
        ),
    ];
    for (condition, expected) in cases {
        let mut dearth = dearth();
        dearth["triggers"][0]["condition"] = condition;
        let error = serde_json::from_value::<Switches>(json!([dearth])).unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
    }
}

/// A switched number with the bounds of a share in thousandths.
fn check_share(value: &Value) -> Result<(), FieldError> {
    let share: Switched<Number<u32>> = serde_json::from_value(value.clone()).unwrap();
    share.check(&switches(), |share| at_most(share, 1000, "a share"))
}

#[test]
fn a_switched_value_has_a_value_for_each_value_of_its_switch() {
    let every = json!({"switch": "dearth", "values": {"normal": 0, "watch": 100, "declared": {"value": 500, "note": "half"}}});
    check_share(&every).unwrap();
    let defaulted = json!({"switch": "dearth", "values": {"declared": 500}, "default": 0});
    check_share(&defaulted).unwrap();
    check_share(&json!(250)).unwrap();

    let share: Switched<Number<u32>> = serde_json::from_value(defaulted.clone()).unwrap();
    assert_eq!(share.switch().unwrap().as_str(), "dearth");
    assert_eq!(share.get("declared").unwrap().get(), 500);
    assert_eq!(share.get("watch").unwrap().get(), 0);
    assert_eq!(serde_json::to_value(&share).unwrap(), defaulted);
    let fixed: Switched<Number<u32>> = Number::new(7).into();
    assert!(fixed.switch().is_none());
    assert_eq!(fixed.get("anything").unwrap().get(), 7);
    assert_eq!(serde_json::to_value(&fixed).unwrap(), json!(7));
    let every: Switched<Number<u32>> = serde_json::from_value(every).unwrap();
    assert!(every.get("famine").is_none());
}

#[test]
fn a_switched_value_that_does_not_fit_its_switch_is_refused() {
    let cases = [
        (
            json!({"switch": "dearth", "values": {"declared": 500}}),
            error(
                "values",
                "there is no value for `normal` of the switch `dearth`, and no default",
            ),
        ),
        (
            json!({"switch": "drought", "values": {"declared": 500}, "default": 0}),
            error("switch", "there is no switch `drought`"),
        ),
        (
            json!({"switch": "dearth", "values": {"famine": 500}, "default": 0}),
            error(
                "values.famine",
                "`famine` is not a value of the switch `dearth`",
            ),
        ),
        (
            json!({"switch": "dearth", "values": {}, "default": 0}),
            error("values", "it gives no value"),
        ),
        (
            json!({"switch": "charter", "values": {"none": 0, "granted": 1}, "default": 0}),
            error(
                "default",
                "every value of the switch `charter` has its own, so the default is never used",
            ),
        ),
        (
            json!({"switch": "dearth", "values": {"declared": 1500}, "default": 0}),
            error(
                "values.declared",
                "1500 is too large for a share, which is at most 1000",
            ),
        ),
        (
            json!({"switch": "dearth", "values": {"declared": 500}, "default": 1001}),
            error(
                "default",
                "1001 is too large for a share, which is at most 1000",
            ),
        ),
        (
            json!(1001),
            error("", "1001 is too large for a share, which is at most 1000"),
        ),
    ];
    for (value, expected) in cases {
        assert_eq!(check_share(&value).unwrap_err(), expected, "{value}");
    }
}

#[test]
fn each_branch_has_the_type_of_the_field() {
    let cases = [
        (
            json!({"switch": "dearth", "values": {"declared": -1}}),
            "-1 is out of range",
        ),
        (
            json!({"switch": "dearth", "values": {"declared": "half"}}),
            "invalid type: string \"half\"",
        ),
        (
            json!({"switch": "dearth", "values": {"Declared": 1}}),
            "\"Declared\" is not a valid identifier",
        ),
        (
            json!({"switch": "dearth", "values": {"declared": 1}, "else": 0}),
            "unknown field `else`",
        ),
        (json!({"switch": "dearth"}), "missing field `values`"),
        // A branch is never itself switched.
        (
            json!({"switch": "dearth", "values": {"declared": {"switch": "charter", "values": {"none": 1}}}}),
            "this number cannot depend on a switch",
        ),
    ];
    for (value, expected) in cases {
        let error = serde_json::from_value::<Switched<Number<u32>>>(value.clone()).unwrap_err();
        assert!(error.to_string().contains(expected), "{value}: {error}");
    }
}

#[test]
fn any_type_may_be_switched() {
    let flag: Switched<bool> = serde_json::from_value(
        json!({"switch": "charter", "values": {"granted": true}, "default": false}),
    )
    .unwrap();
    flag.check(&switches(), |_| Ok(())).unwrap();
    assert_eq!(flag.get("granted"), Some(&true));
    let kinds: Switched<Vec<Id>> = serde_json::from_value(json!(["bakery", "tavern"])).unwrap();
    assert_eq!(kinds.get("none").unwrap().len(), 2);
    let error = serde_json::from_value::<Switched<bool>>(json!("yes")).unwrap_err();
    assert!(error.to_string().contains("expected a boolean"), "{error}");
}

#[test]
fn a_key_given_twice_in_a_switched_value_is_refused() {
    for text in [
        r#"{"switch": "dearth", "values": {"declared": 1}, "switch": "charter"}"#,
        r#"{"switch": "dearth", "values": {"declared": 1, "declared": 2}, "default": 0}"#,
        r#"{"switch": "dearth", "values": {"declared": {"value": 1, "value": 2}}, "default": 0}"#,
        r#"[{"value": 1, "value": 2}]"#,
    ] {
        let error = serde_json::from_str::<Switched<Value>>(text).unwrap_err();
        assert!(
            error.to_string().starts_with("duplicate field"),
            "{text}: {error}"
        );
    }
    let value: Switched<Value> =
        serde_json::from_str(r#"[null, true, -1, 2, 1.5, "a", {"b": []}]"#).unwrap();
    assert_eq!(
        value,
        Switched::Fixed(json!([null, true, -1, 2, 1.5, "a", {"b": []}]))
    );
}

#[test]
fn a_field_that_cannot_vary_refuses_the_switched_form() {
    // Each of these fields is a plain number, as the declarations that fix the accounts are.
    for value in [
        json!({"switch": "dearth", "values": {"declared": 1}, "default": 0}),
        json!({"values": {"declared": 1}, "switch": "dearth"}),
        json!({"default": 0, "switch": "dearth", "values": {}}),
    ] {
        let error = serde_json::from_value::<Number<u32>>(value.clone()).unwrap_err();
        assert_eq!(error.to_string(), "this number cannot depend on a switch");
    }
    let mut charter = charter();
    charter["default"] =
        json!({"switch": "dearth", "values": {"declared": "granted"}, "default": "none"});
    assert!(serde_json::from_value::<Switch>(charter).is_err());
}

#[test]
fn a_condition_names_some_values_of_a_declared_switch() {
    let switches = switches();
    let check = |value: Value| {
        serde_json::from_value::<SwitchCondition>(value)
            .unwrap()
            .check(&switches)
    };
    check(json!({"switch": "dearth", "values": ["watch", "declared"]})).unwrap();
    let cases = [
        (
            json!({"switch": "drought", "values": ["watch"]}),
            error("switch", "there is no switch `drought`"),
        ),
        (
            json!({"switch": "dearth", "values": []}),
            error("values", "it names no value"),
        ),
        (
            json!({"switch": "dearth", "values": ["watch", "watch"]}),
            error("values[1]", "`watch` is given twice"),
        ),
        (
            json!({"switch": "dearth", "values": ["watch", "famine"]}),
            error(
                "values[1]",
                "`famine` is not a value of the switch `dearth`",
            ),
        ),
        (
            json!({"switch": "charter", "values": ["granted", "none"]}),
            error(
                "values",
                "it names every value of the switch `charter`, so it always holds",
            ),
        ),
    ];
    for (value, expected) in cases {
        assert_eq!(check(value.clone()).unwrap_err(), expected, "{value}");
    }
    let when: SwitchCondition =
        serde_json::from_value(json!({"switch": "drought", "values": ["on"]})).unwrap();
    assert_eq!(
        check_when(Some(&when), &switches).unwrap_err().field,
        "when.switch"
    );
    check_when(None, &switches).unwrap();
}

#[test]
fn the_schema_of_a_switched_value_has_both_forms() {
    let schema = schemars::schema_for!(Switched<Number<u32>>);
    let json = schema.as_value();
    assert_eq!(json["title"], "Switched_Count");
    assert_eq!(json["anyOf"][0]["$ref"], "#/$defs/Count");
    assert_eq!(json["anyOf"][1]["required"], json!(["switch", "values"]));
    assert_eq!(
        json["anyOf"][1]["properties"]["values"]["additionalProperties"]["$ref"],
        "#/$defs/Count"
    );
    let threshold = schemars::schema_for!(Threshold<Money>);
    let json = threshold.as_value();
    assert_eq!(json["title"], "Threshold_Money");
    assert_eq!(json["oneOf"][1]["required"], json!(["below"]));
}

#[test]
#[should_panic(expected = "has a key `switch`, so it cannot be switched")]
fn a_type_with_a_key_switch_cannot_be_switched() {
    let _ = schemars::schema_for!(Switched<SwitchCondition>);
}

#[test]
fn has_switch_key_looks_through_alternatives() {
    assert!(has_switch_key(
        &json!({"anyOf": [{"type": "integer"}, {"properties": {"switch": {}}}]})
    ));
    assert!(!has_switch_key(
        &json!({"oneOf": [{"properties": {"value": {}}}]})
    ));
    assert!(!has_switch_key(&json!(true)));
}
