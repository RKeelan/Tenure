use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load, with_more};

/// A kind of loan `extra` from the great to smallholders in money, due at Michaelmas, with
/// `fields` added, and with any field given as null removed.
fn extra(fields: Value) -> Result<(), String> {
    let mut loan = json!({
        "id": "extra",
        "lender": {"kind": "households", "classes": ["great"]},
        "borrower": {"kind": "recourse", "classes": ["smallholder"]},
        "terms": {"denomination": {"kind": "money"}, "due": {"kind": "mark", "mark": "michaelmas"}},
    });
    for (key, value) in fields.as_object().unwrap() {
        if value.is_null() {
            loan.as_object_mut().unwrap().remove(key);
        } else {
            loan[key] = value.clone();
        }
    }
    with_more("credit.json", "/loans", loan)
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("credit.json: loans[extra].{field}: {message}"))
}

/// The terms of a loan in money with no due date, for a loan whose term gives one.
fn undated() -> Value {
    json!({"denomination": {"kind": "money"}})
}

#[test]
fn the_base_loan_loads() {
    assert_eq!(extra(json!({})), Ok(()));
}

#[test]
fn the_condition_is_checked() {
    assert_eq!(
        extra(json!({"when": {"switch": "nowhere", "values": ["on"]}})),
        failure("when.switch", "there is no switch `nowhere`")
    );
}

#[test]
fn households_that_lend_are_of_classes_that_lend() {
    let households =
        |classes: Value| extra(json!({"lender": {"kind": "households", "classes": classes}}));
    assert_eq!(
        households(json!([])),
        failure("lender.classes", "no class lends")
    );
    assert_eq!(
        households(json!(["great", "great"])),
        failure("lender.classes[1]", "`great` is given twice")
    );
    assert_eq!(
        households(json!(["nowhere"])),
        failure("lender.classes[0]", "there is no class `nowhere`")
    );
    assert_eq!(
        households(json!(["poor"])),
        failure(
            "lender.classes[0]",
            "no ladder of wants of `poor` lends its surplus or has a rung for a loan made, so its \
             households have nothing to lend"
        )
    );
    // A rung for a loan made lends as a surplus does.
    let mut files = fixture();
    let poor = files.get_mut("society.json").unwrap()["classes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|class| class["id"] == "poor")
        .unwrap();
    poor["ladder"]["rungs"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "lending", "want": {"kind": "asset", "asset": "loan", "amount": 100}}));
    files.get_mut("credit.json").unwrap()["loans"][0]["lender"]["classes"] = json!(["poor"]);
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn a_fund_that_lends_has_a_step_that_lends() {
    let fund = |actor_kind: &str, fund: &str| {
        extra(json!({"lender": {"kind": "fund", "actor_kind": actor_kind, "fund": fund}}))
    };
    assert_eq!(
        fund("nowhere", "cellarer"),
        failure("lender.actor_kind", "there is no kind of actor `nowhere`")
    );
    assert_eq!(
        fund("abbey", "nowhere"),
        failure(
            "lender.fund",
            "the kind of actor `abbey` has no fund `nowhere`"
        )
    );
    assert_eq!(
        fund("commune", "granary"),
        failure(
            "lender.fund",
            "the surplus rule of `granary` has no step that lends"
        )
    );
    assert_eq!(fund("abbey", "cellarer"), Ok(()));
    // A fund lends its money; goods go through a stock.
    assert_eq!(
        extra(json!({
            "lender": {"kind": "fund", "actor_kind": "abbey", "fund": "cellarer"},
            "terms": {"denomination": {"kind": "good", "good": "wheat"}, "due": {"kind": "mark", "mark": "michaelmas"}},
        })),
        failure(
            "terms.denomination.kind",
            "a fund lends its money, and goods are lent from a stock"
        )
    );
}

#[test]
fn a_stock_that_lends_is_let_go_in_loans_of_the_kind() {
    let stock = |fund: &str, denomination: Value| {
        extra(json!({
            "lender": {"kind": "stock", "actor_kind": "abbey", "fund": fund},
            "terms": {"denomination": denomination, "due": {"kind": "mark", "mark": "michaelmas"}},
        }))
    };
    let wheat = json!({"kind": "good", "good": "wheat"});
    assert_eq!(
        stock("nowhere", wheat.clone()),
        failure(
            "lender.fund",
            "the kind of actor `abbey` has no fund `nowhere`"
        )
    );
    assert_eq!(
        stock("cellarer", wheat),
        failure(
            "lender.fund",
            "no stockholding rule of `cellarer` lets its stock go in loans of the kind"
        )
    );
    // The fixture's loan from the abbey's barn is lent so, and is a loan of a good.
    let mut files = fixture();
    files.get_mut("credit.json").unwrap()["loans"][1]["terms"]["denomination"] =
        json!({"kind": "money"});
    assert_eq!(
        load(&files),
        Err(
            "credit.json: loans[seed-from-the-barn].terms.denomination.kind: a stock lends a \
             good, not money"
                .to_owned()
        )
    );
}

#[test]
fn a_seller_lends_only_to_a_buyer_and_a_buyer_borrows_only_from_a_seller() {
    assert_eq!(
        extra(json!({"lender": {"kind": "seller"}})),
        failure(
            "lender.kind",
            "a seller lends only to its buyer, and the borrower is not a buyer"
        )
    );
    assert_eq!(
        extra(json!({"borrower": {"kind": "buyer"}})),
        failure(
            "borrower.kind",
            "a buyer borrows only from its seller, and the lender is not a seller"
        )
    );
}

#[test]
fn a_dealer_is_of_a_declared_occupation() {
    assert_eq!(
        extra(json!({"lender": {"kind": "dealer", "occupation": "nowhere"}})),
        failure("lender.occupation", "there is no occupation `nowhere`")
    );
}

#[test]
fn households_that_borrow_are_of_declared_classes() {
    let recourse =
        |classes: Value| extra(json!({"borrower": {"kind": "recourse", "classes": classes}}));
    assert_eq!(
        recourse(json!([])),
        failure("borrower.classes", "no class borrows")
    );
    assert_eq!(
        recourse(json!(["poor", "poor"])),
        failure("borrower.classes[1]", "`poor` is given twice")
    );
    assert_eq!(
        recourse(json!(["nowhere"])),
        failure("borrower.classes[0]", "there is no class `nowhere`")
    );
}

#[test]
fn a_buyer_owes_the_price_of_goods_sold_on_credit() {
    let buyer = |borrower: Value, denomination: Value| {
        extra(json!({
            "lender": {"kind": "seller"},
            "borrower": borrower,
            "terms": {"denomination": denomination, "due": {"kind": "mark", "mark": "michaelmas"}},
        }))
    };
    let money = json!({"kind": "money"});
    assert_eq!(
        buyer(json!({"kind": "buyer", "down": 1000}), money.clone()),
        failure(
            "borrower.down",
            "1000 is too large for a share paid down, which is at most 999"
        )
    );
    assert_eq!(
        buyer(
            json!({"kind": "buyer", "goods": ["wine", "wine"]}),
            money.clone()
        ),
        failure("borrower.goods[1]", "`wine` is given twice")
    );
    assert_eq!(
        buyer(
            json!({"kind": "buyer", "goods": ["nowhere"]}),
            money.clone()
        ),
        failure("borrower.goods[0]", "there is no good `nowhere`")
    );
    assert_eq!(
        buyer(json!({"kind": "buyer", "goods": ["bath"]}), money.clone()),
        failure(
            "borrower.goods[0]",
            "`bath` is a flow good, which is not sold on credit"
        )
    );
    assert_eq!(
        buyer(
            json!({"kind": "buyer"}),
            json!({"kind": "good", "good": "wheat"})
        ),
        failure(
            "borrower.kind",
            "a buyer owes the price left owing, so the loan is in money"
        )
    );
    assert_eq!(buyer(json!({"kind": "buyer", "down": 0}), money), Ok(()));
}

#[test]
fn an_actor_borrows_under_a_deficit_rule() {
    let deficit = |actor_kind: &str| {
        extra(json!({"borrower": {"kind": "deficit", "actor_kind": actor_kind}}))
    };
    assert_eq!(
        deficit("nowhere"),
        failure("borrower.actor_kind", "there is no kind of actor `nowhere`")
    );
    assert_eq!(
        deficit("crown"),
        failure(
            "borrower.actor_kind",
            "no fund of `crown` has a deficit rule to borrow under"
        )
    );
    assert_eq!(deficit("commune"), Ok(()));
}

#[test]
fn only_a_dealer_lends_to_clients() {
    assert_eq!(
        extra(json!({"reach": "clientage"})),
        failure(
            "reach",
            "only a dealer has clients, and the lender is not a dealer"
        )
    );
    for reach in ["settlement", "rural-unit", "tenancy"] {
        assert_eq!(extra(json!({"reach": reach})), Ok(()), "{reach}");
    }
}

#[test]
fn what_is_lent_is_money_or_a_good_and_falls_due() {
    assert_eq!(
        extra(
            json!({"terms": {"denomination": {"kind": "good", "good": "nowhere"}, "due": {"kind": "never"}}})
        ),
        failure("terms.denomination.good", "there is no good `nowhere`")
    );
    assert_eq!(
        extra(
            json!({"terms": {"denomination": {"kind": "labour", "group": "man"}, "due": {"kind": "mark", "mark": "michaelmas"}}})
        ),
        failure(
            "terms.denomination.kind",
            "what is lent is handed over, so it is money or a good"
        )
    );
    assert_eq!(
        extra(json!({"terms": {
            "denomination": {"kind": "good", "good": "wheat"},
            "due": {"kind": "mark", "mark": "michaelmas"},
            "delivery": {"place": {"kind": "store", "store_kind": "nowhere"}},
        }})),
        failure(
            "terms.delivery.place.store_kind",
            "there is no kind of store `nowhere`"
        )
    );
    assert_eq!(
        extra(json!({"terms": undated()})),
        failure(
            "terms.due",
            "a loan with neither a due date nor a term falls due the day it is made"
        )
    );
    assert_eq!(
        extra(json!({"term": {"kind": "life"}})),
        failure(
            "terms.due",
            "the loan's term says when it falls due, so its terms do not"
        )
    );
    assert_eq!(
        extra(json!({"terms": {
            "denomination": {"kind": "money"},
            "due": {"kind": "on-presentation"},
            "transferable": true,
            "redeemed": {"fund": "nowhere"},
        }})),
        failure(
            "terms.redeemed.fund",
            "no kind of actor has a fund `nowhere`"
        )
    );
}

#[test]
fn the_term_is_checked() {
    let term = |term: Value| extra(json!({"terms": undated(), "term": term}));
    assert_eq!(
        term(json!({"kind": "levy", "levy": "nowhere"})),
        failure("term.levy", "there is no levy `nowhere`")
    );
    assert_eq!(
        term(json!({"kind": "levy", "levy": "aid"})),
        failure(
            "term.levy",
            "`aid` is not laid on dates, so it gives the loan no due date"
        )
    );
    assert_eq!(
        term(json!({"kind": "shipment", "consignment": "nowhere", "lost": "owed"})),
        failure("term.consignment", "there is no consignment `nowhere`")
    );
    assert_eq!(
        term(json!({"kind": "shipment", "consignment": "granary-to-rouen", "lost": "owed"})),
        Ok(())
    );
    assert_eq!(
        extra(json!({
            "lender": {"kind": "fund", "actor_kind": "abbey", "fund": "cellarer"},
            "terms": undated(),
            "term": {"kind": "life"},
        })),
        failure("term.kind", "the lender is an actor, which does not die")
    );
}

#[test]
fn the_cap_is_checked() {
    let cap = |cap: Value| extra(json!({"cap": cap}));
    let band = |band: &str, amount: i64| json!({"band": band, "amount": amount});
    let not_households = failure(
        "cap.kind",
        "only households that borrow at their recourse have a band of assessment, and the \
         borrower is not such households",
    );
    assert_eq!(
        extra(json!({
            "borrower": {"kind": "deficit", "actor_kind": "commune"},
            "cap": {"kind": "bands", "sums": [band("lesser", 1)]},
        })),
        not_households
    );
    assert_eq!(
        extra(json!({
            "lender": {"kind": "seller"},
            "borrower": {"kind": "buyer"},
            "cap": {"kind": "bands", "sums": [band("lesser", 1)]},
        })),
        not_households
    );
    assert_eq!(
        cap(json!({"kind": "bands", "sums": []})),
        failure("cap.sums", "it gives no sum")
    );
    assert_eq!(
        cap(json!({"kind": "bands", "sums": [band("nowhere", 1)]})),
        failure(
            "cap.sums[0].band",
            "no scale of the assessment has a band `nowhere`"
        )
    );
    assert_eq!(
        cap(json!({"kind": "bands", "sums": [band("lesser", 1), band("lesser", 2)]})),
        failure("cap.sums[1].band", "`lesser` is given twice")
    );
    assert_eq!(
        cap(json!({"kind": "bands", "sums": [band("lesser", 0)]})),
        failure("cap.sums[0].amount", "an amount is at least 1")
    );
    assert_eq!(
        cap(json!({"kind": "income", "share": 0})),
        failure("cap.share", "a share is at least 1")
    );
    assert_eq!(
        cap(json!({"kind": "income", "share": 1_000_001})),
        failure(
            "cap.share",
            "1000001 is too large for a share, which is at most 1000000"
        )
    );
    assert_eq!(
        extra(json!({
            "terms": {"denomination": {"kind": "good", "good": "wheat"}, "due": {"kind": "mark", "mark": "michaelmas"}},
            "cap": {"kind": "income", "share": 500},
        })),
        failure(
            "cap.kind",
            "income is reckoned in money, and the loan is not in money"
        )
    );
}

#[test]
fn the_charge_is_checked() {
    let never = json!({"denomination": {"kind": "money"}, "due": {"kind": "never"}});
    let michaelmas = json!([{"kind": "mark", "mark": "michaelmas"}]);
    assert_eq!(
        extra(json!({"terms": never})),
        failure(
            "terms.due",
            "a loan that is never due and has no charge each period returns nothing to its lender"
        )
    );
    assert_eq!(
        extra(json!({"terms": never, "charge": {"kind": "term", "share": 100}})),
        failure(
            "charge.kind",
            "a charge for the term is due with the principal, which is never due"
        )
    );
    assert_eq!(
        extra(json!({"charge": {"kind": "term", "share": 0}})),
        failure("charge.share", "a share is at least 1")
    );
    assert_eq!(
        extra(json!({"charge": {"kind": "periodic", "share": 1_000_001, "dates": michaelmas}})),
        failure(
            "charge.share",
            "1000001 is too large for a share, which is at most 1000000"
        )
    );
    assert_eq!(
        extra(json!({"charge": {"kind": "periodic", "share": 50, "dates": []}})),
        failure("charge.dates", "the charge falls on no date")
    );
    assert_eq!(
        extra(
            json!({"charge": {"kind": "periodic", "share": 50, "dates": [{"kind": "mark", "mark": "nowhere"}]}})
        ),
        failure("charge.dates[0].mark", "there is no mark `nowhere`")
    );
    assert_eq!(
        extra(
            json!({"charge": {"kind": "periodic", "share": 50, "dates": [
                {"kind": "mark", "mark": "michaelmas"},
                {"kind": "mark", "mark": "michaelmas"},
            ]}})
        ),
        failure("charge.dates[1]", "the date is already given")
    );
    assert_eq!(
        extra(
            json!({"charge": {"kind": "periodic", "share": 50, "dates": [
                {"kind": "anchor", "anchor": {"harvest-end": "nowhere"}},
            ]}})
        ),
        failure(
            "charge.dates[0].anchor.harvest-end",
            "there is no crop `nowhere`"
        )
    );
}

#[test]
fn the_charge_once_overdue_is_checked() {
    let michaelmas = json!([{"kind": "mark", "mark": "michaelmas"}]);
    assert_eq!(
        extra(json!({
            "terms": {"denomination": {"kind": "money"}, "due": {"kind": "never"}},
            "charge": {"kind": "periodic", "share": 50, "dates": michaelmas},
            "overdue": {"share": 50, "dates": michaelmas},
        })),
        failure("overdue", "the loan is never due, so it is never overdue")
    );
    assert_eq!(
        extra(json!({"overdue": {"share": 0, "dates": michaelmas}})),
        failure("overdue.share", "a share is at least 1")
    );
    assert_eq!(
        extra(json!({"overdue": {"share": 50, "dates": []}})),
        failure("overdue.dates", "the charge falls on no date")
    );
}
