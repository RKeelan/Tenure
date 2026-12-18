use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with, with_more};

/// Adds the kind of loan `loan` to the fixture's `credit.json`, and names it at a step that
/// borrows under it: for one borrowed at recourse, at the `pledge` step of the recourse list of
/// each of its classes that has one if it is secured and at the `borrow` step if not; and for one
/// borrowed by an actor, at the `borrow` step of each deficit rule of its kind of actor. A list
/// or rule without the step has it added first.
pub(crate) fn add_loan(files: &mut BTreeMap<String, Value>, loan: Value) {
    let credit = files.get_mut("credit.json").unwrap();
    let borrower = &loan["borrower"];
    let (lists, kind) = match borrower["kind"].as_str() {
        Some("recourse") if loan.get("security").is_some() => ("recourse", "pledge"),
        Some("recourse") => ("recourse", "borrow"),
        Some("deficit") => ("deficits", "borrow"),
        _ => ("", ""),
    };
    if !lists.is_empty() {
        let names = |list: &Value| match lists {
            "recourse" => borrower["classes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|class| list["classes"].as_array().unwrap().contains(class)),
            _ => list["actor_kind"] == borrower["actor_kind"],
        };
        for list in credit[lists].as_array_mut().unwrap() {
            if !names(list) {
                continue;
            }
            let steps = list["steps"].as_array_mut().unwrap();
            match steps.iter_mut().find(|step| step["kind"] == kind) {
                Some(step) => step["loans"]
                    .as_array_mut()
                    .unwrap()
                    .push(loan["id"].clone()),
                None => steps.insert(0, json!({"kind": kind, "loans": [loan["id"]]})),
            }
        }
    }
    credit["loans"].as_array_mut().unwrap().push(loan);
}

/// Removes the kinds of loan for which `removed` holds from the fixture's `credit.json`, and
/// from the steps of its recourse lists and deficit rules, dropping a step left with none.
pub(crate) fn remove_loans(files: &mut BTreeMap<String, Value>, removed: impl Fn(&Value) -> bool) {
    let credit = files.get_mut("credit.json").unwrap();
    let loans = credit["loans"].as_array_mut().unwrap();
    let ids = loans
        .iter()
        .filter(|loan| removed(loan))
        .map(|loan| loan["id"].clone())
        .collect::<Vec<_>>();
    loans.retain(|loan| !removed(loan));
    for lists in ["recourse", "deficits"] {
        for list in credit[lists].as_array_mut().unwrap() {
            let steps = list["steps"].as_array_mut().unwrap();
            for step in steps.iter_mut() {
                if let Some(loans) = step.get_mut("loans") {
                    loans.as_array_mut().unwrap().retain(|id| !ids.contains(id));
                }
            }
            steps.retain(|step| step.get("loans").is_none_or(|loans| loans != &json!([])));
        }
    }
}

#[test]
fn the_section_reads_and_writes_every_field() {
    let json = json!({
        "securities": [{"id": "pawn", "offers": [{"kind": "pawn", "days": 30}]}],
        "defaults": [{"id": "lapse", "after": {"kind": "days", "days": 1}, "steps": [{"kind": "nothing"}]}],
        "loans": [
            {
                "id": "seed-corn",
                "when": {"switch": "dearth", "values": ["declared"]},
                "lender": {"kind": "households", "classes": ["great"]},
                "borrower": {"kind": "recourse", "classes": ["smallholder"]},
                "reach": "rural-unit",
                "terms": {"denomination": {"kind": "good", "good": "wheat"}},
                "term": {"kind": "shipment", "consignment": "cargo", "lost": "owed"},
                "cap": {"kind": "bands", "sums": [{"band": "lesser", "amount": 10}]},
                "charge": {"kind": "periodic", "share": 50, "dates": [{"kind": "mark", "mark": "michaelmas"}]},
                "overdue": {"share": 20, "dates": [{"kind": "mark", "mark": "lady-day"}]},
            },
            {
                "id": "shop-credit",
                "lender": {"kind": "seller"},
                "borrower": {"kind": "buyer", "down": 500, "goods": ["wine"]},
                "terms": {"denomination": {"kind": "money"}},
                "cap": {"kind": "income", "share": 100},
                "security": "pawn",
                "default": "lapse",
                "charge": {"kind": "term", "share": 100},
            },
            {
                "id": "loan",
                "lender": {"kind": "stock", "actor_kind": "abbey", "fund": "cellarer"},
                "borrower": {"kind": "deficit", "actor_kind": "commune"},
                "terms": {"denomination": {"kind": "money"}},
                "term": {"kind": "levy", "levy": "tallage"},
            },
            {
                "id": "advance",
                "lender": {"kind": "dealer", "occupation": "mercer"},
                "borrower": {"kind": "buyer"},
                "terms": {"denomination": {"kind": "money"}},
                "term": {"kind": "life"},
            },
            {
                "id": "town-loan",
                "lender": {"kind": "fund", "actor_kind": "abbey", "fund": "cellarer"},
                "borrower": {"kind": "deficit", "actor_kind": "commune"},
                "terms": {"denomination": {"kind": "money"}},
                "repayment": {"kind": "income", "levy": "tallage"},
                "class": "public",
            },
            {
                "id": "forced",
                "lender": {"kind": "compelled", "take": {"kind": "bands", "sums": [{"band": "greater", "amount": 100}]}},
                "borrower": {"kind": "deficit", "actor_kind": "commune"},
                "terms": {"denomination": {"kind": "money"}, "due": {"kind": "never"}},
                "limit": {"yearly": 500, "outstanding": 2000},
                "charge": {"kind": "due", "due": "rent-charge"},
                "redeemable": true,
            },
            {
                "id": "notes",
                "lender": {"kind": "compelled", "take": {"kind": "balance", "share": 100}},
                "borrower": {"kind": "compelled", "sums": [{"band": "landed", "amount": 10}]},
                "terms": {"denomination": {"kind": "money"}},
                "limit": {"outstanding": 2000},
                "repayment": {"kind": "labour", "group": "man", "rate": {"kind": "day-rate", "per_day": 100}},
                "relief": {"crop": "wheat", "below": 500},
                "class": "subsistence",
                "refusal": 3,
            },
        ],
        "recourse": [{"id": "smallholders", "classes": ["smallholder"], "steps": [{"kind": "pledge", "loans": ["seed-corn"]}, {"kind": "leave"}]}],
        "deficits": [{"id": "town", "actor_kind": "commune", "steps": [{"kind": "borrow", "loans": ["loan"]}, {"kind": "remit"}]}],
        "acts": [{"id": "jubilee", "actor_kind": "crown", "prompts": [{"kind": "command"}], "loans": {"classes": ["subsistence"]}}],
    });
    let section: CreditSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let id = |text: &str| Id::new(text).unwrap();
    let seed = section.loan(&id("seed-corn"), "loan").unwrap();
    assert!(seed.lent_by_class(&id("great")));
    assert!(!seed.lent_by_class(&id("poor")));
    assert!(!seed.lent_by_actor(&id("abbey")));
    let stock = section.loans.get("loan").unwrap();
    assert!(stock.lent_by_actor(&id("abbey")));
    assert!(!stock.lent_from_fund(&id("abbey"), &id("cellarer")));
    assert!(stock.borrowed_by_actor(&id("commune")));
    let town = section.loans.get("town-loan").unwrap();
    assert!(town.lent_by_actor(&id("abbey")));
    assert!(town.lent_from_fund(&id("abbey"), &id("cellarer")));
    assert!(!town.lent_from_fund(&id("abbey"), &id("other")));
    assert!(!seed.borrowed_by_actor(&id("commune")));
    assert_eq!(
        section.recourse_of(&id("smallholder")).map(|list| &list.id),
        Some(&id("smallholders"))
    );
    assert!(section.recourse_of(&id("poor")).is_none());
    assert!(seed.borrowed_by_households());
    assert!(!town.borrowed_by_households());
    assert_eq!(town.sold_due(), None);
    let forced = section.loans.get("forced").unwrap();
    assert!(forced.borrowed_by_actor(&id("commune")));
    assert_eq!(forced.sold_due(), Some(&id("rent-charge")));
    assert!(section.loans.get("notes").unwrap().borrowed_by_households());
    // A fund that buys a due sold does not lend by its lending step.
    let mut bought = town.clone();
    bought.charge = forced.charge.clone();
    assert!(!bought.lent_from_fund(&id("abbey"), &id("cellarer")));
    assert_eq!(
        section.loan(&id("z"), "loan").unwrap_err(),
        FieldError::new("loan", "there is no kind of loan `z`")
    );
    assert_eq!(
        serde_json::to_value(CreditSection::default()).unwrap(),
        json!({})
    );
}

#[test]
fn the_fixture_loads_and_needs_the_section() {
    let mut files = fixture();
    assert_eq!(load(&files), Ok(()));
    files.remove("credit.json");
    assert_eq!(
        load(&files),
        Err("credit.json: the file is missing".to_owned())
    );
}

#[test]
fn the_lenders_that_buy_claims_need_a_kind_of_loan() {
    let mut files = fixture();
    files.insert("credit.json".to_owned(), json!({}));
    files.get_mut("settlements.json").unwrap()["hazards"][2]["event"]
        .as_object_mut()
        .unwrap()
        .remove("remedies");
    files.get_mut("time.json").unwrap()["switches"][0]["triggers"]
        .as_array_mut()
        .unwrap()
        .pop();
    let rules = &mut files.get_mut("markets.json").unwrap()["stockholding"]["rules"];
    rules[0]["recourse"] = json!(false);
    rules[2]["recourse"] = json!(false);
    files.get_mut("money.json").unwrap()["rate_tables"]["tables"][0]["entries"][0]
        .as_object_mut()
        .unwrap()
        .remove("bounds");
    // Without loans, recourse lists or deficit rules, and without the trigger, the stock sold and
    // the rates raised that need a list or a rule, nothing else names a kind of loan, so only the
    // lenders that buy claims, the class whose ladder lends, the stock let go in loans, the fund
    // that lends and the funds' charges and revenues on loans are left to refuse.
    assert_eq!(
        load(&files),
        Err(
            "money.json: obligations.claims.buyers[1].kind: no kind of loan is declared, so \
             there are no lenders to buy claims"
                .to_owned()
        )
    );
    files.get_mut("money.json").unwrap()["obligations"]["claims"]["buyers"] =
        json!([{"kind": "occupation", "occupation": "money-changer"}]);
    assert_eq!(
        load(&files),
        Err(
            "markets.json: stockholding.rules[abbey-seed].channel.loan: there is no kind of loan \
             `seed-from-the-barn`"
                .to_owned()
        )
    );
}

#[test]
fn the_kinds_of_loan_of_stockholding_rules_are_resolved() {
    let rule = |owner: serde_json::Value, good: &str| {
        let rule = json!({
            "id": "extra",
            "owner": owner,
            "good": good,
            "channel": {"kind": "loan", "loan": "seed-from-the-barn"},
        });
        with_more("markets.json", "/stockholding/rules", rule)
    };
    let refused = |message: &str| {
        Err(format!(
            "markets.json: stockholding.rules[extra].channel.loan: {message}"
        ))
    };
    let barn = json!({"kind": "fund", "actor_kind": "abbey", "fund": "cellarer"});
    assert_eq!(
        rule(json!({"kind": "rural-unit"}), "wheat"),
        refused("only households and funds lend from stock, and the rule's owner is neither")
    );
    assert_eq!(
        rule(json!({"kind": "class", "class": "poor"}), "wheat"),
        refused("`seed-from-the-barn` is not lent by the rule's owner")
    );
    assert_eq!(
        rule(
            json!({"kind": "fund", "actor_kind": "church", "fund": "prebends"}),
            "wheat"
        ),
        refused("`seed-from-the-barn` is not lent by the rule's owner")
    );
    assert_eq!(
        rule(barn, "oats"),
        refused("`seed-from-the-barn` is not a loan of the good that the rule lets go")
    );
    // A class's households lend from their stock where the kind of loan is theirs.
    let mut files = fixture();
    files.get_mut("markets.json").unwrap()["stockholding"]["rules"][0]["channel"] =
        json!({"kind": "loan", "loan": "seed-corn"});
    assert_eq!(
        load(&files),
        Err(
            "markets.json: stockholding.rules[smallholder-grain].channel.loan: `seed-corn` is \
             not lent by the rule's owner"
                .to_owned()
        )
    );
}

#[test]
fn the_classes_whose_ladders_lend_lend_under_a_kind_of_loan() {
    let mut files = fixture();
    remove_loans(&mut files, |loan| loan["lender"]["kind"] == "households");
    assert_eq!(
        load(&files),
        Err(
            "society.json: classes[great].ladder.surplus: no kind of loan is lent by households \
             of `great`"
                .to_owned()
        )
    );
    let great = files.get_mut("society.json").unwrap()["classes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|class| class["id"] == "great")
        .unwrap();
    great["ladder"]["surplus"] = json!("hold");
    great["ladder"]["rungs"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "lending", "want": {"kind": "asset", "asset": "loan", "amount": 100}}));
    assert_eq!(
        load(&files),
        Err(
            "society.json: classes[great].ladder.rungs[lending].want.asset: no kind of loan is \
             lent by households of `great`"
                .to_owned()
        )
    );
}

#[test]
fn the_kinds_of_loan_of_labour_obligations_are_resolved() {
    // Days of work a year on the creditor's holdings, of the labour group `group`, owed for a
    // loan, which is made repaid in days of men if `repaid`.
    let owed_in = |loan: &str, creditor: serde_json::Value, repaid: bool, group: &str| {
        let mut files = fixture();
        files.get_mut("work.json").unwrap()["labour_obligations"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "id": "debt-work",
                "source": {"kind": "loan", "loan": loan},
                "base": {"kind": "household"},
                "creditor": creditor,
                "use": {"kind": "holding"},
                "amount": {"kind": "yearly", "days": 4000},
                "terms": {"denomination": {"kind": "labour", "group": group}},
            }));
        if repaid
            && let Some(found) = files.get_mut("credit.json").unwrap()["loans"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|found| found["id"] == loan)
        {
            found["repayment"] = json!({
                "kind": "labour",
                "group": "man",
                "rate": {"kind": "day-rate", "per_day": 1000},
            });
        }
        load(&files)
    };
    let owed = |loan: &str, creditor: serde_json::Value| owed_in(loan, creditor, true, "man");
    let abbey = || json!({"kind": "actor", "actor_kind": "abbey"});
    let household = || json!({"kind": "household"});
    let refused = |id: &str, field: &str, message: &str| {
        Err(format!(
            "work.json: labour_obligations[{id}].{field}: {message}"
        ))
    };
    assert_eq!(
        owed("nowhere", abbey()),
        refused(
            "debt-work",
            "source.loan",
            "there is no kind of loan `nowhere`"
        )
    );
    assert_eq!(
        owed_in("abbey-loan", abbey(), false, "man"),
        refused(
            "debt-work",
            "source.loan",
            "`abbey-loan` is not borrowed by households, so no household owes days for it"
        )
    );
    assert_eq!(
        owed_in("seed-from-the-barn", abbey(), false, "man"),
        refused(
            "debt-work",
            "source.loan",
            "`seed-from-the-barn` is not repaid in days of labour"
        )
    );
    assert_eq!(owed("seed-from-the-barn", abbey()), Ok(()));
    assert_eq!(owed("grain-in-dearth", abbey()), Ok(()));
    assert_eq!(
        owed_in("harvest-advance", household(), false, "woman"),
        refused(
            "debt-work",
            "terms.denomination",
            "`harvest-advance` is repaid in days of `man`, and these days are not"
        )
    );
    // A duty of keep owes no days.
    let mut files = fixture();
    let work = files.get_mut("work.json").unwrap();
    let harvest = work["labour_obligations"]
        .as_array_mut()
        .unwrap()
        .last_mut()
        .unwrap()
        .as_object_mut()
        .unwrap();
    for field in ["amount", "calls", "terms"] {
        harvest.remove(field);
    }
    harvest.insert("keep".to_owned(), json!({"good": "ox", "heads": 1}));
    assert_eq!(
        load(&files),
        refused(
            "harvest-work",
            "keep",
            "`harvest-advance` is repaid in days of labour, and a duty of keep owes none"
        )
    );
    assert_eq!(
        owed(
            "seed-from-the-barn",
            json!({"kind": "actor", "actor_kind": "crown"})
        ),
        refused(
            "debt-work",
            "creditor",
            "the creditor does not lend `seed-from-the-barn`, so the days are not owed to it"
        )
    );
    assert_eq!(
        owed("seed-corn", abbey()),
        refused(
            "debt-work",
            "creditor",
            "the creditor does not lend `seed-corn`, so the days are not owed to it"
        )
    );
    assert_eq!(owed("seed-corn", household()), Ok(()));
    assert_eq!(owed("advance-on-cargo", household()), Ok(()));
    assert_eq!(
        owed("seed-from-the-barn", household()),
        refused(
            "debt-work",
            "creditor",
            "the creditor does not lend `seed-from-the-barn`, so the days are not owed to it"
        )
    );
}

#[test]
fn the_kinds_of_loan_of_funds_are_resolved() {
    let abbey = |pointer: &str, value: serde_json::Value| {
        with(
            "actors.json",
            &format!("/actors/3/funds/0/{pointer}"),
            value,
        )
    };
    let refused = |field: &str, message: &str| {
        Err(format!(
            "actors.json: actors[abbey].funds[cellarer].{field}: {message}"
        ))
    };
    assert_eq!(
        abbey("revenues/2/loan", json!("nowhere")),
        refused("revenues[2].loan", "there is no kind of loan `nowhere`")
    );
    assert_eq!(
        abbey("revenues/2/loan", json!("seed-corn")),
        refused(
            "revenues[2].loan",
            "`seed-corn` is not lent by actors of the kind `abbey`, so they receive no charges on \
             it"
        )
    );
    assert_eq!(
        abbey("revenues/2/loan", json!("seed-from-the-barn")),
        Ok(())
    );
    assert_eq!(
        abbey("revenues/2/loan", json!("house-rent")),
        refused(
            "revenues[2].loan",
            "`house-rent` sells a due, which is received as a levy, not as charges on a loan"
        )
    );
    let interest = |loan: &str| {
        with(
            "actors.json",
            "/actors/5/funds/0/charges/3/purpose/loan",
            json!(loan),
        )
    };
    let field = "actors.json: actors[commune].funds[chamber].charges[interest].purpose.loan";
    assert_eq!(
        interest("nowhere"),
        Err(format!("{field}: there is no kind of loan `nowhere`"))
    );
    assert_eq!(
        interest("seed-corn"),
        Err(format!(
            "{field}: `seed-corn` is not borrowed by actors of the kind `commune`, so they owe no \
             debt on it"
        ))
    );
    assert_eq!(
        interest("house-rent"),
        Err(format!(
            "{field}: `house-rent` sells a due, which is paid as a levy, not as debt on a loan"
        ))
    );
    // The abbey's fund lends, and once the abbey's loans and what names them are gone, no kind
    // of loan lends from it.
    let mut files = fixture();
    files.get_mut("markets.json").unwrap()["stockholding"]["rules"]
        .as_array_mut()
        .unwrap()
        .pop();
    remove_loans(&mut files, |loan| {
        ["seed-from-the-barn", "abbey-loan", "grain-in-dearth"]
            .contains(&loan["id"].as_str().unwrap())
    });
    files.get_mut("actors.json").unwrap()["actors"][3]["funds"][0]["revenues"]
        .as_array_mut()
        .unwrap()
        .pop();
    let commune = &mut files.get_mut("actors.json").unwrap()["actors"][5]["funds"][0]["charges"];
    commune.as_array_mut().unwrap().pop();
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[abbey].funds[cellarer].surplus[1].kind: no kind of loan is lent \
             from the fund by actors of the kind `abbey`"
                .to_owned()
        )
    );
}

#[test]
fn a_due_created_by_sale_is_sold_under_a_kind_of_loan() {
    let mut files = fixture();
    remove_loans(&mut files, |loan| loan["id"] == "house-rent");
    assert_eq!(
        load(&files),
        Err(
            "levies.json: levies[rent-charge].base.charge: no kind of loan sells `rent-charge`, \
             so nothing creates it"
                .to_owned()
        )
    );
}

#[test]
fn the_bonds_by_which_persons_are_pledged_are_offered() {
    // Without the merchant's rule, no rule offers a person held under slavery.
    let mut files = fixture();
    let credit = files.get_mut("credit.json").unwrap();
    credit["securities"]
        .as_array_mut()
        .unwrap()
        .retain(|security| security["id"] != "merchant-pledge");
    credit["loans"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .filter(|loan| loan["security"] == "merchant-pledge")
        .for_each(|loan| {
            let loan = loan.as_object_mut().unwrap();
            for field in ["security", "default", "refusal"] {
                loan.remove(field);
            }
        });
    assert_eq!(
        load(&files),
        Err(
            "society.json: bonds[slavery].powers[3]: no rule of security offers a person held \
             under the bond, so no master pledges one"
                .to_owned()
        )
    );
    // Without the peasant's labour, no rule offers a child's labour under slavery either.
    files.get_mut("credit.json").unwrap()["securities"][0]["offers"]
        .as_array_mut()
        .unwrap()
        .retain(|offer| offer["kind"] != "labour");
    assert_eq!(
        load(&files),
        Err(
            "society.json: bonds[slavery].entry[1]: no rule of security offers a member's labour \
             under the bond, so no one is pledged into it"
                .to_owned()
        )
    );
}

#[test]
fn a_creditor_in_possession_needs_a_holding_handed_over() {
    let mut files = fixture();
    let peasant = &mut files.get_mut("credit.json").unwrap()["securities"][0]["offers"];
    peasant.as_array_mut().unwrap().remove(1);
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: tenures[burgage].upkeep: no rule of security hands a holding to the \
             creditor, so no creditor comes into possession"
                .to_owned()
        )
    );
    let burgage = files.get_mut("holdings.json").unwrap()["tenures"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|tenure| tenure["id"] == "burgage")
        .unwrap()
        .as_object_mut()
        .unwrap();
    burgage.remove("upkeep");
    burgage.insert("levies".to_owned(), json!("creditor"));
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: tenures[burgage].levies: no rule of security hands a holding to the \
             creditor, so no creditor comes into possession"
                .to_owned()
        )
    );
}

#[test]
fn a_farmers_debt_is_secured_on_sureties() {
    let field = "levies.json: levies[poll-tax].collection.default[0].way.owes.security";
    let owed = |security: &str| {
        let mut files = fixture();
        let levies = files.get_mut("levies.json").unwrap()["levies"]
            .as_array_mut()
            .unwrap();
        let farmed = levies
            .iter_mut()
            .find(|levy| levy.pointer("/collection/default/0/way/owes").is_some())
            .unwrap();
        farmed["collection"]["default"][0]["way"]["owes"]["security"] = json!(security);
        load(&files)
    };
    assert_eq!(owed("farmer-sureties"), Ok(()));
    assert_eq!(
        owed("nowhere"),
        Err(format!("{field}: there is no rule of security `nowhere`"))
    );
    assert_eq!(
        owed("merchant-pledge"),
        Err(format!(
            "{field}: `merchant-pledge` offers no sureties, on which a farmer's debt is secured"
        ))
    );
    // A farmer may be an actor, so it offers nothing that only a household or a borrowing actor
    // gives.
    for offer in [
        json!({"kind": "labour", "bond": "slavery"}),
        json!({"kind": "income", "levy": "tallage"}),
        json!({"kind": "guarantee", "actor_kind": "village"}),
    ] {
        let mut files = fixture();
        files.get_mut("credit.json").unwrap()["securities"][4]["offers"]
            .as_array_mut()
            .unwrap()
            .push(offer);
        assert_eq!(
            load(&files),
            Err(format!(
                "{field}: `farmer-sureties` offers a member's labour, a levy's receipts or a \
                 body's guarantee at `offers[2]`, which only a kind of loan's borrower gives"
            ))
        );
    }
}

#[test]
fn a_default_on_a_loan_is_one_that_households_borrow_under_a_rule() {
    let prompted = |prompt: serde_json::Value, keep_defaults: bool| {
        let mut files = fixture();
        files.get_mut("society.json").unwrap()["transitions"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "ruined", "from": "burgess", "to": "inhabitant", "prompt": prompt}));
        if !keep_defaults {
            for loan in files.get_mut("credit.json").unwrap()["loans"]
                .as_array_mut()
                .unwrap()
            {
                let loan = loan.as_object_mut().unwrap();
                loan.remove("default");
                loan.remove("refusal");
            }
        }
        load(&files)
    };
    let field = "society.json: transitions[ruined].prompt";
    assert_eq!(prompted(json!({"kind": "default"}), true), Ok(()));
    assert_eq!(
        prompted(json!({"kind": "default", "loan": "seed-corn"}), true),
        Ok(())
    );
    assert_eq!(
        prompted(json!({"kind": "default", "loan": "nowhere"}), true),
        Err(format!("{field}.loan: there is no kind of loan `nowhere`"))
    );
    assert_eq!(
        prompted(json!({"kind": "default", "loan": "rente"}), true),
        Err(format!(
            "{field}.loan: `rente` is not borrowed by households under a rule of default, so no \
             household defaults on it"
        ))
    );
    assert_eq!(
        prompted(json!({"kind": "default"}), false),
        Err(format!(
            "{field}.kind: no kind of loan is borrowed by households under a rule of default, so \
             no household defaults"
        ))
    );
}

#[test]
fn a_seizable_tenure_needs_a_rule_that_seizes_holdings() {
    let mut files = fixture();
    files.get_mut("credit.json").unwrap()["defaults"][0]["steps"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: tenures[freehold].rights.seizable: no rule of default seizes a \
             holding, so no creditor seizes one"
                .to_owned()
        )
    );
}

#[test]
fn the_remedies_of_a_due_have_no_security_and_evict_only_for_rent() {
    let ruled = |steps: serde_json::Value| {
        let mut files = fixture();
        files.get_mut("credit.json").unwrap()["defaults"][0]["steps"] = steps;
        load(&files)
    };
    let field = "levies.json: levies[cens].base.arrears.remedies";
    assert_eq!(
        ruled(json!([{"kind": "seizure", "holdings": true}, {"kind": "keep"}])),
        Err(format!(
            "{field}: `distraint` calls on guarantors or keeps a pledge at `steps[1]`, and a due \
             has no security"
        ))
    );
    assert_eq!(
        ruled(json!([{"kind": "seizure", "holdings": true}, {"kind": "eviction"}])),
        Err(format!(
            "{field}: `distraint` evicts at `steps[1]`, and the due is not charged on a tenure of \
             dwellings held of a superior, whose rent it would be"
        ))
    );
    // A due on every holding of a tenure of dwellings held of a lord is rent, and evicts.
    let mut files = fixture();
    files.get_mut("credit.json").unwrap()["defaults"][0]["steps"] =
        json!([{"kind": "seizure", "holdings": true}, {"kind": "eviction"}]);
    let censive = files.get_mut("holdings.json").unwrap()["tenures"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|tenure| tenure["id"] == "censive")
        .unwrap();
    censive["objects"]
        .as_array_mut()
        .unwrap()
        .push(json!("dwelling"));
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn the_remedies_of_a_due_take_into_service_only_where_households_pay() {
    let served = |holders: serde_json::Value| {
        let mut files = fixture();
        files.get_mut("credit.json").unwrap()["defaults"][0]["steps"] = json!([
            {"kind": "seizure", "holdings": true},
            {"kind": "service", "bond": "slavery"}
        ]);
        let censive = files.get_mut("holdings.json").unwrap()["tenures"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|tenure| tenure["id"] == "censive")
            .unwrap();
        censive["holders"] = holders;
        load(&files)
    };
    // The censive is held by households alone, whose members may be taken into service.
    assert_eq!(served(json!([{"kind": "household"}])), Ok(()));
    assert_eq!(
        served(json!([{"kind": "household"}, {"kind": "actor"}])),
        Err(
            "levies.json: levies[cens].base.arrears.remedies: `distraint` takes a person into \
             service at `steps[1]`, and the due is not charged on a tenure that only households \
             hold, so its payer may be an actor"
                .to_owned()
        )
    );
}

#[test]
fn a_farmers_default_counts_days_and_needs_no_household() {
    let field = "levies.json: levies[poll-tax].collection.default[0].way.owes.default";
    let defaulted = |rule: &str| {
        let mut files = fixture();
        let levies = files.get_mut("levies.json").unwrap()["levies"]
            .as_array_mut()
            .unwrap();
        let farmed = levies
            .iter_mut()
            .find(|levy| levy["id"] == "poll-tax")
            .unwrap();
        farmed["collection"]["default"][0]["way"]["owes"]["default"] = json!(rule);
        load(&files)
    };
    assert_eq!(
        defaulted("nowhere"),
        Err(format!("{field}: there is no rule of default `nowhere`"))
    );
    assert_eq!(
        defaulted("distraint"),
        Err(format!(
            "{field}: `distraint` counts terms left unpaid, and a farmer's debt is one sum"
        ))
    );
    assert_eq!(
        defaulted("foreclosure"),
        Err(format!(
            "{field}: `foreclosure` takes a person into service or evicts at `steps[3]`, and a \
             farmer may be an actor and owes no rent"
        ))
    );
}

#[test]
fn a_farmers_default_keeps_only_a_pledge_and_keeps_a_holding_to_be_redeemed() {
    let field = "levies.json: levies[poll-tax].collection.default[0].way.owes.default";
    let farmed = |steps: serde_json::Value, offers: serde_json::Value| {
        let mut files = fixture();
        let credit = files.get_mut("credit.json").unwrap();
        credit["securities"][4]["offers"] = offers;
        credit["defaults"][2]["steps"] = steps;
        load(&files)
    };
    let sureties = json!({"kind": "sureties", "count": 2});
    let kept = json!([{"kind": "guarantors"}, {"kind": "keep"}]);
    assert_eq!(
        farmed(kept.clone(), json!([sureties])),
        Err(format!(
            "{field}: `farm-default` keeps the pledge at `steps[1]`, and `farmer-sureties` offers \
             no pledge"
        ))
    );
    assert_eq!(
        farmed(kept.clone(), json!([sureties, {"kind": "charge"}])),
        Ok(())
    );
    let possession = json!({"kind": "possession", "tenant": true, "redeem": 3, "share": 600});
    assert_eq!(
        farmed(
            json!([{"kind": "guarantors"}, {"kind": "seizure"}]),
            json!([sureties, possession])
        ),
        Err(format!(
            "{field}: `farmer-sureties` hands a holding over to be redeemed within a term, and \
             `farm-default` does not keep it when it is not"
        ))
    );
    assert_eq!(farmed(kept, json!([sureties, possession])), Ok(()));
}

#[test]
fn a_trigger_counts_households_at_a_step_that_some_take() {
    // The smallholders draw on no reserve, so no list has a `reserve` step.
    let counted = |step: &str| {
        let mut files = fixture();
        files.get_mut("time.json").unwrap()["switches"][0]["triggers"][2]["condition"]["step"] =
            json!(step);
        files.get_mut("credit.json").unwrap()["recourse"][0]["steps"]
            .as_array_mut()
            .unwrap()
            .remove(0);
        load(&files)
    };
    let field = "time.json: switches[dearth].triggers[debt-bondage].condition.step";
    assert_eq!(
        counted("nowhere"),
        Err(format!("{field}: there is no step of recourse `nowhere`"))
    );
    assert_eq!(
        counted("reserve"),
        Err(format!(
            "{field}: no recourse list has a `reserve` step, so no household is at it"
        ))
    );
    // Every household falls into arrears and leaves, with or without a list.
    assert_eq!(counted("leave"), Ok(()));
    assert_eq!(counted("stock"), Ok(()));
}

#[test]
fn stock_sold_at_recourse_and_persons_sold_into_a_bond_need_a_step() {
    let mut files = fixture();
    files.get_mut("credit.json").unwrap()["recourse"][0]["steps"]
        .as_array_mut()
        .unwrap()
        .retain(|step| step["kind"] != "stock");
    assert_eq!(
        load(&files),
        Err(
            "markets.json: stockholding.rules[smallholder-grain].recourse: the recourse of \
             `smallholder` has no `stock` step, so its households never sell the stock at \
             recourse"
                .to_owned()
        )
    );
    let mut files = fixture();
    files.get_mut("credit.json").unwrap()["recourse"][1]["steps"]
        .as_array_mut()
        .unwrap()
        .retain(|step| step["kind"] != "bind");
    files.get_mut("time.json").unwrap()["switches"][0]["triggers"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert_eq!(
        load(&files),
        Err(
            "society.json: bonds[slavery].entry[3]: no recourse list has a `bind` step that \
             names the bond, so no household sells a person into it"
                .to_owned()
        )
    );
}

#[test]
fn a_fund_follows_a_deficit_rule_of_its_own_kind_of_actor() {
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"][0]["funds"][0]["deficit"] = json!("nowhere");
    let field = "actors.json: actors[crown].funds[treasury].deficit";
    assert_eq!(
        load(&files),
        Err(format!("{field}: there is no deficit rule `nowhere`"))
    );
    files.get_mut("actors.json").unwrap()["actors"][0]["funds"][0]["deficit"] =
        json!("town-recourse");
    assert_eq!(
        load(&files),
        Err(format!(
            "{field}: `town-recourse` is followed by funds of `commune`"
        ))
    );
}

#[test]
fn what_a_deficit_needs_is_named_at_a_step() {
    let without = |rule: usize, kind: &str| {
        let mut files = fixture();
        files.get_mut("credit.json").unwrap()["deficits"][rule]["steps"]
            .as_array_mut()
            .unwrap()
            .retain(|step| step["kind"] != kind);
        load(&files)
    };
    assert_eq!(
        without(1, "borrow"),
        Err(
            "credit.json: loans[rente].borrower.actor_kind: no deficit rule of the borrower's \
             kind of actor has a `borrow` step that names `rente`, so it never borrows under it"
                .to_owned()
        )
    );
    assert_eq!(
        without(3, "rates"),
        Err(
            "money.json: rate_tables.tables[lords-rates].entries[0].bounds: no deficit rule of \
             the poster has a `rates` step that names the table, so its rates are never revised"
                .to_owned()
        )
    );
    // The granary's stock is sold at its deficit only if its rule has the step.
    let mut files = fixture();
    files.get_mut("credit.json").unwrap()["deficits"][4]["steps"] = json!([{"kind": "short"}]);
    assert_eq!(
        load(&files),
        Err(
            "markets.json: stockholding.rules[town-granary].recourse: the deficit rule of the \
             fund `granary` of `commune` has no `stock` step, so the fund never sells the stock \
             at recourse"
                .to_owned()
        )
    );
    // A levy laid at a deficit is laid by some rule.
    let mut files = fixture();
    files.get_mut("credit.json").unwrap()["deficits"][2]["steps"] = json!([{"kind": "draw"}]);
    assert_eq!(
        load(&files),
        Err(
            "levies.json: levies[subsidy].occasion: no deficit rule has a `levy` step that names \
             the levy, so it is never laid"
                .to_owned()
        )
    );
}

#[test]
fn what_an_act_of_remission_reaches_is_resolved() {
    let mut files = fixture();
    let release = |files: &mut BTreeMap<String, Value>, act: &str| {
        let transitions = files.get_mut("society.json").unwrap()["transitions"]
            .as_array_mut()
            .unwrap();
        transitions
            .iter_mut()
            .find(|transition| transition["id"] == "release-from-debt")
            .unwrap()["prompt"]["remission"] = json!(act);
    };
    release(&mut files, "nowhere");
    assert_eq!(
        load(&files),
        Err(
            "credit.json: acts[jubilee].release[0]: no transition out of `slave` that everyone \
             takes is prompted by the act, so no one goes free"
                .to_owned()
        )
    );
    // The transition names an act that releases nothing on its status.
    files.get_mut("credit.json").unwrap()["acts"][0]
        .as_object_mut()
        .unwrap()
        .remove("release");
    assert_eq!(
        load(&files),
        Err(
            "society.json: transitions[release-from-debt].prompt.remission: there is no act of \
             remission `nowhere`"
                .to_owned()
        )
    );
    release(&mut files, "lords-grace");
    assert_eq!(
        load(&files),
        Err(
            "society.json: transitions[release-from-debt].prompt.remission: `lords-grace` \
             releases no bond on `slave`, so no one goes free by it"
                .to_owned()
        )
    );
    // A levy remitted by an act is named by one.
    let mut files = fixture();
    files.get_mut("credit.json").unwrap()["acts"][0]
        .as_object_mut()
        .unwrap()
        .remove("arrears");
    assert_eq!(
        load(&files),
        Err(
            "levies.json: levies[aid].remission[0]: no act of remission remits the levy's arrears \
             or forgives a term of it"
                .to_owned()
        )
    );
}

#[test]
fn a_trigger_counts_households_with_a_member_in_service_for_a_debt() {
    let mut files = fixture();
    files.get_mut("time.json").unwrap()["switches"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .flat_map(|switch| switch["triggers"].as_array_mut().into_iter().flatten())
        .find(|trigger| trigger["id"] == "debt-bondage")
        .unwrap()["condition"]["step"] = json!("service");
    assert_eq!(load(&files), Ok(()));
    files.get_mut("credit.json").unwrap()["defaults"][1]["steps"]
        .as_array_mut()
        .unwrap()
        .retain(|step| step["kind"] != "service");
    assert_eq!(
        load(&files),
        Err(
            "time.json: switches[dearth].triggers[debt-bondage].condition.step: no rule of \
             default has a `service` step, so no household has a member in service for a debt"
                .to_owned()
        )
    );
}
