use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with};

/// The fields of a kind of work besides its form: a day of a labourer's work to build, kept by
/// its holder, and hired for.
pub(super) fn keeping() -> Value {
    json!({
        "cost": {"unit": "each", "labour": [{"occupation": "labourer", "days": 1000}], "per_season": 1},
        "upkeep": {"kind": "share", "share": 10},
        "condition": {"fall": 100, "restore": {"kind": "share", "share": 300}, "scaled": 500, "failed": 100},
        "keeper": {"kind": "holder"},
        "labour_sources": [{"kind": "hire"}],
    })
}

/// The fixture with a kind of work `extra` of the form `form`, whose fields are those of
/// [`keeping`] with `fields` in their place, a field whose value is null being removed.
pub(super) fn extra(form: Value, fields: Value) -> Result<(), String> {
    extra_changed(form, fields, |_| {})
}

/// As [`extra`], with the fixture's files changed by `change`.
pub(super) fn extra_changed(
    form: Value,
    fields: Value,
    change: impl FnOnce(&mut BTreeMap<String, Value>),
) -> Result<(), String> {
    let mut files = fixture();
    change(&mut files);
    let mut work = keeping();
    work["id"] = json!("extra");
    work["form"] = form;
    for (field, value) in fields.as_object().unwrap() {
        if value.is_null() {
            work.as_object_mut().unwrap().remove(field);
        } else {
            work[field] = value.clone();
        }
    }
    files.get_mut("settlements.json").unwrap()["works"]
        .as_array_mut()
        .unwrap()
        .push(work);
    load(&files)
}

/// A bare one-storey building type of thatch and wattle with the fields `fields` added, and a
/// ruin with years for each material its walls allow unless the fields give one.
pub(super) fn building_form(fields: Value) -> Value {
    let mut form = json!({
        "kind": "building",
        "storeys": {"least": 1, "most": 1},
        "roof": {"allowed": ["thatch"], "default": "thatch"},
        "wall": {"allowed": ["wattle-and-daub"], "default": "wattle-and-daub"},
    });
    for (field, value) in fields.as_object().unwrap() {
        form[field] = value.clone();
    }
    if form.get("ruin").is_none() {
        let years: Vec<Value> = form["wall"]["allowed"]
            .as_array()
            .unwrap()
            .iter()
            .map(|material| json!({"material": material, "years": 10}))
            .collect();
        form["ruin"] = json!({"years": years, "rebuild": 500});
    }
    form
}

/// The fixture with a building type `extra` whose form has the fields `fields` added to a bare
/// one-storey building of thatch and wattle.
fn building(fields: Value) -> Result<(), String> {
    extra(building_form(fields), json!({}))
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "settlements.json: works[extra].form.{field}: {message}"
    ))
}

#[test]
fn a_kind_of_work_reads_and_writes_every_field() {
    let json = json!({
        "id": "inn",
        "form": {
            "kind": "building",
            "storeys": {"least": 1, "most": 3},
            "roof": {"allowed": ["tile", "thatch"], "default": "tile"},
            "wall": {"allowed": ["timber"], "default": "timber"},
            "shares": ["room", "bed"],
            "establishments": ["tavern"],
            "share_establishments": [{"share": "bed", "establishments": []}],
            "stores": [{"store": "cellar", "count": 2}, {"store": "loft"}],
            "flows": [{"good": "bath", "capacity": 4000}],
            "ruin": {"years": [{"material": "timber", "years": 15}], "rebuild": 600},
        },
        "cost": {
            "unit": "each",
            "goods": [{"good": "straw", "quantity": 1000, "material": "thatch"}],
            "labour": [{"occupation": "carpenter", "days": 5000}],
            "per_season": 2,
            "season": "spring",
        },
        "upkeep": {"kind": "fixed", "goods": [{"good": "straw", "quantity": 10}]},
        "condition": {
            "fall": 100,
            "restore": {"kind": "share", "share": 300},
            "scaled": 600,
            "failed": 200,
        },
        "keeper": {"kind": "fund", "actor_kind": "town", "fund": "chamber"},
        "labour_sources": [
            {"kind": "institution"},
            {"kind": "owed"},
            {"kind": "hire"},
            {"kind": "contract", "establishment_kind": "builder"},
            {"kind": "hungry", "when": {"switch": "dearth", "values": ["declared"]}},
        ],
        "goods_sources": [
            {"kind": "stock"},
            {"kind": "purchase"},
            {"kind": "compulsion", "compulsion": "purveyance"},
            {"kind": "levy", "levy": "straw-due"},
            {"kind": "remittance", "remittance": "aid"},
        ],
        "started_by": ["command", "planned", "private"],
    });
    let work: WorkKind = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&work).unwrap(), json);
    let found = work.building().unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    assert!(found.has_share(&id("bed")) && !found.has_share(&id("house")));
    assert!(found.share_houses(&id("room"), &id("tavern")));
    assert!(!found.share_houses(&id("bed"), &id("tavern")));
    assert!(!found.share_houses(&id("house"), &id("tavern")));
    assert!(!found.share_houses(&id("room"), &id("bakery")));
    assert!(found.has_store(&id("loft")) && !found.has_store(&id("granary")));
    assert!(work.stands_on_parcel());
    assert_eq!(work.establishments(), [id("tavern")]);
    assert_eq!(work.goods().count(), 2);
    assert_eq!(work.labour().count(), 1);
    let mut json = json!({"id": "forum", "form": {"kind": "ground", "establishments": ["market"]}});
    for (field, value) in keeping().as_object().unwrap() {
        json[field] = value.clone();
    }
    let ground: WorkKind = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&ground).unwrap(), json);
    assert!(ground.stands_on_parcel() && ground.building().is_none());
    assert_eq!(ground.establishments(), [id("market")]);
    for kind in ["segment", "leg", "fortification", "water"] {
        let mut json = json!({"id": "work", "form": {"kind": kind}});
        for (field, value) in keeping().as_object().unwrap() {
            json[field] = value.clone();
        }
        for keeper in [
            json!({
                "kind": "fund", "actor_kind": "town", "fund": "chamber",
                "otherwise": {"actor_kind": "crown", "fund": "treasury"},
            }),
            json!({"kind": "restricted", "actor_kind": "town"}),
            json!({"kind": "toll", "levy": "pontage"}),
            json!({"kind": "levy", "levy": "tallage"}),
            json!({"kind": "labour", "obligation": "dyke-work"}),
            json!({"kind": "frontage"}),
            json!({"kind": "none"}),
        ] {
            json["keeper"] = keeper;
            let work: WorkKind = serde_json::from_value(json.clone()).unwrap();
            assert_eq!(serde_json::to_value(&work).unwrap(), json);
            assert!(work.building().is_none());
            assert!(!work.stands_on_parcel() && work.establishments().is_empty());
        }
    }
    for unit in ["metre", "square-metre", "cubic-metre"] {
        let unit: WorkUnit = serde_json::from_value(json!(unit)).unwrap();
        assert_ne!(unit, WorkUnit::Each);
    }
    let json = json!({"id": "timber", "parts": ["roof", "wall"]});
    let material: Material = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&material).unwrap(), json);
}

#[test]
fn the_fixture_works_load() {
    let files = fixture();
    assert_eq!(
        files["settlements.json"]["works"].as_array().unwrap().len(),
        25
    );
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn a_dwelling_share_houses_kinds_of_establishment_of_its_type() {
    let shares = |rows: Value| {
        building(json!({
            "shares": ["floor", "room"],
            "establishments": ["bakery", "mercery"],
            "share_establishments": rows,
        }))
    };
    assert_eq!(
        shares(json!([
            {"share": "floor", "establishments": ["mercery"]},
            {"share": "room", "establishments": []},
        ])),
        Ok(())
    );
    assert_eq!(
        shares(json!([{"share": "bed", "establishments": []}])),
        failure(
            "share_establishments[0].share",
            "the type is not divided into dwellings of the share `bed`"
        )
    );
    assert_eq!(
        shares(json!([
            {"share": "room", "establishments": []},
            {"share": "room", "establishments": ["bakery"]},
        ])),
        failure("share_establishments[1].share", "`room` is given twice")
    );
    assert_eq!(
        shares(json!([{"share": "room", "establishments": ["bakery", "bakery"]}])),
        failure(
            "share_establishments[0].establishments[1]",
            "`bakery` is given twice"
        )
    );
    assert_eq!(
        shares(json!([{"share": "room", "establishments": ["smithy"]}])),
        failure(
            "share_establishments[0].establishments[0]",
            "the type does not house `smithy`"
        )
    );
}

#[test]
fn a_material_is_for_some_part_given_once() {
    assert_eq!(
        with("settlements.json", "/materials/0/parts", json!([])),
        Err("settlements.json: materials[thatch].parts: it gives no part".to_owned())
    );
    assert_eq!(
        with(
            "settlements.json",
            "/materials/0/parts",
            json!(["roof", "roof"])
        ),
        Err("settlements.json: materials[thatch].parts[1]: `roof` is given twice".to_owned())
    );
}

#[test]
fn the_storeys_are_at_least_one_and_the_most_at_least_the_least() {
    assert_eq!(building(json!({})), Ok(()));
    assert_eq!(
        building(json!({"storeys": {"least": 0, "most": 1}})),
        failure("storeys.least", "the least number of storeys is at least 1")
    );
    assert_eq!(
        building(json!({"storeys": {"least": 3, "most": 2}})),
        failure("storeys.most", "2 is fewer than the least, 3")
    );
}

#[test]
fn the_materials_are_declared_for_their_part_and_include_the_default() {
    assert_eq!(
        building(json!({"roof": {"allowed": [], "default": "thatch"}})),
        failure("roof.allowed", "it allows no material")
    );
    assert_eq!(
        building(json!({"roof": {"allowed": ["thatch", "thatch"], "default": "thatch"}})),
        failure("roof.allowed[1]", "`thatch` is given twice")
    );
    assert_eq!(
        building(json!({"roof": {"allowed": ["straw"], "default": "straw"}})),
        failure("roof.allowed[0]", "there is no material `straw`")
    );
    assert_eq!(
        building(json!({"wall": {"allowed": ["tile"], "default": "tile"}})),
        failure("wall.allowed[0]", "`tile` is not a material for a wall")
    );
    assert_eq!(
        building(json!({"roof": {"allowed": ["stone"], "default": "stone"}})),
        failure("roof.allowed[0]", "`stone` is not a material for a roof")
    );
    assert_eq!(
        building(json!({"roof": {"allowed": ["thatch"], "default": "tile"}})),
        failure("roof.default", "`tile` is not one of the materials allowed")
    );
    assert_eq!(
        building(json!({"roof": {"allowed": ["timber"], "default": "timber"},
                        "wall": {"allowed": ["timber"], "default": "timber"}})),
        Ok(())
    );
}

#[test]
fn the_shares_and_kinds_of_establishment_are_declared_and_given_once() {
    assert_eq!(
        building(json!({"shares": ["house", "house"]})),
        failure("shares[1]", "`house` is given twice")
    );
    assert_eq!(
        building(json!({"shares": ["house", "suite"]})),
        failure("shares[1]", "there is no dwelling share `suite`")
    );
    assert_eq!(
        building(json!({"establishments": ["bakery", "bakery"]})),
        failure("establishments[1]", "`bakery` is given twice")
    );
    assert_eq!(
        building(json!({"establishments": ["tavern"]})),
        failure(
            "establishments[0]",
            "there is no kind of establishment `tavern`"
        )
    );
}

#[test]
fn the_stores_lie_in_buildings_and_are_given_once() {
    assert_eq!(
        building(json!({"stores": [{"store": "granary"}, {"store": "granary", "count": 2}]})),
        failure("stores[1].store", "`granary` is given twice")
    );
    assert_eq!(
        building(json!({"stores": [{"store": "cellar"}]})),
        failure("stores[0].store", "there is no kind of store `cellar`")
    );
    assert_eq!(
        building(json!({"stores": [{"store": "cottage-loft"}]})),
        failure(
            "stores[0].store",
            "`cottage-loft` does not lie in buildings"
        )
    );
    assert_eq!(
        building(json!({"stores": [{"store": "granary", "count": 0}]})),
        failure("stores[0].count", "a count of stores is at least 1")
    );
}

#[test]
fn the_flows_are_flow_goods_with_a_capacity() {
    assert_eq!(
        building(
            json!({"flows": [{"good": "bath", "capacity": 1}, {"good": "bath", "capacity": 2}]})
        ),
        failure("flows[1].good", "`bath` is given twice")
    );
    assert_eq!(
        building(json!({"flows": [{"good": "steam", "capacity": 1}]})),
        failure("flows[0].good", "there is no good `steam`")
    );
    assert_eq!(
        building(json!({"flows": [{"good": "wheat", "capacity": 1}]})),
        failure("flows[0].good", "`wheat` is not a flow good")
    );
    assert_eq!(
        building(json!({"flows": [{"good": "well-water", "capacity": 0}]})),
        failure("flows[0].capacity", "a capacity is at least 1, not 0")
    );
}

#[test]
fn open_ground_houses_declared_kinds_of_establishment_given_once() {
    let ground = |establishments: Value| {
        with(
            "settlements.json",
            "/works/19/form",
            json!({"kind": "ground", "establishments": establishments}),
        )
    };
    assert_eq!(ground(json!(["market", "cloth-hall"])), Ok(()));
    assert_eq!(
        ground(json!(["market", "market"])),
        Err(
            "settlements.json: works[market-place].form.establishments[1]: `market` is given twice"
                .to_owned()
        )
    );
    assert_eq!(
        ground(json!(["fair"])),
        Err(
            "settlements.json: works[market-place].form.establishments[0]: there is no kind of \
             establishment `fair`"
                .to_owned()
        )
    );
}
