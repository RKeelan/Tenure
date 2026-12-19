use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load};

/// The fixture changed by `change`, loaded.
fn changed(change: impl FnOnce(&mut BTreeMap<String, Value>)) -> Result<(), String> {
    let mut files = fixture();
    change(&mut files);
    load(&files)
}

/// The fixture with the field at the JSON pointer `pointer` of the private building rule set to
/// `value`, the field being added if absent.
fn rule(pointer: &str, value: Value) -> Result<(), String> {
    changed(|files| {
        let found = &mut files.get_mut("settlements.json").unwrap()["private_building"];
        let (parent, key) = pointer.rsplit_once('/').unwrap();
        let parent = found.pointer_mut(parent).unwrap();
        match parent {
            Value::Array(items) => items[key.parse::<usize>().unwrap()] = value,
            _ => parent[key] = value,
        }
    })
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "settlements.json: private_building.{field}: {message}"
    ))
}

#[test]
fn the_fixtures_rule_loads() {
    assert_eq!(changed(|_| {}), Ok(()));
}

#[test]
fn its_months_and_years_are_at_least_one() {
    for field in ["months", "payback"] {
        assert!(
            rule(&format!("/{field}"), json!(0))
                .unwrap_err()
                .contains(&format!("private_building.{field}"))
        );
    }
}

#[test]
fn someone_builds() {
    assert_eq!(
        changed(|files| {
            let found = files.get_mut("settlements.json").unwrap()["private_building"]
                .as_object_mut()
                .unwrap();
            found.remove("households");
            found.remove("actors");
        }),
        Err("settlements.json: private_building: neither households nor actors build".to_owned())
    );
}

#[test]
fn households_that_build_save_toward_a_new_building() {
    assert_eq!(
        rule("/households", json!(["great", "great"])),
        failure("households[1]", "`great` is given twice")
    );
    assert_eq!(
        rule("/households", json!(["gentry"])),
        failure("households[0]", "there is no class `gentry`")
    );
    assert_eq!(
        rule("/households", json!(["poor"])),
        failure(
            "households[0]",
            "no ladder of wants of `poor` puts money toward a new building"
        )
    );
}

#[test]
fn actors_that_build_have_a_building_step() {
    assert_eq!(
        rule("/actors", json!(["abbey", "abbey"])),
        failure("actors[1]", "`abbey` is given twice")
    );
    assert_eq!(
        rule("/actors", json!(["duke"])),
        failure("actors[0]", "there is no kind of actor `duke`")
    );
    assert_eq!(
        rule("/actors", json!(["crown"])),
        failure(
            "actors[0]",
            "no fund of `crown` has a building step for a kind of work the rule starts"
        )
    );
    assert_eq!(
        changed(|files| {
            let funds = &mut files.get_mut("actors.json").unwrap()["actors"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|kind| kind["id"] == "abbey")
                .unwrap()["funds"];
            let steps = funds[0]["surplus"].as_array_mut().unwrap();
            *steps.last_mut().unwrap() = json!({"kind": "build", "work": "bridge"});
        }),
        failure(
            "actors[0]",
            "no fund of `abbey` has a building step for a kind of work the rule starts"
        )
    );
}

#[test]
fn loans_are_declared_once() {
    assert_eq!(rule("/loans", json!(["rente"])), Ok(()));
    assert_eq!(
        rule("/loans", json!(["rente", "rente"])),
        failure("loans[1]", "`rente` is given twice")
    );
    assert_eq!(
        rule("/loans", json!(["usury"])),
        failure("loans[0]", "there is no kind of loan `usury`")
    );
}

#[test]
fn sites_are_given_each_once() {
    assert_eq!(
        rule("/sites", json!([])),
        failure("sites", "it names no site")
    );
    assert_eq!(
        rule("/sites", json!(["back", "public-ground", "back"])),
        failure("sites[2]", "`back` is given twice")
    );
}

#[test]
fn a_surplus_has_shares_and_responses_given_once() {
    for (field, value) in [("share", 0), ("share", 1001), ("months", 0)] {
        assert!(
            rule(&format!("/surplus/{field}"), json!(value))
                .unwrap_err()
                .contains(&format!("surplus.{field}"))
        );
    }
    assert_eq!(
        rule("/surplus/responses", json!([])),
        failure("surplus.responses", "it names no response")
    );
    assert_eq!(
        rule("/surplus/responses/1/response", json!("decay")),
        failure("surplus.responses[1].response", "`decay` is given twice")
    );
    assert!(
        rule("/surplus/responses/0/share", json!(0))
            .unwrap_err()
            .contains("surplus.responses[0].share")
    );
    assert_eq!(
        rule(
            "/surplus/responses/2",
            json!({"response": "rebuild", "share": 301})
        ),
        failure(
            "surplus.responses[2].share",
            "the shares come to more than 1000"
        )
    );
    assert_eq!(
        rule(
            "/surplus/responses/2",
            json!({"response": "rebuild", "share": 300})
        ),
        Ok(())
    );
}

#[test]
fn decay_requires_a_dwelling_building_type_with_yearly_upkeep() {
    assert_eq!(
        changed(|files| {
            let works = &mut files.get_mut("settlements.json").unwrap()["works"];
            for work in works.as_array_mut().unwrap() {
                if work["form"]["shares"]
                    .as_array()
                    .is_some_and(|shares| !shares.is_empty())
                {
                    work.as_object_mut().unwrap().remove("upkeep");
                    work["condition"].as_object_mut().unwrap().remove("fall");
                }
            }
        }),
        failure(
            "surplus.responses[0].response",
            "`decay` requires a building type divided into dwellings with yearly upkeep"
        )
    );
}

#[test]
fn new_establishments_need_a_distance() {
    assert!(
        rule("/establishments/distance", json!(0))
            .unwrap_err()
            .contains("establishments.distance")
    );
}

#[test]
fn the_rule_and_the_kinds_it_starts_name_each_other() {
    assert_eq!(
        changed(|files| {
            files
                .get_mut("settlements.json")
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove("private_building");
        }),
        Err(
            "settlements.json: works[town-house].started_by: it is started by the private \
             building rule, and none is declared"
                .to_owned()
        )
    );
    assert_eq!(
        changed(|files| {
            files.get_mut("settlements.json").unwrap()["private_building"]
                .as_object_mut()
                .unwrap()
                .remove("actors");
            for work in files.get_mut("settlements.json").unwrap()["works"]
                .as_array_mut()
                .unwrap()
            {
                if let Some(starters) = work.get_mut("started_by") {
                    starters
                        .as_array_mut()
                        .unwrap()
                        .retain(|starter| starter != "private");
                }
            }
        }),
        Err("settlements.json: private_building: no kind of work is started by it".to_owned())
    );
}

#[test]
fn a_kind_started_privately_needs_a_rent_by_dwelling() {
    assert_eq!(
        changed(|files| {
            let amount = &mut files.get_mut("levies.json").unwrap()["levies"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|levy| levy["base"]["amount"]["kind"] == "dwelling")
                .unwrap()["base"]["amount"];
            *amount = json!({"kind": "fixed", "amount": 240});
        }),
        Err(
            "settlements.json: works[town-house].started_by: `town-house` is started by the \
             private building rule, and no due charges a rent by dwelling on it, so it never \
             repays its cost"
                .to_owned()
        )
    );
}

#[test]
fn a_kind_started_privately_is_divided_into_dwellings() {
    assert_eq!(
        changed(|files| {
            let work = files.get_mut("settlements.json").unwrap()["works"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|work| work["id"] == "bathhouse")
                .unwrap();
            work["started_by"] = json!(["command", "private"]);
        }),
        Err(
            "settlements.json: works[bathhouse].started_by: `bathhouse` is started by the \
             private building rule, and is divided into no dwellings, so no rent repays its cost"
                .to_owned()
        )
    );
}
