use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load, with};
use crate::ruleset::holdings::{
    Adoptee, Beneficiary, Children, HoldingsSection, OneHeir, Passing, Provided, Undivided,
};

/// Loads the fixture ruleset after `change` is made to its files.
fn changed(change: impl FnOnce(&mut BTreeMap<String, Value>)) -> Result<(), String> {
    let mut files = fixture();
    change(&mut files);
    load(&files)
}

/// The item `id` of the list `list` in the file `file` of `files`.
fn item<'a>(
    files: &'a mut BTreeMap<String, Value>,
    file: &str,
    list: &str,
    id: &str,
) -> &'a mut Value {
    files.get_mut(file).unwrap()[list]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|item| item["id"] == id)
        .unwrap()
}

/// Loads the fixture with the succession of the tenure `tenure` set to `value`.
fn holding(tenure: &str, value: Value) -> Result<(), String> {
    changed(|files| item(files, "holdings.json", "tenures", tenure)["succession"] = value)
}

/// Loads the fixture with the rules of succession of estates set to `rules`, each of which sends
/// an estate without an heir to the crown unless it says otherwise, and the last of which, if it
/// has no condition, gives the payment that the fixture's `marriage` rung makes and, unless it
/// gives its own, the free part that the fixture's `soul-portion` gift takes.
fn estates(mut rules: Value) -> Result<(), String> {
    for rule in rules.as_array_mut().unwrap() {
        if rule.get("no_heir").is_none() {
            rule["no_heir"] = json!({"kind": "actor", "actor_kind": "crown"});
        }
    }
    if let Some(last) = rules.as_array_mut().and_then(|rules| rules.last_mut())
        && last.get("statuses").is_none()
        && last.get("classes").is_none()
    {
        last["payment"] = json!({"money": 100});
        if last.get("free").is_none() {
            last["free"] = json!(100);
        }
    }
    with("holdings.json", "/succession", rules)
}

/// Loads the fixture with a single, unconditional rule of succession, `rule`, with the
/// children's rule `all` unless it gives its own.
fn estate(mut rule: Value) -> Result<(), String> {
    if rule.get("children").is_none() {
        rule["children"] = json!({"kind": "all"});
    }
    estates(json!([rule]))
}

/// Loads the fixture with the rule `rule` first among its rules of succession, followed by the
/// unconditional rule `all`.
fn first(mut rule: Value) -> Result<(), String> {
    if rule.get("children").is_none() {
        rule["children"] = json!({"kind": "all"});
    }
    estates(json!([rule, {"children": {"kind": "all"}}]))
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("holdings.json: {field}: {message}"))
}

#[test]
fn succession_reads_and_writes_every_field() {
    let json = json!({
        "tenures": [{
            "id": "fee",
            "objects": ["land"],
            "superior": {"kind": "actor", "actor_kind": "lord"},
            "term": {"kind": "heritable"},
            "rights": {"divide": {}},
            "succession": {
                "passes": {"kind": "whole", "heir": "eldest"},
                "age": 15,
                "serves": true,
                "approval": {"refused": 100},
            },
        }],
        "succession": [
            {
                "statuses": ["noble"],
                "classes": ["great"],
                "children": {"kind": "sons", "eldest": 500},
                "provisions": [
                    {"heir": {"kind": "spouse"}, "takes": {"kind": "life", "share": 333}},
                    {"heir": {"kind": "child", "statuses": ["cleric"]}, "takes": {"kind": "support"}},
                ],
                "free": 100,
                "adoption": {"rate": 50, "of": ["son-in-law"]},
                "undivided": {"kind": "years", "years": 3},
                "no_heir": {"kind": "body"},
            },
            {"children": {"kind": "eldest"}, "no_heir": {"kind": "actor", "actor_kind": "crown"}},
        ],
    });
    let section: HoldingsSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let fee = section
        .tenures
        .get("fee")
        .unwrap()
        .succession
        .as_ref()
        .unwrap();
    assert_eq!(
        fee.passes,
        Some(Passing::Whole {
            heir: OneHeir::Eldest
        })
    );
    let rules = section.succession;
    assert!(matches!(
        rules[0].children,
        Children::Sons { eldest: Some(_) }
    ));
    assert!(matches!(
        rules[0].provisions[1].heir,
        Beneficiary::Child { .. }
    ));
    assert_eq!(rules[0].provisions[1].takes, Provided::Support {});
    assert_eq!(rules[0].adoption.as_ref().unwrap().of, [Adoptee::SonInLaw]);
    assert!(matches!(rules[0].undivided, Some(Undivided::Years { .. })));
}

#[test]
fn the_succession_of_a_holding_is_checked() {
    let outlasts = "the term does not outlast the holder, so no holding under it passes to an heir";
    assert_eq!(
        holding("lodging", json!({"age": 15})),
        failure("tenures[lodging].succession", outlasts)
    );
    assert_eq!(
        holding("prebend", json!({"age": 15})),
        failure("tenures[prebend].succession", outlasts)
    );
    assert_eq!(holding("lease", json!({"age": 15})), Ok(()));
    assert_eq!(
        holding("frankalmoign", json!({"age": 15})),
        failure(
            "tenures[frankalmoign].succession",
            "only actors hold under the tenure, and an actor has no heirs"
        )
    );
    assert_eq!(
        holding("fief", json!({})),
        failure("tenures[fief].succession", "it gives no rule")
    );
    assert_eq!(
        holding("fief", json!({"passes": {"kind": "divided"}})),
        failure(
            "tenures[fief].succession.passes",
            "the tenure gives no right to divide, so a holding under it is not divided"
        )
    );
    assert_eq!(
        holding("fief", json!({"age": 0})),
        failure("tenures[fief].succession.age", "an age is at least 1")
    );
    assert_eq!(
        holding("censive", json!({"serves": true})),
        failure(
            "tenures[censive].succession.serves",
            "no labour obligation arises from holdings of the tenure, so there is no service for \
             the heir to do"
        )
    );
    assert_eq!(
        holding("freehold", json!({"approval": {"refused": 100}})),
        failure(
            "tenures[freehold].succession.approval",
            "the tenure is held of no one, so there is no superior to approve the heir"
        )
    );
    let approval = |refused: u32| holding("censive", json!({"approval": {"refused": refused}}));
    assert_eq!(
        approval(0),
        failure(
            "tenures[censive].succession.approval.refused",
            "a share refused is at least 1"
        )
    );
    assert_eq!(
        approval(1000),
        failure(
            "tenures[censive].succession.approval.refused",
            "1000 is too large for a share refused, which is at most 999"
        )
    );
    assert_eq!(approval(999), Ok(()));
}

#[test]
fn the_rules_of_succession_are_tried_in_order() {
    assert_eq!(
        estates(json!([])),
        failure("succession", "it gives no rule")
    );
    assert_eq!(
        estates(json!([
            {"children": {"kind": "all"}},
            {"statuses": ["noble"], "children": {"kind": "all"}},
        ])),
        failure(
            "succession[0]",
            "a rule without a condition always applies, so it can only be the last"
        )
    );
    assert_eq!(
        estates(json!([{"statuses": ["noble"], "children": {"kind": "all"}}])),
        failure(
            "succession[0]",
            "the last rule has no condition, so that one applies to every household"
        )
    );
    let shadowed = "`succession[0]` applies wherever this rule does, so this one never applies";
    let all = json!({"kind": "all"});
    assert_eq!(
        estates(json!([
            {"statuses": ["noble", "burgess"], "children": all},
            {"statuses": ["burgess", "noble"], "children": all},
            {"children": all},
        ])),
        failure("succession[1]", shadowed)
    );
    assert_eq!(
        estates(json!([
            {"classes": ["artisan"], "children": all},
            {"statuses": ["burgess"], "classes": ["artisan"], "children": all},
            {"children": all},
        ])),
        failure("succession[1]", shadowed)
    );
    assert_eq!(
        estates(json!([
            {"statuses": ["noble"], "children": all},
            {"classes": ["artisan"], "children": all},
            {"statuses": ["burgess", "noble"], "children": all},
            {"children": all},
        ])),
        Ok(())
    );
}

#[test]
fn the_conditions_of_a_rule_of_succession_are_checked() {
    assert_eq!(
        first(json!({"statuses": ["noble", "noble"]})),
        failure("succession[0].statuses[1]", "`noble` is given twice")
    );
    assert_eq!(
        first(json!({"statuses": ["nowhere"]})),
        failure("succession[0].statuses[0]", "there is no status `nowhere`")
    );
    assert_eq!(
        first(json!({"statuses": ["slave"]})),
        failure(
            "succession[0].statuses[0]",
            "a holder of `slave` lives in the master's household, so heads no household whose \
             estate passes"
        )
    );
    // A person under a bond who may live apart heads a household.
    assert_eq!(
        changed(|files| {
            item(files, "society.json", "bonds", "slavery")["apart"] = json!({"takings": 500});
            files.get_mut("holdings.json").unwrap()["succession"] = json!([
                {"statuses": ["slave"], "children": {"kind": "all"}, "free": 100, "no_heir": {"kind": "actor", "actor_kind": "crown"}},
                {
                    "children": {"kind": "all"},
                    "payment": {"money": 100},
                    "no_heir": {"kind": "actor", "actor_kind": "crown"},
                },
            ]);
        }),
        Ok(())
    );
    assert_eq!(
        first(json!({"classes": ["poor", "poor"]})),
        failure("succession[0].classes[1]", "`poor` is given twice")
    );
    assert_eq!(
        first(json!({"classes": ["nowhere"]})),
        failure("succession[0].classes[0]", "there is no class `nowhere`")
    );
    assert_eq!(
        first(json!({"statuses": ["serf"], "classes": ["artisan"]})),
        failure(
            "succession[0].classes",
            "no class it names is open to a status it names, so no household meets the rule"
        )
    );
    // A class that names no status of a dimension is open to every status of it.
    assert_eq!(
        first(json!({"statuses": ["noble"], "classes": ["artisan"]})),
        Ok(())
    );
    assert_eq!(
        first(json!({"statuses": ["serf"], "classes": ["artisan", "great"]})),
        Ok(())
    );
}

#[test]
fn the_shares_of_an_estate_are_checked() {
    assert_eq!(
        estate(json!({"children": {"kind": "sons", "eldest": 0}})),
        failure(
            "succession[0].children.eldest",
            "an extra share is at least 1"
        )
    );
    assert_eq!(
        estate(json!({"children": {"kind": "all", "eldest": 0}})),
        failure(
            "succession[0].children.eldest",
            "an extra share is at least 1"
        )
    );
    let spouse = json!({"heir": {"kind": "spouse"}, "takes": {"kind": "support"}});
    assert_eq!(
        estate(json!({"provisions": [spouse, spouse]})),
        failure(
            "succession[0].provisions[1].heir",
            "the spouse is given twice"
        )
    );
    let child = |statuses: Value, takes: Value| json!({"heir": {"kind": "child", "statuses": statuses}, "takes": takes});
    let support = json!({"kind": "support"});
    assert_eq!(
        estate(json!({"provisions": [child(json!([]), support.clone())]})),
        failure(
            "succession[0].provisions[0].heir.statuses",
            "it names no status"
        )
    );
    assert_eq!(
        estate(json!({"provisions": [child(json!(["cleric", "cleric"]), support.clone())]})),
        failure(
            "succession[0].provisions[0].heir.statuses[1]",
            "`cleric` is given twice"
        )
    );
    assert_eq!(
        estate(json!({"provisions": [child(json!(["nowhere"]), support.clone())]})),
        failure(
            "succession[0].provisions[0].heir.statuses[0]",
            "there is no status `nowhere`"
        )
    );
    assert_eq!(
        estate(json!({"provisions": [
            child(json!(["cleric"]), support.clone()),
            child(json!(["noble", "cleric"]), support.clone()),
        ]})),
        failure(
            "succession[0].provisions[1].heir.statuses[1]",
            "an earlier provision is for a child who holds `cleric`"
        )
    );
    assert_eq!(
        estate(
            json!({"provisions": [child(json!(["slave"]), json!({"kind": "life", "share": 100}))]})
        ),
        failure(
            "succession[0].provisions[0].heir.statuses[0]",
            "the holders of `slave` do not hold property, so a child who holds it holds no share \
             for life"
        )
    );
    assert_eq!(
        estate(json!({"provisions": [child(json!(["slave"]), support)]})),
        Ok(())
    );
    let life = |share: u32| {
        estate(
            json!({"provisions": [{"heir": {"kind": "spouse"}, "takes": {"kind": "life", "share": share}}]}),
        )
    };
    assert_eq!(
        life(0),
        failure(
            "succession[0].provisions[0].takes.share",
            "a share is at least 1"
        )
    );
    assert_eq!(
        life(1001),
        failure(
            "succession[0].provisions[0].takes.share",
            "1001 is too large for a share, which is at most 1000"
        )
    );
    assert_eq!(life(1000), Ok(()));
    let shares = |spouse: u32, child: u32| {
        estate(json!({"provisions": [
            {"heir": {"kind": "spouse"}, "takes": {"kind": "life", "share": spouse}},
            {"heir": {"kind": "child", "statuses": ["cleric"]}, "takes": {"kind": "life", "share": child}},
        ]}))
    };
    assert_eq!(
        shares(600, 600),
        failure(
            "succession[0].provisions[1].takes.share",
            "the shares for life come to 1200, more than 1000, the whole of what is left after \
             the free part"
        )
    );
    assert_eq!(shares(600, 400), Ok(()));
    assert_eq!(
        estate(json!({"free": 0})),
        failure("succession[0].free", "a free part is at least 1")
    );
    assert_eq!(
        estate(json!({"free": 1001})),
        failure(
            "succession[0].free",
            "1001 is too large for a free part, which is at most 1000"
        )
    );
}

#[test]
fn adoption_and_an_undivided_estate_are_checked() {
    assert_eq!(
        estate(json!({"adoption": {"rate": 0, "of": ["younger-son"]}})),
        failure("succession[0].adoption.rate", "a rate is at least 1")
    );
    assert_eq!(
        estate(json!({"adoption": {"rate": 100, "of": []}})),
        failure("succession[0].adoption.of", "it names no one to adopt")
    );
    assert_eq!(
        estate(json!({"adoption": {"rate": 100, "of": ["son-in-law", "son-in-law"]}})),
        failure("succession[0].adoption.of[1]", "it is given twice")
    );
    assert_eq!(
        estate(json!({
            "children": {"kind": "eldest-son"},
            "undivided": {"kind": "years", "years": 3},
        })),
        failure(
            "succession[0].undivided",
            "one child takes the estate whole, so there are no heirs to hold it undivided"
        )
    );
    assert_eq!(
        estate(json!({"undivided": {"kind": "years", "years": 0}})),
        failure(
            "succession[0].undivided.years",
            "a number of years is at least 1"
        )
    );
    assert_eq!(
        estate(json!({"undivided": {"kind": "chance", "rate": 1001}})),
        failure(
            "succession[0].undivided.rate",
            "1001 is too large for a rate, which is at most 1000"
        )
    );
    assert_eq!(
        estate(
            json!({"children": {"kind": "sons"}, "undivided": {"kind": "chance", "rate": 1000}})
        ),
        Ok(())
    );
}
