use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load, with_more};
use crate::ruleset::holdings::{HoldingsSection, Occasion, Refusal};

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

/// Loads the fixture with the field `field` of the tenure `tenure` set to `value`.
fn tenure(tenure: &str, field: &str, value: Value) -> Result<(), String> {
    changed(|files| item(files, "holdings.json", "tenures", tenure)[field] = value)
}

/// Loads the fixture with the field `field` of the grant `grant` set to `value`.
fn grant(grant: &str, field: &str, value: Value) -> Result<(), String> {
    changed(|files| item(files, "holdings.json", "grants", grant)[field] = value)
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("holdings.json: {field}: {message}"))
}

#[test]
fn sale_first_refusal_and_grants_read_and_write_every_field() {
    let json = json!({
        "succession": [{"children": {"kind": "all"}, "no_heir": {"kind": "body"}}],
        "tenures": [{
            "id": "fee",
            "objects": ["land"],
            "superior": {"kind": "actor", "actor_kind": "lord"},
            "term": {"kind": "heritable"},
            "rights": {"sell": true},
            "sale": {
                "consent": {"refused": 100},
                "licence": {"switch": "mortmain", "values": {"enacted": true}, "default": false},
            },
        }],
        "price": {"kind": "area", "rates": [{"money": 100}]},
        "first_refusal": ["kin", "neighbours"],
        "empty_property": {"months": 12, "share": 50},
        "grants": [
            {"id": "lots", "actor": "lord", "land": "arable", "area": 1000, "tenure": "fee"},
            {
                "id": "founders",
                "actor": "lord",
                "land": "arable",
                "area": 2000,
                "tenure": "fee",
                "occasion": {"kind": "foundation", "statuses": ["free"]},
            },
            {
                "id": "settlers",
                "actor": "lord",
                "land": "arable",
                "area": 1000,
                "tenure": "fee",
                "occasion": {"kind": "foundation"},
            },
            {
                "id": "glebe",
                "actor": "lord",
                "land": "arable",
                "area": 500,
                "tenure": "fee",
                "occasion": {"kind": "office", "office": "reeve"},
            },
            {"id": "made", "actor": "lord", "land": "vineyard", "tenure": "fee", "occasion": {"kind": "made"}},
        ],
    });
    let section: HoldingsSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    assert_eq!(
        section.first_refusal.as_deref(),
        Some(&[Refusal::Kin, Refusal::Neighbours][..])
    );
    assert_eq!(section.empty_property.as_ref().unwrap().share.get(), 50);
    assert_eq!(
        section.grants.get("made").unwrap().occasion,
        Some(Occasion::Made {})
    );
}

#[test]
fn the_conditions_of_sale_are_checked() {
    assert_eq!(
        tenure("lease", "sale", json!({"licence": true})),
        failure(
            "tenures[lease].sale",
            "the holders may never sell, so no sale is made on these conditions"
        )
    );
    assert_eq!(
        tenure("freehold", "sale", json!({})),
        failure("tenures[freehold].sale", "it gives no condition")
    );
    assert_eq!(
        tenure("freehold", "sale", json!({"consent": {"refused": 100}})),
        failure(
            "tenures[freehold].sale.consent",
            "the tenure is held of no one, so there is no superior to consent"
        )
    );
    let consent =
        |refused: u32| tenure("censive", "sale", json!({"consent": {"refused": refused}}));
    assert_eq!(
        consent(0),
        failure(
            "tenures[censive].sale.consent.refused",
            "a share refused is at least 1"
        )
    );
    assert_eq!(
        consent(1000),
        failure(
            "tenures[censive].sale.consent.refused",
            "1000 is too large for a share refused, which is at most 999"
        )
    );
    assert_eq!(consent(999), Ok(()));
    // A body that consents to a transfer by its own rules gives that consent as its superior.
    assert_eq!(
        with_more(
            "holdings.json",
            "/tenures",
            json!({
                "id": "extra",
                "objects": ["land"],
                "superior": {"kind": "actor", "actor_kind": "village"},
                "term": {"kind": "heritable"},
                "rights": {"sell": true},
                "sale": {"consent": {"refused": 100}},
            }),
        ),
        failure(
            "tenures[extra].sale.consent",
            "the tenure is held of `village`, whose rules give the consent it gives to a transfer"
        )
    );
    assert_eq!(
        tenure("censive", "sale", json!({"licence": true})),
        failure(
            "tenures[censive].sale.licence",
            "actors may not hold under the tenure, so none buys a holding under it"
        )
    );
    let licence = |licence: Value| tenure("freehold", "sale", json!({"licence": licence}));
    assert_eq!(
        licence(json!(false)),
        failure(
            "tenures[freehold].sale.licence",
            "it is false under every value, so a licence is never needed"
        )
    );
    assert_eq!(
        licence(json!({"switch": "charter", "values": {"granted": false}, "default": false})),
        failure(
            "tenures[freehold].sale.licence",
            "it is false under every value, so a licence is never needed"
        )
    );
    assert_eq!(
        licence(json!({"switch": "mortmain", "values": {"enacted": true}})),
        failure(
            "tenures[freehold].sale.licence.switch",
            "there is no switch `mortmain`"
        )
    );
    assert_eq!(
        licence(json!({"switch": "charter", "values": {"granted": true}, "default": false})),
        Ok(())
    );
    // A tenure open to actors of some kinds is open to actors.
    assert_eq!(
        changed(|files| {
            let freehold = item(files, "holdings.json", "tenures", "freehold");
            freehold["holders"] =
                json!([{"kind": "household"}, {"kind": "actor", "actor_kinds": ["abbey"]}]);
        }),
        Ok(())
    );
}

#[test]
fn first_refusal_is_checked() {
    let refusal = |refusal: Value| {
        changed(|files| files.get_mut("holdings.json").unwrap()["first_refusal"] = refusal)
    };
    assert_eq!(
        refusal(json!([])),
        failure("first_refusal", "it names no one")
    );
    assert_eq!(
        refusal(json!(["neighbours", "neighbours"])),
        failure("first_refusal[1]", "it is given twice")
    );
    assert_eq!(refusal(json!(["neighbours", "kin"])), Ok(()));
    // Where no tenure's holders may sell, no holding is offered to anyone first.
    assert_eq!(
        changed(|files| {
            for tenure in files.get_mut("holdings.json").unwrap()["tenures"]
                .as_array_mut()
                .unwrap()
            {
                let tenure = tenure.as_object_mut().unwrap();
                tenure.remove("sale");
                if let Some(rights) = tenure.get_mut("rights") {
                    rights.as_object_mut().unwrap().remove("sell");
                }
            }
        }),
        failure(
            "first_refusal",
            "no tenure's holders may sell, so no holding is offered to anyone first"
        )
    );
}

#[test]
fn the_sale_of_empty_property_is_checked() {
    let empty = |months: u32, share: u32| {
        changed(|files| {
            files.get_mut("holdings.json").unwrap()["empty_property"] =
                json!({"months": months, "share": share});
        })
    };
    assert_eq!(empty(1, 1000), Ok(()));
    for (months, share, field) in [
        (0, 50, "empty_property.months"),
        (12, 0, "empty_property.share"),
        (12, 1001, "empty_property.share"),
    ] {
        let error = empty(months, share).unwrap_err();
        assert!(
            error.starts_with(&format!("holdings.json: {field}: ")),
            "{error}"
        );
    }
    // An empty property returns nothing, so years' purchase of its return is no price.
    assert_eq!(
        changed(|files| {
            files.get_mut("holdings.json").unwrap()["price"] =
                json!({"kind": "purchase", "years": 20});
        }),
        failure(
            "empty_property",
            "the price rule is not by area, so empty property has no price"
        )
    );
    // A tenure of land alone gives no owner a lot or a building to sell.
    assert_eq!(
        changed(|files| {
            for tenure in files.get_mut("holdings.json").unwrap()["tenures"]
                .as_array_mut()
                .unwrap()
            {
                if tenure["rights"]["sell"].is_null() {
                    continue;
                }
                let tenure = tenure.as_object_mut().unwrap();
                let objects = tenure["objects"].as_array_mut().unwrap();
                if objects.iter().any(|object| object == "land") {
                    objects.retain(|object| object != "parcel" && object != "dwelling");
                } else if let Some(rights) = tenure.get_mut("rights") {
                    rights.as_object_mut().unwrap().remove("sell");
                    tenure.remove("sale");
                }
            }
        }),
        failure(
            "empty_property",
            "no tenure's holders may sell a parcel or a dwelling, so no owner offers one"
        )
    );
}

#[test]
fn a_grant_names_a_grantor_land_an_area_and_a_tenure() {
    assert_eq!(
        grant("knights-fee", "actor", json!("nowhere")),
        failure(
            "grants[knights-fee].actor",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        grant("knights-fee", "land", json!("marsh")),
        failure(
            "grants[knights-fee].land",
            "there is no kind of land `marsh`"
        )
    );
    assert_eq!(
        grant("knights-fee", "area", json!(0)),
        failure("grants[knights-fee].area", "an area is at least 1")
    );
    assert_eq!(
        changed(|files| {
            item(files, "holdings.json", "grants", "knights-fee")
                .as_object_mut()
                .unwrap()
                .remove("area");
        }),
        failure(
            "grants[knights-fee].area",
            "a grant other than of land made gives its area"
        )
    );
    assert_eq!(
        grant("new-vineyard", "area", json!(100)),
        failure(
            "grants[new-vineyard].area",
            "the grant is of the land made, whose area is what was made"
        )
    );
    let held = |tenure: &str| grant("knights-fee", "tenure", json!(tenure));
    let refused = |message: &str| failure("grants[knights-fee].tenure", message);
    assert_eq!(held("allod"), refused("there is no tenure `allod`"));
    assert_eq!(
        held("burgage"),
        refused("`burgage` is not a tenure of land, so no land is granted under it")
    );
    assert_eq!(
        held("frankalmoign"),
        refused(
            "households may not hold under `frankalmoign`, so no one granted the land holds it"
        )
    );
    assert_eq!(
        held("censive"),
        refused("`censive` is held of another than `crown`, which grants the land from its own")
    );
    assert_eq!(held("freehold"), Ok(()));
    assert_eq!(held("lease"), Ok(()));
}

#[test]
fn the_occasion_of_a_grant_is_checked() {
    let foundation = |statuses: Value| {
        grant(
            "burgesses-lots",
            "occasion",
            json!({"kind": "foundation", "statuses": statuses}),
        )
    };
    let refused = |field: &str, message: &str| {
        failure(&format!("grants[burgesses-lots].occasion.{field}"), message)
    };
    assert_eq!(
        foundation(json!(["burgess", "burgess"])),
        refused("statuses[1]", "`burgess` is given twice")
    );
    assert_eq!(
        foundation(json!(["alien"])),
        refused("statuses[0]", "there is no status `alien`")
    );
    assert_eq!(
        foundation(json!(["slave"])),
        refused("statuses[0]", "the holders of `slave` do not hold property")
    );
    assert_eq!(
        changed(|files| {
            let lots = item(files, "holdings.json", "grants", "burgesses-lots");
            lots["actor"] = json!("crown");
            lots["tenure"] = json!("fief");
            lots["occasion"]["statuses"] = json!(["commoner"]);
        }),
        refused(
            "statuses[0]",
            "`fief` is not open to `commoner`, so a settler who holds it cannot hold the land"
        )
    );
    // A grant to every settler household is held under a tenure open to every status that holds
    // property.
    assert_eq!(
        changed(|files| {
            let lots = item(files, "holdings.json", "grants", "settlers-lots");
            lots["actor"] = json!("crown");
            lots["tenure"] = json!("fief");
        }),
        failure(
            "grants[settlers-lots].occasion",
            "the grant is to every settler household, and `fief` is not open to `commoner`, \
             which holds property, so a settler who holds it cannot hold the land"
        )
    );
    // A settler takes the first grant at a foundation that applies.
    let more = |statuses: Value, actor: &str, tenure: &str| {
        with_more(
            "holdings.json",
            "/grants",
            json!({
                "id": "more-lots",
                "actor": actor,
                "land": "arable",
                "area": 100,
                "tenure": tenure,
                "occasion": {"kind": "foundation", "statuses": statuses},
            }),
        )
    };
    assert_eq!(
        more(json!(["burgess"]), "lord", "censive"),
        failure(
            "grants[more-lots].occasion",
            "`burgesses-lots` applies wherever this grant does, and a settler takes the first \
             grant of `lord` that applies"
        )
    );
    assert_eq!(
        more(json!(["free", "burgess"]), "lord", "censive"),
        failure(
            "grants[more-lots].occasion",
            "`settlers-lots` applies wherever this grant does, and a settler takes the first \
             grant of `lord` that applies"
        )
    );
    assert_eq!(more(json!(["burgess"]), "crown", "freehold"), Ok(()));
    let office = |office: &str| {
        grant(
            "reeves-acre",
            "occasion",
            json!({"kind": "office", "office": office}),
        )
    };
    assert_eq!(
        office("bailiff"),
        failure(
            "grants[reeves-acre].occasion.office",
            "there is no office `bailiff`"
        )
    );
    assert_eq!(
        office("mayor"),
        failure(
            "grants[reeves-acre].occasion.office",
            "`mayor` is an office of `commune`, not of `village`, which grants the land"
        )
    );
    // The holder of the office holds some status that holds property, and holds the land under
    // the grant's tenure.
    let closed_to = |statuses: &[&str]| {
        changed(|files| {
            for status in files.get_mut("society.json").unwrap()["statuses"]
                .as_array_mut()
                .unwrap()
            {
                if statuses.contains(&status["id"].as_str().unwrap()) {
                    status["offices"] = json!({"closed": ["reeve"]});
                }
            }
        })
    };
    assert_eq!(closed_to(&["free", "commoner", "burgess"]), Ok(()));
    assert_eq!(
        closed_to(&[
            "free",
            "serf",
            "commoner",
            "noble",
            "cleric",
            "inhabitant",
            "burgess"
        ]),
        failure(
            "grants[reeves-acre].occasion.office",
            "no status that holds property is open both to `reeve` and under `reeve-land`, so \
             no holder of the office can hold the land"
        )
    );
    assert_eq!(
        grant("new-vineyard", "land", json!("arable")),
        failure(
            "grants[new-vineyard].occasion",
            "no conversion of land makes `arable`, so no one makes land of the kind"
        )
    );
}

#[test]
fn a_grant_without_an_occasion_can_be_named_only_by_a_campaign() {
    let mut files = fixture();
    item(&mut files, "society.json", "transitions", "ennoblement")
        .as_object_mut()
        .unwrap()
        .remove("grant");
    assert_eq!(load(&files), Ok(()));

    item(&mut files, "settlements.json", "campaigns", "siege")["returns"]["grants"] = json!([]);
    assert_eq!(
        load(&files),
        failure(
            "grants[knights-fee]",
            "it has no occasion, and no transition, kind of institutional household or campaign \
             names it, so it is never made"
        )
    );
}

#[test]
fn the_grants_made_on_leaving_an_institutional_household_are_resolved() {
    // Derogation names the veterans' lots as well, so that they are named whatever the garrison
    // grants.
    let exit = |change: &dyn Fn(&mut BTreeMap<String, Value>)| {
        changed(|files| {
            item(files, "society.json", "transitions", "derogation")["grant"] =
                json!("veterans-lots");
            change(files);
        })
    };
    fn garrison(files: &mut BTreeMap<String, Value>) -> &mut Value {
        item(files, "work.json", "institutional_households", "garrison")
    }
    let refused = |message: &str| {
        Err(format!(
            "work.json: institutional_households[garrison].exit.grant: {message}"
        ))
    };
    assert_eq!(exit(&|_| {}), Ok(()));
    assert_eq!(
        exit(&|files| garrison(files)["exit"]["grant"] = json!("allod")),
        refused("there is no grant `allod`")
    );
    assert_eq!(
        exit(&|files| garrison(files)["exit"]["grant"] = json!("settlers-lots")),
        refused("`settlers-lots` is made at a foundation, so it is not made on this occasion")
    );
    assert_eq!(
        exit(&|files| garrison(files)["exit"]["to"] = json!({"kind": "away"})),
        refused("the leaver goes to another settlement, so holds no land granted here")
    );
    let bond = |files: &mut BTreeMap<String, Value>| {
        garrison(files)["exit"]["to"] = json!({"kind": "bond", "bond": "slavery"});
    };
    assert_eq!(
        exit(&bond),
        refused(
            "the leaver holds `slave` under the bond `slavery`, and a holder of it holds no \
             property, so cannot be granted land"
        )
    );
    let closed = |files: &mut BTreeMap<String, Value>| {
        bond(files);
        item(files, "society.json", "statuses", "slave")["holds_property"] = json!(true);
        item(files, "holdings.json", "grants", "veterans-lots")["tenure"] = json!("villeinage");
    };
    assert_eq!(
        exit(&closed),
        refused(
            "`villeinage` is not open to `slave`, which the leaver holds under the bond \
             `slavery`, so the leaver cannot hold `veterans-lots`"
        )
    );
    assert_eq!(
        exit(&|files| {
            closed(files);
            item(files, "holdings.json", "grants", "veterans-lots")["tenure"] = json!("freehold");
        }),
        Ok(())
    );
    let members = |statuses: Value| {
        exit(&move |files| garrison(files)["members"]["statuses"] = statuses.clone())
    };
    assert_eq!(
        members(json!(["slave"])),
        refused(
            "no status the members hold both holds property and is open under `freehold`, so \
             no leaver can hold `veterans-lots`"
        )
    );
    assert_eq!(members(json!(["slave", "free"])), Ok(()));
}
