use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with_more};

/// Loads the fixture with a levy `extra` added: the tallage laid again, with `fields` merged in,
/// a null field removed.
fn extra(fields: Value) -> Result<(), String> {
    let files = fixture();
    let mut levy = files["levies.json"]["levies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|levy| levy["id"] == "tallage")
        .unwrap()
        .clone();
    levy["id"] = json!("extra");
    for (key, value) in fields.as_object().unwrap() {
        if value.is_null() {
            levy.as_object_mut().unwrap().remove(key);
        } else {
            levy[key] = value.clone();
        }
    }
    with_more("levies.json", "/levies", levy)
}

/// The levy `extra` collected in the ways `ways`.
fn collected(ways: Value) -> Result<(), String> {
    extra(json!({"collection": ways, "answers": null}))
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("levies.json: levies[extra].{field}: {message}"))
}

#[test]
fn collection_reads_and_writes_every_field() {
    let json = json!([
        {"settlement_kinds": ["town"], "way": {"kind": "officers"}},
        {"settlement_kinds": ["village"], "way": {"kind": "farm", "tenure": "tax-farm", "share": 800, "owes": {"security": "farmer-sureties"}}},
        {"settlement_kinds": ["hamlet"], "way": {"kind": "community", "actor_kind": "ward"}},
        {"way": {"kind": "payer"}},
    ]);
    let ways: Vec<Collecting> = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&ways).unwrap(), json);
    assert_eq!(ways[3].way, Collection::Payer {});
    let answers: Answers = serde_json::from_value(json!("collector")).unwrap();
    assert_eq!(answers, Answers::Collector);
}

#[test]
fn the_ways_of_collection_are_tried_in_order() {
    let way = |kind: Value| json!({"way": kind});
    let payer = json!({"kind": "payer"});
    assert_eq!(collected(json!([way(payer.clone())])), Ok(()));
    assert_eq!(
        collected(json!([])),
        failure("collection", "it gives no way of collection")
    );
    assert_eq!(
        collected(
            json!([{"settlement_kinds": ["town", "town"], "way": payer}, way(payer.clone())])
        ),
        failure("collection[0].settlement_kinds[1]", "`town` is given twice")
    );
    assert_eq!(
        collected(json!([{"settlement_kinds": ["town"], "way": payer}])),
        failure(
            "collection[0].settlement_kinds",
            "the last way is for some kinds of settlement, so the levy goes uncollected in the rest"
        )
    );
    assert_eq!(
        collected(json!([way(payer.clone()), way(payer.clone())])),
        failure(
            "collection[0].settlement_kinds",
            "only the last way is for any kind of settlement, since the ways after it never apply"
        )
    );
    assert_eq!(
        collected(json!([
            {"settlement_kinds": ["town", "village"], "way": payer},
            {"settlement_kinds": ["town"], "way": payer},
            way(payer.clone()),
        ])),
        failure(
            "collection[1]",
            "`collection[0]` applies wherever this way does, so this one never applies"
        )
    );
}

#[test]
fn each_way_of_collection_is_checked() {
    let one = |way: Value| collected(json!([{"way": way}]));
    assert_eq!(
        one(json!({"kind": "officers"})),
        failure(
            "collection[0].way.kind",
            "no office collects the levy, so it has no officers to collect it"
        )
    );
    let farm = |tenure: &str, share: u32| {
        extra(json!({
            "actor_kind": "crown",
            "surcharges": null,
            "collection": [{"way": {"kind": "farm", "tenure": tenure, "share": share, "owes": {"security": "farmer-sureties"}}}],
            "answers": null,
        }))
    };
    assert_eq!(farm("tax-farm", 800), Ok(()));
    let not_let = failure(
        "collection[0].way.tenure",
        "`tax-farm` is not held of any holder or of whoever is paid the levy, so the farm is not \
         let by its payee",
    );
    let tax_farm = json!({"kind": "farm", "tenure": "tax-farm", "share": 800});
    assert_eq!(one(tax_farm.clone()), not_let);
    // Loads the fixture with the tax farm held of `superior`, with no regrant, and the levy `id`
    // collected by it in place of the poll tax.
    let farmed = |superior: Value, id: &str| {
        let mut files = fixture();
        let tenures = files.get_mut("holdings.json").unwrap()["tenures"]
            .as_array_mut()
            .unwrap();
        let farm = tenures
            .iter_mut()
            .find(|tenure| tenure["id"] == "tax-farm")
            .unwrap();
        farm["superior"] = superior;
        farm.as_object_mut().unwrap().remove("regrant");
        for levy in files.get_mut("levies.json").unwrap()["levies"]
            .as_array_mut()
            .unwrap()
        {
            if levy["id"] == "poll-tax" {
                let poll = levy.as_object_mut().unwrap();
                poll.remove("collection");
                poll.remove("answers");
            } else if levy["id"] == id {
                levy["collection"] = json!([{"way": tax_farm}]);
            }
        }
        load(&files).map_err(|error| error.replace(&format!("levies[{id}]"), "levies[extra]"))
    };
    let lord = json!({"kind": "actor", "actor_kind": "lord"});
    assert_eq!(farmed(json!({"kind": "any"}), "tallage"), Ok(()));
    assert_eq!(farmed(json!({"kind": "none"}), "tallage"), not_let);
    assert_eq!(farmed(lord.clone(), "cens"), Ok(()));
    assert_eq!(
        farmed(
            json!({"kind": "joint", "superiors": [
                {"actor_kind": "lord", "share": 500},
                {"actor_kind": "crown", "share": 500},
            ]}),
            "cens"
        ),
        Ok(())
    );
    assert_eq!(
        farmed(json!({"kind": "actor", "actor_kind": "crown"}), "cens"),
        not_let
    );
    assert_eq!(farmed(lord, "house-rent"), not_let);
    assert_eq!(farmed(json!({"kind": "any"}), "house-rent"), Ok(()));
    assert_eq!(
        farm("nowhere", 800),
        failure("collection[0].way.tenure", "there is no tenure `nowhere`")
    );
    assert_eq!(
        farm("censive", 800),
        failure(
            "collection[0].way.tenure",
            "`censive` holds no right to collect a levy"
        )
    );
    assert_eq!(
        farm("tax-farm", 0),
        failure(
            "collection[0].way.share",
            "a share of the receipts is at least 1"
        )
    );
    let community = |kind: &str| one(json!({"kind": "community", "actor_kind": kind}));
    assert_eq!(community("ward"), Ok(()));
    assert_eq!(
        community("nowhere"),
        failure(
            "collection[0].way.actor_kind",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        community("guild"),
        failure(
            "collection[0].way.actor_kind",
            "`guild` has no head to collect through"
        )
    );
    assert_eq!(
        community("village"),
        failure(
            "collection[0].way.actor_kind",
            "the levy is owed by bodies of `ward` or their members, which collect it"
        )
    );
    let owed_by = |base: Value| {
        extra(json!({
            "base": base,
            "collection": [{"way": {"kind": "community", "actor_kind": "ward"}}],
            "answers": null,
            "remission": null,
        }))
    };
    assert_eq!(
        owed_by(
            json!({"kind": "apportioned", "community": {"kind": "households", "key": "heads"}, "total": {"kind": "fixed"}})
        ),
        failure(
            "collection[0].way.kind",
            "the levy is apportioned among households without a body, which has no head to collect it"
        )
    );
    assert_eq!(
        owed_by(
            json!({"kind": "direct", "payer": {"kind": "member", "actor_kind": "village"}, "rate": {"kind": "sum", "amount": 1}})
        ),
        failure(
            "collection[0].way.actor_kind",
            "the levy is owed by bodies of `village` or their members, which collect it"
        )
    );
    assert_eq!(
        owed_by(
            json!({"kind": "direct", "payer": {"kind": "household"}, "rate": {"kind": "sum", "amount": 1}})
        ),
        failure(
            "collection[0].way.kind",
            "only a levy owed by bodies or by their members is collected through a body's head"
        )
    );
}

#[test]
fn who_answers_for_arrears_is_checked() {
    let answers = |answers: &str, collection: Value| {
        extra(json!({
            "actor_kind": "crown",
            "surcharges": null,
            "answers": answers,
            "collection": collection,
        }))
    };
    let payer = json!([{"way": {"kind": "payer"}}]);
    assert_eq!(answers("payer", payer.clone()), Ok(()));
    assert_eq!(answers("body", payer.clone()), Ok(()));
    assert_eq!(
        extra(json!({
            "base": {"kind": "apportioned", "community": {"kind": "households", "key": "heads"}, "total": {"kind": "fixed"}},
            "collection": payer,
            "answers": "body",
            "remission": null,
        })),
        failure(
            "answers",
            "no body owes or collects the levy to answer for its arrears"
        )
    );
    let members = |collection: Value| {
        extra(json!({
            "base": {"kind": "direct", "payer": {"kind": "member", "actor_kind": "ward"}, "rate": {"kind": "sum", "amount": 1}},
            "collection": collection,
            "answers": "body",
            "remission": null,
        }))
    };
    assert_eq!(
        members(json!([{"way": {"kind": "community", "actor_kind": "ward"}}])),
        Ok(())
    );
    assert_eq!(
        members(payer.clone()),
        failure(
            "answers",
            "no body owes or collects the levy to answer for its arrears"
        )
    );
    assert_eq!(
        answers("collector", payer.clone()),
        failure(
            "answers",
            "no farmer collects the levy to answer for its arrears"
        )
    );
    let farmed = |owes: Value| {
        answers(
            "collector",
            json!({
                "switch": "charter",
                "values": {"granted": payer},
                "default": [{"way": {"kind": "farm", "tenure": "tax-farm", "share": 800, "owes": owes}}],
            }),
        )
    };
    assert_eq!(
        farmed(Value::Null),
        failure(
            "answers",
            "no farmer that collects the levy owes what it does not collect, so none answers for \
             its arrears"
        )
    );
    assert_eq!(farmed(json!({"security": "farmer-sureties"})), Ok(()));
    // A body without joint liability does not answer for its members.
    let mut files = fixture();
    let ward = files.get_mut("actors.json").unwrap()["actors"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|kind| kind["id"] == "ward")
        .unwrap();
    ward["rules"].as_object_mut().unwrap().remove("joint");
    assert_eq!(
        load(&files),
        Err(
            "levies.json: levies[tallage].answers: no body that owes or collects the levy has \
             joint liability, by which it answers for its members' arrears"
                .to_owned()
        )
    );
}
