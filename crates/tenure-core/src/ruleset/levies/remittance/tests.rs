use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with, with_more};
use crate::ruleset::levies::LeviesSection;

/// The fixture's files with `fields` merged into its remittance `id`, a field whose value is
/// null removed.
fn merged(id: &str, fields: &Value) -> BTreeMap<String, Value> {
    let mut files = fixture();
    let remittance = files.get_mut("levies.json").unwrap()["remittances"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|remittance| remittance["id"] == id)
        .unwrap();
    for (key, value) in fields.as_object().unwrap() {
        if value.is_null() {
            remittance.as_object_mut().unwrap().remove(key);
        } else {
            remittance[key] = value.clone();
        }
    }
    files
}

/// Loads the fixture with `fields` merged into the commune's fee farm, paid to the crown.
fn farm(fields: Value) -> Result<(), String> {
    load(&merged("fee-farm", &fields))
}

/// Loads the fixture with `fields` merged into the exchequer's transfer to the crown from the
/// outside world.
fn transfer(fields: Value) -> Result<(), String> {
    load(&merged("exchequer-transfer", &fields))
}

/// Loads the fixture with `fields` merged into the lordship's call for labour by the outside
/// world.
fn host(fields: Value) -> Result<(), String> {
    load(&merged("host-service", &fields))
}

fn failure(id: &str, field: &str, message: &str) -> Result<(), String> {
    Err(format!("levies.json: remittances[{id}].{field}: {message}"))
}

#[test]
fn a_remittance_reads_and_writes_every_field() {
    let json = json!({"remittances": [
        {
            "id": "farm",
            "when": {"switch": "war", "values": ["peace"]},
            "payer": {"kind": "actor", "actor_kind": "commune"},
            "payee": {"kind": "outside"},
            "amount": {"kind": "quota", "quotas": [{"levy": "tallage", "amount": 10}]},
            "stands_for": {"kind": "levies", "levies": ["tallage"]},
            "terms": {"denomination": {"kind": "money"}},
            "dates": [{"kind": "mark", "mark": "michaelmas"}],
            "arrears": {"office": "mayor", "remedy": {"kind": "reduce", "share": 100}},
        },
        {
            "id": "grain",
            "payer": {"kind": "outside"},
            "payee": {"kind": "actor", "actor_kind": "crown"},
            "amount": {"kind": "scenario", "harvest": true},
            "stands_for": {"kind": "tribute"},
            "terms": {"denomination": {"kind": "good", "good": "wheat"}},
        },
        {
            "id": "gang",
            "payer": {"kind": "outside"},
            "payee": {"kind": "actor", "actor_kind": "crown"},
            "amount": {"kind": "call", "chance": 10, "amount": 1000, "institution": "garrison"},
            "terms": {"denomination": {"kind": "labour", "group": "man"}},
        },
    ]});
    let section: LeviesSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let gang = section.remittances.get("gang").unwrap();
    assert!(gang.in_labour());
    assert_eq!(gang.payer.actor_kind(), None);
    assert!(!section.remittances.get("farm").unwrap().in_labour());
    for amount in [
        json!({"kind": "fixed", "amount": 1}),
        json!({"kind": "assessed", "levies": ["tallage"]}),
        json!({"kind": "collected", "levies": ["tallage"], "kept": 1}),
        json!({"kind": "receipts", "levies": ["tallage"], "share": 1}),
        json!({"kind": "official", "amount": 1}),
        json!({"kind": "scenario"}),
    ] {
        let read: RemittanceAmount = serde_json::from_value(amount.clone()).unwrap();
        assert_eq!(serde_json::to_value(&read).unwrap(), amount);
    }
    for stands_for in [
        json!({"kind": "service"}),
        json!({"kind": "standing", "standing": "charter"}),
    ] {
        let read: StandsFor = serde_json::from_value(stands_for.clone()).unwrap();
        assert_eq!(serde_json::to_value(&read).unwrap(), stands_for);
    }
    let replace: RemittanceRemedy = serde_json::from_value(json!({"kind": "replace"})).unwrap();
    assert_eq!(replace, RemittanceRemedy::Replace {});
}

#[test]
fn the_parties_are_checked() {
    assert_eq!(
        farm(json!({"when": {"switch": "nowhere", "values": ["on"]}})),
        failure("fee-farm", "when.switch", "there is no switch `nowhere`")
    );
    assert_eq!(
        farm(json!({"payer": {"kind": "actor", "actor_kind": "nowhere"}})),
        failure(
            "fee-farm",
            "payer.actor_kind",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        farm(json!({"payee": {"kind": "actor", "actor_kind": "nowhere"}})),
        failure(
            "fee-farm",
            "payee.actor_kind",
            "there is no kind of actor `nowhere`"
        )
    );
    assert_eq!(
        transfer(json!({"payee": {"kind": "outside"}})),
        failure(
            "exchequer-transfer",
            "payee",
            "the payer is the outside world, so the payee is not"
        )
    );
}

#[test]
fn the_amount_is_checked() {
    let amount = |amount: Value| farm(json!({"amount": amount}));
    let refused = |field: &str, message: &str| failure("fee-farm", field, message);
    let no_levy = refused("amount.levies", "it gives no levy");
    assert_eq!(
        amount(json!({"kind": "fixed", "amount": 0})),
        refused("amount.amount", "an amount is at least 1")
    );
    assert_eq!(
        amount(json!({"kind": "quota", "quotas": []})),
        refused("amount.quotas", "it gives no quota")
    );
    assert_eq!(
        amount(json!({"kind": "quota", "quotas": [{"levy": "tallage", "amount": 0}]})),
        refused("amount.quotas[0].amount", "an amount is at least 1")
    );
    assert_eq!(
        amount(json!({"kind": "quota", "quotas": [
            {"levy": "tallage", "amount": 1}, {"levy": "tallage", "amount": 1},
        ]})),
        refused("amount.quotas[1].levy", "`tallage` is given twice")
    );
    assert_eq!(amount(json!({"kind": "assessed", "levies": []})), no_levy);
    assert_eq!(
        amount(json!({"kind": "assessed", "levies": ["nowhere"]})),
        refused("amount.levies[0]", "there is no levy `nowhere`")
    );
    assert_eq!(
        amount(json!({"kind": "assessed", "levies": ["champart"]})),
        refused(
            "amount.levies[0]",
            "`champart` is not paid to actors of the kind `commune`, which pay this"
        )
    );
    assert_eq!(
        amount(json!({"kind": "assessed", "levies": ["tallage"]})),
        Ok(())
    );
    assert_eq!(
        amount(json!({"kind": "collected", "levies": [], "kept": 1})),
        no_levy
    );
    assert_eq!(
        amount(json!({"kind": "collected", "levies": ["tallage"], "kept": 1000})),
        refused(
            "amount.kept",
            "1000 is too large for a share kept, which is at most 999"
        )
    );
    assert_eq!(
        amount(json!({"kind": "collected", "levies": ["tallage"], "kept": 100})),
        Ok(())
    );
    assert_eq!(
        amount(json!({"kind": "receipts", "levies": [], "share": 1})),
        no_levy
    );
    assert_eq!(
        amount(json!({"kind": "receipts", "levies": ["tallage"], "share": 0})),
        refused("amount.share", "a share is at least 1")
    );
    assert_eq!(
        amount(json!({"kind": "receipts", "levies": ["tallage"], "share": 500})),
        Ok(())
    );
    assert_eq!(
        amount(json!({"kind": "official", "amount": 1})),
        refused(
            "amount.kind",
            "the assessment gives `commune` no official figure"
        )
    );
    let outside = |field: &str, message: &str| failure("exchequer-transfer", field, message);
    assert_eq!(
        transfer(
            json!({"amount": {"kind": "official", "amount": 1}, "dates": [{"kind": "mark", "mark": "michaelmas"}]})
        ),
        outside(
            "amount.kind",
            "the payer is the outside world, which has no official assessment"
        )
    );
    assert_eq!(
        transfer(json!({"amount": {"kind": "assessed", "levies": ["tallage"]}})),
        outside(
            "amount.kind",
            "the payer is the outside world, which receives no levy"
        )
    );
    assert_eq!(
        transfer(json!({"amount": {"kind": "scenario", "harvest": true}})),
        outside(
            "amount.harvest",
            "the quantities are not of a good, so no harvest scales them"
        )
    );
    assert_eq!(
        transfer(json!({
            "amount": {"kind": "scenario", "harvest": true},
            "terms": {"denomination": {"kind": "good", "good": "wheat"}},
        })),
        Ok(())
    );
}

#[test]
fn a_call_is_checked() {
    let call = |fields: Value| {
        let mut amount = json!({"kind": "call", "chance": 100, "amount": 40000});
        for (key, value) in fields.as_object().unwrap() {
            amount[key] = value.clone();
        }
        host(json!({"amount": amount}))
    };
    let refused = |field: &str, message: &str| failure("host-service", field, message);
    assert_eq!(
        call(json!({"chance": 1000})),
        refused(
            "amount.chance",
            "1000 is too large for a chance, which is at most 999"
        )
    );
    assert_eq!(
        call(json!({"amount": 0})),
        refused("amount.amount", "an amount is at least 1")
    );
    assert_eq!(
        call(json!({"institution": "garrison"})),
        refused(
            "amount.institution",
            "only a gang called for labour from the outside world arrives as an institutional \
             household"
        )
    );
    let from_outside = |institution: Option<&str>| {
        let mut amount = json!({"kind": "call", "chance": 100, "amount": 40000});
        if let Some(institution) = institution {
            amount["institution"] = json!(institution);
        }
        host(json!({
            "payer": {"kind": "outside"},
            "payee": {"kind": "actor", "actor_kind": "crown"},
            "amount": amount,
        }))
    };
    assert_eq!(
        from_outside(None),
        refused(
            "amount.institution",
            "a gang called for labour from the outside world arrives as an institutional \
             household, and none is given"
        )
    );
    assert_eq!(
        from_outside(Some("nowhere")),
        refused(
            "amount.institution",
            "there is no kind of institutional household `nowhere`"
        )
    );
    assert_eq!(from_outside(Some("garrison")), Ok(()));
    assert_eq!(
        host(json!({"terms": {"denomination": {"kind": "labour", "group": "nowhere"}}})),
        refused(
            "terms.denomination.group",
            "there is no labour group `nowhere`"
        )
    );
    assert_eq!(
        host(json!({"dates": [{"kind": "mark", "mark": "michaelmas"}]})),
        refused("dates", "a call is drawn by its chance, so it has no dates")
    );
}

#[test]
fn the_terms_and_dates_are_checked() {
    let refused = |field: &str, message: &str| failure("fee-farm", field, message);
    assert_eq!(
        farm(json!({"terms": {"denomination": {"kind": "labour", "group": "man"}}})),
        refused(
            "terms.denomination.group",
            "days of labour are owed by a remittance only on a call"
        )
    );
    assert_eq!(
        farm(json!({"terms": {"denomination": {"kind": "good", "good": "nowhere"}}})),
        refused("terms.denomination.good", "there is no good `nowhere`")
    );
    assert_eq!(
        farm(json!({"terms": {
            "denomination": {"kind": "good", "good": "wheat"},
            "delivery": {"place": {"kind": "store", "store_kind": "nowhere"}},
        }})),
        refused(
            "terms.delivery.place.store_kind",
            "there is no kind of store `nowhere`"
        )
    );
    assert_eq!(
        farm(json!({"dates": null})),
        refused("dates", "the remittance has no dates, so it is never owed")
    );
    assert_eq!(
        farm(json!({"dates": [{"kind": "mark", "mark": "nowhere"}]})),
        refused("dates[0].mark", "there is no mark `nowhere`")
    );
    assert_eq!(
        farm(json!({"dates": [
            {"kind": "mark", "mark": "michaelmas"}, {"kind": "mark", "mark": "michaelmas"},
        ]})),
        refused("dates[1]", "the date is already given")
    );
    assert_eq!(
        transfer(json!({"dates": [{"kind": "mark", "mark": "michaelmas"}]})),
        failure(
            "exchequer-transfer",
            "dates",
            "the scenario's table dates it, so it has no dates"
        )
    );
}

#[test]
fn what_it_stands_for_and_its_arrears_are_checked() {
    let refused = |field: &str, message: &str| failure("fee-farm", field, message);
    let stands_for =
        |levies: Value| farm(json!({"stands_for": {"kind": "levies", "levies": levies}}));
    assert_eq!(
        stands_for(json!([])),
        refused("stands_for.levies", "it gives no levy")
    );
    assert_eq!(
        stands_for(json!(["tallage", "tallage"])),
        refused("stands_for.levies[1]", "`tallage` is given twice")
    );
    assert_eq!(
        stands_for(json!(["champart"])),
        refused(
            "stands_for.levies[0]",
            "`champart` is not paid to actors of the kind `commune`, which pay this"
        )
    );
    assert_eq!(
        transfer(json!({"stands_for": {"kind": "levies", "levies": ["tallage"]}})),
        failure(
            "exchequer-transfer",
            "stands_for.kind",
            "the payer is the outside world, which receives no levy"
        )
    );
    let arrears = |arrears: Value| farm(json!({"arrears": arrears}));
    assert_eq!(
        arrears(json!({"office": "nowhere"})),
        refused("arrears.office", "there is no office `nowhere`")
    );
    assert_eq!(
        arrears(json!({"office": "bishop"})),
        refused(
            "arrears.office",
            "`bishop` is not an office of the payer, `commune`"
        )
    );
    assert_eq!(
        arrears(json!({"remedy": {"kind": "reduce", "share": 1000}})),
        refused(
            "arrears.remedy.share",
            "1000 is too large for a share, which is at most 999"
        )
    );
    assert_eq!(arrears(json!({"remedy": {"kind": "replace"}})), Ok(()));
    assert_eq!(
        load(&merged(
            "lordship-aid",
            &json!({"arrears": {"remedy": {"kind": "withdraw"}}})
        )),
        failure(
            "lordship-aid",
            "arrears.remedy",
            "the remittance stands for no levies or standing, so nothing is withdrawn"
        )
    );
    assert_eq!(
        farm(json!({"stands_for": {"kind": "standing", "standing": "charter"}})),
        Ok(())
    );
    assert_eq!(
        transfer(json!({"arrears": {}})),
        failure(
            "exchequer-transfer",
            "arrears",
            "the payer is the outside world, which falls into no arrears"
        )
    );
}

#[test]
fn the_funds_that_pay_and_receive_it_are_checked() {
    assert_eq!(
        with(
            "actors.json",
            "/actors/2/funds/0/charges",
            json!([{"id": "household", "amount": {"kind": "remainder"}, "purpose": {"kind": "allowance"}}])
        ),
        failure(
            "lordship-aid",
            "payer",
            "no charge of a fund of `lordship` pays the remittance, so it has no place among the \
             fund's charges"
        )
    );
    assert_eq!(
        with(
            "actors.json",
            "/actors/0/funds/0/revenues",
            json!([{"kind": "remittance", "remittance": "lordship-aid"}, {"kind": "remittance", "remittance": "exchequer-transfer"}])
        ),
        failure(
            "fee-farm",
            "payee",
            "no fund of `crown` is assigned the remittance, so none receives it"
        )
    );
}

#[test]
fn the_remittances_of_funds_are_resolved() {
    let revenue = |remittance: &str| {
        with_more(
            "actors.json",
            "/actors/0/funds/0/revenues",
            json!({"kind": "remittance", "remittance": remittance}),
        )
    };
    let in_treasury = |field: &str, message: &str| {
        Err(format!(
            "actors.json: actors[crown].funds[treasury].{field}: {message}"
        ))
    };
    assert_eq!(
        revenue("nowhere"),
        in_treasury("revenues[3].remittance", "there is no remittance `nowhere`")
    );
    assert_eq!(
        revenue("host-service"),
        in_treasury(
            "revenues[3].remittance",
            "`host-service` is not paid to actors of the kind `crown`, so none of their funds \
             receives it"
        )
    );
    let mut files = merged(
        "host-service",
        &json!({"payee": {"kind": "actor", "actor_kind": "crown"}}),
    );
    files.get_mut("actors.json").unwrap()["actors"][0]["funds"][0]["revenues"]
        .as_array_mut()
        .unwrap()
        .push(json!({"kind": "remittance", "remittance": "host-service"}));
    assert_eq!(
        load(&files),
        in_treasury(
            "revenues[3].remittance",
            "`host-service` is owed in days of labour, which no fund holds"
        )
    );
    let charges = |charges: Value| with("actors.json", "/actors/2/funds/0/charges", charges);
    let in_chamber = |field: &str, message: &str| {
        Err(format!(
            "actors.json: actors[lordship].funds[chamber].{field}: {message}"
        ))
    };
    let pays = |id: &str, remittance: &str| json!({"id": id, "amount": {"kind": "fixed", "money": 1}, "purpose": {"kind": "remittance", "remittance": remittance}});
    assert_eq!(
        charges(json!([
            pays("aid", "lordship-aid"),
            pays("farm", "nowhere")
        ])),
        in_chamber(
            "charges[farm].purpose.remittance",
            "there is no remittance `nowhere`"
        )
    );
    assert_eq!(
        charges(json!([
            pays("aid", "lordship-aid"),
            pays("farm", "fee-farm")
        ])),
        in_chamber(
            "charges[farm].purpose.remittance",
            "`fee-farm` is not paid by actors of the kind `lordship`, so none of their funds pays \
             it"
        )
    );
    assert_eq!(
        charges(json!([
            pays("aid", "lordship-aid"),
            pays("host", "host-service")
        ])),
        in_chamber(
            "charges[host].purpose.remittance",
            "`host-service` is owed in days of labour, which no fund holds"
        )
    );
    assert_eq!(
        charges(json!([
            pays("aid", "lordship-aid"),
            pays("again", "lordship-aid")
        ])),
        in_chamber(
            "charges[again].purpose.remittance",
            "`lordship-aid` is already paid by the charge `aid` of `chamber`"
        )
    );
}

#[test]
fn the_remittance_that_funds_an_institutional_household_is_resolved() {
    let funding = |remittance: &str| {
        let mut files = fixture();
        let garrison = files.get_mut("work.json").unwrap()["institutional_households"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|kind| kind["id"] == "garrison")
            .unwrap();
        garrison["presence"]["funding"]["remittance"] = json!(remittance);
        load(&files)
    };
    let refused = |message: &str| {
        Err(format!(
            "work.json: institutional_households[garrison].presence.funding.remittance: {message}"
        ))
    };
    assert_eq!(
        funding("nowhere"),
        refused("there is no remittance `nowhere`")
    );
    assert_eq!(
        funding("host-service"),
        refused("`host-service` is not paid to the keeper, `crown`")
    );
    assert_eq!(
        funding("fee-farm"),
        refused(
            "`fee-farm` is not paid from the outside world, where the keeper's fund elsewhere is"
        )
    );
}

#[test]
fn a_call_for_labour_owes_nothing_besides() {
    let mixed = json!({
        "denomination": {"kind": "labour", "group": "man"},
        "components": [
            {"share": 500, "denomination": {"kind": "labour", "group": "man"}},
            {"share": 500, "denomination": {"kind": "money"}, "rate": {"kind": "day-rate", "wage_factor": 1000}},
        ],
    });
    // Terms that owe days of labour and something besides are not wholly in labour.
    let remittance: Remittance = serde_json::from_value(json!({
        "id": "mixed",
        "payer": {"kind": "outside"},
        "payee": {"kind": "outside"},
        "amount": {"kind": "call", "chance": 1, "amount": 1},
        "terms": mixed,
    }))
    .unwrap();
    assert!(!remittance.in_labour());
    assert_eq!(
        host(json!({"terms": mixed})),
        failure(
            "host-service",
            "terms.denomination.group",
            "a call for labour is owed wholly in days of labour, and the terms pay something \
             besides"
        )
    );
}

#[test]
fn levies_reckoned_on_are_owed_in_the_remittance_denomination() {
    let wheat = json!({"denomination": {"kind": "good", "good": "wheat"}});
    let refused = |id: &str, levy: &str| {
        failure(
            id,
            "amount.levies[0]",
            &format!(
                "`{levy}` is not owed in the remittance's denomination, so the amount is not \
                 reckoned in its unit"
            ),
        )
    };
    for amount in [
        json!({"kind": "assessed", "levies": ["tallage"]}),
        json!({"kind": "collected", "levies": ["tallage"], "kept": 100}),
        json!({"kind": "receipts", "levies": ["tallage"], "share": 500}),
    ] {
        assert_eq!(
            farm(json!({"amount": amount, "terms": wheat})),
            refused("fee-farm", "tallage")
        );
    }
    let aid = |files: &mut BTreeMap<String, Value>| {
        let remittance = files.get_mut("levies.json").unwrap()["remittances"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|remittance| remittance["id"] == "lordship-aid")
            .unwrap();
        remittance["amount"] = json!({"kind": "assessed", "levies": ["champart"]});
        remittance["terms"] = json!({"denomination": {"kind": "good", "good": "wheat"}});
    };
    // The due is owed in wheat, but in wine on vineyards.
    let mut files = fixture();
    aid(&mut files);
    assert_eq!(load(&files), refused("lordship-aid", "champart"));
}

#[test]
fn an_institutional_household_is_funded_by_a_standing_remittance_in_money_or_goods() {
    let fund = |files: &mut BTreeMap<String, Value>, remittance: &str| {
        let garrison = files.get_mut("work.json").unwrap()["institutional_households"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|kind| kind["id"] == "garrison")
            .unwrap();
        garrison["presence"]["funding"]["remittance"] = json!(remittance);
    };
    let refused = |message: &str| {
        Err(format!(
            "work.json: institutional_households[garrison].presence.funding.remittance: {message}"
        ))
    };
    let mut files = merged(
        "host-service",
        &json!({
            "payer": {"kind": "outside"},
            "payee": {"kind": "actor", "actor_kind": "crown"},
            "amount": {"kind": "call", "chance": 100, "amount": 40000, "institution": "garrison"},
        }),
    );
    fund(&mut files, "host-service");
    assert_eq!(
        load(&files),
        refused("`host-service` is owed in days of labour, and a fund remits money or goods")
    );
    let mut files = merged(
        "exchequer-transfer",
        &json!({"amount": {"kind": "call", "chance": 100, "amount": 1000}}),
    );
    fund(&mut files, "exchequer-transfer");
    assert_eq!(
        load(&files),
        refused(
            "`exchequer-transfer` is an occasional call, and the household is funded while here \
             by a standing remittance"
        )
    );
    let mut files = merged(
        "exchequer-transfer",
        &json!({"terms": {"denomination": {"kind": "good", "good": "wheat"}}}),
    );
    fund(&mut files, "exchequer-transfer");
    assert_eq!(load(&files), Ok(()));
}
