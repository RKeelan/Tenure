use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::{fixture, load, with, with_more};

/// The pointer to the fund at `at` of the commune, the fixture's sixth kind of actor, whose funds
/// are its chamber, its granary and its box.
fn commune(at: usize, rest: &str) -> String {
    format!("/actors/5/funds/{at}{rest}")
}

/// Loads the fixture ruleset with the funds `funds` given to the crown before its treasury, which
/// receives its remittances and has no charges.
fn with_funds(funds: &[Value]) -> Result<(), String> {
    let mut files = fixture();
    let crown = files.get_mut("actors.json").unwrap()["actors"][0]["funds"]
        .as_array_mut()
        .unwrap();
    for (at, fund) in funds.iter().enumerate() {
        crown.insert(at, fund.clone());
    }
    load(&files)
}

/// Loads the fixture ruleset with the fund `fund` given to the crown.
fn with_fund(fund: Value) -> Result<(), String> {
    with_funds(&[fund])
}

/// A fund of the crown with the fields of `fields`.
fn fund(fields: Value) -> Value {
    let mut fund = json!({"id": "exchequer"});
    for (key, value) in fields.as_object().unwrap() {
        fund[key] = value.clone();
    }
    fund
}

/// A fund of the crown with the single charge `amount` for `purpose`.
fn charge(amount: Value, purpose: Value) -> Result<(), String> {
    with_fund(fund(
        json!({"charges": [{"id": "pay", "amount": amount, "purpose": purpose}]}),
    ))
}

/// A fund of the crown with the surplus rule `surplus`.
fn surplus(surplus: Value) -> Result<(), String> {
    with_funds(&[
        fund(json!({"surplus": surplus, "charges": [
            {"id": "pay", "amount": {"kind": "fixed", "money": 10}, "purpose": {"kind": "gifts"}},
        ]})),
        json!({"id": "wardrobe"}),
    ])
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "actors.json: actors[crown].funds[exchequer].{field}: {message}"
    ))
}

fn no_fund(file: &str, field: &str, kind: &str) -> Result<(), String> {
    Err(format!(
        "{file}: {field}: the kind of actor `{kind}` has no fund `nowhere`"
    ))
}

fn fixed() -> Value {
    json!({"kind": "fixed", "money": 10})
}

#[test]
fn a_fund_reads_and_writes_every_field() {
    let json = json!({
        "actors": [{
            "id": "crown",
            "funds": [
                {
                    "id": "exchequer",
                    "revenues": [
                        {"kind": "levy", "levy": "aid", "share": 500},
                        {"kind": "holdings", "tenure": "fee"},
                        {"kind": "establishments", "establishment_kind": "mint"},
                        {"kind": "remittance", "remittance": "farm"},
                        {"kind": "gifts"},
                        {"kind": "loans", "loan": "rent-charge"},
                    ],
                    "charges": [
                        {"id": "a", "amount": {"kind": "fixed", "money": 1},
                         "purpose": {"kind": "office", "office": "bailiff"}},
                        {"id": "b", "amount": {"kind": "head", "money": 1},
                         "purpose": {"kind": "institution", "institution": "garrison"}},
                        {"id": "c", "amount": {"kind": "share", "share": 10},
                         "purpose": {"kind": "allowance"}},
                        {"id": "d", "amount": {"kind": "fixed", "money": 1},
                         "purpose": {"kind": "upkeep", "work": "bridge"}},
                        {"id": "e", "amount": {"kind": "fixed", "money": 1},
                         "purpose": {"kind": "remittance", "remittance": "farm"}},
                        {"id": "f", "amount": {"kind": "fixed", "money": 1},
                         "purpose": {"kind": "debt", "loan": "rent-charge"}},
                        {"id": "g", "amount": {"kind": "fixed", "money": 1},
                         "purpose": {"kind": "distribution", "distribution": "dole"}},
                        {"id": "h", "amount": {"kind": "fixed", "money": 1},
                         "purpose": {"kind": "stock", "rule": "town-granary"}},
                        {"id": "i", "amount": {"kind": "fixed", "money": 1},
                         "purpose": {"kind": "mark", "mark": "michaelmas", "goods": ["wine"]}},
                        {"id": "j", "amount": {"kind": "fixed", "money": 1},
                         "purpose": {"kind": "building", "work": "bridge"}},
                        {"id": "k", "amount": {"kind": "remainder"}, "purpose": {"kind": "gifts"}},
                    ],
                    "restriction": {"kind": "term", "years": 5, "work": "bridge"},
                    "surplus": [
                        {"kind": "reserve", "target": {"kind": "money", "money": 1}},
                        {"kind": "debt"},
                        {"kind": "build", "work": "bridge"},
                        {"kind": "buy"},
                        {"kind": "lend"},
                        {"kind": "widen", "charges": ["a"]},
                        {"kind": "pass", "fund": "wardrobe"},
                    ],
                    "deficit": "recourse",
                },
                {
                    "id": "wardrobe",
                    "restriction": {"kind": "fixed"},
                    "surplus": [
                        {"kind": "reserve", "target": {"kind": "stock", "good": "wine", "quantity": 1}},
                    ],
                },
            ],
        }],
    });
    let section: ActorsSection = serde_json::from_value(json.clone()).unwrap();
    let id = |text: &str| Id::new(text).unwrap();
    assert_eq!(
        section
            .fund(&id("crown"), &id("wardrobe"), "actor", "fund")
            .unwrap()
            .restriction,
        Some(Restriction::Fixed {})
    );
    assert_eq!(
        section.fund(&id("crown"), &id("nowhere"), "actor", "fund"),
        Err(FieldError::new(
            "fund",
            "the kind of actor `crown` has no fund `nowhere`"
        ))
    );
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
}

#[test]
fn the_fixture_declares_funds_on_kinds_of_actor() {
    assert_eq!(load(&fixture()), Ok(()));
    // An identifier is unique only within its kind of actor: the commune and the bakers both have a
    // box.
    let error = with_more("actors.json", "/actors/5/funds", json!({"id": "box"})).unwrap_err();
    assert!(error.contains("`box` is declared twice"), "{error}");
}

#[test]
fn the_revenues_of_a_fund_are_checked() {
    let revenue = |revenue: Value| with_fund(fund(json!({"revenues": [revenue]})));
    assert_eq!(
        with_fund(fund(json!({"revenues": [
            {"kind": "levy", "levy": "aid", "share": 100},
            {"kind": "levy", "levy": "aid", "share": 100},
        ]}))),
        failure("revenues[1].levy", "the fund is already assigned `aid`")
    );
    assert_eq!(
        revenue(json!({"kind": "levy", "levy": "aid", "share": 0})),
        failure("revenues[0].share", "a share is at least 1")
    );
    assert_eq!(
        revenue(json!({"kind": "levy", "levy": "aid", "share": 1001})),
        failure(
            "revenues[0].share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        revenue(json!({"kind": "establishments", "establishment_kind": "nowhere"})),
        failure(
            "revenues[0].establishment_kind",
            "there is no kind of establishment `nowhere`"
        )
    );
    let confraternity = json!({
        "id": "confraternity",
        "members": {"kind": "choice"},
        "funds": [{"id": "chest", "revenues": [{"kind": "dues"}]}],
    });
    assert_eq!(with("actors.json", "/actors/15", confraternity), Ok(()));
    assert_eq!(
        revenue(json!({"kind": "dues"})),
        failure(
            "revenues[0]",
            "`crown` is not a body that households join by choice, so none pay it dues"
        )
    );
    assert_eq!(
        with("actors.json", &commune(1, "/revenues/0/share"), json!(201)),
        Err(
            "actors.json: actors[commune].funds[granary].revenues[0]: the funds of `commune` are \
             assigned more than the whole of `tallage`"
                .to_owned()
        )
    );
    assert_eq!(
        with_more(
            "actors.json",
            &commune(2, "/revenues"),
            json!({"kind": "gifts"})
        ),
        Err(
            "actors.json: actors[commune].funds[box].revenues[1]: the revenue is also assigned to \
             `chamber`"
                .to_owned()
        )
    );
}

#[test]
fn the_amounts_of_charges_are_checked() {
    let gifts = json!({"kind": "gifts"});
    assert_eq!(
        with_fund(fund(json!({"charges": [
            {"id": "some", "amount": {"kind": "share", "share": 1}, "purpose": gifts.clone()},
            {"id": "more", "amount": {"kind": "share", "share": 4_294_967_295_u32}, "purpose": gifts.clone()},
        ]}))),
        failure(
            "charges[more].amount.share",
            "4294967295 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        charge(json!({"kind": "fixed", "money": 0}), gifts.clone()),
        failure("charges[pay].amount.money", "a sum is at least 1, not 0")
    );
    assert_eq!(
        charge(json!({"kind": "share", "share": 0}), gifts.clone()),
        failure("charges[pay].amount.share", "a share is at least 1")
    );
    assert_eq!(
        charge(json!({"kind": "share", "share": 1001}), gifts.clone()),
        failure(
            "charges[pay].amount.share",
            "1001 is too large for a share in thousandths, which is at most 1000"
        )
    );
    assert_eq!(
        charge(json!({"kind": "head", "money": 10}), gifts.clone()),
        failure(
            "charges[pay].amount",
            "a sum a head is for the holders of an office or the members of an institutional \
             household, and the charge pays for neither"
        )
    );
    assert_eq!(
        with_fund(fund(json!({"charges": [
            {"id": "rest", "amount": {"kind": "remainder"}, "purpose": gifts.clone()},
            {"id": "pay", "amount": fixed(), "purpose": gifts.clone()},
        ]}))),
        failure(
            "charges[rest].amount",
            "the charge takes what remains, so it is the fund's last"
        )
    );
    assert_eq!(
        with_fund(fund(json!({"charges": [
            {"id": "half", "amount": {"kind": "share", "share": 600}, "purpose": gifts.clone()},
            {"id": "more", "amount": {"kind": "share", "share": 600}, "purpose": gifts},
        ]}))),
        failure(
            "charges[more].amount.share",
            "the shares of the fund's revenue that its charges take come to more than 1000"
        )
    );
}

#[test]
fn the_purposes_of_charges_are_checked() {
    assert_eq!(
        charge(fixed(), json!({"kind": "office", "office": "mayor"})),
        failure(
            "charges[pay].purpose.office",
            "`crown` has no office `mayor`"
        )
    );
    assert_eq!(
        charge(
            json!({"kind": "head", "money": 10}),
            json!({"kind": "institution", "institution": "garrison"})
        ),
        Ok(())
    );
    assert_eq!(
        charge(
            fixed(),
            json!({"kind": "institution", "institution": "chapter"})
        ),
        failure(
            "charges[pay].purpose.institution",
            "`chapter` is not kept by `crown`, so its funds do not support it"
        )
    );
    assert_eq!(
        with(
            "actors.json",
            "/actors/5/funds/0/charges/0/purpose",
            json!({"kind": "allowance"})
        ),
        Err(
            "actors.json: actors[commune].funds[chamber].charges[hospital].purpose: `commune` is \
             a body, which has no family household to pay an allowance to"
                .to_owned()
        )
    );
    assert_eq!(
        charge(fixed(), json!({"kind": "stock", "rule": "nowhere"})),
        failure(
            "charges[pay].purpose.rule",
            "there is no stockholding rule `nowhere`"
        )
    );
    assert_eq!(
        charge(fixed(), json!({"kind": "stock", "rule": "town-granary"})),
        failure(
            "charges[pay].purpose.rule",
            "the stock that `town-granary` gives is not the fund's"
        )
    );
    let mark = |mark: &str, goods: Value| {
        charge(
            fixed(),
            json!({"kind": "mark", "mark": mark, "goods": goods}),
        )
    };
    assert_eq!(
        mark("nowhere", json!(["wine"])),
        failure("charges[pay].purpose.mark", "there is no mark `nowhere`")
    );
    assert_eq!(
        mark("michaelmas", json!([])),
        failure(
            "charges[pay].purpose.goods",
            "the fund buys no goods on the mark"
        )
    );
    assert_eq!(
        mark("michaelmas", json!(["bath"])),
        failure(
            "charges[pay].purpose.goods[0]",
            "`bath` is a flow good, which is not bought at market"
        )
    );
}

#[test]
fn the_restriction_of_a_fund_is_checked() {
    assert_eq!(
        with_fund(fund(
            json!({"restriction": {"kind": "term", "years": 0, "work": "bridge"}})
        )),
        failure("restriction.years", "a number of years is at least 1")
    );
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"][0]["funds"] = json!([
        fund(json!({"restriction": {"kind": "fixed"}, "surplus": [{"kind": "pass", "fund": "privy"}]})),
        {"id": "privy"},
    ]);
    assert_eq!(
        load(&files),
        failure(
            "restriction",
            "the fund's purposes are restricted, and its surplus passes to `privy`, which spends \
             it on others"
        )
    );
}

#[test]
fn the_surplus_rule_of_a_fund_is_checked() {
    assert_eq!(
        with_fund(fund(json!({
            "charges": [{"id": "rest", "amount": {"kind": "remainder"}, "purpose": {"kind": "gifts"}}],
            "surplus": [{"kind": "lend"}],
        }))),
        failure(
            "surplus[0]",
            "`rest` takes what remains after the fund's charges, so there is no surplus"
        )
    );
    assert_eq!(
        surplus(json!([{"kind": "lend"}, {"kind": "lend"}])),
        failure(
            "surplus[1].kind",
            "the surplus rule has a `lend` step already"
        )
    );
    let reserve = |target: Value| surplus(json!([{"kind": "reserve", "target": target}]));
    assert_eq!(
        reserve(json!({"kind": "money", "money": 0})),
        failure("surplus[0].target.money", "a sum is at least 1, not 0")
    );
    assert_eq!(reserve(json!({"kind": "resident", "money": 1})), Ok(()));
    assert_eq!(
        reserve(json!({"kind": "resident", "money": 0})),
        failure("surplus[0].target.money", "a sum is at least 1, not 0")
    );
    assert_eq!(
        reserve(json!({"kind": "stock", "good": "nowhere", "quantity": 1})),
        failure("surplus[0].target.good", "there is no good `nowhere`")
    );
    assert_eq!(
        reserve(json!({"kind": "stock", "good": "bath", "quantity": 1})),
        failure(
            "surplus[0].target.good",
            "`bath` is a flow good, which is not held in stock"
        )
    );
    assert_eq!(
        reserve(json!({"kind": "stock", "good": "wine", "quantity": 0})),
        failure("surplus[0].target.quantity", "a stock is at least 1, not 0")
    );
    let widen = |charges: Value| surplus(json!([{"kind": "widen", "charges": charges}]));
    assert_eq!(
        widen(json!([])),
        failure("surplus[0].charges", "it widens no charge")
    );
    assert_eq!(
        widen(json!(["pay", "pay"])),
        failure("surplus[0].charges[1]", "`pay` is given twice")
    );
    assert_eq!(
        widen(json!(["nowhere"])),
        failure("surplus[0].charges[0]", "the fund has no charge `nowhere`")
    );
    assert_eq!(
        surplus(json!([{"kind": "pass", "fund": "wardrobe"}, {"kind": "lend"}])),
        failure(
            "surplus[0]",
            "the step passes the rest on, so it is the surplus rule's last"
        )
    );
    assert_eq!(
        surplus(json!([{"kind": "pass", "fund": "nowhere"}])),
        failure(
            "surplus[0].fund",
            "the kind of actor `crown` has no fund `nowhere`"
        )
    );
    assert_eq!(
        surplus(json!([{"kind": "pass", "fund": "exchequer"}])),
        failure(
            "surplus[0].fund",
            "the surplus of `exchequer` passes back to `exchequer`, so it never comes to rest"
        )
    );
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"][0]["funds"] = json!([
        fund(json!({"surplus": [{"kind": "pass", "fund": "wardrobe"}]})),
        {"id": "wardrobe", "surplus": [{"kind": "pass", "fund": "exchequer"}]},
    ]);
    assert_eq!(
        load(&files),
        failure(
            "surplus[0].fund",
            "the surplus of `wardrobe` passes back to `exchequer`, so it never comes to rest"
        )
    );
}

#[test]
fn the_funds_of_goods_production_and_markets_are_resolved() {
    assert_eq!(
        with(
            "goods.json",
            "/restrictions/0/others/payee/fund",
            json!("nowhere")
        ),
        no_fund(
            "goods.json",
            "restrictions[bakers].others.payee.fund",
            "bakers-guild"
        )
    );
    assert_eq!(
        with(
            "production.json",
            "/common_rights/1/due/payee/fund",
            json!("nowhere")
        ),
        no_fund(
            "production.json",
            "common_rights[lammas-hay].due.payee.fund",
            "commune"
        )
    );
    let mut files = fixture();
    let markets = files.get_mut("markets.json").unwrap();
    markets["stockholding"]["rules"][2]["owner"]["fund"] = json!("nowhere");
    markets["consignments"][0]["fund"] = json!("nowhere");
    files.get_mut("actors.json").unwrap()["actors"][5]["funds"][1]["charges"] = json!([]);
    assert_eq!(
        load(&files),
        no_fund(
            "markets.json",
            "stockholding.rules[town-granary].owner.fund",
            "commune"
        )
    );
    // The consignment to Rouen is sold at an outside market, so it may pay its proceeds to a fund.
    let proceeds = |fund: &str| {
        let mut files = fixture();
        files.get_mut("markets.json").unwrap()["consignments"][0]["proceeds"] = json!(fund);
        load(&files)
    };
    assert_eq!(proceeds("chamber"), Ok(()));
    assert_eq!(
        proceeds("nowhere"),
        no_fund(
            "markets.json",
            "consignments[granary-to-rouen].proceeds",
            "commune"
        )
    );
    assert_eq!(
        with("markets.json", "/consignments/1/fund", json!("nowhere")),
        no_fund("markets.json", "consignments[tithe-barn].fund", "abbey")
    );
    assert_eq!(
        with(
            "markets.json",
            "/consignments/1/depots/0/purchase/fund",
            json!("nowhere")
        ),
        no_fund(
            "markets.json",
            "consignments[tithe-barn].depots[0].purchase.fund",
            "abbey"
        )
    );
}

/// A claim redeemed at the fund `fund`.
fn redeemed(fund: &str) -> Value {
    json!({
        "denomination": {"kind": "money"},
        "transferable": true,
        "due": {"kind": "on-presentation"},
        "redeemed": {"fund": fund},
    })
}

#[test]
fn the_funds_of_society_are_resolved() {
    assert_eq!(
        with(
            "society.json",
            "/transitions/2/payment/payee/fund",
            json!("nowhere")
        ),
        no_fund(
            "society.json",
            "transitions[enfranchisement].payment.payee.fund",
            "lordship"
        )
    );
    assert_eq!(
        with(
            "society.json",
            "/transitions/2/payment/terms",
            redeemed("nowhere")
        ),
        Err(
            "society.json: transitions[enfranchisement].payment.terms.redeemed.fund: no kind of \
             actor has a fund `nowhere`"
                .to_owned()
        )
    );
    assert_eq!(
        with(
            "society.json",
            "/transitions/2/payment/terms",
            redeemed("granary")
        ),
        Ok(())
    );
}

#[test]
fn the_funds_of_work_are_resolved() {
    let attached = |fund: &str| {
        with_more(
            "work.json",
            "/terms_of_hire",
            json!({
                "id": "prebend",
                "occupation": "baker",
                "period": {"kind": "term", "length": {"kind": "life"}},
                "attached": {"kind": "fund", "actor": "church", "fund": fund},
            }),
        )
    };
    assert_eq!(attached("prebends"), Ok(()));
    assert_eq!(
        attached("nowhere"),
        no_fund(
            "work.json",
            "terms_of_hire[prebend].attached.fund",
            "church"
        )
    );
    assert_eq!(
        with(
            "work.json",
            "/terms_of_hire/1/pay/terms",
            redeemed("nowhere")
        ),
        Err(
            "work.json: terms_of_hire[baker-by-the-day].pay.terms.redeemed.fund: no kind of \
             actor has a fund `nowhere`"
                .to_owned()
        )
    );
    assert_eq!(
        with(
            "work.json",
            "/institutional_households/0/support/endowment",
            json!("nowhere")
        ),
        no_fund(
            "work.json",
            "institutional_households[chapter].support.endowment",
            "church"
        )
    );
    assert_eq!(
        with(
            "work.json",
            "/institutional_households/0/presence/funding/fund",
            json!("nowhere")
        ),
        no_fund(
            "work.json",
            "institutional_households[chapter].presence.funding.fund",
            "church"
        )
    );
}
