use serde_json::json;

use super::*;
use crate::ruleset::Ruleset;
use crate::ruleset::actors::tests::{fixture, load, with};

const POPULATION: &str = "population.json";

fn fixture_mechanisms() -> Mechanisms {
    Ruleset::from_files(
        fixture()
            .into_iter()
            .map(|(name, json)| (name, json.to_string().into_bytes())),
    )
    .unwrap()
    .mechanisms
}

#[test]
fn movement_parameters_and_references_are_checked() {
    assert_eq!(load(&fixture()), Ok(()));
    for (field, value) in [
        ("pull/base_rate", json!(1001)),
        ("pull/distributions/0", json!("missing")),
        ("pull/gateways/0/gateway", json!("missing")),
        ("pull/singles/hire", json!([])),
        ("pull/singles/hire/0", json!("bath-keeper-by-the-day")),
        ("arrival/days", json!(0)),
        ("arrival/idle_class", json!("smallholder")),
        ("arrival/join", json!(0)),
        ("moving_house/reached_months", json!(0)),
        ("moving_house/settled_months", json!(0)),
        ("moving_house/share", json!(0)),
        ("moving_house/share", json!(1001)),
        ("leaving_in_deficit/return_years", json!(0)),
        ("leaving_in_deficit/goods", json!(1001)),
        ("refugees/distributions", json!([])),
        ("refugees/floods/0", json!("fire")),
        ("refugees/enlist/household", json!("missing")),
        ("refugees/enlist/share", json!(31)),
        ("between_rural_units/distance", json!(0)),
        ("between_rural_units/tenures/0", json!("burgage")),
    ] {
        let error = with(POPULATION, &format!("/movement/{field}"), value).unwrap_err();
        assert!(
            error.starts_with("population.json: movement."),
            "{field}: {error}"
        );
    }
}

#[test]
fn arrivals_are_at_a_fixed_rate_or_in_proportion_to_the_residents() {
    let gateway = "/movement/pull/gateways/0";
    let proportional = json!({"gateway": "river-port", "per_thousand_residents": 750});
    assert_eq!(with(POPULATION, gateway, proportional), Ok(()));
    for arrivals in [
        json!({"gateway": "river-port"}),
        json!({"gateway": "river-port", "rate": 2500, "per_thousand_residents": 750}),
    ] {
        assert_eq!(
            with(POPULATION, gateway, arrivals).unwrap_err(),
            "population.json: movement.pull.gateways[0]: arrivals give a rate or a rate per \
             thousand residents, exactly one"
        );
    }
}

#[test]
fn harvest_refugees_use_the_rated_yield_of_land() {
    let mut files = fixture();
    let refugees = &mut files.get_mut(POPULATION).unwrap()["movement"]["refugees"];
    refugees["floods"] = json!([]);
    assert!(
        load(&files)
            .unwrap_err()
            .contains("give a harvest threshold")
    );

    files.get_mut(POPULATION).unwrap()["movement"]["refugees"]["harvest_below"] = json!(450);
    assert_eq!(load(&files), Ok(()));

    files.get_mut("holdings.json").unwrap()["assessment"]["survey"] = json!({"kind": "value"});
    let error = load(&files).unwrap_err();
    assert!(
        error.ends_with("requires an assessment by yield"),
        "{error}"
    );
}

#[test]
fn rural_movement_accepts_tenures_with_unrestricted_holders() {
    assert_eq!(
        with("holdings.json", "/tenures/4/holders", json!([])),
        Ok(())
    );
}

#[test]
fn classes_using_default_recourse_require_leaving_in_deficit() {
    let mut sections = fixture_mechanisms();
    sections.credit.recourse = Default::default();
    let movement = &mut sections.population.movement;
    movement.leaving_in_deficit = None;

    let error = sections
        .population
        .movement
        .resolve_earlier_sections(&sections)
        .unwrap_err()
        .to_string();
    assert!(error.starts_with("society.json: classes["), "{error}");
    assert!(error.ends_with("movement.leaving_in_deficit"), "{error}");
}

#[test]
fn demolition_requires_displacement_without_displacing_hazards() {
    let mut sections = fixture_mechanisms();
    sections.settlements.hazards = Default::default();
    sections.population.movement.displacement = None;

    let error = sections
        .population
        .movement
        .resolve_earlier_sections(&sections)
        .unwrap_err()
        .to_string();
    assert!(
        error.starts_with("settlements.json: building_rules[town-ordinance].changes[3]:"),
        "{error}"
    );
    assert!(error.ends_with("movement.displacement"), "{error}");
}

#[test]
fn building_a_home_requires_moving_house_and_tenants_displacement() {
    let mut sections = fixture_mechanisms();
    sections.settlements.hazards = Default::default();
    sections.settlements.building_rules = Default::default();
    sections.population.movement.displacement = None;
    let error = |sections: &Mechanisms| {
        sections
            .population
            .movement
            .resolve_earlier_sections(sections)
            .unwrap_err()
            .to_string()
    };
    let found = error(&sections);
    assert!(
        found.starts_with("settlements.json: private_building.own_homes.sitting_tenants: "),
        "{found}"
    );
    assert!(found.ends_with("movement.displacement"), "{found}");

    sections.population.movement.moving_house = None;
    let found = error(&sections);
    assert!(
        found.starts_with("settlements.json: private_building.own_homes: "),
        "{found}"
    );
    assert!(found.ends_with("movement.moving_house"), "{found}");
}

#[test]
fn households_that_move_house_need_a_rent_for_each_step_of_dwelling() {
    let without = |rent: &str, moving: bool| {
        let mut files = fixture();
        files.get_mut("levies.json").unwrap()["levies"]
            .as_array_mut()
            .unwrap()
            .retain(|levy| levy["id"] != rent);
        if !moving {
            for (file, rule, field) in [
                (POPULATION, "movement", "moving_house"),
                ("settlements.json", "private_building", "own_homes"),
            ] {
                files.get_mut(file).unwrap()[rule]
                    .as_object_mut()
                    .unwrap()
                    .remove(field);
            }
            // A kind started as an own home needs the rule that says who builds one.
            for work in files.get_mut("settlements.json").unwrap()["works"]
                .as_array_mut()
                .unwrap()
            {
                if let Some(starters) = work.get_mut("started_by") {
                    starters
                        .as_array_mut()
                        .unwrap()
                        .retain(|starter| starter != "own-home");
                }
            }
        }
        load(&files)
    };
    let failure = |field: &str, tenure: &str, share: &str| {
        Err(format!(
            "society.json: {field}.want.share: households move house by comparing rents, and no \
             due by dwelling is under a tenure {tenure} that is open to households, so `{share}` \
             has no rent"
        ))
    };
    assert_eq!(
        without("house-rent", true),
        failure(
            "classes[great].ladder.rungs[hotel]",
            "other than by the night",
            "house"
        )
    );
    assert_eq!(
        without("bed-rent", true),
        failure("classes[labourer].ladder.rungs[bed]", "by the night", "bed")
    );
    assert_eq!(without("house-rent", false), Ok(()));
    assert_eq!(without("bed-rent", false), Ok(()));
}

#[test]
fn earlier_sections_require_the_movement_rules_they_invoke() {
    for (kind, file, declaration) in [
        ("leaving_in_deficit", "credit.json", "recourse["),
        ("attached", "actors.json", "actors["),
        ("displacement", "settlements.json", "hazards["),
        ("pull", "settlements.json", "foundations["),
        ("directed", "settlements.json", "foundations["),
    ] {
        let error = with(POPULATION, &format!("/movement/{kind}"), json!(null)).unwrap_err();
        assert!(
            error.starts_with(&format!("{file}: {declaration}")),
            "{error}"
        );
        assert!(error.ends_with(&format!("movement.{kind}")), "{error}");
    }
}

#[test]
fn movement_rules_require_their_fallbacks() {
    for (kind, field) in [
        ("arrival", "arrival"),
        ("between_rural_units", "leaving_in_deficit.destination"),
    ] {
        let error = with(POPULATION, &format!("/movement/{kind}"), json!(null)).unwrap_err();
        assert!(
            error.starts_with(&format!("population.json: movement.{field}:")),
            "{error}"
        );
        assert!(error.ends_with(&format!("movement.{kind}")), "{error}");
    }
}

#[test]
fn epidemic_measures_and_refugee_risk_use_movement() {
    let mut files = fixture();
    let population = files.get_mut(POPULATION).unwrap();
    population["diseases"][2]["occurrence"]["measures"][0]["action"] =
        json!({"kind": "flight", "classes": ["smallholder"], "share": 250, "days": 60});
    population["movement"]["flight"] = json!(null);
    let error = load(&files).unwrap_err();
    assert!(error.ends_with("movement.flight"), "{error}");

    let population = files.get_mut(POPULATION).unwrap();
    population["movement"]["flight"] = json!({});
    population["diseases"][2]["occurrence"]["entry"]["yearly_chance"] = json!(2);
    population["diseases"][2]["occurrence"]["entry"]["refugees"] =
        json!([{"distribution": "lenten-alms", "factor": 1500}]);
    assert_eq!(load(&files), Ok(()));

    files.get_mut(POPULATION).unwrap()["movement"]["refugees"] = json!(null);
    let error = load(&files).unwrap_err();
    assert!(
        error.contains("movement.refugees does not name distribution"),
        "{error}"
    );
}
