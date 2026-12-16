use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::with_more;
use crate::ruleset::levies::LeviesSection;

/// Loads the fixture with an apportioned levy `extra` added, laid by the commune in money at
/// Michaelmas as a fixed total on each ward, with `base` merged into its base and `fields` into
/// the levy.
fn apportioned(base: Value, fields: Value) -> Result<(), String> {
    let mut levy = json!({
        "id": "extra",
        "actor_kind": "commune",
        "base": {
            "kind": "apportioned",
            "community": {"kind": "body", "actor_kind": "ward"},
            "total": {"kind": "fixed"},
        },
        "terms": {"denomination": {"kind": "money"}},
        "dates": [{"kind": "mark", "mark": "michaelmas"}],
    });
    for (key, value) in base.as_object().unwrap() {
        levy["base"][key] = value.clone();
    }
    for (key, value) in fields.as_object().unwrap() {
        if value.is_null() {
            levy.as_object_mut().unwrap().remove(key);
        } else {
            levy[key] = value.clone();
        }
    }
    with_more("levies.json", "/levies", levy)
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "levies.json: levies[extra].base.{field}: {message}"
    ))
}

#[test]
fn an_apportioned_levy_reads_and_writes_every_field() {
    let json = json!({"levies": [{
        "id": "taille",
        "actor_kind": "commune",
        "base": {
            "kind": "apportioned",
            "community": {"kind": "bodies", "actor_kind": "ward", "key": "frontage"},
            "total": {"kind": "charge", "fund": "chamber", "charge": "feast"},
            "assessors": "officers",
        },
        "terms": {"denomination": {"kind": "money"}},
        "dates": [{"kind": "mark", "mark": "michaelmas"}],
    }]});
    let section: LeviesSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let taille = section.levies.get("taille").unwrap().apportioned().unwrap();
    assert_eq!(taille.community.body().map(Id::as_str), Some("ward"));
    let households: Community =
        serde_json::from_value(json!({"kind": "households", "key": "heads"})).unwrap();
    assert_eq!(households.body(), None);
    let rate: Total = serde_json::from_value(json!({"kind": "rate", "rate": 50})).unwrap();
    assert_eq!(
        serde_json::to_value(&rate).unwrap(),
        json!({"kind": "rate", "rate": 50})
    );
}

#[test]
fn the_community_and_its_key_are_checked() {
    let community = |community: Value| apportioned(json!({"community": community}), json!({}));
    assert_eq!(
        community(json!({"kind": "body", "actor_kind": "ward"})),
        Ok(())
    );
    assert_eq!(
        community(json!({"kind": "body", "actor_kind": "nowhere"})),
        failure(
            "community.actor_kind",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        community(json!({"kind": "body", "actor_kind": "church"})),
        failure(
            "community.actor_kind",
            "`church` has no key to divide the total among its members by"
        )
    );
    let bodies = |key: &str| community(json!({"kind": "bodies", "actor_kind": "ward", "key": key}));
    assert_eq!(bodies("assessment"), Ok(()));
    assert_eq!(
        community(json!({"kind": "bodies", "actor_kind": "church", "key": "heads"})),
        failure(
            "community.actor_kind",
            "`church` has no key to divide the total among its members by"
        )
    );
    assert_eq!(
        bodies("band"),
        failure(
            "community.key",
            "a body has no band of assessment to divide the total by"
        )
    );
    let households = |key: &str| community(json!({"kind": "households", "key": key}));
    assert_eq!(households("band"), Ok(()));
    assert_eq!(households("wealth"), Ok(()));
    let none = HoldingsSection::default();
    assert_eq!(
        check_key(Key::Assessment, &none, "households"),
        Err(FieldError::new(
            "key",
            "the ruleset declares no assessment, so households have no assessment to divide the \
             total by"
        ))
    );
    assert_eq!(
        check_key(Key::Band, &none, "households"),
        Err(FieldError::new(
            "key",
            "the ruleset declares no assessment, so households have no band to divide the total \
             by"
        ))
    );
    assert_eq!(check_key(Key::Heads, &none, "households"), Ok(()));
}

#[test]
fn the_total_and_the_assessors_are_checked() {
    let total = |total: Value| apportioned(json!({"total": total}), json!({}));
    assert_eq!(total(json!({"kind": "rate", "rate": 50})), Ok(()));
    assert_eq!(
        total(json!({"kind": "rate", "rate": 0})),
        failure("total.rate", "a rate is at least 1")
    );
    assert_eq!(
        apportioned(
            json!({"total": {"kind": "rate", "rate": 50}}),
            json!({"terms": {"denomination": {"kind": "good", "good": "wheat"}}})
        ),
        failure(
            "total",
            "a rate on the assessment is in the assessment's unit, and the terms are not"
        )
    );
    assert_eq!(
        total(json!({"kind": "charge", "fund": "chamber", "charge": "feast"})),
        Ok(())
    );
    assert_eq!(
        total(json!({"kind": "charge", "fund": "nowhere", "charge": "feast"})),
        failure(
            "total.fund",
            "the kind of actor `commune` has no fund `nowhere`"
        )
    );
    assert_eq!(
        total(json!({"kind": "charge", "fund": "chamber", "charge": "nowhere"})),
        failure("total.charge", "the fund `chamber` has no charge `nowhere`")
    );
    assert_eq!(
        apportioned(
            json!({"total": {"kind": "charge", "fund": "chamber", "charge": "feast"}}),
            json!({"terms": {"denomination": {"kind": "good", "good": "wheat"}}})
        ),
        failure(
            "total",
            "a fund's charge is in money, and the terms are not"
        )
    );
    assert_eq!(
        apportioned(json!({"assessors": "members"}), json!({})),
        Ok(())
    );
    assert_eq!(
        apportioned(
            json!({"community": {"kind": "households", "key": "heads"}, "assessors": "members"}),
            json!({})
        ),
        failure(
            "assessors",
            "households without a body have no members to assess their shares, so the payee's \
             officers do"
        )
    );
}
