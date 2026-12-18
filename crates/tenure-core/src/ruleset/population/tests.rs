use serde_json::json;

use super::PopulationSection;
use crate::ruleset::actors::tests::{fixture, load, with, with_more};
use crate::ruleset::mechanisms::POPULATION_FILE;

#[test]
fn the_fixture_loads_round_trips_and_requires_population() {
    let mut files = fixture();
    assert_eq!(load(&files), Ok(()));
    let json = files.remove(POPULATION_FILE).unwrap();
    let section: PopulationSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(section).unwrap(), json);
    assert!(load(&files).unwrap_err().contains(POPULATION_FILE));
}

#[test]
fn vital_rates_check_schedule_bounds_and_references() {
    for (pointer, value, path) in [
        ("/mortality", json!([]), "mortality"),
        ("/mortality/0/age", json!(1), "mortality[1].age"),
        (
            "/mortality/0/deaths/female",
            json!(1001),
            "mortality[0].deaths.female",
        ),
        (
            "/mortality_factors/months/0/region",
            json!("nowhere"),
            "mortality_factors.months[0].region",
        ),
        (
            "/mortality_factors/months/0/month",
            json!(13),
            "mortality_factors.months[0].month",
        ),
        (
            "/mortality_factors/hunger/days",
            json!(0),
            "mortality_factors.hunger.days",
        ),
        (
            "/mortality_factors/hunger/bands/1/at_least",
            json!(7000),
            "mortality_factors.hunger.bands[1].at_least",
        ),
        (
            "/mortality_factors/fields/0/field",
            json!("nowhere"),
            "mortality_factors.fields[0].field",
        ),
        (
            "/mortality_factors/statuses/0/status",
            json!("nowhere"),
            "mortality_factors.statuses[0].status",
        ),
        (
            "/mortality_factors/settlement_kinds/0/settlement_kind",
            json!("nowhere"),
            "mortality_factors.settlement_kinds[0].settlement_kind",
        ),
        ("/childbirth", json!(1001), "childbirth"),
        ("/care/0/good", json!("wheat"), "care[0].good"),
        ("/care/0/reduction", json!(1001), "care[0].reduction"),
        ("/fertility/bands/5/births", json!(1), "fertility.bands"),
        (
            "/fertility/limits/0/rung",
            json!("nowhere"),
            "fertility.limits[0].rung",
        ),
        ("/marriage/age/female", json!(0), "marriage.age.female"),
        (
            "/marriage/ages/0/class",
            json!("nowhere"),
            "marriage.ages[0].class",
        ),
        (
            "/marriage/never/0/heir",
            json!(1001),
            "marriage.never[0].heir",
        ),
        (
            "/marriage/service/0/years",
            json!(0),
            "marriage.service[0].years",
        ),
        (
            "/marriage/service/0/class",
            json!("artisan"),
            "marriage.service[0]",
        ),
    ] {
        let error = with(POPULATION_FILE, &format!("/vital_rates{pointer}"), value).unwrap_err();
        assert!(
            error.starts_with(&format!("{POPULATION_FILE}: vital_rates.{path}:")),
            "{pointer}: {error}"
        );
    }
}

#[test]
fn care_resolves_diseases_and_disallows_duplicate_selectors() {
    let pointer = "/vital_rates/care";
    let mut care = json!({
        "good": "midwifery", "cause": { "kind": "disease", "disease": "smallpox" }, "reduction": 200
    });
    assert!(
        with_more(POPULATION_FILE, pointer, care.clone())
            .unwrap_err()
            .starts_with("population.json: vital_rates.care[1].cause.disease:")
    );
    care["cause"]["disease"] = json!("plague");
    assert_eq!(with_more(POPULATION_FILE, pointer, care), Ok(()));
    let files = fixture();
    let existing = files[POPULATION_FILE].pointer(pointer).unwrap()[0].clone();
    assert_eq!(
        with_more(POPULATION_FILE, pointer, existing),
        Err("population.json: vital_rates.care[1]: this selector is already given".into())
    );
}

#[test]
fn fertility_limits_check_only_ladders_households_can_use() {
    let mut files = fixture();
    let class = &mut files.get_mut("society.json").unwrap()["classes"][3];
    assert_eq!(class["id"], "smallholder");
    let ladder = class["ladder"].clone();
    class["ladder"]["rungs"][1]["id"] = json!("home");
    class["grades"] = json!([{ "id": "cottager", "ladder": ladder }]);
    assert_eq!(load(&files), Ok(()));

    files.get_mut("society.json").unwrap()["classes"][3]["grades"][0]["by"] =
        json!({ "kind": "status", "status": "serf" });
    assert!(
        load(&files)
            .unwrap_err()
            .starts_with("population.json: vital_rates.fertility.limits[0].rung:")
    );
}

#[test]
fn marriage_age_and_month_selectors_can_overlap_but_are_unique() {
    let age = json!({ "female": 24, "male": 28 });
    let class_only = json!({ "class": "smallholder", "age": age });
    let region_only = json!({ "region": "paris-basin", "age": age });
    let both = json!({ "class": "smallholder", "region": "paris-basin", "age": age });
    let ages = "/vital_rates/marriage/ages";
    let rows = json!([class_only, region_only, both]);
    assert_eq!(with(POPULATION_FILE, ages, rows.clone()), Ok(()));
    for row in rows.as_array().unwrap() {
        let mut duplicate = rows.clone();
        duplicate.as_array_mut().unwrap().push(row.clone());
        assert_eq!(
            with(POPULATION_FILE, ages, duplicate),
            Err(
                "population.json: vital_rates.marriage.ages[3]: this selector is already given"
                    .into()
            )
        );
    }
    assert_eq!(
        with(POPULATION_FILE, ages, json!([{ "age": age }])),
        Err(
            "population.json: vital_rates.marriage.ages[0]: a class or weather region is required"
                .into()
        )
    );

    let months = "/vital_rates/mortality_factors/months";
    let global = json!({ "month": 1, "factor": 1100 });
    let regional = json!({ "region": "paris-basin", "month": 1, "factor": 1120 });
    let rows = json!([global, regional]);
    assert_eq!(with(POPULATION_FILE, months, rows.clone()), Ok(()));
    for row in rows.as_array().unwrap() {
        let mut duplicate = rows.clone();
        duplicate.as_array_mut().unwrap().push(row.clone());
        assert_eq!(
            with(POPULATION_FILE, months, duplicate),
            Err("population.json: vital_rates.mortality_factors.months[2]: this selector is already given".into())
        );
    }
}
