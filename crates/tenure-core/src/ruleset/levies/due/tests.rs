use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with_more};
use crate::ruleset::credit::tests::remove_loans;
use crate::ruleset::levies::LeviesSection;

/// Loads the fixture with a due `extra` added: the cens of a holding under `censive`, a fixed 5
/// in money at Michaelmas, with `base` merged into its base and `fields` into the levy, and with
/// any field given as null removed.
fn due(base: Value, fields: Value) -> Result<(), String> {
    let mut levy = json!({
        "id": "extra",
        "base": {"kind": "due", "tenure": "censive", "amount": {"kind": "fixed", "amount": 5}},
        "terms": {"denomination": {"kind": "money"}},
        "dates": [{"kind": "mark", "mark": "michaelmas"}],
    });
    let merge = |target: &mut Value, fields: &Value| {
        for (key, value) in fields.as_object().unwrap() {
            if value.is_null() {
                target.as_object_mut().unwrap().remove(key);
            } else {
                target[key] = value.clone();
            }
        }
    };
    merge(&mut levy["base"], &base);
    merge(&mut levy, &fields);
    with_more("levies.json", "/levies", levy)
}

/// A due `extra` whose amount is `amount`, with `fields` merged into its base.
fn amount(amount: Value, fields: Value) -> Result<(), String> {
    let mut base = fields;
    base["amount"] = amount;
    due(base, json!({}))
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("levies.json: levies[extra].{field}: {message}"))
}

/// The fixture's files with the levies changed by `change`, and no compulsory purchase commuted,
/// since a commutation names a direct or apportioned levy that `change` may change.
fn levies_changed(change: impl Fn(&mut Value)) -> Result<(), String> {
    let mut files = fixture();
    let levies = files.get_mut("levies.json").unwrap();
    for levy in levies["levies"].as_array_mut().unwrap() {
        change(levy);
    }
    for compulsion in levies["compulsions"].as_array_mut().unwrap() {
        compulsion.as_object_mut().unwrap().remove("commutation");
    }
    load(&files)
}

#[test]
fn a_due_reads_and_writes_every_field() {
    let json = json!({
        "levies": [
            {
                "id": "cens",
                "base": {
                    "kind": "due",
                    "tenure": "censive",
                    "amount": {"kind": "area", "rates": [{"land": "arable", "grade": "good", "amount": 3}]},
                    "advance": true,
                    "entry": 500,
                    "standing_of": "occupier",
                    "new_holdings": 5,
                    "charge": {"years": 10, "redeemable": true, "lapses": 3},
                    "arrears": {"penalty": 100, "remedies": "distraint"},
                    "land_terms": [{"land": "arable", "terms": {"denomination": {"kind": "money"}}}],
                },
                "terms": {"denomination": {"kind": "money"}},
                "dates": [{"kind": "mark", "mark": "michaelmas"}],
            },
            {
                "id": "rent",
                "actor_kind": "crown",
                "base": {"kind": "due", "amount": {"kind": "dwelling", "rates": [
                    {"building_type": "house", "share": "room", "settlement_kinds": ["town"], "amount": 4},
                    {"amount": 5},
                ]}},
                "terms": {"denomination": {"kind": "money"}},
                "dates": [{"kind": "mark", "mark": "michaelmas"}],
            },
        ],
    });
    let section: LeviesSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let cens = section.levies.get("cens").unwrap().due().unwrap();
    assert_eq!(cens.standing_of, Some(StandingOf::Occupier));
    assert!(
        section
            .levies
            .get("rent")
            .unwrap()
            .due()
            .unwrap()
            .tenure
            .is_none()
    );
    for amount in [
        json!({"kind": "frontage", "amount": 2}),
        json!({"kind": "stock", "rates": [{"good": "sheep", "amount": 3}]}),
        json!({"kind": "assessment", "rate": 50}),
        json!({"kind": "harvest", "shares": [{"crop": "wheat", "share": 100}, {"herd": "fold", "share": 100}], "after": ["tithe"]}),
        json!({"kind": "receipts", "share": 100}),
        json!({"kind": "due", "due": "cens", "rate": 500}),
    ] {
        let read: DueAmount = serde_json::from_value(amount.clone()).unwrap();
        assert_eq!(serde_json::to_value(&read).unwrap(), amount);
    }
}

#[test]
fn a_due_on_a_tenure_with_no_kind_of_actor_is_paid_to_the_superior() {
    assert_eq!(due(json!({}), json!({})), Ok(()));
    assert_eq!(due(json!({}), json!({"actor_kind": "lordship"})), Ok(()));
    assert_eq!(
        due(json!({"tenure": null}), json!({})),
        failure(
            "actor_kind",
            "only a due charged on every holding of a tenure has no kind of actor that lays it, \
             being paid to the superior of each holding"
        )
    );
    assert_eq!(
        due(json!({"tenure": null}), json!({"actor_kind": "lordship"})),
        Ok(())
    );
    assert_eq!(
        due(json!({"tenure": "nowhere"}), json!({})),
        failure("base.tenure", "there is no tenure `nowhere`")
    );
    assert_eq!(
        due(json!({"tenure": "freehold"}), json!({})),
        failure(
            "base.tenure",
            "a holding under the tenure is held of no one, so a due paid to its superior is paid \
             to no one"
        )
    );
    assert_eq!(
        due(json!({}), json!({"payee": {"kind": "household"}})),
        failure(
            "payee",
            "the due is paid to the superior of each holding, so it has no other payee"
        )
    );
    assert_eq!(
        due(
            json!({}),
            json!({"surcharges": [{"purpose": {"kind": "fund", "fund": "box"}, "share": 10}]})
        ),
        failure(
            "surcharges[0].purpose.fund",
            "no kind of actor lays the levy, so it has no funds to receive a surcharge"
        )
    );
    assert_eq!(
        due(json!({}), json!({"liable": {"residence": "residents"}})),
        failure(
            "liable.residence",
            "no kind of actor lays the levy, so it has no jurisdiction to reside in"
        )
    );
    assert_eq!(
        due(json!({}), json!({"liable": {"classes": ["great"]}})),
        Ok(())
    );
}

#[test]
fn an_amount_by_area_frontage_or_stock_needs_what_it_is_charged_on() {
    let area = |rates: Value| amount(json!({"kind": "area", "rates": rates}), json!({}));
    assert_eq!(
        amount(json!({"kind": "fixed", "amount": 0}), json!({})),
        failure("base.amount.amount", "an amount is at least 1")
    );
    assert_eq!(
        amount(
            json!({"kind": "area", "rates": [{"land": "arable", "amount": 1}]}),
            json!({"tenure": "prebend"})
        ),
        failure(
            "base.amount",
            "the tenure `prebend` holds no object with an area"
        )
    );
    assert_eq!(
        area(json!([])),
        failure("base.amount.rates", "it gives no rate")
    );
    assert_eq!(
        area(json!([{"land": "nowhere", "amount": 1}])),
        failure(
            "base.amount.rates[0].land",
            "there is no kind of land `nowhere`"
        )
    );
    assert_eq!(
        area(json!([{"land": "arable", "grade": "nowhere", "amount": 1}])),
        failure(
            "base.amount.rates[0].grade",
            "there is no grade of land `nowhere`"
        )
    );
    assert_eq!(
        area(json!([{"land": "arable", "amount": 1}, {"land": "arable", "amount": 2}])),
        failure(
            "base.amount.rates[1]",
            "an earlier rate is for the same kind and grade of land"
        )
    );
    assert_eq!(
        area(json!([{"land": "arable", "amount": 0}])),
        failure("base.amount.rates[0].amount", "an amount is at least 1")
    );
    let frontage = |value: i64, tenure: &str| {
        amount(
            json!({"kind": "frontage", "amount": value}),
            json!({"tenure": tenure}),
        )
    };
    assert_eq!(
        frontage(1, "lodging"),
        failure(
            "base.amount",
            "the tenure `lodging` holds no parcels, which alone have frontage"
        )
    );
    assert_eq!(
        frontage(0, "censive"),
        failure("base.amount.amount", "an amount is at least 1")
    );
    let stock = |rates: Value, tenure: &str| {
        amount(
            json!({"kind": "stock", "rates": rates}),
            json!({"tenure": tenure}),
        )
    };
    assert_eq!(
        stock(json!([{"good": "sheep", "amount": 1}]), "lease-with-stock"),
        Ok(())
    );
    assert_eq!(
        stock(json!([{"good": "sheep", "amount": 1}]), "censive"),
        failure(
            "base.amount",
            "the due is not charged on a tenure whose superior supplies capital"
        )
    );
    assert_eq!(
        amount(
            json!({"kind": "stock", "rates": [{"good": "sheep", "amount": 1}]}),
            json!({"tenure": null})
        ),
        Err(
            "levies.json: levies[extra].actor_kind: only a due charged on every holding of a \
             tenure has no kind of actor that lays it, being paid to the superior of each holding"
                .to_owned()
        )
    );
    assert_eq!(
        stock(json!([]), "lease-with-stock"),
        failure("base.amount.rates", "it gives no rate")
    );
    assert_eq!(
        stock(
            json!([{"good": "sheep", "amount": 1}, {"good": "sheep", "amount": 2}]),
            "lease-with-stock"
        ),
        failure("base.amount.rates[1]", "`sheep` is given twice")
    );
    assert_eq!(
        stock(json!([{"good": "oats", "amount": 1}]), "lease-with-stock"),
        failure(
            "base.amount.rates[0].good",
            "`oats` is not supplied as the tenure's capital"
        )
    );
    assert_eq!(
        stock(json!([{"good": "wheat", "amount": 0}]), "lease-with-stock"),
        failure("base.amount.rates[0].amount", "an amount is at least 1")
    );
}

#[test]
fn a_rent_by_dwelling_tries_its_rates_in_order() {
    let dwelling = |rates: Value| {
        amount(
            json!({"kind": "dwelling", "rates": rates}),
            json!({"tenure": "lodging"}),
        )
    };
    assert_eq!(
        amount(
            json!({"kind": "dwelling", "rates": [{"amount": 1}]}),
            json!({})
        ),
        failure("base.amount", "the tenure `censive` holds no dwellings")
    );
    assert_eq!(
        dwelling(json!([])),
        failure("base.amount.rates", "it gives no rate")
    );
    assert_eq!(
        dwelling(json!([{"share": "nowhere", "amount": 1}, {"amount": 1}])),
        failure(
            "base.amount.rates[0].share",
            "there is no dwelling share `nowhere`"
        )
    );
    assert_eq!(
        dwelling(json!([{"settlement_kinds": ["town", "town"], "amount": 1}, {"amount": 1}])),
        failure(
            "base.amount.rates[0].settlement_kinds[1]",
            "`town` is given twice"
        )
    );
    assert_eq!(
        dwelling(json!([{"amount": 0}])),
        failure("base.amount.rates[0].amount", "an amount is at least 1")
    );
    assert_eq!(
        dwelling(json!([{"building_type": "hall", "amount": 1}])),
        failure(
            "base.amount.rates[0]",
            "the last rate has a condition, so some dwelling may have no rent"
        )
    );
    assert_eq!(
        dwelling(json!([{"amount": 1}, {"amount": 2}])),
        failure(
            "base.amount.rates[0]",
            "only the last rate has no condition, since the rates after it never apply"
        )
    );
    assert_eq!(
        dwelling(json!([
            {"share": "room", "amount": 1},
            {"share": "room", "settlement_kinds": ["town"], "amount": 2},
            {"amount": 3},
        ])),
        failure(
            "base.amount.rates[1]",
            "`rates[0]` applies wherever this rate does, so this one never applies"
        )
    );
}

#[test]
fn a_rate_on_the_assessment_is_in_its_unit() {
    let assessed = |rate: u32, fields: Value| {
        let mut base = fields;
        base["amount"] = json!({"kind": "assessment", "rate": rate});
        base["tenure"] = json!("lease");
        due(base, json!({}))
    };
    assert_eq!(assessed(50, json!({})), Ok(()));
    assert_eq!(
        assessed(
            50,
            json!({"land_terms": [{"land": "meadow", "terms": {"denomination": {"kind": "money"}, "due": {"kind": "from-start", "days": 30}}}]})
        ),
        Ok(())
    );
    assert_eq!(
        assessed(0, json!({})),
        failure("base.amount.rate", "a rate is at least 1")
    );
    let unit = failure(
        "base.amount",
        "a rate on the assessment is in the assessment's unit, and the terms are not",
    );
    assert_eq!(
        due(
            json!({"tenure": "lease", "amount": {"kind": "assessment", "rate": 50}}),
            json!({"terms": {"denomination": {"kind": "good", "good": "wheat"}}})
        ),
        unit
    );
    assert_eq!(
        assessed(
            50,
            json!({"land_terms": [{"land": "arable", "terms": {"denomination": {"kind": "good", "good": "wheat"}}}]})
        ),
        unit
    );
    let mut files = fixture();
    files.get_mut("holdings.json").unwrap()["assessment"]["denomination"] =
        json!({"kind": "good", "good": "wheat"});
    let mut cens = json!({
        "id": "extra",
        "base": {"kind": "due", "tenure": "lease", "amount": {"kind": "assessment", "rate": 50}},
        "terms": {"denomination": {"kind": "good", "good": "wheat"}},
        "dates": [{"kind": "mark", "mark": "michaelmas"}],
    });
    let push = |files: &mut std::collections::BTreeMap<String, Value>, levy: &Value| {
        files.get_mut("levies.json").unwrap()["levies"]
            .as_array_mut()
            .unwrap()
            .push(levy.clone());
    };
    let mut good = files.clone();
    push(&mut good, &cens);
    assert_eq!(load(&good), Ok(()));
    cens["terms"]["denomination"]["good"] = json!("oats");
    push(&mut files, &cens);
    assert_eq!(load(&files), unit);
}

#[test]
fn a_share_of_the_harvest_is_of_a_crop_or_a_herd_in_the_good_it_yields() {
    let wheat = json!({"denomination": {"kind": "good", "good": "wheat"}});
    let harvest = |shares: Value, after: Value| {
        due(
            json!({"tenure": "villeinage", "amount": {"kind": "harvest", "shares": shares, "after": after}}),
            json!({"terms": wheat}),
        )
    };
    let share = |crop: &str| json!([{"crop": crop, "share": 100}]);
    assert_eq!(harvest(share("wheat"), json!(["tithe"])), Ok(()));
    assert_eq!(
        due(
            json!({"tenure": "villeinage", "amount": {"kind": "harvest", "shares": share("wheat")}}),
            json!({})
        ),
        failure(
            "base.amount.shares[0]",
            "a share of the harvest is taken in the good harvested, and the terms for its land \
             are not in a good"
        )
    );
    assert_eq!(
        harvest(json!([]), json!([])),
        failure("base.amount.shares", "it gives no share")
    );
    assert_eq!(
        harvest(share("nowhere"), json!([])),
        failure("base.amount.shares[0].crop", "there is no crop `nowhere`")
    );
    assert_eq!(
        harvest(json!([{"herd": "nowhere", "share": 100}]), json!([])),
        failure("base.amount.shares[0].herd", "there is no herd `nowhere`")
    );
    let one = failure(
        "base.amount.shares[0]",
        "a share is of a crop or of a herd, exactly one",
    );
    assert_eq!(harvest(json!([{"share": 100}]), json!([])), one);
    assert_eq!(
        harvest(
            json!([{"crop": "wheat", "herd": "sheepfold", "share": 100}]),
            json!([])
        ),
        one
    );
    assert_eq!(
        harvest(
            json!([{"crop": "wheat", "share": 100}, {"crop": "wheat", "share": 50}]),
            json!([])
        ),
        failure(
            "base.amount.shares[1]",
            "an earlier share is of the same harvest"
        )
    );
    assert_eq!(
        harvest(share("oats"), json!([])),
        failure(
            "base.amount.shares[0]",
            "the harvest does not yield `wheat`, the good the terms for its land are in"
        )
    );
    assert_eq!(
        harvest(json!([{"crop": "wheat", "share": 1001}]), json!([])),
        failure(
            "base.amount.shares[0].share",
            "1001 is too large for a share, which is at most 1000"
        )
    );
    assert_eq!(
        due(
            json!({"tenure": "villeinage", "amount": {"kind": "harvest", "shares": [{"herd": "sheepfold", "share": 100}]}}),
            json!({"terms": {"denomination": {"kind": "good", "good": "wool"}}})
        ),
        Ok(())
    );
    assert_eq!(
        harvest(share("wheat"), json!(["tithe", "tithe"])),
        failure("base.amount.after[1]", "`tithe` is given twice")
    );
    assert_eq!(
        harvest(share("wheat"), json!(["nowhere"])),
        failure("base.amount.after[0]", "there is no levy `nowhere`")
    );
    let not_harvest = failure(
        "base.amount.after[0]",
        "`cens` is not a due that takes a share of the harvest",
    );
    assert_eq!(harvest(share("wheat"), json!(["cens"])), not_harvest);
    assert_eq!(
        harvest(share("wheat"), json!(["tallage"])),
        failure(
            "base.amount.after[0]",
            "`tallage` is not a due that takes a share of the harvest"
        )
    );
}

#[test]
fn a_share_of_receipts_or_a_rate_on_another_due_is_checked() {
    let receipts = |share: u32, terms: Value| {
        due(
            json!({"amount": {"kind": "receipts", "share": share}}),
            json!({"terms": terms}),
        )
    };
    let money = json!({"denomination": {"kind": "money"}});
    assert_eq!(receipts(100, money.clone()), Ok(()));
    assert_eq!(
        receipts(0, money.clone()),
        failure("base.amount.share", "a share is at least 1")
    );
    assert_eq!(
        receipts(
            100,
            json!({"denomination": {"kind": "good", "good": "wheat"}})
        ),
        failure(
            "base.amount",
            "net receipts are money, and the terms are not in money"
        )
    );
    let on = |other: &str, rate: u32, tenure: Value| {
        due(
            json!({"tenure": tenure, "amount": {"kind": "due", "due": other, "rate": rate}}),
            json!({"actor_kind": "lordship"}),
        )
    };
    assert_eq!(on("cens", 500, json!("censive")), Ok(()));
    assert_eq!(on("rent-charge", 500, json!("censive")), Ok(()));
    assert_eq!(on("cens", 500, Value::Null), Ok(()));
    assert_eq!(
        on("extra", 500, json!("censive")),
        failure("base.amount.due", "a due is not a rate on itself")
    );
    assert_eq!(
        on("nowhere", 500, json!("censive")),
        failure("base.amount.due", "there is no levy `nowhere`")
    );
    assert_eq!(
        on("tallage", 500, json!("censive")),
        failure(
            "base.amount.due",
            "`tallage` is not a due, a levy on a holding"
        )
    );
    assert_eq!(
        on("champart", 500, json!("censive")),
        failure(
            "base.amount.due",
            "`champart` is charged on holdings of another tenure"
        )
    );
    assert_eq!(
        on("cens", 0, json!("censive")),
        failure("base.amount.rate", "a rate is at least 1")
    );
    assert_eq!(
        due(
            json!({"amount": {"kind": "due", "due": "cens", "rate": 500}}),
            json!({"terms": {"denomination": {"kind": "good", "good": "wheat"}}})
        ),
        failure(
            "base.amount",
            "a rate on another due is in that due's unit, and `cens` is not owed in the terms' \
             denomination"
        )
    );
    assert_eq!(
        due(
            json!({"tenure": "villeinage", "amount": {"kind": "due", "due": "champart", "rate": 500}}),
            json!({"actor_kind": "lordship", "terms": {"denomination": {"kind": "good", "good": "wheat"}}})
        ),
        failure(
            "base.amount",
            "a rate on another due is in that due's unit, and `champart` is not owed in the \
             terms' denomination"
        )
    );
}

#[test]
fn the_fields_of_a_due_after_its_amount_are_checked() {
    let base = |fields: Value| due(fields, json!({}));
    assert_eq!(
        base(json!({"entry": 0})),
        failure("base.entry", "a share paid on entry is at least 1")
    );
    assert_eq!(
        base(json!({"entry": 1001})),
        failure(
            "base.entry",
            "1001 is too large for a share paid on entry, which is at most 1000"
        )
    );
    assert_eq!(
        base(json!({"standing_of": "occupier"})),
        failure(
            "base.standing_of",
            "the levy gives neither liability nor exemptions, so whose standing they read does \
             not matter"
        )
    );
    assert_eq!(
        due(
            json!({"standing_of": "occupier"}),
            json!({"exemptions": [{"by": {"kind": "status", "status": "cleric"}}]})
        ),
        Ok(())
    );
    assert_eq!(
        base(json!({"new_holdings": 0})),
        failure("base.new_holdings", "a number of years is at least 1")
    );
    assert_eq!(
        base(json!({"charge": {"years": 0}})),
        failure("base.charge.years", "a years' purchase is at least 1")
    );
    assert_eq!(
        base(json!({"charge": {"years": 10, "lapses": 0}})),
        failure("base.charge.lapses", "a number of years is at least 1")
    );
    assert_eq!(
        base(json!({"arrears": {}})),
        failure("base.arrears", "it gives neither a penalty nor remedies")
    );
    assert_eq!(
        base(json!({"arrears": {"penalty": 0}})),
        failure("base.arrears.penalty", "a penalty is at least 1")
    );
    assert_eq!(
        base(json!({"arrears": {"remedies": "nowhere"}})),
        failure(
            "base.arrears.remedies",
            "there is no rule of default `nowhere`"
        )
    );
}

#[test]
fn terms_by_kind_of_land_are_for_land_the_amount_charges() {
    let area = json!({"kind": "area", "rates": [{"land": "arable", "amount": 1}]});
    let money = json!({"denomination": {"kind": "money"}});
    let land_terms = |amount: Value, land_terms: Value| {
        due(
            json!({"amount": amount, "land_terms": land_terms}),
            json!({}),
        )
    };
    assert_eq!(
        land_terms(area.clone(), json!([{"land": "arable", "terms": money}])),
        Ok(())
    );
    assert_eq!(
        land_terms(
            json!({"kind": "fixed", "amount": 1}),
            json!([{"land": "arable", "terms": money}])
        ),
        failure(
            "base.land_terms",
            "the amount is not by land, its assessment or its harvest, so it does not differ by \
             kind of land"
        )
    );
    assert_eq!(
        land_terms(area.clone(), json!([{"land": "nowhere", "terms": money}])),
        failure(
            "base.land_terms[0].land",
            "there is no kind of land `nowhere`"
        )
    );
    assert_eq!(
        land_terms(
            area.clone(),
            json!([{"land": "arable", "terms": money}, {"land": "arable", "terms": money}])
        ),
        failure("base.land_terms[1].land", "`arable` already has terms")
    );
    assert_eq!(
        land_terms(area.clone(), json!([{"land": "pasture", "terms": money}])),
        failure(
            "base.land_terms[0].land",
            "the amount charges nothing on land of the kind `pasture`"
        )
    );
    assert_eq!(
        due(
            json!({
                "tenure": "villeinage",
                "amount": {"kind": "harvest", "shares": [{"herd": "sheepfold", "share": 100}]},
                "land_terms": [{"land": "arable", "terms": {"denomination": {"kind": "good", "good": "wheat"}}}],
            }),
            json!({"terms": {"denomination": {"kind": "good", "good": "wool"}}})
        ),
        failure(
            "base.land_terms[0].land",
            "the amount charges nothing on land of the kind `arable`"
        )
    );
    assert_eq!(
        land_terms(
            area.clone(),
            json!([{"land": "arable", "terms": {"denomination": {"kind": "good", "good": "nowhere"}}}])
        ),
        failure(
            "base.land_terms[0].terms.denomination.good",
            "there is no good `nowhere`"
        )
    );
    assert_eq!(
        land_terms(
            area,
            json!([{"land": "arable", "terms": {"denomination": {"kind": "labour", "group": "man"}}}])
        ),
        failure(
            "base.land_terms[0].terms.denomination.group",
            "days of labour owed by rule are a labour obligation, not a levy"
        )
    );
}

#[test]
fn no_due_leads_back_to_itself() {
    let mut files = fixture();
    let levies = files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap();
    let cens = levies.iter_mut().find(|levy| levy["id"] == "cens").unwrap();
    cens["base"]["amount"] = json!({"kind": "due", "due": "lods", "rate": 500});
    assert_eq!(
        load(&files),
        Err(
            "levies.json: levies[cens].base.amount: the due leads back to itself through the dues \
             it reads or is taken after"
                .to_owned()
        )
    );
    assert_eq!(
        levies_changed(|levy| {
            if levy["id"] == "tithe" {
                levy["base"]["amount"]["after"] = json!(["champart"]);
            }
        }),
        Err(
            "levies.json: levies[champart].base.amount: the due leads back to itself through the \
             dues it reads or is taken after"
                .to_owned()
        )
    );
}

#[test]
fn of_several_loops_of_dues_the_first_due_that_waits_leads_to_the_one_named() {
    let due = |(id, after): (&str, &str)| {
        json!({
            "id": id,
            "base": {"kind": "due", "amount": {"kind": "harvest", "shares": [], "after": [after]}},
            "terms": {"denomination": {"kind": "money"}},
        })
    };
    // The loops are of b and c and of d and e, and a leads to the second.
    let dues = [("a", "d"), ("b", "c"), ("c", "b"), ("d", "e"), ("e", "d")].map(due);
    let error = check_loops(&serde_json::from_value(json!(dues)).unwrap()).unwrap_err();
    assert_eq!(error.field, "levies[d].base.amount");
}

#[test]
fn a_chain_of_dues_may_be_as_long_as_a_ruleset() {
    let count = 35_000;
    // Each due reads the next, and the last reads `last`.
    let check = |last: usize| {
        let due = |at: usize| {
            let read = if at == count { last } else { at + 1 };
            format!(
                r#"{{"id":"d{at}","base":{{"kind":"due","amount":{{"kind":"due","due":"d{read}","rate":500}}}},"terms":{{"denomination":{{"kind":"money"}}}}}}"#
            )
        };
        let dues: Vec<String> = (1..=count).map(due).collect();
        let dues = format!("[{}]", dues.join(","));
        // More than the 4 MB that a ruleset has at most in a snapshot.
        assert!(dues.len() > 4 << 20);
        check_loops(&serde_json::from_str(&dues).unwrap())
    };
    assert_eq!(check(count + 1), Ok(()));
    assert_eq!(
        check(30_000).unwrap_err().field,
        "levies[d30000].base.amount"
    );
}

#[test]
fn a_tenure_that_needs_levies_has_them() {
    let no_dues_on_censive = |levy: &mut Value| {
        let id = levy["id"].as_str().unwrap().to_owned();
        if ["cens", "lods"].contains(&id.as_str()) {
            levy["base"]["tenure"] = json!("burgage");
        }
        if id == "entry-fine" {
            levy["base"]["event"]["tenures"] = json!(["burgage"]);
        }
        if ["tithe", "rent-charge", "water-grant"].contains(&id.as_str()) {
            levy["base"]["tenure"] = json!("villeinage");
        }
    };
    let mut files = fixture();
    for levy in files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap()
    {
        no_dues_on_censive(levy);
    }
    // A charge sold falls on the one holding it is sold on, so the rent charge on every holding
    // of a tenure is sold under no kind of loan.
    remove_loans(&mut files, |loan| loan["id"] == "house-rent");
    // A grant of water's fee falls on the holdings the city document names, so a fee on every
    // holding of a tenure is no grant's.
    files.get_mut("settlements.json").unwrap()["water"]["grants"]
        .as_object_mut()
        .unwrap()
        .remove("fee");
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: tenures[censive].forfeiture.arrears: no due is charged on every \
             holding of the tenure or on single holdings, so a holding under it has no dues to \
             fall into arrears"
                .to_owned()
        )
    );
    let holdings = files.get_mut("holdings.json").unwrap();
    let censive = holdings["tenures"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|tenure| tenure["id"] == "censive")
        .unwrap();
    censive["forfeiture"]
        .as_object_mut()
        .unwrap()
        .remove("arrears");
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: tenures[censive].regrant.default.kind: no due is charged on every \
             holding of the tenure or on single holdings, so there are no dues for a taker to pay"
                .to_owned()
        )
    );
    assert_eq!(
        levies_changed(|levy| {
            // The subsidy, laid at a deficit, and the aid, remitted by an act, are laid on
            // households, and the water rate, a fee for drawing heavily, on establishments, not
            // holdings.
            if ["direct", "apportioned"].contains(&levy["base"]["kind"].as_str().unwrap())
                && !["subsidy", "aid", "water-rate"].contains(&levy["id"].as_str().unwrap())
            {
                levy["base"] = json!({"kind": "event", "event": {"kind": "default"}, "rate": {"kind": "sum", "amount": 1}});
                let levy = levy.as_object_mut().unwrap();
                for field in ["dates", "occasion", "remission", "collection", "answers"] {
                    levy.remove(field);
                }
            }
        }),
        Err(
            "holdings.json: tenures[censive].levies: no direct or apportioned levy is charged on \
             holdings, by their assessment or frontage, so no levy other than a due is charged on \
             the object for another than the holder to bear"
                .to_owned()
        )
    );
}
