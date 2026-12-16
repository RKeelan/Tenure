use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with, with_more};

/// Loads the fixture with `levy` added to its levies.
fn more(levy: Value) -> Result<(), String> {
    with_more("levies.json", "/levies", levy)
}

/// A direct levy `extra` laid by the crown in money at Michaelmas, with `fields` added, and with
/// any field given as null removed.
fn extra(fields: Value) -> Result<(), String> {
    let mut levy = json!({
        "id": "extra",
        "actor_kind": "crown",
        "base": {"kind": "direct", "payer": {"kind": "household"}, "rate": {"kind": "sum", "amount": 1}},
        "terms": {"denomination": {"kind": "money"}},
        "dates": [{"kind": "mark", "mark": "michaelmas"}],
    });
    for (key, value) in fields.as_object().unwrap() {
        if value.is_null() {
            levy.as_object_mut().unwrap().remove(key);
        } else {
            levy[key] = value.clone();
        }
    }
    more(levy)
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("levies.json: levies[extra].{field}: {message}"))
}

#[test]
fn the_section_reads_and_writes_every_field() {
    let json = json!({
        "levies": [
            {
                "id": "tallage",
                "when": {"switch": "charter", "values": ["granted"]},
                "actor_kind": "commune",
                "base": {"kind": "apportioned", "community": {"kind": "households", "key": "heads"}, "total": {"kind": "fixed"}},
                "payee": {"kind": "joint", "payees": [
                    {"actor_kind": "commune", "share": 600},
                    {"actor_kind": "crown", "share": 400},
                ]},
                "terms": {"denomination": {"kind": "money"}},
                "dates": [{"kind": "mark", "mark": "michaelmas"}],
                "surcharges": [
                    {"purpose": {"kind": "loss"}, "share": 10},
                    {"purpose": {"kind": "collection"}, "share": 20},
                    {"purpose": {"kind": "fund", "fund": "box"}, "share": 30},
                ],
                "liable": {"key": "taille", "classes": ["notable"], "bands": ["lesser"], "residence": "outsiders"},
                "exemptions": [{"by": {"kind": "office", "office": "echevin"}, "rate": 500}],
                "bounds": {"below": 100, "above": 200},
                "compliance": 900,
                "remission": [
                    {"kind": "loss", "above": 300, "years": 3},
                    {"kind": "decay", "below": 500},
                    {"kind": "switch", "on": {"switch": "dearth", "values": ["declared"]}},
                    {"kind": "act"},
                ],
            },
            {
                "id": "aid",
                "actor_kind": "crown",
                "base": {"kind": "direct", "payer": {"kind": "household"}, "rate": {"kind": "sum", "amount": 1}},
                "payee": {"kind": "office", "office": "reeve"},
                "terms": {"denomination": {"kind": "money"}},
                "occasion": {"kind": "scenario", "event": "knighting"},
                "liable": {"residence": "residents"},
            },
            {
                "id": "fines",
                "actor_kind": "crown",
                "base": {"kind": "due", "amount": {"kind": "fixed", "amount": 5}},
                "payee": {"kind": "household"},
                "terms": {"denomination": {"kind": "money"}},
                "occasion": {"kind": "chance", "chance": 50},
            },
            {
                "id": "subsidy",
                "actor_kind": "crown",
                "base": {"kind": "direct", "payer": {"kind": "household"}, "rate": {"kind": "sum", "amount": 1}},
                "terms": {"denomination": {"kind": "money"}},
                "occasion": {"kind": "deficit"},
            },
            {"id": "toll", "actor_kind": "crown", "base": {"kind": "event", "event": {"kind": "estate"}, "rate": {"kind": "estate", "rate": 50}}, "terms": {"denomination": {"kind": "money"}}},
        ],
    });
    let section: LeviesSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let holdings = HoldingsSection::default();
    let tallage = section.levy(&Id::new("tallage").unwrap(), "levy").unwrap();
    assert!(tallage.received_by(&Id::new("crown").unwrap(), &holdings));
    assert!(!tallage.received_by(&Id::new("abbey").unwrap(), &holdings));
    let toll = section.levies.get("toll").unwrap();
    assert!(toll.received_by(&Id::new("crown").unwrap(), &holdings));
    assert!(
        !section
            .levies
            .get("aid")
            .unwrap()
            .received_by(&Id::new("crown").unwrap(), &holdings)
    );
    assert!(
        !section
            .levies
            .get("fines")
            .unwrap()
            .received_by(&Id::new("crown").unwrap(), &holdings)
    );
    assert_eq!(
        section.levy(&Id::new("z").unwrap(), "levy").unwrap_err(),
        FieldError::new("levy", "there is no levy `z`")
    );
    assert_eq!(
        serde_json::to_value(LeviesSection::default()).unwrap(),
        json!({})
    );
}

#[test]
fn the_fixture_loads_and_needs_the_section() {
    let mut files = fixture();
    assert_eq!(load(&files), Ok(()));
    files.remove("levies.json");
    assert_eq!(
        load(&files),
        Err("levies.json: the file is missing".to_owned())
    );
}

#[test]
fn the_kind_of_actor_and_the_payee_are_checked() {
    assert_eq!(
        extra(json!({"actor_kind": "nowhere"})),
        failure("actor_kind", "there is no kind of actor `nowhere`")
    );
    let joint = |payees: Value| extra(json!({"payee": {"kind": "joint", "payees": payees}}));
    assert_eq!(
        joint(json!([{"actor_kind": "crown", "share": 1000}])),
        failure("payee.payees", "joint payees are at least two")
    );
    assert_eq!(
        joint(
            json!([{"actor_kind": "crown", "share": 500}, {"actor_kind": "nowhere", "share": 500}])
        ),
        failure(
            "payee.payees[1].actor_kind",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        joint(
            json!([{"actor_kind": "crown", "share": 500}, {"actor_kind": "crown", "share": 500}])
        ),
        failure("payee.payees[1].actor_kind", "`crown` is already a payee")
    );
    assert_eq!(
        joint(json!([{"actor_kind": "crown", "share": 0}, {"actor_kind": "abbey", "share": 500}])),
        failure("payee.payees[0].share", "a share is at least 1")
    );
    assert_eq!(
        joint(
            json!([{"actor_kind": "crown", "share": 1000}, {"actor_kind": "abbey", "share": 500}])
        ),
        failure(
            "payee.payees[0].share",
            "1000 is too large for a share, which is at most 999"
        )
    );
    assert_eq!(
        joint(
            json!([{"actor_kind": "crown", "share": 500}, {"actor_kind": "abbey", "share": 400}])
        ),
        failure("payee.payees", "the shares come to 900, not 1000")
    );
    assert_eq!(
        extra(json!({"payee": {"kind": "office", "office": "nowhere"}})),
        failure("payee.office", "there is no office `nowhere`")
    );
    assert_eq!(extra(json!({"payee": {"kind": "household"}})), Ok(()));
}

#[test]
fn the_terms_are_checked() {
    assert_eq!(
        extra(json!({"terms": {"denomination": {"kind": "good", "good": "nowhere"}}})),
        failure("terms.denomination.good", "there is no good `nowhere`")
    );
    assert_eq!(
        extra(json!({"terms": {"denomination": {"kind": "labour", "group": "man"}}})),
        failure(
            "terms.denomination.group",
            "days of labour owed by rule are a labour obligation, not a levy"
        )
    );
    assert_eq!(
        extra(json!({"terms": {
            "denomination": {"kind": "good", "good": "wheat"},
            "delivery": {"place": {"kind": "store", "store_kind": "nowhere"}},
        }})),
        failure(
            "terms.delivery.place.store_kind",
            "there is no kind of store `nowhere`"
        )
    );
    assert_eq!(
        extra(json!({"terms": {
            "denomination": {"kind": "money"},
            "transferable": true,
            "due": {"kind": "on-presentation"},
            "redeemed": {"fund": "nowhere"},
        }})),
        failure(
            "terms.redeemed.fund",
            "no kind of actor has a fund `nowhere`"
        )
    );
}

#[test]
fn when_a_levy_is_laid_is_checked() {
    assert_eq!(
        extra(json!({"when": {"switch": "nowhere", "values": ["on"]}})),
        failure("when.switch", "there is no switch `nowhere`")
    );
    assert_eq!(
        extra(json!({"dates": null})),
        failure(
            "dates",
            "the levy is laid neither on dates nor on an occasion, so it is never laid"
        )
    );
    assert_eq!(
        extra(json!({"occasion": {"kind": "deficit"}})),
        failure(
            "occasion",
            "the levy is laid on dates, so it is not also laid on an occasion"
        )
    );
    let event = |fields: Value| {
        let mut fields = fields;
        fields["base"] = json!({"kind": "event", "event": {"kind": "default"}, "rate": {"kind": "sum", "amount": 1}});
        extra(fields)
    };
    assert_eq!(
        event(json!({})),
        failure(
            "dates",
            "a levy on an event is laid when the event occurs, not on dates or an occasion"
        )
    );
    assert_eq!(
        event(json!({"dates": null, "occasion": {"kind": "deficit"}})),
        failure(
            "occasion",
            "a levy on an event is laid when the event occurs, not on dates or an occasion"
        )
    );
    assert_eq!(event(json!({"dates": null})), Ok(()));
    assert_eq!(
        extra(json!({"dates": [{"kind": "mark", "mark": "nowhere"}]})),
        failure("dates[0].mark", "there is no mark `nowhere`")
    );
    assert_eq!(
        extra(json!({"dates": [
            {"kind": "anchor", "anchor": {"harvest-start": "nowhere"}},
        ]})),
        failure(
            "dates[0].anchor.harvest-start",
            "there is no crop `nowhere`"
        )
    );
    assert_eq!(
        extra(
            json!({"dates": [{"kind": "mark", "mark": "michaelmas"}, {"kind": "mark", "mark": "michaelmas"}]})
        ),
        failure("dates[1]", "the date is already given")
    );
    let chance = |chance: u32| {
        extra(json!({"dates": null, "occasion": {"kind": "chance", "chance": chance}}))
    };
    assert_eq!(
        chance(0),
        failure("occasion.chance", "a chance is at least 1")
    );
    assert_eq!(
        chance(1000),
        failure(
            "occasion.chance",
            "a chance of every year is no chance, so the levy is laid on a date instead"
        )
    );
    assert_eq!(chance(999), Ok(()));
}

#[test]
fn surcharges_are_checked() {
    let surcharges = |surcharges: Value| extra(json!({"surcharges": surcharges}));
    assert_eq!(
        surcharges(json!([
            {"purpose": {"kind": "loss"}, "share": 10},
            {"purpose": {"kind": "loss"}, "share": 20},
        ])),
        failure(
            "surcharges[1].purpose",
            "an earlier surcharge is for the same purpose"
        )
    );
    assert_eq!(
        surcharges(json!([{"purpose": {"kind": "fund", "fund": "nowhere"}, "share": 10}])),
        failure(
            "surcharges[0].purpose.fund",
            "the kind of actor `crown` has no fund `nowhere`"
        )
    );
    assert_eq!(
        surcharges(json!([{"purpose": {"kind": "collection"}, "share": 0}])),
        failure("surcharges[0].share", "a surcharge is at least 1")
    );
    assert_eq!(
        surcharges(json!([{"purpose": {"kind": "collection"}, "share": 1001}])),
        failure(
            "surcharges[0].share",
            "1001 is too large for a surcharge, which is at most 1000"
        )
    );
}

#[test]
fn liability_is_checked() {
    let liable = |liable: Value| extra(json!({"liable": liable}));
    assert_eq!(
        liable(json!({})),
        failure(
            "liable",
            "it gives no condition, so it is the same as giving none"
        )
    );
    assert_eq!(
        liable(json!({"key": "nowhere"})),
        failure("liable.key", "no status gives the key `nowhere`")
    );
    assert_eq!(
        liable(json!({"classes": ["great", "great"]})),
        failure("liable.classes[1]", "`great` is given twice")
    );
    assert_eq!(
        liable(json!({"classes": ["nowhere"]})),
        failure("liable.classes[0]", "there is no class `nowhere`")
    );
    assert_eq!(
        liable(json!({"bands": ["lesser", "lesser"]})),
        failure("liable.bands[1]", "`lesser` is given twice")
    );
    assert_eq!(
        liable(json!({"bands": ["nowhere"]})),
        failure(
            "liable.bands[0]",
            "no scale of the assessment has a band `nowhere`"
        )
    );
}

#[test]
fn exemptions_are_checked() {
    let exemptions = |exemptions: Value| extra(json!({"exemptions": exemptions}));
    assert_eq!(
        exemptions(json!([{"by": {"kind": "office", "office": "nowhere"}}])),
        failure("exemptions[0].by.office", "there is no office `nowhere`")
    );
    assert_eq!(
        exemptions(json!([{"by": {"kind": "status", "status": "nowhere"}}])),
        failure("exemptions[0].by.status", "there is no status `nowhere`")
    );
    assert_eq!(
        exemptions(json!([
            {"by": {"kind": "household", "members": {"below": 3}}},
            {"by": {"kind": "household", "members": {"at_least": 2}}},
        ])),
        failure(
            "exemptions[1].by",
            "an earlier exemption applies to some of the same persons"
        )
    );
    assert_eq!(
        exemptions(json!([{"by": {"kind": "owed-elsewhere"}, "rate": 1000}])),
        failure(
            "exemptions[0].rate",
            "1000 is too large for a reduced rate, which is at most 999"
        )
    );
}

#[test]
fn the_bounds_compliance_and_remission_are_checked() {
    let bounds =
        |below: u32, above: u32| extra(json!({"bounds": {"below": below, "above": above}}));
    assert_eq!(
        bounds(1000, 0),
        failure(
            "bounds.below",
            "1000 is too large for a share below the rate, which is at most 999"
        )
    );
    assert_eq!(
        bounds(0, 1_000_001),
        failure(
            "bounds.above",
            "1000001 is too large for a share above the rate, which is at most 1000000"
        )
    );
    assert_eq!(
        bounds(0, 0),
        failure(
            "bounds",
            "the payee may move the rate neither down nor up, so it sets nothing"
        )
    );
    assert_eq!(bounds(0, 1), Ok(()));
    assert_eq!(
        extra(json!({"compliance": 0})),
        failure("compliance", "a share that pays is at least 1")
    );
    assert_eq!(extra(json!({"compliance": 1000})), Ok(()));
    let remission = |remission: Value| extra(json!({"remission": remission}));
    assert_eq!(
        remission(json!([{"kind": "act"}, {"kind": "act"}])),
        failure("remission[1].kind", "an earlier remission is by act")
    );
    assert_eq!(
        remission(json!([{"kind": "loss", "above": 1000}])),
        failure(
            "remission[0].above",
            "1000 is too large for a threshold of loss, which is at most 999"
        )
    );
    assert_eq!(
        remission(json!([{"kind": "loss", "above": 300, "years": 0}])),
        failure("remission[0].years", "a number of years is at least 1")
    );
    assert_eq!(
        remission(json!([{"kind": "decay", "below": 500}])),
        failure(
            "remission[0].kind",
            "only the fixed total of an apportioned levy stays as it was set while a community's \
             households fall in number"
        )
    );
    assert_eq!(
        extra(json!({
            "actor_kind": "commune",
            "base": {"kind": "apportioned", "community": {"kind": "households", "key": "heads"}, "total": {"kind": "rate", "rate": 50}},
            "remission": [{"kind": "decay", "below": 500}],
        })),
        failure(
            "remission[0].kind",
            "only the fixed total of an apportioned levy stays as it was set while a community's \
             households fall in number"
        )
    );
    assert_eq!(
        extra(
            json!({"base": {"kind": "apportioned", "community": {"kind": "households", "key": "heads"}, "total": {"kind": "fixed"}}, "remission": [{"kind": "decay", "below": 0}]})
        ),
        failure("remission[0].below", "a share of households is at least 1")
    );
    assert_eq!(
        remission(json!([{"kind": "switch", "on": {"switch": "dearth", "values": ["nowhere"]}}])),
        failure(
            "remission[0].on.values[0]",
            "`nowhere` is not a value of the switch `dearth`"
        )
    );
}

#[test]
fn the_levies_that_markets_name_are_resolved() {
    let origin = |levy: &str| {
        with(
            "markets.json",
            "/consignments/1/origin",
            json!({"kind": "collection", "levy": levy}),
        )
    };
    assert_eq!(
        origin("nowhere"),
        Err(
            "markets.json: consignments[tithe-barn].origin.levy: there is no levy `nowhere`"
                .to_owned()
        )
    );
    assert_eq!(
        origin("tallage"),
        Err(
            "markets.json: consignments[tithe-barn].origin.levy: `tallage` is not paid to actors \
             of the kind `abbey`, so they have no collection point of it"
                .to_owned()
        )
    );
    let mut files = fixture();
    let tithe = &mut files.get_mut("levies.json").unwrap()["levies"][1];
    tithe["terms"]["denomination"]["good"] = json!("oats");
    tithe["base"]["amount"]["shares"][0]["crop"] = json!("oats");
    assert_eq!(
        load(&files),
        Err(
            "markets.json: consignments[tithe-barn].origin.levy: `tithe` is neither owed nor paid \
             in `wheat`, so its collection point has none to take"
                .to_owned()
        )
    );
    let tithe = &mut files.get_mut("levies.json").unwrap()["levies"][1];
    tithe["base"]["amount"]["shares"][0]["crop"] = json!("wheat");
    tithe["base"]["land_terms"] =
        json!([{"land": "arable", "terms": {"denomination": {"kind": "good", "good": "wheat"}}}]);
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn the_levies_that_work_names_are_resolved() {
    // Loads the fixture with the field `field` of the labour obligation `id` set to `value`.
    let obligation = |id: &str, field: &str, value: Value| {
        let mut files = fixture();
        let obligations = files.get_mut("work.json").unwrap()["labour_obligations"]
            .as_array_mut()
            .unwrap();
        let found = obligations
            .iter_mut()
            .find(|obligation| obligation["id"] == id)
            .unwrap();
        found[field] = value;
        load(&files)
    };
    assert_eq!(
        obligation("market-porterage", "default", json!({"kind": "fine", "levy": "nowhere"})),
        Err("work.json: labour_obligations[market-porterage].default.levy: there is no levy `nowhere`".to_owned())
    );
    let relief = |relief: Value| {
        obligation(
            "plough-team",
            "keep",
            json!({"good": "ox", "heads": 1, "relief": relief}),
        )
    };
    assert_eq!(
        relief(json!(["nowhere"])),
        Err(
            "work.json: labour_obligations[plough-team].keep.relief[0]: there is no levy `nowhere`"
                .to_owned()
        )
    );
    assert_eq!(
        relief(json!(["tithe", "aid"])),
        Err(
            "work.json: labour_obligations[plough-team].keep.relief[1]: `aid` is not a due, a levy \
             on a holding"
                .to_owned()
        )
    );
    assert_eq!(
        relief(json!(["champart"])),
        Err(
            "work.json: labour_obligations[plough-team].keep.relief[0]: the obligation's creditor \
             relieves the household, and `champart` is not paid to actors of the kind `abbey`"
                .to_owned()
        )
    );
    let fine = |levy: &str| {
        obligation(
            "market-porterage",
            "default",
            json!({"kind": "fine", "levy": levy}),
        )
    };
    assert_eq!(
        fine("aid"),
        Err(
            "work.json: labour_obligations[market-porterage].default.levy: a fine for days not \
             served is charged when they are not served, so it is a levy on the default of a \
             labour obligation, and `aid` is not one"
                .to_owned()
        )
    );
    assert_eq!(
        fine("merchet"),
        Err(
            "work.json: labour_obligations[market-porterage].default.levy: a fine for days not \
             served is charged when they are not served, so it is a levy on the default of a \
             labour obligation, and `merchet` is not one"
                .to_owned()
        )
    );
    assert_eq!(
        fine("porterage-fine"),
        Err(
            "work.json: labour_obligations[market-porterage].default.levy: the obligation's \
             creditor is owed the fine, and `porterage-fine` is not paid to actors of the kind `commune`"
                .to_owned()
        )
    );
    assert_eq!(
        obligation(
            "market-porterage",
            "creditor",
            json!({"kind": "office", "office": "alderman"})
        ),
        Err(
            "work.json: labour_obligations[market-porterage].default.levy: the obligation's \
             creditor is owed the fine, and `corvee-fine` is not paid to the holder of `alderman`"
                .to_owned()
        )
    );
    let mut files = fixture();
    let porterage = files.get_mut("work.json").unwrap()["labour_obligations"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|obligation| obligation["id"] == "market-porterage")
        .unwrap();
    porterage["default"] = json!({"kind": "fine", "levy": "porterage-fine"});
    let household = |files: &mut std::collections::BTreeMap<String, Value>, relief: &str| {
        let team = files.get_mut("work.json").unwrap()["labour_obligations"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|obligation| obligation["id"] == "plough-team")
            .unwrap();
        team["creditor"] = json!({"kind": "household"});
        team["keep"]["relief"] = json!([relief]);
        load(files)
    };
    let mut relieved = fixture();
    let rent = household(&mut relieved, "house-rent");
    assert!(
        !rent
            .as_ref()
            .is_err_and(|error| error.contains("keep.relief")),
        "{rent:?}"
    );
    assert_eq!(
        household(&mut relieved, "cens"),
        Err(
            "work.json: labour_obligations[plough-team].keep.relief[0]: the obligation's creditor \
             relieves the household, and `cens` is not paid to a household"
                .to_owned()
        )
    );
    porterage["creditor"] = json!({"kind": "household"});
    let household = load(&files);
    assert!(
        !household
            .as_ref()
            .is_err_and(|error| error.contains("default.levy")),
        "{household:?}"
    );
}

#[test]
fn the_levies_that_actors_name_are_resolved() {
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"][2]["funds"][0]["revenues"][0]["levy"] =
        json!("nowhere");
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[lordship].funds[chamber].revenues[0].levy: there is no levy \
             `nowhere`"
                .to_owned()
        )
    );
    files.get_mut("actors.json").unwrap()["actors"][2]["funds"][0]["revenues"][0]["levy"] =
        json!("tallage");
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[lordship].funds[chamber].revenues[0].levy: `tallage` is not \
             paid to actors of the kind `lordship`, so none of their funds receives it"
                .to_owned()
        )
    );
    files.get_mut("actors.json").unwrap()["actors"][2]["funds"][0]["revenues"][0]["levy"] =
        json!("cens");
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[lordship].funds[chamber].revenues[0].levy: `cens` is paid to the \
             superior of each holding, whose funds receive it by their `holdings` revenues for \
             `censive`"
                .to_owned()
        )
    );
    let mut files = fixture();
    let ward = files.get_mut("actors.json").unwrap()["actors"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|kind| kind["id"] == "ward")
        .unwrap();
    ward["offices"][0]["collects"] = json!(["tallage", "nowhere"]);
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[ward].offices[alderman].collects[1]: there is no levy `nowhere`"
                .to_owned()
        )
    );
}

#[test]
fn the_levies_that_holdings_name_are_resolved() {
    let regrant = |regrant: Value| {
        let mut files = fixture();
        let tenures = files.get_mut("holdings.json").unwrap()["tenures"]
            .as_array_mut()
            .unwrap();
        let lease = tenures
            .iter_mut()
            .find(|tenure| tenure["id"] == "lease-with-stock")
            .unwrap();
        lease["regrant"] = regrant;
        load(&files)
    };
    assert_eq!(
        regrant(json!({"kind": "heir", "levy": "nowhere"})),
        Err(
            "holdings.json: tenures[lease-with-stock].regrant.levy: there is no levy `nowhere`"
                .to_owned()
        )
    );
    assert_eq!(
        regrant(json!({
            "switch": "dearth",
            "values": {"declared": {"kind": "heir", "levy": "champart"}},
            "default": {"kind": "heir"},
        })),
        Err(
            "holdings.json: tenures[lease-with-stock].regrant.values.declared.levy: the charge an \
             heir pays to enter is a levy on a succession to holdings of `lease-with-stock`, and \
             `champart` is not one"
                .to_owned()
        )
    );
    assert_eq!(
        regrant(json!({"kind": "heir", "levy": "relief"})),
        Err(
            "holdings.json: tenures[lease-with-stock].regrant.levy: the charge an heir pays to \
             enter is a levy on a succession to holdings of `lease-with-stock`, and `relief` is \
             not one"
                .to_owned()
        )
    );
}

#[test]
fn the_levies_another_bears_are_charged_on_holdings() {
    let ward_key = |key: &str, levy: Option<Value>| {
        let mut files = fixture();
        let ward = files.get_mut("actors.json").unwrap()["actors"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|kind| kind["id"] == "ward")
            .unwrap();
        ward["rules"]["key"] = json!(key);
        if let Some(levy) = levy {
            files.get_mut("levies.json").unwrap()["levies"]
                .as_array_mut()
                .unwrap()
                .push(levy);
        }
        load(&files)
    };
    let bearer = Err(
        "holdings.json: tenures[censive].levies: no direct or apportioned levy is charged on \
         holdings, by their assessment or frontage, so no levy other than a due is charged on the \
         object for another than the holder to bear"
            .to_owned(),
    );
    assert_eq!(ward_key("heads", None), bearer);
    assert_eq!(ward_key("assessment", None), Ok(()));
    let levy = |base: Value| {
        json!({
            "id": "extra",
            "actor_kind": "crown",
            "base": base,
            "terms": {"denomination": {"kind": "money"}},
            "dates": [{"kind": "mark", "mark": "michaelmas"}],
        })
    };
    assert_eq!(
        ward_key(
            "heads",
            Some(levy(json!({
                "kind": "direct",
                "payer": {"kind": "household"},
                "rate": {"kind": "assessment", "rate": 50},
            })))
        ),
        Ok(())
    );
    assert_eq!(
        ward_key(
            "heads",
            Some(levy(json!({
                "kind": "apportioned",
                "community": {"kind": "households", "key": "frontage"},
                "total": {"kind": "fixed"},
            })))
        ),
        Ok(())
    );
    assert_eq!(
        ward_key(
            "heads",
            Some(levy(json!({
                "kind": "apportioned",
                "community": {"kind": "body", "actor_kind": "village"},
                "total": {"kind": "fixed"},
            })))
        ),
        Ok(())
    );
    assert_eq!(
        ward_key(
            "heads",
            Some(levy(json!({
                "kind": "direct",
                "payer": {"kind": "household"},
                "rate": {"kind": "movables", "rate": 50},
            })))
        ),
        bearer
    );
}
