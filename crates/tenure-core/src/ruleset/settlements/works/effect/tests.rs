use serde_json::{Value, json};

use super::super::tests::{building_form, extra};
use super::Effect;
use crate::document::Id;
use crate::ruleset::number::Number;

/// The fixture with a kind of work `extra` of the form `kind` whose effects are `effects`.
fn effects(kind: &str, effects: Value) -> Result<(), String> {
    let form = if kind == "building" {
        building_form(json!({}))
    } else {
        json!({ "kind": kind })
    };
    extra(form, json!({ "effects": effects }))
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "settlements.json: works[extra].effects[{field}: {message}"
    ))
}

#[test]
fn mitigation_names_a_declared_ground_field() {
    assert_eq!(
        effects(
            "segment",
            json!([{"kind": "mitigation", "field": "missing", "share": 400}])
        ),
        failure("0].field", "there is no ground field `missing`")
    );
}

#[test]
fn protection_and_flooding_name_declared_floods() {
    for mut effect in [
        json!({"kind": "protection", "hazard": "flood", "share": 400}),
        json!({"kind": "flooding", "hazard": "flood", "rise": 20}),
    ] {
        assert_eq!(effects("segment", json!([effect])), Ok(()));
        for hazard in ["fire", "causeway-failure"] {
            effect["hazard"] = json!(hazard);
            assert_eq!(
                effects("segment", json!([effect])),
                failure("0].hazard", &format!("`{hazard}` is not a flood"))
            );
        }
        effect["hazard"] = json!("missing");
        assert_eq!(
            effects("segment", json!([effect])),
            failure("0].hazard", "there is no hazard `missing`")
        );
    }
}

#[test]
fn an_effect_reads_and_writes_every_field() {
    let json = json!([
        {"kind": "route", "leg_kind": "road", "capacity": 40, "time": 800, "closes": true},
        {"kind": "gateway", "tonnes": 100},
        {"kind": "source", "source": "spring"},
        {"kind": "channel", "channel": "aqueduct"},
        {"kind": "mitigation", "field": "contamination", "share": 600},
        {"kind": "protection", "hazard": "flood", "share": 900},
        {"kind": "enclosure"},
        {"kind": "diversion", "share": 300},
        {"kind": "flooding", "hazard": "flood", "rise": 20},
    ]);
    let read: Vec<Effect> = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(
        read[0],
        Effect::Route {
            leg_kind: Some(Id::new("road").unwrap()),
            capacity: Some(Number::new(40)),
            time: Some(Number::new(800)),
            closes: true,
        }
    );
    assert_eq!(serde_json::to_value(&read).unwrap(), json);
}

#[test]
fn a_route_effect_is_on_a_segment_or_a_leg() {
    let route = json!([{"kind": "route", "closes": true}]);
    assert_eq!(effects("segment", route.clone()), Ok(()));
    assert_eq!(effects("leg", route.clone()), Ok(()));
    assert_eq!(
        effects("water", route),
        failure(
            "0]",
            "only a work on a street segment or a leg has an effect on a route"
        )
    );
}

#[test]
fn a_route_effect_does_something_within_bounds() {
    let route = |effect: Value| effects("segment", json!([effect]));
    assert_eq!(
        route(json!({"kind": "route"})),
        failure(
            "0]",
            "it gives no kind of leg, capacity or time, and does not close"
        )
    );
    assert_eq!(
        route(json!({"kind": "route", "leg_kind": "road", "capacity": 1, "time": 1000000})),
        Ok(())
    );
    assert_eq!(
        route(json!({"kind": "route", "leg_kind": "lane"})),
        failure("0].leg_kind", "there is no kind of leg `lane`")
    );
    assert_eq!(
        route(json!({"kind": "route", "capacity": 0})),
        failure("0].capacity", "a capacity is at least 1")
    );
    assert!(route(json!({"kind": "route", "time": 0})).is_err());
    assert!(route(json!({"kind": "route", "time": 1000001})).is_err());
}

#[test]
fn a_gateway_effect_is_off_a_parcel_and_adds_capacity() {
    let gateway = json!([{"kind": "gateway", "tonnes": 50}]);
    assert_eq!(effects("water", gateway.clone()), Ok(()));
    assert_eq!(
        effects("ground", gateway),
        failure("0]", "a work on a parcel does not stand at a gateway")
    );
    assert_eq!(
        effects("point", json!([{"kind": "gateway", "tonnes": 50}])),
        failure("0]", "a work at a point does not stand at a gateway")
    );
    assert_eq!(
        effects("water", json!([{"kind": "gateway", "tonnes": 0}])),
        failure("0].tonnes", "a capacity is at least 1")
    );
}

#[test]
fn an_effect_on_the_water_network_is_of_a_water_feature() {
    for effect in [
        json!({"kind": "source", "source": "spring"}),
        json!({"kind": "channel", "channel": "aqueduct"}),
        json!({"kind": "diversion", "share": 200}),
    ] {
        assert_eq!(effects("water", json!([effect])), Ok(()));
        assert_eq!(
            effects("segment", json!([effect])),
            failure("0]", "only a water feature is part of the water network")
        );
    }
    assert_eq!(
        effects("water", json!([{"kind": "diversion", "share": 1001}])),
        failure(
            "0].share",
            "1001 is too large for a share of capacity, which is at most 1000"
        )
    );
}

#[test]
fn only_a_fortification_encloses() {
    let enclosure = json!([{"kind": "enclosure"}]);
    assert_eq!(effects("fortification", enclosure.clone()), Ok(()));
    assert_eq!(
        effects("building", enclosure),
        failure("0]", "only a fortification encloses")
    );
}

#[test]
fn a_share_or_a_rise_is_from_1_to_1000() {
    let one = |effect: Value| effects("building", json!([effect]));
    assert_eq!(
        one(json!({"kind": "mitigation", "field": "contamination", "share": 1000})),
        Ok(())
    );
    assert_eq!(
        one(json!({"kind": "mitigation", "field": "contamination", "share": 0})),
        failure("0].share", "a share is at least 1")
    );
    assert_eq!(
        one(json!({"kind": "protection", "hazard": "flood", "share": 1001})),
        failure(
            "0].share",
            "1001 is too large for a share, which is at most 1000"
        )
    );
    assert_eq!(
        one(json!({"kind": "flooding", "hazard": "flood", "rise": 0})),
        failure("0].rise", "a rise in a yearly chance is at least 1")
    );
}

#[test]
fn no_effect_is_given_twice() {
    assert_eq!(
        effects(
            "water",
            json!([
                {"kind": "mitigation", "field": "contamination", "share": 100},
                {"kind": "mitigation", "field": "fire-risk", "share": 100},
                {"kind": "protection", "hazard": "flood", "share": 100},
                {"kind": "flooding", "hazard": "flood", "rise": 100},
            ])
        ),
        Ok(())
    );
    assert_eq!(
        effects(
            "water",
            json!([
                {"kind": "mitigation", "field": "contamination", "share": 100},
                {"kind": "mitigation", "field": "contamination", "share": 200},
            ])
        ),
        failure(
            "1]",
            "a `mitigation` effect on `contamination` is given twice"
        )
    );
    assert_eq!(
        effects(
            "segment",
            json!([{"kind": "route", "closes": true}, {"kind": "route", "time": 900}])
        ),
        failure("1]", "a `route` effect is given twice")
    );
}
