use serde_json::json;

use crate::ruleset::actors::tests::{fixture, load, with, with_more};

const FILE: &str = "generation.json";

#[test]
fn thresholds_and_reference_ranges_are_optional() {
    let mut files = fixture();
    let generation = files.get_mut(FILE).unwrap().as_object_mut().unwrap();
    generation.remove("thresholds");
    generation.remove("reference_ranges");
    load(&files).unwrap();
}

#[test]
fn bounds_and_measurement_windows_are_checked() {
    for (pointer, value, field) in [
        ("/thresholds/0/bounds", json!({}), "thresholds[0].bounds"),
        (
            "/thresholds/0/bounds",
            json!({"least": 1801, "most": 1800}),
            "thresholds[0].bounds",
        ),
        (
            "/thresholds/1/bounds/least",
            json!(-1),
            "thresholds[1].bounds.least",
        ),
        ("/thresholds/0/years", json!(0), "thresholds[0].years"),
        (
            "/reference_ranges/0/bounds/most",
            json!(100),
            "reference_ranges[0].bounds",
        ),
        (
            "/reference_ranges/0/years",
            json!(0),
            "reference_ranges[0].years",
        ),
    ] {
        let error = with(FILE, pointer, value).unwrap_err();
        assert!(error.starts_with(&format!("{FILE}: {field}:")), "{error}");
    }
}

#[test]
fn metric_kinds_and_their_fields_are_closed() {
    for (pointer, value) in [
        ("/thresholds/0/metric/kind", json!("anything")),
        ("/thresholds/0/metric", json!({"kind": "stock-days"})),
        (
            "/thresholds/0/metric",
            json!({"kind": "density", "good": "wheat"}),
        ),
        ("/thresholds/0/severity", json!("info")),
        ("/reference_ranges/0/place", json!("")),
        ("/reference_ranges/0/source", json!("")),
    ] {
        assert!(with(FILE, pointer, value).unwrap_err().contains(FILE));
    }
}

#[test]
fn metric_references_resolve_to_declared_values() {
    for (metric, field) in [
        (
            json!({"kind": "consumption-per-head", "good": "missing"}),
            "good",
        ),
        (
            json!({"kind": "price-against-reference", "good": "well-water"}),
            "good",
        ),
        (
            json!({"kind": "households-at-recourse-step", "class": "missing", "step": "arrears"}),
            "class",
        ),
        (
            json!({"kind": "households-at-recourse-step", "class": "smallholder", "step": "bind"}),
            "step",
        ),
        (json!({"kind": "land-share", "class": "missing"}), "class"),
        (
            json!({"kind": "land-share", "class": "smallholder", "land_kind": "missing"}),
            "land_kind",
        ),
        (
            json!({"kind": "deaths-by-cause", "cause": {"kind": "disease", "disease": "missing"}}),
            "cause.disease",
        ),
        (
            json!({"kind": "ground-field-exposure", "field": "missing"}),
            "field",
        ),
        (
            json!({"kind": "works-unfinished", "work": "missing"}),
            "work",
        ),
    ] {
        let error = with(FILE, "/reference_ranges/0/metric", metric).unwrap_err();
        let path = format!("{FILE}: reference_ranges[0].metric.{field}:");
        assert!(error.starts_with(&path), "{error}");
    }
}

#[test]
fn metrics_require_goods_suited_to_what_they_measure() {
    for (kind, good, reason) in [
        (
            "stock-days",
            "well-water",
            "`well-water` is a flow good, which is never stocked",
        ),
        (
            "outside-trade-dependence",
            "midwifery",
            "`midwifery` cannot be carried by outside trade",
        ),
        (
            "staple-wage-share",
            "wine",
            "good `wine` is not a staple of any class",
        ),
    ] {
        let error = with(
            FILE,
            "/thresholds/0/metric",
            json!({"kind": kind, "good": good}),
        )
        .unwrap_err();
        assert_eq!(
            error,
            format!("{FILE}: thresholds[0].metric.good: {reason}")
        );
    }
}

#[test]
fn thresholds_can_use_declared_recourse_steps_land_kinds_and_diseases() {
    for metric in [
        json!({"kind": "households-at-recourse-step", "class": "smallholder", "step": "stock"}),
        json!({"kind": "land-share", "class": "smallholder", "land_kind": "pasture"}),
        json!({"kind": "deaths-by-cause", "cause": {"kind": "disease", "disease": "dysentery"}}),
        json!({"kind": "ground-field-exposure", "field": "crowding"}),
        json!({"kind": "works-failed", "work": "well"}),
    ] {
        with_more(
            FILE,
            "/thresholds",
            json!({"metric": metric, "bounds": {"most": 5}, "severity": "error", "years": 1}),
        )
        .unwrap();
    }
}

#[test]
fn a_land_share_cannot_exceed_the_whole() {
    let error = with_more(
        FILE,
        "/thresholds",
        json!({
            "metric": {"kind": "land-share", "class": "smallholder"},
            "bounds": {"least": 1001},
            "severity": "warning",
            "years": 1
        }),
    )
    .unwrap_err();
    assert!(
        error.contains(".bounds.least: must be from 0 to 1000"),
        "{error}"
    );
}
