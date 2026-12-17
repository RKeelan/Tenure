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
}

#[test]
fn a_note_is_redeemed_at_a_fund_of_the_actor_that_borrows() {
    let note = |borrower: Value, fund: &str| {
        extra(json!({
            "borrower": borrower,
            "terms": {
                "denomination": {"kind": "money"},
                "due": {"kind": "on-presentation"},
                "transferable": true,
                "redeemed": {"fund": fund},
            },
            "limit": {"yearly": 100, "outstanding": 500},
        }))
    };
    let commune = || json!({"kind": "deficit", "actor_kind": "commune"});
    assert_eq!(
        note(
            json!({"kind": "recourse", "classes": ["smallholder"]}),
            "chamber"
        ),
        failure(
            "terms.redeemed",
            "a note is a claim on the actor that issues it, and the borrower is not an actor"
        )
    );
    // The abbey has a cellarer's fund, but the note is the commune's.
    assert_eq!(
        note(commune(), "cellarer"),
        failure(
            "terms.redeemed.fund",
            "the kind of actor `commune` has no fund `cellarer`"
        )
    );
    assert_eq!(note(commune(), "chamber"), Ok(()));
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
    assert_eq!(
        extra(json!({
            "lender": {"kind": "compelled", "take": {"kind": "balance", "share": 100}},
            "borrower": {"kind": "deficit", "actor_kind": "commune"},
            "terms": undated(),
            "term": {"kind": "life"},
            "limit": {"yearly": 100, "outstanding": 500},
        })),
        failure(
            "term.kind",
            "a forced loan is the actor's debt to the households it takes from, which do not buy \
             a life annuity"
        )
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

#[test]
fn households_compelled_to_lend_lend_their_money_to_an_actor() {
    let commune = || json!({"kind": "deficit", "actor_kind": "commune"});
    let limit = || json!({"yearly": 100, "outstanding": 500});
    let take = |take: Value| {
        extra(json!({
            "lender": {"kind": "compelled", "take": take},
            "borrower": commune(),
            "limit": limit(),
        }))
    };
    assert_eq!(
        extra(json!({"lender": {"kind": "compelled", "take": {"kind": "balance", "share": 100}}})),
        failure(
            "lender.kind",
            "households are compelled to lend only to an actor that borrows under its deficit \
             rule, and the borrower is not one"
        )
    );
    assert_eq!(
        take(json!({"kind": "bands", "sums": [{"band": "nowhere", "amount": 1}]})),
        failure(
            "lender.take.sums[0].band",
            "no scale of the assessment has a band `nowhere`"
        )
    );
    assert_eq!(
        take(json!({"kind": "balance", "share": 0})),
        failure("lender.take.share", "a share is at least 1")
    );
    assert_eq!(
        take(json!({"kind": "balance", "share": 1001})),
        failure(
            "lender.take.share",
            "1001 is too large for a share, which is at most 1000"
        )
    );
    assert_eq!(
        take(json!({"kind": "bands", "sums": [{"band": "greater", "amount": 1}]})),
        Ok(())
    );
    assert_eq!(
        extra(json!({
            "lender": {"kind": "compelled", "take": {"kind": "balance", "share": 100}},
            "borrower": commune(),
            "terms": {"denomination": {"kind": "good", "good": "wheat"}, "due": {"kind": "mark", "mark": "michaelmas"}},
            "limit": limit(),
        })),
        failure(
            "terms.denomination.kind",
            "households are compelled to lend their money, so the loan is in money"
        )
    );
}

#[test]
fn households_compelled_to_borrow_borrow_from_an_actor_by_band() {
    let compelled = |lender: Value, sums: Value| {
        extra(json!({
            "lender": lender,
            "borrower": {"kind": "compelled", "sums": sums},
            "limit": {"outstanding": 500},
        }))
    };
    let cellarer = || json!({"kind": "fund", "actor_kind": "abbey", "fund": "cellarer"});
    let landed = || json!([{"band": "landed", "amount": 100}]);
    assert_eq!(
        compelled(
            json!({"kind": "households", "classes": ["great"]}),
            landed()
        ),
        failure(
            "borrower.kind",
            "only an actor compels households to borrow, from a fund or a stock, and the lender \
             is neither"
        )
    );
    assert_eq!(
        compelled(cellarer(), json!([])),
        failure("borrower.sums", "it gives no sum")
    );
    assert_eq!(compelled(cellarer(), landed()), Ok(()));
    assert_eq!(
        extra(json!({
            "lender": cellarer(),
            "borrower": {"kind": "compelled", "sums": landed()},
            "cap": {"kind": "income", "share": 100},
            "limit": {"outstanding": 500},
        })),
        failure(
            "cap",
            "households compelled to borrow are assigned their sums, so the kind has no cap"
        )
    );
}

#[test]
fn the_limit_is_given_exactly_for_forced_loans_and_notes() {
    let forced_lending = |limit: Value| {
        extra(json!({
            "lender": {"kind": "fund", "actor_kind": "abbey", "fund": "cellarer"},
            "borrower": {"kind": "compelled", "sums": [{"band": "landed", "amount": 100}]},
            "limit": limit,
        }))
    };
    let forced_borrowing = |limit: Value| {
        extra(json!({
            "lender": {"kind": "compelled", "take": {"kind": "balance", "share": 100}},
            "borrower": {"kind": "deficit", "actor_kind": "commune"},
            "limit": limit,
        }))
    };
    assert_eq!(
        extra(json!({"limit": {"outstanding": 500}})),
        failure(
            "limit",
            "no actor lends or borrows by force under the kind or issues notes under it, so it \
             has no limit"
        )
    );
    assert_eq!(
        forced_lending(Value::Null),
        failure(
            "limit",
            "an actor lends or borrows by force, or issues notes, within a limit, and the kind \
             gives none"
        )
    );
    assert_eq!(
        forced_lending(json!({"yearly": 100, "outstanding": 500})),
        failure(
            "limit.yearly",
            "what an actor lends by force is bounded by its fund, not in each year"
        )
    );
    assert_eq!(
        forced_lending(json!({"outstanding": 0})),
        failure("limit.outstanding", "a share is at least 1")
    );
    assert_eq!(
        forced_borrowing(json!({"outstanding": 500})),
        failure(
            "limit",
            "what an actor borrows by force or by notes is bounded in each year, and the limit \
             gives no yearly bound"
        )
    );
    assert_eq!(
        forced_borrowing(json!({"yearly": 1_000_001, "outstanding": 500})),
        failure(
            "limit.yearly",
            "1000001 is too large for a share, which is at most 1000000"
        )
    );
}

/// The fixture with a kind of loan `extra` from the chapter's chest to artisans that sells the
/// rent charge on a house, with `fields` added, and with any field given as null removed.
fn rent(fields: Value) -> Result<(), String> {
    let mut changed = json!({
        "lender": {"kind": "fund", "actor_kind": "church", "fund": "chapter-chest"},
        "borrower": {"kind": "recourse", "classes": ["artisan"]},
        "terms": {"denomination": {"kind": "money"}, "due": {"kind": "never"}},
        "charge": {"kind": "due", "due": "rent-charge"},
    });
    for (key, value) in fields.as_object().unwrap() {
        changed[key] = value.clone();
    }
    extra(changed)
}

#[test]
fn a_due_sold_on_a_holding_is_a_charge_created_by_sale_paid_to_the_lender() {
    assert_eq!(rent(json!({})), Ok(()));
    assert_eq!(
        rent(json!({"lender": {"kind": "dealer", "occupation": "mercer"}})),
        failure(
            "lender.kind",
            "a due is bought by households or by a fund, and the lender is neither"
        )
    );
    assert_eq!(
        rent(json!({"lender": {"kind": "fund", "actor_kind": "commune", "fund": "granary"}})),
        failure(
            "lender.fund",
            "the surplus rule of `granary` has no step that buys holdings or rent charges"
        )
    );
    // The abbey's cellarer buys rent charges, but this one is paid to the church.
    assert_eq!(
        rent(json!({"lender": {"kind": "fund", "actor_kind": "abbey", "fund": "cellarer"}})),
        failure(
            "charge.due",
            "`rent-charge` is not paid to the lender, who buys it"
        )
    );
    assert_eq!(
        rent(json!({"lender": {"kind": "households", "classes": ["poor"]}})),
        failure(
            "lender.classes[0]",
            "no ladder of wants of `poor` lends its surplus or has a rung for a loan made or a \
             rent charge, so its households buy no due"
        )
    );
    assert_eq!(
        rent(
            json!({"terms": {"denomination": {"kind": "money"}, "due": {"kind": "mark", "mark": "michaelmas"}}})
        ),
        failure(
            "terms.due",
            "a due sold on a holding is owed each term for ever, so the capital is never due"
        )
    );
    assert_eq!(
        rent(json!({
            "borrower": {"kind": "compelled", "sums": [{"band": "landed", "amount": 1}]},
            "limit": {"outstanding": 500},
        })),
        failure(
            "charge.kind",
            "a due is sold by the holder of a holding, households at their recourse or an actor \
             under its deficit rule, and the borrower is neither"
        )
    );
    assert_eq!(
        rent(json!({
            "lender": {"kind": "seller"},
            "borrower": {"kind": "buyer"},
        })),
        failure(
            "lender.kind",
            "a due is bought by households or by a fund, and the lender is neither"
        )
    );
    assert_eq!(
        rent(json!({"charge": {"kind": "due", "due": "nowhere"}})),
        failure("charge.due", "there is no levy `nowhere`")
    );
    assert_eq!(
        rent(json!({"charge": {"kind": "due", "due": "tallage"}})),
        failure("charge.due", "`tallage` is not a due")
    );
    assert_eq!(
        rent(json!({"charge": {"kind": "due", "due": "under-rent"}})),
        failure(
            "charge.due",
            "`under-rent` is not a charge created by sale, which gives its years' purchase"
        )
    );
    assert_eq!(
        rent(
            json!({"terms": {"denomination": {"kind": "good", "good": "wheat"}, "due": {"kind": "never"}}})
        ),
        failure(
            "terms.denomination.kind",
            "a fund lends its money, and goods are lent from a stock"
        )
    );
    // The rent charge is paid to the church, not to the great who would buy it.
    assert_eq!(
        rent(json!({"lender": {"kind": "households", "classes": ["great"]}})),
        failure(
            "charge.due",
            "`rent-charge` is not paid to the lender, who buys it"
        )
    );
    assert_eq!(
        rent(json!({"redeemable": true})),
        failure(
            "redeemable",
            "the `charge` of the due sold says whether it may be redeemed"
        )
    );
    // The chapter's chest buys the rent charge, so it receives it.
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"][4]["funds"][0]["revenues"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert_eq!(
        load(&files),
        Err(
            "credit.json: loans[house-rent].charge.due: `rent-charge` is not a revenue of \
             `chapter-chest`, the fund that buys it"
                .to_owned()
        )
    );
    // A charge sold on every holding of a tenure, or in another denomination, is refused.
    let mut files = fixture();
    let levies = files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap();
    let charge = levies
        .iter_mut()
        .find(|levy| levy["id"] == "rent-charge")
        .unwrap();
    charge["terms"]["denomination"] = json!({"kind": "good", "good": "wheat"});
    assert_eq!(
        load(&files),
        Err(
            "credit.json: loans[house-rent].charge.due: `rent-charge` is not owed in the loan's \
             denomination, in which its years' purchase is paid"
                .to_owned()
        )
    );
    let charge = files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|levy| levy["id"] == "rent-charge")
        .unwrap();
    charge["terms"]["denomination"] = json!({"kind": "money"});
    charge["base"]["tenure"] = json!("burgage");
    assert_eq!(
        load(&files),
        Err(
            "credit.json: loans[house-rent].charge.due: `rent-charge` is charged on every holding \
             of a tenure, and a charge sold falls on the one holding it is sold on"
                .to_owned()
        )
    );
    // A due paid to a household is bought by households.
    let mut files = fixture();
    files.get_mut("levies.json").unwrap()["levies"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "house-rent-to-a-burgess",
            "actor_kind": "commune",
            "payee": {"kind": "household"},
            "base": {"kind": "due", "amount": {"kind": "fixed", "amount": 240}, "charge": {"years": 12}},
            "terms": {"denomination": {"kind": "money"}},
            "dates": [{"kind": "mark", "mark": "michaelmas"}],
        }));
    files.get_mut("credit.json").unwrap()["loans"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "burgess-rent",
            "lender": {"kind": "households", "classes": ["great"]},
            "borrower": {"kind": "recourse", "classes": ["artisan"]},
            "terms": {"denomination": {"kind": "money"}, "due": {"kind": "never"}},
            "charge": {"kind": "due", "due": "house-rent-to-a-burgess"},
        }));
    assert_eq!(load(&files), Ok(()));
}

#[test]
fn only_a_loan_that_is_never_due_is_redeemable() {
    assert_eq!(
        extra(json!({"redeemable": true})),
        failure(
            "redeemable",
            "the loan falls due and is repaid then, so only a loan that is never due is redeemed"
        )
    );
    assert_eq!(
        extra(json!({
            "terms": {"denomination": {"kind": "money"}, "due": {"kind": "never"}},
            "charge": {"kind": "periodic", "share": 50, "dates": [{"kind": "mark", "mark": "michaelmas"}]},
            "redeemable": true,
        })),
        Ok(())
    );
}

#[test]
fn a_loan_repaid_in_days_of_labour_is_owed_by_households_under_a_labour_obligation() {
    let labour =
        |rate: Value| json!({"repayment": {"kind": "labour", "group": "man", "rate": rate}});
    let per_day = || json!({"kind": "day-rate", "per_day": 1000});
    // The base loan is repaid in days, but no labour obligation arises from it.
    assert_eq!(
        extra(labour(per_day())),
        failure(
            "repayment.kind",
            "no labour obligation arises from the kind, so no days are owed for it"
        )
    );
    assert_eq!(
        extra(json!({
            "borrower": {"kind": "deficit", "actor_kind": "commune"},
            "repayment": {"kind": "labour", "group": "man", "rate": per_day()},
        })),
        failure(
            "repayment.kind",
            "only households serve days, and the borrower is not households"
        )
    );
    assert_eq!(
        extra(json!({"repayment": {"kind": "labour", "group": "nowhere", "rate": per_day()}})),
        failure("repayment.group", "there is no labour group `nowhere`")
    );
    assert_eq!(
        extra(labour(json!({"kind": "day-rate"}))),
        failure(
            "repayment.rate",
            "a day rate gives an amount a day or a share of the day wage, exactly one"
        )
    );
    // The fixture's advance is repaid in days that a labour obligation owes.
    let mut files = fixture();
    files.get_mut("work.json").unwrap()["labour_obligations"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert_eq!(
        load(&files),
        Err(
            "credit.json: loans[harvest-advance].repayment.kind: no labour obligation arises from \
             the kind, so no days are owed for it"
                .to_owned()
        )
    );
}

#[test]
fn a_loan_repaid_out_of_an_income_is_an_actors_from_a_levy_it_receives() {
    let income = |levy: &str| {
        extra(json!({
            "borrower": {"kind": "deficit", "actor_kind": "commune"},
            "repayment": {"kind": "income", "levy": levy},
        }))
    };
    assert_eq!(
        extra(json!({"repayment": {"kind": "income", "levy": "tallage"}})),
        failure(
            "repayment.kind",
            "only an actor has a levy's receipts to assign, and the borrower is not an actor"
        )
    );
    // A loan in wheat is not repaid by the tallage, which is owed in money.
    assert_eq!(
        extra(json!({
            "borrower": {"kind": "deficit", "actor_kind": "commune"},
            "terms": {"denomination": {"kind": "good", "good": "wheat"}, "due": {"kind": "mark", "mark": "michaelmas"}},
            "repayment": {"kind": "income", "levy": "tallage"},
        })),
        failure(
            "repayment.levy",
            "`tallage` is not owed in the loan's denomination, so its receipts do not repay the \
             loan"
        )
    );
    assert_eq!(
        income("nowhere"),
        failure("repayment.levy", "there is no levy `nowhere`")
    );
    assert_eq!(
        income("tithe"),
        failure(
            "repayment.levy",
            "no fund of `commune` receives `tithe`, so its receipts are not the borrower's to \
             assign"
        )
    );
    assert_eq!(income("tallage"), Ok(()));
}

#[test]
fn relief_is_for_households_on_a_declared_crop() {
    let relief = |relief: Value| extra(json!({"relief": relief}));
    let no_date = failure(
        "relief",
        "the loan does not fall due by a date in its terms, so it has no date to stand over",
    );
    assert_eq!(
        extra(json!({
            "terms": undated(),
            "term": {"kind": "shipment", "consignment": "granary-to-rouen", "lost": "owed"},
            "relief": {"crop": "wheat", "below": 500},
        })),
        no_date
    );
    assert_eq!(
        extra(json!({
            "borrower": {"kind": "deficit", "actor_kind": "commune"},
            "relief": {"crop": "wheat", "below": 500},
        })),
        failure(
            "relief",
            "only households' land has a harvest to assess, and the borrower is not households"
        )
    );
    assert_eq!(
        extra(json!({
            "terms": {"denomination": {"kind": "money"}, "due": {"kind": "never"}},
            "charge": {"kind": "periodic", "share": 50, "dates": [{"kind": "mark", "mark": "michaelmas"}]},
            "relief": {"crop": "wheat", "below": 500},
        })),
        failure(
            "relief",
            "the loan does not fall due by a date in its terms, so it has no date to stand over"
        )
    );
    assert_eq!(
        relief(json!({"crop": "nowhere", "below": 500})),
        failure("relief.crop", "there is no crop `nowhere`")
    );
    assert_eq!(
        relief(json!({"crop": "wheat", "below": 0})),
        failure("relief.below", "a share is at least 1")
    );
    assert_eq!(
        relief(json!({"crop": "wheat", "below": 1000})),
        failure(
            "relief.below",
            "1000 is too large for a share, which is at most 999"
        )
    );
}

#[test]
fn the_class_and_the_refusal_are_checked() {
    let secured = |refusal: u32| {
        extra(json!({
            "class": "trade",
            "security": "peasant-pledge",
            "default": "foreclosure",
            "refusal": refusal,
        }))
    };
    assert_eq!(secured(2), Ok(()));
    assert_eq!(
        secured(0),
        failure("refusal", "a number of years is at least 1")
    );
    // A loan without remedy refuses its defaulters and does nothing else.
    assert_eq!(
        extra(json!({"default": "no-remedy", "refusal": 2})),
        failure(
            "default",
            "`no-remedy` counts terms left unpaid, and the loan has no periodic charge whose dates \
             are its terms"
        )
    );
    assert_eq!(
        extra(json!({
            "default": "no-remedy",
            "charge": {"kind": "periodic", "share": 50, "dates": [{"kind": "mark", "mark": "michaelmas"}]},
            "refusal": 2,
        })),
        Ok(())
    );
    assert_eq!(
        extra(json!({"refusal": 2})),
        failure(
            "refusal",
            "the kind has no rule of default, so no borrower defaults to be refused"
        )
    );
}

#[test]
fn a_loan_names_a_rule_of_security_its_borrower_can_give() {
    assert_eq!(
        extra(json!({"security": "nowhere"})),
        failure("security", "there is no rule of security `nowhere`")
    );
    assert_eq!(extra(json!({"security": "peasant-pledge"})), Ok(()));
    assert_eq!(
        extra(json!({
            "security": "peasant-pledge",
            "lender": {"kind": "compelled", "take": {"kind": "balance", "share": 100}},
            "borrower": {"kind": "deficit", "actor_kind": "commune"},
            "limit": {"yearly": 100, "outstanding": 100},
        })),
        failure(
            "security",
            "an actor that borrows by force or by notes gives no security"
        )
    );
    assert_eq!(
        extra(json!({
            "security": "peasant-pledge",
            "lender": {"kind": "fund", "actor_kind": "abbey", "fund": "cellarer"},
            "borrower": {"kind": "compelled", "sums": [{"band": "landed", "amount": 10}]},
            "limit": {"outstanding": 1000},
        })),
        failure(
            "security",
            "households compelled to borrow are assigned their sums, whatever they could offer, so \
             the kind takes no security"
        )
    );
    let actor = json!({"kind": "deficit", "actor_kind": "commune"});
    assert_eq!(
        extra(json!({
            "security": "peasant-pledge",
            "borrower": actor,
            "terms": {"denomination": {"kind": "money"}, "due": {"kind": "never"}},
            "charge": {"kind": "due", "due": "rent-charge"},
        })),
        failure(
            "security",
            "a due sold is charged on the holding, which secures it"
        )
    );
    assert_eq!(
        extra(json!({"security": "peasant-pledge", "borrower": actor})),
        failure(
            "security",
            "`peasant-pledge` offers a member's labour at `offers[3]`, which only households \
             give, and the borrower is not households"
        )
    );
    assert_eq!(
        extra(json!({"security": "tithing", "borrower": actor})),
        failure(
            "security",
            "`tithing` offers a body's guarantee at `offers[0]`, which only households give, and \
             the borrower is not households"
        )
    );
    assert_eq!(
        extra(json!({"security": "town-revenue"})),
        failure(
            "security",
            "`town-revenue` offers a levy's receipts at `offers[0]`, and the borrower is not an \
             actor that receives levies"
        )
    );
    assert_eq!(
        extra(json!({"security": "town-revenue", "borrower": actor})),
        Ok(())
    );
    assert_eq!(
        extra(json!({
            "security": "town-revenue",
            "borrower": {"kind": "deficit", "actor_kind": "bakers-guild"},
        })),
        failure(
            "security",
            "`town-revenue` offers the receipts of `tallage` at `offers[0]`, which no fund of \
             `bakers-guild` receives"
        )
    );
    assert_eq!(
        extra(json!({
            "security": "town-revenue",
            "borrower": actor,
            "repayment": {"kind": "income", "levy": "tallage"},
        })),
        failure(
            "security",
            "`town-revenue` offers the receipts of `tallage` at `offers[0]`, which already repay \
             the loan"
        )
    );
}

#[test]
fn a_loan_names_a_rule_of_default_its_lender_can_follow() {
    assert_eq!(
        extra(json!({"default": "nowhere"})),
        failure("default", "there is no rule of default `nowhere`")
    );
    // The loan `extra` with `fields`, under a rule of default `own`, thirty days after, with the
    // steps `steps`.
    let ruled = |steps: Value, fields: Value| {
        let mut files = fixture();
        files.get_mut("credit.json").unwrap()["defaults"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "own", "after": {"kind": "days", "days": 30}, "steps": steps}));
        let mut loan = json!({
            "id": "extra",
            "lender": {"kind": "households", "classes": ["great"]},
            "borrower": {"kind": "recourse", "classes": ["smallholder"]},
            "terms": {"denomination": {"kind": "money"}, "due": {"kind": "mark", "mark": "michaelmas"}},
            "default": "own",
        });
        for (key, value) in fields.as_object().unwrap() {
            loan[key] = value.clone();
        }
        files.get_mut("credit.json").unwrap()["loans"]
            .as_array_mut()
            .unwrap()
            .push(loan);
        load(&files)
    };
    let refused = |message: &str| failure("default", message);
    assert_eq!(
        ruled(json!([{"kind": "guarantors"}]), json!({})),
        refused("`own` calls on guarantors at `steps[0]`, and the loan's security offers none")
    );
    assert_eq!(
        ruled(
            json!([{"kind": "guarantors"}]),
            json!({"security": "merchant-pledge"})
        ),
        refused("`own` calls on guarantors at `steps[0]`, and the loan's security offers none")
    );
    assert_eq!(
        ruled(
            json!([{"kind": "guarantors"}]),
            json!({"security": "tithing"})
        ),
        Ok(())
    );
    assert_eq!(
        ruled(json!([{"kind": "keep"}]), json!({"security": "tithing"})),
        refused("`own` keeps the pledge at `steps[0]`, and the loan's security offers no pledge")
    );
    assert_eq!(
        ruled(
            json!([{"kind": "keep"}]),
            json!({"security": "merchant-pledge"})
        ),
        Ok(())
    );
    assert_eq!(
        ruled(
            json!([{"kind": "service", "bond": "slavery"}]),
            json!({"borrower": {"kind": "deficit", "actor_kind": "commune"}})
        ),
        refused(
            "`own` takes a person into service at `steps[0]`, and the borrower is not households"
        )
    );
    assert_eq!(
        ruled(json!([{"kind": "eviction"}]), json!({})),
        refused(
            "`own` evicts at `steps[0]`, which is for a dwelling's rent, and a loan is not rent"
        )
    );
    // A holding handed over to be redeemed within three years is kept if it is not.
    assert_eq!(
        ruled(
            json!([{"kind": "guarantors"}]),
            json!({"security": "peasant-pledge"})
        ),
        refused(
            "the loan's security hands a holding over to be redeemed within a term, and `own` \
             does not keep it when it is not"
        )
    );
}
