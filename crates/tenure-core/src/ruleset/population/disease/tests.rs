use serde_json::json;

use crate::ruleset::actors::tests::{fixture, load, with, with_more};
use crate::ruleset::mechanisms::{POPULATION_FILE, TIME_FILE};

#[test]
fn disease_fields_resolve_references_and_check_bounds() {
    for (index, disease, pointer, value, field) in [
        (
            0,
            "dysentery",
            "/seasons/0/season",
            json!("nowhere"),
            "seasons[0].season",
        ),
        (
            0,
            "dysentery",
            "/seasons/0/exposure/field",
            json!("nowhere"),
            "seasons[0].exposure.field",
        ),
        (
            0,
            "dysentery",
            "/seasons/0/exposure/bands/0/factor",
            json!(1_000_001),
            "seasons[0].exposure.bands[0].factor",
        ),
        (
            1,
            "ergotism",
            "/harvest/by/event",
            json!("late-frost"),
            "harvest.by.event",
        ),
        (
            2,
            "plague",
            "/entry/gateways/0/gateway",
            json!("nowhere"),
            "entry.gateways[0].gateway",
        ),
        (
            2,
            "plague",
            "/entry/gateways/0/outside_market",
            json!("nowhere"),
            "entry.gateways[0].outside_market",
        ),
        (
            2,
            "plague",
            "/entry/gateways/0/outbreaks",
            json!({"kind": "interval", "years": 0}),
            "entry.gateways[0].outbreaks.years",
        ),
        (
            2,
            "plague",
            "/course/ages/0/deaths",
            json!(451),
            "course.ages[0].deaths",
        ),
        (
            2,
            "plague",
            "/course/crowding/field",
            json!("nowhere"),
            "course.crowding.field",
        ),
        (
            2,
            "plague",
            "/course/settlement_kinds/0/settlement_kind",
            json!("nowhere"),
            "course.settlement_kinds[0].settlement_kind",
        ),
        (
            2,
            "plague",
            "/measures/0/when/values/0",
            json!("ordinary"),
            "measures[0].when.values[0]",
        ),
        (
            2,
            "plague",
            "/measures/0/action/days",
            json!(0),
            "measures[0].action.days",
        ),
        (
            2,
            "plague",
            "/measures/0/payer/fund",
            json!("nowhere"),
            "measures[0].payer.fund",
        ),
    ] {
        let result = with(
            POPULATION_FILE,
            &format!("/diseases/{index}/occurrence{pointer}"),
            value,
        );
        assert!(
            result.unwrap_err().starts_with(&format!(
                "{POPULATION_FILE}: diseases[{disease}].occurrence.{field}:"
            )),
            "{pointer}"
        );
    }
}

#[test]
fn a_harvest_crop_can_yield_the_consumed_good_directly() {
    assert_eq!(load(&fixture()), Ok(()));
}

#[test]
fn a_harvest_crop_can_supply_the_consumed_good_through_two_recipes() {
    assert_eq!(
        with(
            POPULATION_FILE,
            "/diseases/1/occurrence/good",
            json!("wheat-bread")
        ),
        Ok(())
    );
}

#[test]
fn a_harvest_crop_must_supply_the_consumed_good() {
    assert_eq!(
        with(POPULATION_FILE, "/diseases/1/occurrence/harvest/crop", json!("oats")),
        Err("population.json: diseases[ergotism].occurrence.harvest.crop: the crop neither yields `wheat` nor supplies it through a chain of recipes".to_owned())
    );
}

#[test]
fn outbreak_triggers_resolve_against_population_and_can_end_with_the_outbreak() {
    let mut switch = fixture()[TIME_FILE]["switches"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    switch["id"] = json!("another-quarantine");
    switch["triggers"][0]["condition"]["disease"] = json!("unknown");
    let error = with_more(TIME_FILE, "/switches", switch.clone()).unwrap_err();
    assert!(error.starts_with(
        "time.json: switches[another-quarantine].triggers[plague-at-rouen].condition.disease:"
    ));

    switch["triggers"][0]["condition"]["at"] = json!("here");
    for disease in ["dysentery", "ergotism"] {
        switch["triggers"][0]["condition"]["disease"] = json!(disease);
        assert_eq!(
            with_more(TIME_FILE, "/switches", switch.clone()),
            Err(format!(
                "time.json: switches[another-quarantine].triggers[plague-at-rouen].condition.disease: `{disease}` is not an epidemic disease"
            ))
        );
    }

    switch["triggers"][0]["condition"] = json!({"kind": "hazard", "hazard": "fire",
        "of": "buildings", "share": { "above": 200 }});
    let error = with_more(TIME_FILE, "/switches", switch).unwrap_err();
    assert!(
        error
            .starts_with("time.json: switches[another-quarantine].triggers[plague-at-rouen].ends:")
    );
}

#[test]
fn an_outbreak_behind_a_gateway_requires_gateway_entry() {
    let mut files = fixture();
    let plague = &mut files.get_mut(POPULATION_FILE).unwrap()["diseases"][2]["occurrence"];
    plague["entry"] = json!({"yearly_chance": 10});
    plague.as_object_mut().unwrap().remove("measures");
    assert_eq!(
        load(&files),
        Err("time.json: switches[quarantine].triggers[plague-at-rouen].condition.at: `plague` has no gateway entries".to_owned())
    );

    files.get_mut(TIME_FILE).unwrap()["switches"]
        .as_array_mut()
        .unwrap()
        .last_mut()
        .unwrap()["triggers"][0]["condition"]["at"] = json!("here");
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn yearly_hazards_range_from_zero_to_one_million() {
    for value in [0, 1_000_000, 1_000_001] {
        let check = |index, pointer, hazard, field| {
            let result = with(
                POPULATION_FILE,
                &format!("/diseases/{index}/occurrence{pointer}"),
                hazard,
            );
            if value <= 1_000_000 {
                assert_eq!(result, Ok(()));
            } else {
                assert!(result.unwrap_err().contains(field));
            }
        };
        check(
            0,
            "/seasons/0/exposure/bands/0/factor",
            json!(value),
            "exposure.bands[0].factor:",
        );
        check(1, "/hazard", json!(value), "occurrence.hazard:");
        check(
            0,
            "/seasons/0/exposure",
            json!({"kind": "water", "source": "well", "hazard": value}),
            "exposure.hazard:",
        );
    }
}

#[test]
fn case_fatality_is_a_required_share_of_the_sick() {
    for (index, disease) in [(0, "dysentery"), (1, "ergotism")] {
        let path = format!("/diseases/{index}/occurrence/case_fatality");
        for value in [0, 1000] {
            assert_eq!(with(POPULATION_FILE, &path, json!(value)), Ok(()));
        }
        assert!(
            with(POPULATION_FILE, &path, json!(1001))
                .unwrap_err()
                .contains(&format!("diseases[{disease}].occurrence.case_fatality:"))
        );
        let mut files = fixture();
        files.get_mut(POPULATION_FILE).unwrap()["diseases"][index]["occurrence"]
            .as_object_mut()
            .unwrap()
            .remove("case_fatality");
        assert!(load(&files).unwrap_err().contains("case_fatality"));
    }
}

#[test]
fn outbreak_measures_resolve_their_action_references() {
    let path = "/diseases/2/occurrence/measures/0/action";
    for (action, field) in [
        (
            json!({"kind": "close-gateway", "gateway": "river-port", "outside_market": "rouen"}),
            None,
        ),
        (json!({"kind": "seal-settlement"}), None),
        (json!({"kind": "stop-district-movement"}), None),
        (
            json!({"kind": "take-building", "building_type": "hospital", "days": 40, "rent": 1000}),
            None,
        ),
        (
            json!({"kind": "flight", "classes": ["smallholder"], "share": 250, "days": 60}),
            None,
        ),
        (
            json!({"kind": "send-household", "overlord": "crown", "household": "chapter", "travel_days": 3, "shortening": 200}),
            None,
        ),
        (
            json!({"kind": "take-building", "building_type": "nowhere", "days": 40}),
            Some("building_type"),
        ),
        (
            json!({"kind": "flight", "classes": ["nowhere"], "share": 250, "days": 60}),
            Some("classes[0]"),
        ),
        (
            json!({"kind": "send-household", "overlord": "crown", "household": "nowhere", "travel_days": 3, "shortening": 200}),
            Some("household"),
        ),
    ] {
        let result = with(POPULATION_FILE, path, action);
        if let Some(field) = field {
            assert!(
                result
                    .unwrap_err()
                    .contains(&format!(".measures[0].action.{field}:"))
            );
        } else {
            assert_eq!(result, Ok(()));
        }
    }
}

#[test]
fn delayed_care_uses_the_vital_rates_care_for_that_disease() {
    let mut files = fixture();
    let population = files.get_mut(POPULATION_FILE).unwrap();
    let plague = &mut population["diseases"][2]["occurrence"];
    plague["care_after"] = json!({"overlord": "crown", "household": "chapter", "days": 5});
    plague["removal"] = json!({"household": "chapter", "share": 100});
    assert!(
        load(&files)
            .unwrap_err()
            .contains(".occurrence.care_after:")
    );

    files.get_mut(POPULATION_FILE).unwrap()["vital_rates"]["care"][0]["cause"] =
        json!({"kind": "disease", "disease": "plague"});
    assert_eq!(load(&files), Ok(()));
}
