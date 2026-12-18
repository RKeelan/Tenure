use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load, with};

fn field(pointer: &str, value: Value) -> Result<(), String> {
    with("settlements.json", &format!("/fields/{pointer}"), value)
}

#[test]
fn a_field_has_sources_with_strength_and_a_positive_recomputation_period() {
    for (pointer, value, error) in [
        (
            "0/sources",
            json!([]),
            "contamination].sources: it gives no source",
        ),
        (
            "0/sources/0/strength",
            json!(0),
            "contamination].sources[0].strength: a strength is at least 1",
        ),
        (
            "2/recompute_days",
            json!(0),
            "fire-risk].recompute_days: a recomputation period is at least 1",
        ),
    ] {
        assert_eq!(
            field(pointer, value),
            Err(format!("settlements.json: fields[{error}"))
        );
    }
}

#[test]
fn sources_name_declarations_of_the_right_kind() {
    for (pointer, value, message) in [
        (
            "0/sources/0/source/work",
            json!("missing"),
            "there is no kind of work `missing`",
        ),
        (
            "0/sources/3/source/channel",
            json!("pond"),
            "`pond` is a kind of water that is not a channel",
        ),
        (
            "3/sources/0/source/body",
            json!("canal"),
            "`canal` is a kind of water that is not a body",
        ),
        (
            "2/sources/0/source/part",
            json!("wall"),
            "`thatch` is not a material for a wall",
        ),
        (
            "2/sources/2/source/establishment_kind",
            json!("missing"),
            "there is no kind of establishment `missing`",
        ),
        (
            "2/sources/3/season",
            json!("missing"),
            "there is no mark `missing`",
        ),
    ] {
        assert!(
            field(pointer, value).unwrap_err().ends_with(message),
            "{pointer}"
        );
    }
    assert_eq!(
        field(
            "3/sources/0/source",
            json!({"kind": "land", "land_kind": "meadow"})
        ),
        Ok(())
    );
    assert!(
        field(
            "3/sources/0/source",
            json!({"kind": "land", "land_kind": "missing"})
        )
        .unwrap_err()
        .ends_with("there is no kind of land `missing`")
    );
}

#[test]
fn mitigation_has_a_share_and_names_posts_or_a_rule_that_sets_distances() {
    for (pointer, value, message) in [
        ("share", json!(0), "a share is at least 1"),
        (
            "share",
            json!(1001),
            "1001 is too large for a share, which is at most 1000",
        ),
        ("by/posts", json!(0), "a number of posts is at least 1"),
        (
            "by/occupation",
            json!("missing"),
            "there is no occupation `missing`",
        ),
        (
            "by",
            json!({"kind": "distance-rule", "rule": "missing"}),
            "there is no building rule `missing`",
        ),
        (
            "by",
            json!({"kind": "distance-rule", "rule": "lords-rule"}),
            "building rule `lords-rule` sets no distances",
        ),
    ] {
        assert!(
            field(&format!("0/mitigation/0/{pointer}"), value)
                .unwrap_err()
                .ends_with(message),
            "{pointer}"
        );
    }
    assert_eq!(
        field(
            "0/mitigation/0/by",
            json!({"kind": "distance-rule", "rule": "town-ordinance"})
        ),
        Ok(())
    );
}

#[test]
fn household_waste_names_a_per_head_recipe_output() {
    let mut files = fixture();
    let settlements = files.get_mut("settlements.json").unwrap();
    settlements["fields"][0]["sources"][0]["source"] =
        json!({"kind": "household-waste", "good": "wheat", "threshold": 500});
    settlements["fields"][0]["mitigation"][0]["by"] =
        json!({"kind": "waste-removal", "good": "wheat"});
    assert_eq!(
        load(&files),
        Err("settlements.json: fields[contamination].sources[0].source.good: `wheat` is not an output of a per-head recipe".into())
    );

    files.get_mut("production.json").unwrap()["recipes"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "household-by-product",
            "venue": {"kind": "household"},
            "per_head": true,
            "outputs": [{"good": "wheat", "quantity": 1}]
        }));
    assert_eq!(load(&files), Ok(()));

    let settlements = files.get_mut("settlements.json").unwrap();
    settlements["fields"][0]["sources"][0]["source"]["threshold"] = json!(-1);
    assert_eq!(
        load(&files),
        Err("settlements.json: fields[contamination].sources[0].source.threshold: a threshold is at least 0".into())
    );
}
