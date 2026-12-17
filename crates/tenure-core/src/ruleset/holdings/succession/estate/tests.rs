use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load, with};
use crate::ruleset::holdings::{Debts, HoldingsSection, Minority, NoHeir, Portioned, TenureTerm};

/// The unconditional rule that ends the rules in these tests, which gives the payment that the
/// fixture's `marriage` rung makes and the free part that its `soul-portion` gift takes.
fn last() -> Value {
    json!({
        "children": {"kind": "all"},
        "payment": {"money": 100},
        "free": 100,
        "no_heir": {"kind": "actor", "actor_kind": "crown"},
    })
}

/// Loads the fixture with `rule` first among its rules of succession, with the children's rule
/// `all` unless it gives its own, followed by the rule `last`.
fn first(mut rule: Value) -> Result<(), String> {
    if rule.get("children").is_none() {
        rule["children"] = json!({"kind": "all"});
    }
    if rule.get("no_heir").is_none() {
        rule["no_heir"] = json!({"kind": "actor", "actor_kind": "crown"});
    }
    with("holdings.json", "/succession", json!([rule, last()]))
}

/// Loads the fixture with the fields `fields` added to the last rule.
fn finally(fields: Value) -> Result<(), String> {
    let mut rule = last();
    for (key, value) in fields.as_object().unwrap() {
        rule[key] = value.clone();
    }
    with("holdings.json", "/succession", json!([rule]))
}

/// Loads the fixture after `change` is made to its files.
fn changed(change: impl FnOnce(&mut BTreeMap<String, Value>)) -> Result<(), String> {
    let mut files = fixture();
    change(&mut files);
    load(&files)
}

/// Loads the fixture with the succession of the tenure at `at` set to `value`.
fn holding(at: usize, value: Value) -> Result<(), String> {
    changed(|files| files.get_mut("holdings.json").unwrap()["tenures"][at]["succession"] = value)
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("holdings.json: {field}: {message}"))
}

#[test]
fn the_ends_of_an_estate_read_and_write_every_field() {
    let json = json!({
        "tenures": [{
            "id": "fee",
            "objects": ["land"],
            "superior": {"kind": "actor", "actor_kind": "lord"},
            "term": {"kind": "heritable"},
            "succession": {"age": 21, "minority": {"kind": "substitute", "widow": 333}},
        }],
        "succession": [
            {
                "statuses": ["free"],
                "children": {"kind": "sons"},
                "master": 500,
                "portion": {"to": "sons", "share": 100, "counted": true},
                "payment": {"money": 1200},
                "division": {"band": "great", "rate": 50},
                "debts": "full",
                "no_heir": {"kind": "master"},
                "claim": {"actor_kind": "lord"},
            },
            {
                "children": {"kind": "all"},
                "portion": {"to": "daughters", "share": 100, "kept": true},
                "no_heir": {"kind": "body"},
            },
            {"children": {"kind": "all"}, "no_heir": {"kind": "actor", "actor_kind": "crown"}},
        ],
    });
    let section: HoldingsSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let fee = section.tenures.get("fee").unwrap();
    assert_eq!(fee.term, TenureTerm::Heritable {});
    assert!(matches!(
        fee.succession.as_ref().unwrap().minority,
        Some(Minority::Substitute { .. })
    ));
    let rules = section.succession;
    assert_eq!(rules[0].portion.as_ref().unwrap().to, Portioned::Sons);
    assert_eq!(rules[0].debts, Some(Debts::Full));
    assert_eq!(rules[1].no_heir, NoHeir::Body {});
}

#[test]
fn the_former_masters_share_is_checked() {
    assert_eq!(
        finally(json!({"master": 100})),
        failure(
            "succession[0].master",
            "the rule is for any status, and only a holder of one that a transition from a \
             bondable status gives has a former master"
        )
    );
    assert_eq!(
        first(json!({"statuses": ["noble"], "master": 100})),
        failure(
            "succession[0].master",
            "no transition from a bondable status gives `noble`, so its holders have no former \
             master"
        )
    );
    assert_eq!(
        first(json!({"statuses": ["free"], "master": 0})),
        failure("succession[0].master", "a share is at least 1")
    );
    assert_eq!(
        first(json!({"statuses": ["free"], "master": 1001})),
        failure(
            "succession[0].master",
            "1001 is too large for a share, which is at most 1000"
        )
    );
    assert_eq!(first(json!({"statuses": ["free"], "master": 1000})), Ok(()));
    // A status that a transition from a bondable status gives in another dimension also has a
    // former master.
    assert_eq!(
        changed(|files| {
            let transitions = files.get_mut("society.json").unwrap()["transitions"]
                .as_array_mut()
                .unwrap();
            let manumission = transitions
                .iter_mut()
                .find(|transition| transition["id"] == "manumission")
                .unwrap();
            manumission["also"] = json!(["inhabitant"]);
            files.get_mut("holdings.json").unwrap()["succession"] = json!([
                {
                    "statuses": ["inhabitant"],
                    "children": {"kind": "all"},
                    "master": 100,
                    "no_heir": {"kind": "master"},
                },
                last(),
            ]);
        }),
        Ok(())
    );
}

#[test]
fn portions_and_the_payment_at_a_marriage_are_checked() {
    let portion = |portion: Value| first(json!({"statuses": ["noble"], "portion": portion}));
    assert_eq!(
        portion(json!({"to": "all", "share": 0})),
        failure("succession[0].portion.share", "a share is at least 1")
    );
    assert_eq!(
        portion(json!({"to": "all", "share": 1000})),
        failure(
            "succession[0].portion.share",
            "1000 is too large for a share, which is at most 999"
        )
    );
    assert_eq!(
        portion(json!({"to": "sons", "share": 100, "kept": true})),
        failure(
            "succession[0].portion.kept",
            "only sons take a portion, so no wife keeps one"
        )
    );
    assert_eq!(
        portion(json!({"to": "daughters", "share": 999, "kept": true, "counted": true})),
        Ok(())
    );
    assert_eq!(
        finally(json!({"payment": {"money": 0}})),
        failure(
            "succession[0].payment.money",
            "a payment is at least 1, not 0"
        )
    );
    let never = "no class whose households can come to the rule has a rung that makes the \
                 payment, so it is never made";
    assert_eq!(
        first(json!({"classes": ["poor"], "payment": {"money": 100}})),
        failure("succession[0].payment", never)
    );
    // Rules are tried in order, so a rule that every household of the class meets first leaves
    // none of them to come to a later one.
    let after = |rule: Value| {
        let mut rule = rule;
        rule["children"] = json!({"kind": "all"});
        rule["no_heir"] = json!({"kind": "actor", "actor_kind": "crown"});
        with("holdings.json", "/succession", json!([rule, last()]))
    };
    assert_eq!(
        after(json!({"classes": ["notable"]})),
        failure("succession[1].payment", never)
    );
    // Every head holds one of the statuses of freedom that may head a household.
    assert_eq!(
        after(json!({"statuses": ["free", "serf"]})),
        failure("succession[1].payment", never)
    );
    assert_eq!(after(json!({"statuses": ["free"]})), Ok(()));
    // Earlier rules together catch every household that none catches alone.
    let rule = |fields: Value| {
        let mut rule = fields;
        rule["children"] = json!({"kind": "all"});
        rule["no_heir"] = json!({"kind": "actor", "actor_kind": "crown"});
        rule
    };
    assert_eq!(
        with(
            "holdings.json",
            "/succession",
            json!([
                rule(json!({"classes": ["notable"], "statuses": ["free"]})),
                rule(json!({"statuses": ["serf"]})),
                last(),
            ])
        ),
        failure("succession[2].payment", never)
    );
    assert_eq!(
        with(
            "holdings.json",
            "/succession",
            json!([
                rule(json!({"classes": ["artisan"], "statuses": ["free"]})),
                rule(json!({"statuses": ["serf"]})),
                last(),
            ])
        ),
        Ok(())
    );
    assert_eq!(
        after(json!({"classes": ["notable"], "statuses": ["noble"]})),
        Ok(())
    );
    assert_eq!(
        first(
            json!({"statuses": ["serf"], "classes": ["artisan", "notable"], "payment": {"money": 100}})
        ),
        Ok(())
    );
}

#[test]
fn a_marriage_rung_needs_a_rule_that_gives_its_payment() {
    assert_eq!(
        with(
            "holdings.json",
            "/succession",
            json!([{"children": {"kind": "all"}, "free": 100, "no_heir": {"kind": "actor", "actor_kind": "crown"}}])
        ),
        Err(
            "society.json: classes[notable].ladder.rungs[bride-gift].want: no rule of succession \
             that the class's households can come to gives a payment at a marriage"
                .to_owned()
        )
    );
    // Every ruleset gives rules of succession.
    let missing = changed(|files| {
        files
            .get_mut("holdings.json")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("succession");
    });
    assert!(
        missing
            .as_ref()
            .unwrap_err()
            .contains("missing field `succession`"),
        "{missing:?}"
    );
    // A rung of a grade's ladder is resolved as a class's is.
    assert_eq!(
        changed(|files| {
            let classes = files.get_mut("society.json").unwrap()["classes"]
                .as_array_mut()
                .unwrap();
            let poor = classes
                .iter_mut()
                .find(|class| class["id"] == "poor")
                .unwrap();
            let ladder = poor["ladder"].clone();
            poor["grades"] = json!([{"id": "householder", "ladder": ladder}]);
            poor["grades"][0]["ladder"]["rungs"]
                .as_array_mut()
                .unwrap()
                .push(json!({"id": "dower", "want": {"kind": "marriage"}}));
            files.get_mut("holdings.json").unwrap()["succession"] = json!([
                {
                    "classes": ["notable"],
                    "children": {"kind": "all"},
                    "payment": {"money": 100},
                    "no_heir": {"kind": "actor", "actor_kind": "crown"},
                },
                {"children": {"kind": "all"}, "free": 100, "no_heir": {"kind": "actor", "actor_kind": "crown"}},
            ]);
        }),
        Err(
            "society.json: classes[poor].grades[householder].ladder.rungs[dower].want: no rule of \
             succession that the class's households can come to gives a payment at a marriage"
                .to_owned()
        )
    );
    assert_eq!(
        changed(|files| {
            let classes = files.get_mut("society.json").unwrap()["classes"]
                .as_array_mut()
                .unwrap();
            let notable = classes
                .iter_mut()
                .find(|class| class["id"] == "notable")
                .unwrap();
            notable["ladder"]["rungs"]
                .as_array_mut()
                .unwrap()
                .push(json!({"id": "second-gift", "want": {"kind": "marriage"}}));
        }),
        Err(
            "society.json: classes[notable].ladder.rungs[second-gift].want: a lower rung of the \
             ladder already spends on it"
                .to_owned()
        )
    );
}

#[test]
fn division_in_life_is_checked() {
    let division = |rule: Value| finally(rule);
    assert_eq!(
        division(
            json!({"children": {"kind": "eldest"}, "division": {"band": "greater", "rate": 10}})
        ),
        failure(
            "succession[0].division",
            "one child takes the estate whole, so the sons do not divide it in life"
        )
    );
    assert_eq!(
        division(json!({"division": {"band": "nowhere", "rate": 10}})),
        failure(
            "succession[0].division.band",
            "no scale of the assessment has a band `nowhere`"
        )
    );
    assert_eq!(
        division(json!({"division": {"band": "greater", "rate": 0}})),
        failure("succession[0].division.rate", "a rate is at least 1")
    );
    // A band of a scale for some kinds of settlement is declared.
    assert_eq!(
        division(json!({"division": {"band": "landed", "rate": 1000}})),
        Ok(())
    );
    assert_eq!(
        changed(|files| {
            let holdings = files.get_mut("holdings.json").unwrap();
            holdings["assessment"]
                .as_object_mut()
                .unwrap()
                .remove("bands");
            holdings["succession"] = json!([{
                "children": {"kind": "all"},
                "payment": {"money": 100},
                "division": {"band": "greater", "rate": 10},
                "no_heir": {"kind": "actor", "actor_kind": "crown"},
            }]);
        }),
        failure(
            "succession[0].division.band",
            "the assessment has no bands, so a household has no band to divide by"
        )
    );
}

#[test]
fn an_estate_without_an_heir_and_a_claim_are_checked() {
    assert_eq!(
        finally(json!({"no_heir": {"kind": "body"}})),
        failure(
            "succession[0].no_heir",
            "the rule is for any status, and some status has no body"
        )
    );
    assert_eq!(
        first(json!({"statuses": ["cleric", "noble"], "no_heir": {"kind": "body"}})),
        failure(
            "succession[0].no_heir",
            "`noble` has no body for the estate to go to"
        )
    );
    assert_eq!(
        finally(json!({"no_heir": {"kind": "actor", "actor_kind": "nowhere"}})),
        failure(
            "succession[0].no_heir.actor_kind",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        first(json!({"statuses": ["noble"], "no_heir": {"kind": "master"}})),
        failure(
            "succession[0].no_heir",
            "no transition from a bondable status gives `noble`, so its holders have no former \
             master"
        )
    );
    assert_eq!(
        first(json!({"statuses": ["free"], "no_heir": {"kind": "master"}, "debts": "estate"})),
        Ok(())
    );
    assert_eq!(
        first(json!({"statuses": ["serf"], "claim": {"actor_kind": "nowhere"}})),
        failure(
            "succession[0].claim.actor_kind",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        finally(json!({"claim": {"actor_kind": "lord"}})),
        failure(
            "succession[0].claim",
            "the rule is for any status, and a claim is on the goods of the holders of stated \
             statuses"
        )
    );
    assert_eq!(
        first(json!({"statuses": ["serf"], "claim": {"actor_kind": "abbey"}})),
        failure(
            "succession[0].claim.actor_kind",
            "no tenure held of `abbey` is open to a status the rule names, so no head holds of it"
        )
    );
}

#[test]
fn the_minority_of_an_heir_is_checked() {
    // The fixture's tenures by position: freehold 0, fief 2, censive 4.
    assert_eq!(
        holding(4, json!({"minority": {"kind": "wardship"}})),
        failure(
            "tenures[censive].succession.minority",
            "the rule gives no age, so no heir is under age"
        )
    );
    assert_eq!(
        holding(0, json!({"age": 15, "minority": {"kind": "wardship"}})),
        failure(
            "tenures[freehold].succession.minority",
            "the tenure is held of no one, so there is no superior to take the revenue"
        )
    );
    assert_eq!(
        holding(
            4,
            json!({"age": 15, "minority": {"kind": "wardship", "sale": 0}})
        ),
        failure(
            "tenures[censive].succession.minority.sale",
            "a sum is at least 1, not 0"
        )
    );
    let widow = |share: u32| {
        holding(
            0,
            json!({"age": 15, "minority": {"kind": "substitute", "widow": share}}),
        )
    };
    assert_eq!(
        widow(0),
        failure(
            "tenures[freehold].succession.minority.widow",
            "a share is at least 1"
        )
    );
    assert_eq!(
        widow(1000),
        failure(
            "tenures[freehold].succession.minority.widow",
            "1000 is too large for a share, which is at most 999"
        )
    );
    assert_eq!(widow(999), Ok(()));
}
