use serde_json::{Value, json};

use super::*;

fn calendar() -> Calendar {
    serde_json::from_value(json!({
        "year": {"kind": "modern"},
        "marks": [{"id": "michaelmas", "date": {"kind": "date", "month": 9, "day": 29}}],
    }))
    .unwrap()
}

fn switches() -> Switches {
    serde_json::from_value(json!([
        {"id": "reform", "values": ["old", "new"], "default": "old", "set_by": ["command"]},
    ]))
    .unwrap()
}

fn money() -> MoneySection {
    serde_json::from_value(json!({
        "money_of_account": {"base_unit": "cash", "accounts_in": "cash"},
        "money_good": {"good": "silver", "par": 2},
        "rate_tables": {
            "reckoning_units": [{"id": "tael"}],
            "tables": [
                {
                    "id": "receivers-rates",
                    "entries": [
                        {"good": "rice", "rate": {"kind": "fixed", "price": 12}},
                        {"good": "silk", "rate": {"kind": "fixed", "price": 900}},
                        {"unit": "tael", "rate": {"kind": "scenario"}},
                    ],
                },
            ],
        },
    }))
    .unwrap()
}

fn goods() -> GoodsSection {
    let goods = ["rice", "silk", "millet", "wheat", "silver"]
        .map(|id| json!({"id": id, "unit": "kilogram", "mass": 1000}));
    serde_json::from_value(json!({"goods": goods})).unwrap()
}

/// Terms with every field, written as they serialise: a salary stated in money, paid seven
/// tenths in money and three in rice at the receiver's rate, whose rice part the payer may settle
/// in silk or at market price in millet, delivered to a depot.
fn full() -> Value {
    json!({
        "denomination": {"kind": "money"},
        "components": {
            "switch": "reform",
            "values": {
                "old": [
                    {"share": 700, "denomination": {"kind": "money"}},
                    {"share": 300, "denomination": {"kind": "good", "good": "rice"}, "rate": {"kind": "table", "table": "receivers-rates"}},
                ],
                "new": [{"share": 1000, "denomination": {"kind": "money"}}],
            },
        },
        "settlement": {
            "media": [
                {"denomination": {"kind": "good", "good": "silk"}, "rate": {"kind": "table", "table": "receivers-rates"}},
                {"denomination": {"kind": "good", "good": "millet"}, "rate": {"kind": "market", "factor": 1100}},
            ],
            "chosen_by": "payer",
        },
        "due": {"kind": "offset", "from": {"kind": "mark", "mark": "michaelmas"}, "days": 30},
        "delivery": {"place": {"kind": "store", "store_kind": "granary"}, "carriage": "payer", "distance": 40000},
        "transferable": true,
        "redeemed": {"fund": "treasury", "good": "silver"},
    })
}

fn terms(json: &Value) -> ObligationTerms {
    serde_json::from_value(json.clone()).unwrap()
}

fn check(json: &Value) -> Result<(), FieldError> {
    let calendar = calendar();
    let switches = switches();
    let money = money();
    let goods = goods();
    terms(json).check(&TermsContext {
        calendar: &calendar,
        switches: &switches,
        money: &money,
        goods: &goods,
    })
}

fn error(field: &str, message: &str) -> FieldError {
    FieldError::new(field, message)
}

#[test]
fn terms_with_every_field_are_read_and_written_back() {
    let json = full();
    check(&json).unwrap();
    assert_eq!(serde_json::to_value(terms(&json)).unwrap(), json);
}

#[test]
fn terms_need_only_a_denomination() {
    for json in [
        json!({"denomination": {"kind": "money"}}),
        json!({"denomination": {"kind": "good", "good": "wheat"}}),
        json!({"denomination": {"kind": "reckoning-unit", "unit": "tael"}}),
        json!({"denomination": {"kind": "labour", "group": "adult-man"}}),
    ] {
        check(&json).unwrap();
        assert_eq!(serde_json::to_value(terms(&json)).unwrap(), json);
    }
}

#[test]
fn a_reckoning_unit_is_declared_by_the_rate_tables() {
    let json = json!({"denomination": {"kind": "reckoning-unit", "unit": "mark"}});
    assert_eq!(
        check(&json),
        Err(error(
            "denomination.unit",
            "there is no reckoning unit `mark`"
        ))
    );
}

#[test]
fn the_parts_share_the_whole_amount() {
    let components = "components.values.old";
    let money = json!({"kind": "money"});
    let rice = json!({"kind": "good", "good": "rice"});
    let table = json!({"kind": "table", "table": "receivers-rates"});
    let cases = [
        (json!([]), "", "there is no part"),
        (
            json!([{"share": 0, "denomination": money}, {"share": 1000, "denomination": rice, "rate": table}]),
            "[0].share",
            "a part's share is at least 1",
        ),
        (
            json!([{"share": 1001, "denomination": money}]),
            "[0].share",
            "1001 is too large for a share in thousandths, which is at most 1000",
        ),
        (
            json!([{"share": 500, "denomination": money}, {"share": 500, "denomination": money}]),
            "[1].denomination",
            "money is a part twice",
        ),
        (
            json!([{"share": 600, "denomination": money}, {"share": 300, "denomination": rice, "rate": table}]),
            "",
            "the parts' shares sum to 900, not 1000",
        ),
        (
            json!([{"share": 1000, "denomination": money, "rate": table}]),
            "[0].rate",
            "the part is in the obligation's own denomination, so it is not converted",
        ),
        (
            json!([{"share": 1000, "denomination": rice}]),
            "[0].rate",
            "the part is in the good `rice`, not the obligation's denomination, so it needs a rate",
        ),
        (
            json!([{"share": 1000, "denomination": {"kind": "reckoning-unit", "unit": "mark"}, "rate": table}]),
            "[0].denomination.unit",
            "there is no reckoning unit `mark`",
        ),
    ];
    for (parts, field, message) in cases {
        let mut json = full();
        json["components"]["values"]["old"] = parts;
        let field = if field.is_empty() {
            components.to_owned()
        } else {
            format!("{components}{field}")
        };
        assert_eq!(check(&json), Err(error(&field, message)));
    }
}

#[test]
fn a_conversion_is_by_a_table_with_entries_for_both_sides_or_at_market_price() {
    let at = "components[1].rate";
    let cases = [
        (
            json!({"kind": "good", "good": "rice"}),
            json!({"kind": "table", "table": "lords-rates"}),
            format!("{at}.table"),
            "there is no rate table `lords-rates`",
        ),
        (
            json!({"kind": "good", "good": "wheat"}),
            json!({"kind": "table", "table": "receivers-rates"}),
            format!("{at}.table"),
            "the rate table `receivers-rates` has no entry for the good `wheat`",
        ),
        (
            json!({"kind": "reckoning-unit", "unit": "tael"}),
            json!({"kind": "market", "factor": 1000}),
            at.to_owned(),
            "the reckoning unit `tael` has no market price, so it is converted by a rate table",
        ),
        (
            json!({"kind": "good", "good": "wheat"}),
            json!({"kind": "market", "factor": 0}),
            format!("{at}.factor"),
            "a factor is at least 1",
        ),
        (
            json!({"kind": "labour", "group": "adult-man"}),
            json!({"kind": "market", "factor": 1000}),
            at.to_owned(),
            "days of the labour group `adult-man` are served, not converted (M33), so they are \
             not settled at a rate",
        ),
    ];
    for (denomination, rate, field, message) in cases {
        let json = json!({
            "denomination": {"kind": "money"},
            "components": [
                {"share": 500, "denomination": {"kind": "money"}},
                {"share": 500, "denomination": denomination, "rate": rate},
            ],
        });
        assert_eq!(check(&json), Err(error(&field, message)));
    }
}

#[test]
fn the_money_good_converts_at_par_and_needs_no_entry() {
    let json = json!({
        "denomination": {"kind": "good", "good": "silver"},
        "components": [
            {"share": 500, "denomination": {"kind": "good", "good": "silver"}},
            {"share": 500, "denomination": {"kind": "reckoning-unit", "unit": "tael"}, "rate": {"kind": "table", "table": "receivers-rates"}},
        ],
        "settlement": {
            "media": [{"denomination": {"kind": "good", "good": "rice"}, "rate": {"kind": "table", "table": "receivers-rates"}}],
            "chosen_by": "payee",
        },
    });
    check(&json).unwrap();
}

#[test]
fn the_media_of_settlement_are_other_denominations_at_a_rate() {
    let mut json = full();
    json["settlement"]["media"] = json!([]);
    assert_eq!(
        check(&json),
        Err(error(
            "settlement.media",
            "there is no medium of settlement"
        ))
    );
    let mut json = full();
    json["settlement"]["media"][1]["denomination"] = json!({"kind": "good", "good": "silk"});
    assert_eq!(
        check(&json),
        Err(error(
            "settlement.media[1].denomination",
            "the good `silk` is a medium twice"
        ))
    );
    // The money part is converted into wheat by the table, which has no entry for wheat.
    let mut json = full();
    json["settlement"]["media"][0]["denomination"] = json!({"kind": "good", "good": "wheat"});
    assert_eq!(
        check(&json),
        Err(error(
            "settlement.media[0].rate.table",
            "the rate table `receivers-rates` has no entry for the good `wheat`"
        ))
    );
    let json = json!({
        "denomination": {"kind": "money"},
        "settlement": {"media": [{"denomination": {"kind": "money"}, "rate": {"kind": "market", "factor": 1000}}], "chosen_by": "payer"},
    });
    assert_eq!(
        check(&json),
        Err(error(
            "settlement.media[0].denomination",
            "every part is in money, so it is not another medium"
        ))
    );
    let json = json!({
        "denomination": {"kind": "labour", "group": "adult-man"},
        "settlement": {"media": [{"denomination": {"kind": "money"}, "rate": {"kind": "market", "factor": 1000}}], "chosen_by": "payer"},
    });
    assert_eq!(
        check(&json),
        Err(error(
            "settlement.media[0].rate",
            "days of the labour group `adult-man` are served, not converted (M33), so they are \
             not settled at a rate"
        ))
    );
    let json = json!({
        "denomination": {"kind": "money"},
        "settlement": {"media": [{"denomination": {"kind": "reckoning-unit", "unit": "mark"}, "rate": {"kind": "table", "table": "receivers-rates"}}], "chosen_by": "payee"},
    });
    assert_eq!(
        check(&json),
        Err(error(
            "settlement.media[0].denomination.unit",
            "there is no reckoning unit `mark`"
        ))
    );
}

#[test]
fn a_switched_settlement_is_checked_under_every_value() {
    let mut json = full();
    let media = json["settlement"].clone();
    let mut broken = media.clone();
    broken["chosen_by"] = json!("payee");
    broken["media"][1]["rate"]["factor"] = json!(0);
    json["settlement"] = json!({"switch": "reform", "values": {"old": media, "new": broken}});
    assert_eq!(
        check(&json),
        Err(error(
            "settlement.values.new.media[1].rate.factor",
            "a factor is at least 1"
        ))
    );
}

#[test]
fn the_due_date_may_count_from_the_start_of_the_obligation() {
    let mut json = full();
    json["due"] = json!({"kind": "from-start", "days": 365});
    check(&json).unwrap();
    json["due"] = json!({"kind": "mark", "mark": "lady-day"});
    assert_eq!(
        check(&json),
        Err(error("due.mark", "there is no mark `lady-day`"))
    );
}

#[test]
fn only_goods_are_delivered() {
    let mut json = json!({
        "denomination": {"kind": "money"},
        "delivery": {"place": {"kind": "payee"}},
    });
    assert_eq!(
        check(&json),
        Err(error(
            "delivery",
            "no good is owed or paid under these terms, so nothing is delivered"
        ))
    );
    json["settlement"] = json!({
        "media": [{"denomination": {"kind": "good", "good": "rice"}, "rate": {"kind": "table", "table": "receivers-rates"}}],
        "chosen_by": "payer",
    });
    check(&json).unwrap();
}

#[test]
fn the_payers_duty_to_carry_is_limited_only_where_it_has_one() {
    let cases = [
        (
            json!({"place": {"kind": "payee"}, "carriage": "payee", "distance": 1000}),
            "the payee bears the carriage, so the payer has no duty to carry",
        ),
        (
            json!({"place": {"kind": "payer"}, "distance": 1000}),
            "the goods are delivered at the payer's, so the payer carries them nowhere",
        ),
        (
            json!({"place": {"kind": "payee"}, "distance": 0}),
            "a distance is at least 1 metre",
        ),
    ];
    for (delivery, message) in cases {
        let json = json!({"denomination": {"kind": "good", "good": "wheat"}, "delivery": delivery});
        assert_eq!(check(&json), Err(error("delivery.distance", message)));
    }
    let json = json!({
        "denomination": {"kind": "good", "good": "wheat"},
        "delivery": {"switch": "reform", "values": {"old": {"place": {"kind": "payer"}}, "new": {"place": {"kind": "payee"}, "distance": 30000}}},
    });
    check(&json).unwrap();
}

#[test]
fn only_a_transferable_obligation_is_redeemed() {
    let mut json = full();
    json.as_object_mut().unwrap().remove("transferable");
    assert_eq!(
        check(&json),
        Err(error(
            "redeemed",
            "only a transferable obligation is a claim payable on presentation"
        ))
    );
}

#[test]
fn the_goods_the_terms_name_are_declared() {
    let mut json = full();
    json["denomination"] = json!({"kind": "good", "good": "barley"});
    assert_eq!(
        check(&json),
        Err(error("denomination.good", "there is no good `barley`"))
    );
    let mut json = full();
    json["settlement"]["media"][1]["denomination"]["good"] = json!("barley");
    assert_eq!(
        check(&json),
        Err(error(
            "settlement.media[1].denomination.good",
            "there is no good `barley`"
        ))
    );
    let mut json = full();
    json["redeemed"]["good"] = json!("gold");
    assert_eq!(
        check(&json),
        Err(error("redeemed.good", "there is no good `gold`"))
    );
}

#[test]
fn a_denomination_says_what_it_is() {
    let labour = Denomination::Labour {
        group: Id::try_from("adult-woman").unwrap(),
    };
    assert_eq!(labour.to_string(), "days of the labour group `adult-woman`");
    assert!(labour.is_labour());
    assert!(!Denomination::Money {}.is_labour());
}
