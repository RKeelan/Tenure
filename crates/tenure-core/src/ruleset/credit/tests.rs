use serde_json::json;

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with, with_more};

#[test]
fn the_section_reads_and_writes_every_field() {
    let json = json!({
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
            },
        ],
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
    // Without loans nothing else names a kind of loan, so only the lenders that buy claims, the
    // class whose ladder lends, the stock let go in loans, the fund that lends and the funds'
    // charges and revenues on loans are left to refuse.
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
    let loans = files.get_mut("credit.json").unwrap()["loans"]
        .as_array_mut()
        .unwrap();
    loans.retain(|loan| loan["lender"]["kind"] != "households");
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
    // Days of work a year on the creditor's holdings, owed for a loan.
    let owed = |loan: &str, creditor: serde_json::Value| {
        with_more(
            "work.json",
            "/labour_obligations",
            json!({
                "id": "debt-work",
                "source": {"kind": "loan", "loan": loan},
                "base": {"kind": "household"},
                "creditor": creditor,
                "use": {"kind": "holding"},
                "amount": {"kind": "yearly", "days": 4000},
                "terms": {"denomination": {"kind": "labour", "group": "man"}},
            }),
        )
    };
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
        owed("abbey-loan", abbey()),
        refused(
            "debt-work",
            "source.loan",
            "`abbey-loan` is not borrowed by households, so no household owes days for it"
        )
    );
    assert_eq!(owed("seed-from-the-barn", abbey()), Ok(()));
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
    // The abbey's fund lends, and once the abbey's loans and what names them are gone, no kind
    // of loan lends from it.
    let mut files = fixture();
    files.get_mut("markets.json").unwrap()["stockholding"]["rules"]
        .as_array_mut()
        .unwrap()
        .pop();
    files.get_mut("credit.json").unwrap()["loans"]
        .as_array_mut()
        .unwrap()
        .retain(|loan| loan["id"] != "seed-from-the-barn" && loan["id"] != "abbey-loan");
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
