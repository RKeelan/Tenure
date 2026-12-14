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
                        {"unit": "tael", "rate": {"kind": "scenario", "default": 40}},
                    ],
                },
            ],
        },
    }))
    .unwrap()
}

fn goods() -> GoodsSection {
    let mut goods: Vec<Value> = ["rice", "silk", "millet", "wheat", "silver"]
        .iter()
        .map(|id| json!({"id": id, "unit": "kilogram", "mass": 1000}))
        .collect();
    goods.push(json!({"id": "bath", "unit": "litre", "flow": {}}));
    serde_json::from_value(json!({"goods": goods})).unwrap()
}

/// Terms with every field but a redemption, written as they serialise: a salary stated in
/// money, paid seven tenths in money and three in rice at the receiver's rate, whose rice part
/// the payer may settle in silk or at market price in millet, delivered to a depot.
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
    })
}

/// A note: a claim in money on an actor, payable when it is presented at the actor's treasury.
fn note() -> Value {
    json!({
        "denomination": {"kind": "money"},
        "due": {"kind": "on-presentation"},
        "transferable": true,
        "redeemed": {"fund": "treasury"},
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
    for json in [full(), note()] {
        check(&json).unwrap();
        assert_eq!(serde_json::to_value(terms(&json)).unwrap(), json);
    }
}

#[test]
fn terms_need_only_a_denomination() {
    for json in [
        json!({"denomination": {"kind": "money"}}),
        json!({"denomination": {"kind": "good", "good": "wheat"}}),
        json!({"denomination": {"kind": "labour", "group": "adult-man"}}),
    ] {
        check(&json).unwrap();
        assert_eq!(serde_json::to_value(terms(&json)).unwrap(), json);
    }
}

#[test]
fn a_part_in_a_reckoning_unit_is_paid_in_a_medium() {
    let unit = json!({"kind": "reckoning-unit", "unit": "tael"});
    let message = "nobody holds the reckoning unit `tael`, so a part in it is paid in a medium of \
                   settlement, and the terms have none";
    let json = json!({"denomination": unit});
    assert_eq!(check(&json), Err(error("settlement", message)));
    let json = json!({
        "denomination": {"kind": "money"},
        "components": {
            "switch": "reform",
            "values": {
                "old": [{"share": 1000, "denomination": {"kind": "money"}}],
                "new": [{"share": 1000, "denomination": unit, "rate": {"kind": "table", "table": "receivers-rates"}}],
            },
        },
    });
    assert_eq!(check(&json), Err(error("settlement", message)));
    let json = json!({
        "denomination": unit,
        "settlement": {
            "media": [{"denomination": {"kind": "money"}, "rate": {"kind": "table", "table": "receivers-rates"}}],
            "chosen_by": "payer",
        },
    });
    check(&json).unwrap();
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
fn nothing_is_owed_or_paid_in_a_flow_good() {
    let bath = json!({"kind": "good", "good": "bath"});
    let message = "`bath` is a flow good, which is used the day it is taken, so nothing is owed or \
                   paid in it";
    assert_eq!(
        check(&json!({"denomination": bath})),
        Err(error("denomination.good", message))
    );
    let json = json!({
        "denomination": {"kind": "money"},
        "settlement": {"media": [{"denomination": bath, "rate": {"kind": "market", "factor": 1000}}], "chosen_by": "payer"},
    });
    assert_eq!(
        check(&json),
        Err(error("settlement.media[0].denomination.good", message))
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
            json!({"kind": "good", "good": "wheat"}),
            json!({"kind": "market", "factor": 1_000_001}),
            format!("{at}.factor"),
            "1000001 is too large for a factor in thousandths, which is at most 1000000",
        ),
        (
            json!({"kind": "labour", "group": "adult-man"}),
            json!({"kind": "market", "factor": 1000}),
            at.to_owned(),
            "nothing is converted into days of the labour group `adult-man`, which are served \
             (M33)",
        ),
        (
            json!({"kind": "good", "good": "wheat"}),
            json!({"kind": "day-rate", "per_day": 3000}),
            at.to_owned(),
            "a day rate converts days of labour, not money",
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
fn days_of_labour_are_converted_only_at_a_day_rate_into_money_or_a_good() {
    // A labour service of which half is commuted into money at 80 base units a day, payable at
    // the payer's choice in rice at 2 kilograms a day.
    let mut json = json!({
        "denomination": {"kind": "labour", "group": "adult-man"},
        "components": [
            {"share": 500, "denomination": {"kind": "labour", "group": "adult-man"}},
            {"share": 500, "denomination": {"kind": "money"}, "rate": {"kind": "day-rate", "per_day": 80}},
        ],
        "settlement": {
            "media": [{"denomination": {"kind": "good", "good": "rice"}, "rate": {"kind": "day-rate", "per_day": 2000}}],
            "chosen_by": "payer",
        },
    });
    // The rice medium converts the money part too, which is not labour.
    assert_eq!(
        check(&json),
        Err(error(
            "settlement.media[0].rate",
            "a day rate converts days of labour, not money"
        ))
    );
    json["components"] = json!([
        {"share": 1000, "denomination": {"kind": "labour", "group": "adult-man"}},
    ]);
    check(&json).unwrap();
    let cases = [
        (
            json!({"kind": "money"}),
            json!({"kind": "table", "table": "receivers-rates"}),
            "days of the labour group `adult-man` are converted only at a day rate",
        ),
        (
            json!({"kind": "reckoning-unit", "unit": "tael"}),
            json!({"kind": "day-rate", "per_day": 1}),
            "a day rate converts days of labour into money or a good, not the reckoning unit \
             `tael`",
        ),
    ];
    for (denomination, rate, message) in cases {
        let json = json!({
            "denomination": {"kind": "labour", "group": "adult-man"},
            "components": [{"share": 1000, "denomination": denomination, "rate": rate}],
        });
        assert_eq!(
            check(&json),
            Err(error("components[0].rate", message)),
            "{message}"
        );
    }
    let json = json!({
        "denomination": {"kind": "labour", "group": "adult-man"},
        "components": [{"share": 1000, "denomination": {"kind": "money"}, "rate": {"kind": "day-rate", "per_day": 0}}],
    });
    assert_eq!(
        check(&json),
        Err(error(
            "components[0].rate.per_day",
            "a day rate is at least 1"
        ))
    );
}

#[test]
fn a_day_rate_may_be_a_share_of_the_day_wage_into_money_only() {
    let commuted = |rate: Value, denomination: Value| {
        json!({
            "denomination": {"kind": "labour", "group": "adult-man"},
            "components": [{"share": 1000, "denomination": denomination, "rate": rate}],
        })
    };
    let money = json!({"kind": "money"});
    // A day commuted at three quarters of the group's reference day wage.
    let rate = json!({"kind": "day-rate", "wage_factor": 750});
    check(&commuted(rate.clone(), money.clone())).unwrap();
    let parsed = terms(&commuted(rate, money.clone()));
    let Some(Switched::Fixed(components)) = &parsed.components else {
        panic!("the terms have components");
    };
    assert_eq!(
        components[0].rate,
        Some(Conversion::DayRate {
            per_day: None,
            wage_factor: Some(Number::new(750)),
        })
    );
    let cases = [
        (
            json!({"kind": "day-rate", "wage_factor": 750}),
            json!({"kind": "good", "good": "rice"}),
            "components[0].rate.wage_factor",
            "a share of the day wage is a sum of money, so it converts into money, not the good \
             `rice`",
        ),
        (
            json!({"kind": "day-rate", "per_day": 80, "wage_factor": 750}),
            money.clone(),
            "components[0].rate",
            "a day rate gives an amount a day or a share of the day wage, exactly one",
        ),
        (
            json!({"kind": "day-rate"}),
            money.clone(),
            "components[0].rate",
            "a day rate gives an amount a day or a share of the day wage, exactly one",
        ),
        (
            json!({"kind": "day-rate", "wage_factor": 0}),
            money.clone(),
            "components[0].rate.wage_factor",
            "a factor is at least 1",
        ),
        (
            json!({"kind": "day-rate", "wage_factor": 1_000_001}),
            money,
            "components[0].rate.wage_factor",
            "1000001 is too large for a factor in thousandths, which is at most 1000000",
        ),
    ];
    for (rate, denomination, field, message) in cases {
        assert_eq!(
            check(&commuted(rate, denomination)),
            Err(error(field, message)),
            "{message}"
        );
    }
}

#[test]
fn money_and_the_money_good_convert_at_par_with_no_rate() {
    let json = json!({
        "denomination": {"kind": "good", "good": "silver"},
        "components": [
            {"share": 500, "denomination": {"kind": "good", "good": "silver"}},
            {"share": 300, "denomination": {"kind": "money"}},
            {"share": 200, "denomination": {"kind": "reckoning-unit", "unit": "tael"}, "rate": {"kind": "table", "table": "receivers-rates"}},
        ],
        "settlement": {
            "media": [{"denomination": {"kind": "good", "good": "rice"}, "rate": {"kind": "table", "table": "receivers-rates"}}],
            "chosen_by": "payee",
        },
    });
    check(&json).unwrap();
    // A money part of an obligation in the money good has no rate.
    let mut needless = json.clone();
    needless["components"][1]["rate"] = json!({"kind": "market", "factor": 1000});
    assert_eq!(
        check(&needless),
        Err(error(
            "components[1].rate",
            "money and the money good convert at par, so the part has no rate"
        ))
    );
    // Money settles an obligation in the money good at par, with no table.
    let at_par = json!({
        "denomination": {"kind": "good", "good": "silver"},
        "settlement": {"media": [{"denomination": {"kind": "money"}}], "chosen_by": "payer"},
    });
    check(&at_par).unwrap();
    assert_eq!(serde_json::to_value(terms(&at_par)).unwrap(), at_par);
    let mut needless = at_par.clone();
    needless["settlement"]["media"][0]["rate"] =
        json!({"kind": "table", "table": "receivers-rates"});
    assert_eq!(
        check(&needless),
        Err(error(
            "settlement.media[0].rate",
            "every other part converts into money at par, so it has no rate"
        ))
    );
    // Money settles the reckoning unit's part only at a rate.
    let mut missing = json.clone();
    missing["settlement"]["media"] = json!([{"denomination": {"kind": "money"}}]);
    assert_eq!(
        check(&missing),
        Err(error(
            "settlement.media[0].rate",
            "a part in the reckoning unit `tael` is converted into money, so it needs a rate"
        ))
    );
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
            "days of the labour group `adult-man` are converted only at a day rate"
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
fn a_medium_is_money_or_a_good() {
    let cases = [
        (
            json!({"kind": "reckoning-unit", "unit": "tael"}),
            "nothing is paid in the reckoning unit `tael`, since nobody holds it",
        ),
        (
            json!({"kind": "labour", "group": "adult-man"}),
            "nothing is paid in days of the labour group `adult-man`, since days of labour are \
             served (M33)",
        ),
    ];
    for (denomination, message) in cases {
        let json = json!({
            "denomination": {"kind": "good", "good": "rice"},
            "settlement": {"media": [{"denomination": denomination, "rate": {"kind": "table", "table": "receivers-rates"}}], "chosen_by": "payer"},
        });
        assert_eq!(
            check(&json),
            Err(error("settlement.media[0].denomination", message))
        );
    }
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
fn a_row_falls_due_by_a_date_expression_on_presentation_or_never() {
    let mut json = full();
    json["due"] = json!({"kind": "from-start", "days": 365});
    check(&json).unwrap();
    json["due"] = json!({"kind": "from-start", "days": 0});
    assert_eq!(
        check(&json),
        Err(error(
            "due.days",
            "a row falls due after the day it is created, so a due date counted from its start \
             is at least 1 day"
        ))
    );
    json["due"] = json!({"kind": "mark", "mark": "lady-day"});
    assert_eq!(
        check(&json),
        Err(error("due.mark", "there is no mark `lady-day`"))
    );
    json["due"] = json!({"kind": "never"});
    check(&json).unwrap();
    assert_eq!(terms(&json).due, Some(Due::Never));
    assert_eq!(serde_json::to_value(terms(&json)).unwrap(), json);
    json["due"] = json!({"kind": "on-presentation"});
    assert_eq!(
        check(&json),
        Err(error(
            "due",
            "a row due on presentation is presented at a fund, so the terms need `redeemed`"
        ))
    );
    json["due"] = json!({"kind": "never", "days": 3});
    let refused = serde_json::from_value::<ObligationTerms>(json).unwrap_err();
    assert!(
        refused.to_string().contains("unknown field `days`"),
        "{refused}"
    );
}

#[test]
fn the_due_schema_has_a_date_expression_and_two_events() {
    let schema = schemars::schema_for!(Due);
    let alternatives = schema.get("anyOf").unwrap().as_array().unwrap();
    assert_eq!(alternatives.len(), 2);
    assert_eq!(
        alternatives[1]["properties"]["kind"]["enum"],
        json!(["on-presentation", "never"])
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
fn a_claim_is_redeemed_in_its_denomination_when_presented() {
    // A note payable in silver delivered to the bearer is a good owed, so it may have a delivery.
    let mut json = note();
    json["denomination"] = json!({"kind": "good", "good": "silver"});
    json["delivery"] = json!({"place": {"kind": "payer"}});
    check(&json).unwrap();
    let mut json = note();
    json.as_object_mut().unwrap().remove("transferable");
    let cases = [
        (
            json,
            "only a transferable obligation is a claim payable on presentation",
        ),
        (
            {
                let mut json = note();
                json["due"] = json!({"kind": "never"});
                json
            },
            "a claim redeemed at a fund is payable when it is presented, so it is due \
             `on-presentation`",
        ),
        (
            {
                let mut json = note();
                json["components"] = json!([{"share": 1000, "denomination": {"kind": "money"}}]);
                json
            },
            "a claim redeemed at a fund is payable in its denomination, so it has no parts",
        ),
        (
            {
                let mut json = note();
                json["denomination"] = json!({"kind": "reckoning-unit", "unit": "tael"});
                json["settlement"] = json!({"media": [{"denomination": {"kind": "money"}, "rate": {"kind": "table", "table": "receivers-rates"}}], "chosen_by": "payer"});
                json
            },
            "a fund holds money and goods, so a claim it redeems is in one of them, not in the \
             reckoning unit `tael`",
        ),
        (
            {
                let mut json = note();
                json["settlement"] = json!({"media": [{"denomination": {"kind": "good", "good": "rice"}, "rate": {"kind": "table", "table": "receivers-rates"}}], "chosen_by": "payer"});
                json
            },
            "a claim redeemed at a fund is paid in its denomination, so it has no other medium \
             of settlement",
        ),
    ];
    for (json, message) in cases {
        assert_eq!(check(&json), Err(error("redeemed", message)), "{message}");
    }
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

#[test]
fn the_labour_groups_of_terms_are_listed_with_their_fields() {
    let days = |group: &str| json!({"kind": "labour", "group": group});
    let mut json = json!({"denomination": days("man")});
    assert_eq!(
        terms(&json).labour_groups(),
        vec![(
            "denomination.group".to_owned(),
            &Id::try_from("man").unwrap()
        )]
    );
    assert!(!terms(&json).pays_besides_labour());
    json["components"] = json!({
        "switch": "reform",
        "values": {"new": [{"share": 1000, "denomination": {"kind": "money"}, "rate": {"kind": "day-rate", "wage_factor": 1000}}]},
        "default": [{"share": 1000, "denomination": days("man")}],
    });
    let listed: Vec<String> = terms(&json)
        .labour_groups()
        .into_iter()
        .map(|(field, group)| format!("{field}: {group}"))
        .collect();
    assert_eq!(
        listed,
        [
            "denomination.group: man",
            "components.default[0].denomination.group: man"
        ]
    );
    assert!(terms(&json).pays_besides_labour());
    let fixed = json!({
        "denomination": days("man"),
        "components": [{"share": 1000, "denomination": days("man")}],
        "settlement": {"media": [{"denomination": {"kind": "money"}, "rate": {"kind": "day-rate", "per_day": 2}}], "chosen_by": "payer"},
    });
    assert_eq!(terms(&fixed).labour_groups().len(), 2);
    assert_eq!(
        terms(&fixed).labour_groups()[1].0,
        "components[0].denomination.group"
    );
    assert!(terms(&fixed).pays_besides_labour());
    assert!(terms(&full()).labour_groups().is_empty());
}
