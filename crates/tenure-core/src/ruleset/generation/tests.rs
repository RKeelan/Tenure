use serde_json::json;

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with, with_more};

const FILE: &str = "generation.json";

#[test]
fn priors_load_and_round_trip() {
    let files = fixture();
    load(&files).unwrap();
    let section: GenerationSection = serde_json::from_value(files[FILE].clone()).unwrap();
    assert_eq!(serde_json::to_value(section).unwrap(), files[FILE]);
}

#[test]
fn generation_file_is_required() {
    let mut files = fixture();
    files.remove(FILE);
    assert!(load(&files).unwrap_err().contains(FILE));
}

#[test]
fn selectors_must_be_distinct_even_with_empty_location_or_different_notes() {
    let mut row = fixture()[FILE]["priors"][0].clone();
    row["location"] = json!({});
    let duplicate = format!("{FILE}: priors[3]: this selector is already given");
    assert_eq!(with_more(FILE, "/priors", row), Err(duplicate.clone()));

    let mut row = fixture()[FILE]["priors"][1].clone();
    row["location"]["market_distance"]["most"] = json!({"value": 180, "note": "illustrative"});
    assert_eq!(with_more(FILE, "/priors", row), Err(duplicate));
}

#[test]
fn references_resolve_in_the_sections_that_declare_them() {
    for (pointer, field) in [
        ("/0/settlement_kind", "priors[0].settlement_kind"),
        ("/1/location/street_rank", "priors[1].location.street_rank"),
        (
            "/1/location/enclosure/work",
            "priors[1].location.enclosure.work",
        ),
        ("/1/location/quarter", "priors[1].location.quarter"),
        (
            "/0/plan/land_use/0/id",
            "priors[0].plan.land_use[nowhere].id",
        ),
        (
            "/0/plan/land_by_status/0/id",
            "priors[0].plan.land_by_status[nowhere].id",
        ),
        (
            "/0/plan/street_widths/0/id",
            "priors[0].plan.street_widths[nowhere].id",
        ),
        (
            "/0/plan/buildings/0/id",
            "priors[0].plan.buildings[nowhere].id",
        ),
        (
            "/0/plan/buildings/0/roofs/0/id",
            "priors[0].plan.buildings[row-house].roofs[nowhere].id",
        ),
        (
            "/0/plan/buildings/0/walls/0/id",
            "priors[0].plan.buildings[row-house].walls[nowhere].id",
        ),
        (
            "/0/plan/buildings/0/dwellings/0/id",
            "priors[0].plan.buildings[row-house].dwellings[nowhere].id",
        ),
        (
            "/0/per_thousand_residents/establishments/0/id",
            "priors[0].per_thousand_residents.establishments[nowhere].id",
        ),
        (
            "/0/per_thousand_residents/facilities/0/id",
            "priors[0].per_thousand_residents.facilities[nowhere].id",
        ),
        (
            "/0/per_thousand_residents/institutional_households/0/id",
            "priors[0].per_thousand_residents.institutional_households[nowhere].id",
        ),
        (
            "/0/per_thousand_residents/actors/0/id",
            "priors[0].per_thousand_residents.actors[nowhere].id",
        ),
        (
            "/0/people/statuses/0/id",
            "priors[0].people.statuses[nowhere].id",
        ),
        (
            "/0/people/classes/0/id",
            "priors[0].people.classes[nowhere].id",
        ),
        (
            "/0/people/occupations/0/id",
            "priors[0].people.occupations[nowhere].id",
        ),
        (
            "/0/people/occupations/0/shares/0/id",
            "priors[0].people.occupations[artisan].shares[nowhere].id",
        ),
        (
            "/0/people/tenures/0/tenure",
            "priors[0].people.tenures[0].tenure",
        ),
        (
            "/2/country/land_per_household/0/id",
            "priors[2].country.land_per_household[nowhere].id",
        ),
        (
            "/2/country/animals_per_thousand_households/0/id",
            "priors[2].country.animals_per_thousand_households[nowhere].id",
        ),
    ] {
        refuses(pointer, field, json!("nowhere"));
    }
}

#[test]
fn references_must_be_applicable() {
    refuses(
        "/1/location/enclosure/work",
        "priors[1].location.enclosure.work",
        json!("well"),
    );
    refuses(
        "/0/plan/buildings/0/roofs/0/id",
        "priors[0].plan.buildings[row-house].roofs[slate].id",
        json!("slate"),
    );
    refuses(
        "/0/plan/buildings/0/dwellings/0/id",
        "priors[0].plan.buildings[row-house].dwellings[bed].id",
        json!("bed"),
    );
    refuses(
        "/0/people/tenures/0/object",
        "priors[0].people.tenures[0].object",
        json!("levy"),
    );
    let duplicate = fixture()[FILE]["priors"][0]["people"]["tenures"][0].clone();
    assert_eq!(
        with_more(FILE, "/priors/0/people/tenures", duplicate),
        Err(format!(
            "{FILE}: priors[0].people.tenures[2]: this tenure and object are already given"
        ))
    );
}

#[test]
fn quarters_link_society_to_foundation_layouts() {
    for (pointer, value, field) in [
        ("/quarters/0/foundation", json!("nowhere"), "foundation"),
        ("/quarters/0/status", json!("free"), "status"),
    ] {
        let error = with(FILE, pointer, value).unwrap_err();
        assert!(
            error.starts_with(&format!("{FILE}: quarters[burgesses-quarter].{field}:")),
            "{error}"
        );
    }
    let duplicate = json!({"id": "second-name", "foundation": "new-town", "status": "burgess"});
    assert_eq!(
        with_more(FILE, "/quarters", duplicate),
        Err(format!(
            "{FILE}: quarters[second-name]: this foundation and status are already given"
        ))
    );

    let mut files = fixture();
    let status = files.get_mut("society.json").unwrap()["statuses"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|status| status["id"] == "burgess")
        .unwrap();
    status["quarters"] = json!(["nowhere"]);
    assert_eq!(
        load(&files),
        Err(
            "society.json: statuses[burgess].quarters[0]: there is no kind of quarter `nowhere`"
                .into()
        )
    );
    files.get_mut("generation.json").unwrap()["quarters"][0]["id"] = json!("nowhere");
    files.get_mut("generation.json").unwrap()["priors"][1]["location"]["quarter"] =
        json!("nowhere");
    load(&files).unwrap();
}

#[test]
fn standalone_quarters_can_be_named_by_statuses_and_priors() {
    let mut files = fixture();
    files.get_mut(FILE).unwrap()["priors"][1]["location"]["quarter"] = json!("inhabitants-quarter");
    load(&files).unwrap();
    assert_eq!(
        with_more(FILE, "/quarters", json!({"id": "another-quarter"})),
        Ok(())
    );
}

#[test]
fn a_foundation_quarter_requires_both_foundation_and_status() {
    for (quarter, field, given) in [
        (
            json!({"id": "partial-quarter", "foundation": "new-town"}),
            "status",
            "foundation",
        ),
        (
            json!({"id": "partial-quarter", "status": "burgess"}),
            "foundation",
            "status",
        ),
    ] {
        assert_eq!(
            with_more(FILE, "/quarters", quarter),
            Err(format!(
                "{FILE}: quarters[partial-quarter].{field}: required when {given} is given"
            ))
        );
    }
}

#[test]
fn ranges_must_be_ordered_and_within_their_domain() {
    refuses(
        "/1/location/market_distance/least",
        "priors[1].location.market_distance",
        json!(181),
    );
    refuses(
        "/0/plan/plot_depth/least",
        "priors[0].plan.plot_depth",
        json!(0),
    );
    refuses(
        "/0/people/classes/0/range/most",
        "priors[0].people.classes[artisan].range",
        json!(1001),
    );
    refuses(
        "/0/plan/buildings/0/storeys/most",
        "priors[0].plan.buildings[row-house].storeys",
        json!(4),
    );
    refuses(
        "/0/per_thousand_residents/facilities/0",
        "priors[0].per_thousand_residents.facilities[well]",
        json!({"id": "well"}),
    );
    refuses(
        "/2/country/field_aspect/least",
        "priors[2].country.field_aspect",
        json!(99),
    );
}

fn refuses(pointer: &str, field: &str, value: serde_json::Value) {
    let error = with(FILE, &format!("/priors{pointer}"), value).unwrap_err();
    assert!(error.starts_with(&format!("{FILE}: {field}:")), "{error}");
}
