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
fn households_that_build_their_homes_save_for_one_and_seek_a_whole_building() {
    assert_eq!(
        rule("/own_homes/classes", json!([])),
        failure("own_homes.classes", "it names no class")
    );
    assert_eq!(
        rule("/own_homes/classes", json!(["notable", "notable"])),
        failure("own_homes.classes[1]", "`notable` is given twice")
    );
    assert_eq!(
        rule("/own_homes/classes", json!(["gentry"])),
        failure("own_homes.classes[0]", "there is no class `gentry`")
    );
    assert_eq!(
        rule("/own_homes/classes", json!(["artisan"])),
        failure(
            "own_homes.classes[0]",
            "no ladder of wants of `artisan` puts money toward a house or a new building"
        )
    );
    // The great save for a new building, and their hotel is not built as an own home.
    assert_eq!(
        rule("/own_homes/classes", json!(["great"])),
        failure(
            "own_homes.classes[0]",
            "no ladder of wants of `great` that puts money toward a home has a step that is the \
             whole of a building type started by `own-home`"
        )
    );
}

#[test]
fn households_build_their_homes_after_months_on_sites_given_once() {
    assert!(
        rule("/own_homes/months", json!(0))
            .unwrap_err()
            .contains("private_building.own_homes.months")
    );
    assert_eq!(
        rule("/own_homes/sites", json!([])),
        failure("own_homes.sites", "it names no site")
    );
    assert_eq!(
        rule("/own_homes/sites", json!(["replace", "vacant", "replace"])),
        failure("own_homes.sites[2]", "`replace` is given twice")
    );
    assert_eq!(
        rule("/own_homes/sites", json!(["vacant"])),
        failure(
            "own_homes.sitting_tenants",
            "no building is bought and cleared, since `replace` is not among the sites"
        )
    );
}

/// The fixture with the kind of work `work` started also by households that build their homes,
/// and with a private building rule that has households do so only if `built`.
fn own_home(work: &str, built: bool) -> Result<(), String> {
    changed(|files| {
        let settlements = files.get_mut("settlements.json").unwrap();
        let works = settlements["works"].as_array_mut().unwrap();
        let work = works.iter_mut().find(|found| found["id"] == work).unwrap();
        let starters = work["started_by"].as_array_mut().unwrap();
        if !starters.contains(&json!("own-home")) {
            starters.push(json!("own-home"));
        }
        if !built {
            let rule = settlements["private_building"].as_object_mut().unwrap();
            rule.remove("own_homes");
        }
    })
}

#[test]
fn a_kind_started_as_an_own_home_has_a_builder_who_seeks_it_and_is_one_dwelling() {
    let hotels = |classes: Value| {
        changed(|files| {
            let settlements = files.get_mut("settlements.json").unwrap();
            settlements["private_building"]["own_homes"]["classes"] = classes;
            let works = settlements["works"].as_array_mut().unwrap();
            let hotel = works.iter_mut().find(|work| work["id"] == "hotel").unwrap();
            hotel["started_by"] = json!(["planned", "own-home"]);
        })
    };
    assert_eq!(hotels(json!(["great", "notable"])), Ok(()));
    assert_eq!(
        hotels(json!(["notable"])),
        Err(
            "settlements.json: works[hotel].started_by: no class that builds a home to live in \
             puts money toward one and seeks a whole `hotel`"
                .to_owned()
        )
    );
    assert_eq!(
        own_home("town-house", false),
        Err(
            "settlements.json: works[town-house].started_by: it is started by households that \
             build a home to live in, and no private building rule says which do"
                .to_owned()
        )
    );
    assert_eq!(
        own_home("row-house", true),
        Err(
            "settlements.json: works[row-house].started_by: `row-house` is started by households \
             that build a home to live in, and no dwelling is the whole of it"
                .to_owned()
        )
    );
}

#[test]
fn a_home_is_built_on_property_that_has_a_price_and_is_sold() {
    let unpriced = failure(
        "own_homes",
        "the price rule of `holdings.json` is not by area, so a lot or a building to clear has no \
         price",
    );
    let mut files = fixture();
    let holdings = files.get_mut("holdings.json").unwrap();
    holdings.as_object_mut().unwrap().remove("empty_property");
    holdings["price"] = json!({"kind": "purchase", "years": 20});
    assert_eq!(load(&files), unpriced);
    let holdings = files.get_mut("holdings.json").unwrap();
    holdings.as_object_mut().unwrap().remove("price");
    files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap()
        .retain(|levy| levy["base"]["rate"]["kind"] != "price");
    assert_eq!(load(&files), unpriced);

    // Land is still sold, but neither lots nor buildings.
    assert_eq!(
        changed(|files| {
            let holdings = files.get_mut("holdings.json").unwrap();
            holdings.as_object_mut().unwrap().remove("empty_property");
            for tenure in holdings["tenures"].as_array_mut().unwrap() {
                if tenure["rights"]["sell"].is_null() {
                    continue;
                }
                let tenure = tenure.as_object_mut().unwrap();
                let objects = tenure["objects"].as_array_mut().unwrap();
                if objects.iter().any(|object| object == "land") {
                    objects.retain(|object| object != "parcel" && object != "dwelling");
                } else if let Some(rights) = tenure.get_mut("rights") {
                    rights.as_object_mut().unwrap().remove("sell");
                }
            }
        }),
        failure(
            "own_homes.sites[1]",
            "no tenure's holders may sell a parcel or a dwelling, so no building to clear is \
             bought"
        )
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
            for levy in files.get_mut("levies.json").unwrap()["levies"]
                .as_array_mut()
                .unwrap()
            {
                if levy["base"]["amount"]["kind"] == "dwelling" {
                    levy["base"]["amount"] = json!({"kind": "fixed", "amount": 240});
                }
            }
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
