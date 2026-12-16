use serde_json::{Value, json};

use super::super::tests::{check, error, full, id, section};
use super::*;

/// `full()` with the term of hire `term` added, given the identifier `t`.
fn with(term: Value) -> Value {
    let mut term = term;
    term["id"] = json!("t");
    if term.get("occupation").is_none() {
        term["occupation"] = json!("baker");
    }
    let mut json = full();
    json["terms_of_hire"].as_array_mut().unwrap().push(term);
    json
}

/// Pay in money at the rates `rates`.
fn pay(rates: Value) -> Value {
    json!({"terms": {"denomination": {"kind": "money"}}, "rates": rates})
}

/// A term of seven years.
fn years() -> Value {
    json!({"kind": "term", "length": {"kind": "years", "years": 7}})
}

fn day() -> Value {
    json!({"kind": "day"})
}

/// Checks each case: a term of hire, the field it is refused in and the message.
fn refused(cases: Vec<(Value, &str, &str)>) {
    for (term, field, message) in cases {
        assert_eq!(
            check(&with(term)),
            Err(error(&format!("terms_of_hire[t]{field}"), message)),
            "{message}"
        );
    }
}

#[test]
fn terms_of_hire_are_read_and_found_by_identifier() {
    let work = section(&full());
    let term = work.term_of_hire(&id("apprenticeship"), "hire").unwrap();
    assert_eq!(term.keep, Some(Keep::Resident));
    assert!(!term.may_leave);
    assert!(term.held);
    assert_eq!(
        term.premium.as_ref().unwrap().years.as_ref().unwrap().get(),
        1
    );
    assert!(matches!(
        term.period.length(),
        Some(Length::Years { years }) if years.get() == 7
    ));
    let spinning = work.term_of_hire(&id("spinning"), "hire").unwrap();
    assert_eq!(spinning.period, Period::Piece {});
    assert_eq!(spinning.period.length(), None);
    let mistress = work.term_of_hire(&id("spinning-mistress"), "hire").unwrap();
    assert!(!mistress.period.length().unwrap().ends());
    assert_eq!(
        work.term_of_hire(&id("ploughman"), "hire").unwrap_err(),
        error("hire", "there is no term of hire `ploughman`")
    );
    // A term with no pay and no attached income is for keep alone.
    check(&with(json!({"period": years(), "keep": "resident"}))).unwrap();
}

#[test]
fn a_term_is_for_a_declared_occupation_and_a_period_that_checks() {
    refused(vec![
        (
            json!({"occupation": "miller", "period": day()}),
            ".occupation",
            "there is no occupation `miller`",
        ),
        (
            json!({"period": {"kind": "term", "length": {"kind": "days", "days": 0}}}),
            ".period.length.days",
            "a term in days is at least 1",
        ),
        (
            json!({"period": {"kind": "retained", "length": {"kind": "years", "years": 0}}}),
            ".period.length.years",
            "a term in years is at least 1",
        ),
        (
            json!({"period": {"kind": "term", "length": {"kind": "marks", "from": "martinmas", "to": "whitsun"}}}),
            ".period.length.to",
            "there is no mark `whitsun`",
        ),
        (
            json!({"period": {"kind": "term", "length": {"kind": "marks", "from": "harvest", "to": "martinmas"}}}),
            ".period.length.from",
            "a term begins and ends on a day, and the mark `harvest` is not one",
        ),
    ]);
    check(&with(
        json!({"period": {"kind": "term", "length": {"kind": "office"}}, "attached": {"kind": "holding", "tenure": "benefice"}}),
    ))
    .unwrap();
}

#[test]
fn pay_is_not_in_days_of_labour_and_has_rates_tried_in_order() {
    refused(vec![
        (
            json!({"period": day(), "pay": {"terms": {"denomination": {"kind": "labour", "group": "man"}}, "rates": [{"amount": 1}]}}),
            ".pay.terms.denomination",
            "pay is paid, and days of labour are served, not paid",
        ),
        (
            json!({"period": day(), "pay": {"terms": {"denomination": {"kind": "good", "good": "bath"}}, "rates": [{"amount": 1}]}}),
            ".pay.terms.denomination.good",
            "`bath` is a flow good, which is used the day it is taken, so nothing is owed or \
             paid in it",
        ),
        (
            json!({"period": day(), "pay": pay(json!([]))}),
            ".pay.rates",
            "the pay gives no rate",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"amount": 2}, {"season": "harvest", "amount": 3}]))}),
            ".pay.rates[0]",
            "a rate without a condition holds on every day, so it can only be the last",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"season": "harvest", "amount": 3}]))}),
            ".pay.rates[0]",
            "the last rate has no condition, so that every day has a rate",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"season": "harvest", "amount": 3}, {"season": "harvest", "amount": 4}, {"amount": 2}]))}),
            ".pay.rates[1]",
            "`rates[0]` applies wherever this rate does, so this one never applies",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"settlement_kinds": ["town", "city"], "amount": 3}, {"settlement_kinds": ["city", "town"], "amount": 4}, {"amount": 2}]))}),
            ".pay.rates[1]",
            "`rates[0]` applies wherever this rate does, so this one never applies",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"season": "harvest", "amount": 3}, {"settlement_kinds": ["town"], "amount": 5}, {"season": "harvest", "settlement_kinds": ["town"], "amount": 4}, {"amount": 2}]))}),
            ".pay.rates[2]",
            "`rates[0]` applies wherever this rate does, so this one never applies",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"season": "lent", "amount": 3}, {"amount": 2}]))}),
            ".pay.rates[0].season",
            "there is no mark `lent`",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"settlement_kinds": ["town", "town"], "amount": 3}, {"amount": 2}]))}),
            ".pay.rates[0].settlement_kinds[1]",
            "`town` is given twice",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"amount": 0}]))}),
            ".pay.rates[0].amount",
            "a rate is at least 1",
        ),
    ]);
    check(&with(json!({"period": day(), "pay": pay(json!([
        {"season": "harvest", "settlement_kinds": ["town"], "amount": 4},
        {"season": "harvest", "amount": 3},
        {"settlement_kinds": ["town", "city"], "amount": 5},
        {"amount": 2},
    ]))})))
    .unwrap();
}

#[test]
fn a_term_says_when_its_pay_is_paid_and_how_much_is_paid_short() {
    let paid = |period: Value, paid: Option<Value>, short: Option<u32>| {
        let mut pay = pay(json!([{"amount": 2}]));
        if let Some(paid) = paid {
            pay["paid"] = paid;
        }
        if let Some(short) = short {
            pay["short"] = json!(short);
        }
        json!({"period": period, "pay": pay})
    };
    let life = json!({"kind": "retained", "length": {"kind": "life"}});
    let lady_day = json!({"kind": "mark", "mark": "lady-day"});
    check(&with(paid(life.clone(), Some(lady_day.clone()), Some(999)))).unwrap();
    check(&with(paid(years(), None, None))).unwrap();
    refused(vec![
        (
            paid(day(), Some(lady_day), None),
            ".pay.paid",
            "pay by the day or the piece is paid at the end of the day or the week, so it has \
             no days of its own",
        ),
        (
            paid(life, None, None),
            ".pay.paid",
            "a term for life has no end at which to pay, so it gives the days its pay is paid",
        ),
        (
            paid(years(), Some(json!({"kind": "mark", "mark": "lent"})), None),
            ".pay.paid.mark",
            "there is no mark `lent`",
        ),
        (
            paid(day(), None, Some(0)),
            ".pay.short",
            "a share paid short is at least 1",
        ),
        (
            paid(day(), None, Some(1000)),
            ".pay.short",
            "1000 is too large for a share paid short, which is at most 999",
        ),
    ]);
}

#[test]
fn what_belongs_to_a_term_is_refused_by_the_day_or_the_piece() {
    let by_the_day = |field: &str, value: Value| {
        let mut term = json!({"period": day(), "pay": pay(json!([{"amount": 2}]))});
        term[field] = value;
        term
    };
    let message = |what: &str| {
        format!("{what} belongs to a term, and the worker is hired by the day or the piece")
    };
    let cases = [
        (
            "keep",
            json!("resident"),
            "living in the employer's household",
        ),
        (
            "advance",
            json!({"share": 100, "to": "worker"}),
            "an advance",
        ),
        ("held", json!(true), "pay held until the worker leaves"),
        (
            "days_off",
            json!({"kind": "mark", "mark": "lady-day"}),
            "days off",
        ),
        ("may_leave", json!(false), "staying to the end"),
        ("status", json!("apprenticed"), "a status held for the term"),
    ];
    for (field, value, what) in cases {
        assert_eq!(
            check(&with(by_the_day(field, value))),
            Err(error(&format!("terms_of_hire[t].{field}"), &message(what))),
            "{field}"
        );
    }
    assert_eq!(
        check(&with(
            json!({"period": {"kind": "piece"}, "attached": {"kind": "holding", "tenure": "glebe"}})
        )),
        Err(error(
            "terms_of_hire[t].attached",
            &message("an attached income")
        ))
    );
    assert_eq!(
        check(&with(json!({"period": day(), "premium": {"amount": 10}}))),
        Err(error(
            "terms_of_hire[t].premium",
            "a premium buys a term, and the worker is hired by the day or the piece"
        ))
    );
    // A day labourer may eat at the employer's table.
    check(&with(by_the_day("keep", json!("table")))).unwrap();
}

#[test]
fn an_advance_deductions_and_held_pay_need_pay() {
    let attached = json!({"kind": "fund", "actor": "guild", "fund": "chest"});
    refused(vec![
        (
            json!({"period": years(), "pay": pay(json!([{"amount": 2}])), "attached": attached}),
            ".attached",
            "an attached income is in place of pay, and the term has pay",
        ),
        (
            json!({"period": years(), "advance": {"share": 100, "to": "supplier"}}),
            ".advance",
            "an advance is a share of the pay, and the term has none",
        ),
        (
            json!({"period": years(), "pay": pay(json!([{"amount": 2}])), "advance": {"share": 0, "to": "worker"}}),
            ".advance.share",
            "a share of the pay is at least 1",
        ),
        (
            json!({"period": years(), "pay": pay(json!([{"amount": 2}])), "advance": {"share": 1001, "to": "worker"}}),
            ".advance.share",
            "1001 is too large for a share in thousandths, which is at most 1000",
        ),
        (
            json!({"period": years(), "held": true}),
            ".held",
            "the employer holds the pay, and the term has none",
        ),
        (
            json!({"period": day(), "deductions": [{"good": "bread", "quantity": 1}]}),
            ".deductions",
            "goods are deducted from the pay, and the term has none",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"amount": 2}])), "deductions": [{"good": "bath", "quantity": 1}]}),
            ".deductions[0].good",
            "`bath` is a flow good, which has a fee but no market price to deduct",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"amount": 2}])), "deductions": [{"good": "ale", "quantity": 1}]}),
            ".deductions[0].good",
            "there is no good `ale`",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"amount": 2}])), "deductions": [{"good": "bread", "quantity": 1}, {"good": "bread", "quantity": 2}]}),
            ".deductions[1].good",
            "`bread` is deducted twice",
        ),
        (
            json!({"period": day(), "pay": pay(json!([{"amount": 2}])), "deductions": [{"good": "bread", "quantity": 0}]}),
            ".deductions[0].quantity",
            "a quantity is at least 1",
        ),
    ]);
}

#[test]
fn a_premium_buys_off_fewer_years_than_a_term_in_years() {
    let premium = |period: Value, premium: Value| json!({"period": period, "premium": premium});
    let days = json!({"kind": "term", "length": {"kind": "days", "days": 300}});
    check(&with(premium(days.clone(), json!({"amount": 10})))).unwrap();
    refused(vec![
        (
            premium(years(), json!({"amount": 0})),
            ".premium.amount",
            "a premium is at least 1",
        ),
        (
            premium(years(), json!({"amount": 10, "years": 0})),
            ".premium.years",
            "the years bought off is at least 1",
        ),
        (
            premium(days, json!({"amount": 10, "years": 1})),
            ".premium.years",
            "a premium buys off years of a term in years, and the term is not one",
        ),
        (
            premium(years(), json!({"amount": 10, "years": 7})),
            ".premium.years",
            "the premium buys off 7 years of a term of 7, which leaves none to serve",
        ),
    ]);
}

#[test]
fn days_off_and_a_status_for_the_term_check() {
    refused(vec![
        (
            json!({"period": years(), "days_off": {"kind": "mark", "mark": "lent"}}),
            ".days_off.mark",
            "there is no mark `lent`",
        ),
        (
            json!({"period": years(), "status": "journeyman"}),
            ".status",
            "there is no status `journeyman`",
        ),
        (
            json!({"period": years(), "status": "slave"}),
            ".status",
            "`slave` is bondable, and a person holds a bondable status only under a bond",
        ),
    ]);
}

#[test]
fn a_maximum_limits_some_rate_of_the_pay() {
    let maximum = |rates: Value, maximum: Value| json!({"period": day(), "pay": pay(rates), "maximum": maximum});
    refused(vec![
        (
            json!({"period": day(), "maximum": {"amount": 2, "share": 500}}),
            ".maximum",
            "a maximum limits the pay, and the term has none",
        ),
        (
            maximum(
                json!([{"amount": 3}]),
                json!({"when": {"switch": "reform", "values": ["new"]}, "amount": 2, "share": 500}),
            ),
            ".maximum.when.switch",
            "there is no switch `reform`",
        ),
        (
            maximum(json!([{"amount": 3}]), json!({"amount": 0, "share": 500})),
            ".maximum.amount",
            "a maximum is at least 1",
        ),
        (
            maximum(
                json!([{"season": "harvest", "amount": 3}, {"amount": 2}]),
                json!({"amount": 3, "share": 500}),
            ),
            ".maximum.amount",
            "no rate is above 3, so the maximum changes nothing",
        ),
        (
            maximum(json!([{"amount": 3}]), json!({"amount": 2, "share": 0})),
            ".maximum.share",
            "a share of hirings is at least 1",
        ),
        (
            maximum(json!([{"amount": 3}]), json!({"amount": 2, "share": 1001})),
            ".maximum.share",
            "1001 is too large for a share in thousandths, which is at most 1000",
        ),
    ]);
}

#[test]
fn a_post_filled_by_hire_has_an_occupation_with_a_term_of_hire() {
    let mut json = full();
    json["terms_of_hire"] = json!([]);
    json["establishments"] = json!([{
        "id": "bakery",
        "working_capital": 2,
        "posts": [{"occupation": "baker", "number": {"kind": "fixed", "count": 1}, "sources": ["household", "hire"]}],
    }]);
    assert_eq!(
        check(&json),
        Err(error(
            "establishments[bakery].posts[0].sources[1]",
            "the post is filled by hire, and `baker` has no term of hire"
        ))
    );
}
