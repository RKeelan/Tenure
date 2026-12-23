use serde_json::{Value, json};

use super::super::tests::{check, error, full, id, section};
use super::*;

/// `full()` with its first labour obligation, `boon-work`, changed by `change`.
fn changed(change: &dyn Fn(&mut Value)) -> Value {
    let mut json = full();
    change(&mut json["labour_obligations"][0]);
    json
}

/// A change to a labour obligation.
type Change<'a> = &'a dyn Fn(&mut Value);

/// Checks each case: a change to `boon-work`, the field it is refused in and the message.
fn refused(cases: Vec<(Change<'_>, &str, &str)>) {
    for (change, field, message) in cases {
        assert_eq!(
            check(&changed(change)),
            Err(error(
                &format!("labour_obligations[boon-work]{field}"),
                message
            )),
            "{message}"
        );
    }
}

/// Terms in days of the labour group `man`.
fn days() -> Value {
    json!({"denomination": {"kind": "labour", "group": "man"}})
}

#[test]
fn a_labour_obligation_is_read_and_takes_every_kind_of_each_field() {
    let work = section(&full());
    let boon = work.labour_obligation(&id("boon-work"), "o").unwrap();
    assert_eq!(boon.base, LabourBase::Household {});
    assert_eq!(boon.creditor, Creditor::Household {});
    assert!(boon.substitute && boon.proceeds_hire);
    let carrying = work.labour_obligation(&id("carrying"), "o").unwrap();
    assert_eq!(
        carrying.base,
        LabourBase::Holding {
            by: Some(Measure::Area),
            unit: Some(Number::from(40000))
        }
    );
    assert_eq!(
        work.labour_obligation(&id("watch"), "o").unwrap_err(),
        error("o", "there is no labour obligation `watch`")
    );
    let kinds: Vec<(&str, Value)> = vec![
        ("source", json!({"kind": "residence", "actor_kind": "town"})),
        ("source", json!({"kind": "body", "actor_kind": "village"})),
        ("source", json!({"kind": "holding", "tenure": "villeinage"})),
        ("source", json!({"kind": "transition"})),
        (
            "source",
            json!({"kind": "loan", "loan": "advance-on-wages"}),
        ),
        ("source", json!({"kind": "grant", "actor": "lord"})),
        ("base", json!({"kind": "person"})),
        ("base", json!({"kind": "holding"})),
        (
            "base",
            json!({"kind": "holding", "by": "frontage", "unit": 10}),
        ),
        ("base", json!({"kind": "capital", "good": "ox"})),
        ("base", json!({"kind": "community", "allot": "rotation"})),
        ("base", json!({"kind": "community", "allot": "adult-men"})),
        ("creditor", json!({"kind": "actor", "actor_kind": "town"})),
        ("creditor", json!({"kind": "office", "office": "constable"})),
        ("use", json!({"kind": "holding"})),
        (
            "use",
            json!({"kind": "work", "work": "town-wall", "upkeep": true}),
        ),
        ("use", json!({"kind": "office", "office": "watch"})),
        ("use", json!({"kind": "leg", "leg_kind": "road"})),
        ("use", json!({"kind": "armed-service"})),
        ("amount", json!({"kind": "turn", "days": 1, "every": 1})),
        ("amount", json!({"kind": "need", "cap": 10_000})),
        (
            "amount",
            json!({"kind": "extraordinary", "chance": 1000, "days": 40_000}),
        ),
    ];
    for (field, kind) in kinds {
        // A use elsewhere is given to `carrying`, since the bakery's post is filled from
        // `boon-work`.
        let at = usize::from(field == "use");
        let mut json = full();
        json["labour_obligations"][at][field] = kind.clone();
        check(&json).unwrap_or_else(|error| panic!("{kind}: {error:?}"));
        assert_eq!(serde_json::to_value(section(&json)).unwrap(), json);
    }
    let member = changed(&|obligation| {
        obligation["source"] = json!({"kind": "body", "actor_kind": "village"});
        obligation["base"] = json!({"kind": "member"});
    });
    check(&member).unwrap();
}

#[test]
fn a_standing_rule_on_a_status_reads_a_key_that_a_status_gives() {
    refused(vec![(
        &|obligation| obligation["source"]["key"] = json!("tallage"),
        ".source.key",
        "no status gives the key `tallage`",
    )]);
}

#[test]
fn an_obligation_that_arises_from_a_transition_is_named_by_one() {
    let mut json = full();
    json["labour_obligations"][1]["source"] = json!({"kind": "transition"});
    assert_eq!(
        check(&json),
        Err(error(
            "labour_obligations[carrying].source",
            "the obligation arises from a transition, and no transition names it as its `labour`"
        ))
    );
}

#[test]
fn a_base_has_its_measure_and_unit_and_names_a_head_of_capital() {
    refused(vec![
        (
            &|obligation| obligation["base"] = json!({"kind": "holding", "by": "area"}),
            ".base.unit",
            "a holding measured by its area, assessment or frontage gives the size of a unit",
        ),
        (
            &|obligation| obligation["base"] = json!({"kind": "holding", "unit": 100}),
            ".base.unit",
            "each holding is one unit, so there is no unit of a measure",
        ),
        (
            &|obligation| {
                obligation["base"] = json!({"kind": "holding", "by": "assessment", "unit": 0});
            },
            ".base.unit",
            "a unit of a measure is at least 1",
        ),
        (
            &|obligation| obligation["base"] = json!({"kind": "capital", "good": "horse"}),
            ".base.good",
            "there is no good `horse`",
        ),
        (
            &|obligation| obligation["base"] = json!({"kind": "capital", "good": "bath"}),
            ".base.good",
            "`bath` is a flow good, which is never stocked, so no one has a head of it",
        ),
        (
            &|obligation| obligation["base"] = json!({"kind": "capital", "good": "wheat"}),
            ".base.good",
            "a head of capital is counted, and `wheat` is not counted in items",
        ),
        (
            &|obligation| obligation["base"] = json!({"kind": "member"}),
            ".base",
            "each member of a body owes it, so it arises from membership of a body",
        ),
    ]);
}

#[test]
fn a_use_at_an_establishment_names_a_declared_kind() {
    let mut json = full();
    json["labour_obligations"][1]["use"] =
        json!({"kind": "establishment", "establishment_kind": "mill"});
    assert_eq!(
        check(&json),
        Err(error(
            "labour_obligations[carrying].use.establishment_kind",
            "there is no kind of establishment `mill`"
        ))
    );
}

#[test]
fn an_amount_is_within_its_bounds_under_every_value_of_its_switch() {
    refused(vec![
        (
            &|obligation| obligation["amount"]["values"]["enacted"]["days"] = json!(0),
            ".amount.values.enacted.days",
            "a number of days is at least 1",
        ),
        (
            &|obligation| obligation["amount"]["default"]["days"] = json!(0),
            ".amount.default.days",
            "a turn is at least 1",
        ),
        (
            &|obligation| obligation["amount"]["default"]["every"] = json!(1),
            ".amount.default.every",
            "a turn starts no sooner than the last one ends, so `every` is at least the days of \
             a turn",
        ),
        (
            &|obligation| obligation["amount"] = json!({"kind": "need", "cap": 0}),
            ".amount.cap",
            "a cap is at least 1",
        ),
        (
            &|obligation| {
                obligation["amount"] = json!({"kind": "extraordinary", "chance": 0, "days": 1});
            },
            ".amount.chance",
            "a chance is at least 1",
        ),
        (
            &|obligation| {
                obligation["amount"] = json!({"kind": "extraordinary", "chance": 1001, "days": 1});
            },
            ".amount.chance",
            "1001 is too large for a chance in thousandths, which is at most 1000",
        ),
        (
            &|obligation| {
                obligation["amount"] = json!({"kind": "extraordinary", "chance": 10, "days": 0});
            },
            ".amount.days",
            "a number of days is at least 1",
        ),
        (
            &|obligation| obligation["amount"]["switch"] = json!("dearth"),
            ".amount.switch",
            "there is no switch `dearth`",
        ),
        (
            &|obligation| obligation["when"] = json!({"switch": "statute", "values": ["repealed"]}),
            ".when.values[0]",
            "`repealed` is not a value of the switch `statute`",
        ),
    ]);
}

#[test]
fn the_terms_are_in_days_of_a_declared_labour_group() {
    refused(vec![
        (
            &|obligation| obligation["terms"] = json!({"denomination": {"kind": "money"}}),
            ".terms.denomination",
            "a labour obligation is owed in days of labour, not in money",
        ),
        (
            &|obligation| obligation["terms"]["denomination"]["group"] = json!("girl"),
            ".terms.denomination.group",
            "there is no labour group `girl`",
        ),
        (
            &|obligation| {
                obligation["terms"]["components"] = json!([
                    {"share": 500, "denomination": {"kind": "labour", "group": "man"}},
                    {"share": 500, "denomination": {"kind": "labour", "group": "woman"}},
                ]);
            },
            ".terms.components[1].rate",
            "the part is in days of the labour group `woman`, not the obligation's \
             denomination, so it needs a rate",
        ),
        (
            &|obligation| {
                obligation["terms"]["settlement"]["media"][0]["rate"] =
                    json!({"kind": "market", "factor": 1000});
            },
            ".terms.settlement.media[0].rate",
            "days of the labour group `man` are converted only at a day rate",
        ),
        (
            &|obligation| {
                obligation["terms"]["settlement"]["media"][0] = json!({
                    "denomination": {"kind": "good", "good": "bread"},
                    "rate": {"kind": "day-rate", "wage_factor": 800},
                });
            },
            ".terms.settlement.media[0].rate.wage_factor",
            "a share of the day wage is a sum of money, so it converts into money, not the good \
             `bread`",
        ),
    ]);
    // A part of the days commuted wholly under a switch names its group too.
    let commuted = changed(&|obligation| {
        obligation["terms"]["components"] = json!({
            "switch": "statute",
            "values": {"enacted": [{"share": 1000, "denomination": {"kind": "money"}, "rate": {"kind": "day-rate", "per_day": 2}}]},
            "default": [{"share": 1000, "denomination": {"kind": "labour", "group": "man"}}],
        });
    });
    check(&commuted).unwrap();
    let mut girls = commuted;
    girls["labour_obligations"][0]["terms"]["denomination"]["group"] = json!("girl");
    girls["labour_obligations"][0]["terms"]["components"]["default"][0]["denomination"]["group"] =
        json!("girl");
    assert_eq!(
        check(&girls),
        Err(error(
            "labour_obligations[boon-work].terms.denomination.group",
            "there is no labour group `girl`"
        ))
    );
}

#[test]
fn proceeds_are_spent_on_hire_only_where_something_is_paid_in_place_of_the_days() {
    refused(vec![(
        &|obligation| obligation["terms"] = days(),
        ".proceeds_hire",
        "nothing is paid in place of the days, so there are no proceeds to spend on hire",
    )]);
    let mut json = full();
    json["labour_obligations"][1]["substitute"] = json!(true);
    check(&json).unwrap();
}

#[test]
fn a_post_filled_from_owed_labour_has_an_obligation_used_at_its_kind() {
    let mut json = full();
    json["labour_obligations"][0]["use"] = json!({"kind": "holding"});
    assert_eq!(
        check(&json),
        Err(error(
            "establishments[bakery].posts[0].sources[2]",
            "the post is filled from owed labour, and no labour obligation that owes days is used \
             at `bakery`"
        ))
    );
    json["labour_obligations"][2]["use"] =
        json!({"kind": "establishment", "establishment_kind": "bakery"});
    assert_eq!(
        check(&json),
        Err(error(
            "establishments[bakery].posts[0].sources[2]",
            "the post is filled from owed labour, and no labour obligation that owes days is used \
             at `bakery`"
        ))
    );
}

#[test]
fn a_duty_of_keep_is_not_named_where_days_are_needed() {
    let work = section(&full());
    let markets: MarketsSection = serde_json::from_value(json!({
        "groups": [],
        "market_rule": {"damping": 100, "step": 50, "carry_over": 60, "days": 30},
        "consignments": [{
            "id": "tithe-corn",
            "actor_kind": "manor",
            "fund": "barn",
            "good": "wheat",
            "origin": {"kind": "store", "store_kind": "barn"},
            "destination": {"kind": "store", "store_kind": "granary"},
            "quantity": {"kind": "share", "share": 1000},
            "trips": 2,
            "carrier": {"kind": "owed", "obligation": "stud"},
        }],
    }))
    .unwrap();
    assert_eq!(
        work.resolve_markets(&markets),
        Err(error(
            "consignments[tithe-corn].carrier.obligation",
            "the labour obligation `stud` is a duty of keep, which owes no days"
        ))
    );
    let society: SocietySection = serde_json::from_value(json!({
        "dimensions": [],
        "statuses": [],
        "classes": [],
        "scale": [{"share": 1000}],
        "bonds": [{"id": "b", "status": "s", "entry": [{"kind": "sentence"}], "apart": {"labour": "stud"}}],
    }))
    .unwrap();
    assert_eq!(
        work.resolve_society(&society),
        Err(error(
            "bonds[b].apart.labour",
            "the labour obligation `stud` is a duty of keep, which owes no days"
        ))
    );
}

#[test]
fn the_labour_obligations_that_goods_markets_and_society_name_resolve_against_the_section() {
    let work = section(&full());
    let goods = |duty: &str| -> GoodsSection {
        serde_json::from_value(json!({
            "goods": [],
            "restrictions": [{
                "id": "carters",
                "goods": ["wheat"],
                "act": "carry",
                "place": {"kind": "leg", "leg_kind": "road"},
                "favoured": [{"kind": "status", "status": "villein"}],
                "others": {"kind": "shut-out"},
                "duty": duty,
            }],
        }))
        .unwrap()
    };
    work.resolve_goods(&goods("carrying")).unwrap();
    assert_eq!(
        work.resolve_goods(&goods("cartage")),
        Err(error(
            "restrictions[carters].duty",
            "there is no labour obligation `cartage`"
        ))
    );

    let markets = |obligation: &str| -> MarketsSection {
        serde_json::from_value(json!({
            "groups": [],
            "market_rule": {"damping": 100, "step": 50, "carry_over": 60, "days": 30},
            "consignments": [{
                "id": "tithe-corn",
                "actor_kind": "manor",
                "fund": "barn",
                "good": "wheat",
                "origin": {"kind": "store", "store_kind": "barn"},
                "destination": {"kind": "store", "store_kind": "granary"},
                "quantity": {"kind": "share", "share": 1000},
                "trips": 2,
                "carrier": {"kind": "owed", "obligation": obligation},
            }],
        }))
        .unwrap()
    };
    work.resolve_markets(&markets("carrying")).unwrap();
    let field = "consignments[tithe-corn].carrier.obligation";
    assert_eq!(
        work.resolve_markets(&markets("cartage")),
        Err(error(field, "there is no labour obligation `cartage`"))
    );
    assert_eq!(
        work.resolve_markets(&markets("boon-work")),
        Err(error(
            field,
            "the labour obligation `boon-work` is not used for the carriage of consignments"
        ))
    );

    let society = |json: Value| -> SocietySection {
        let mut society =
            json!({"dimensions": [], "statuses": [], "classes": [], "scale": [{"share": 1000}]});
        society
            .as_object_mut()
            .unwrap()
            .extend(json.as_object().unwrap().clone());
        serde_json::from_value(society).unwrap()
    };
    let apart = |labour: &str| {
        society(json!({"bonds": [{
            "id": "b",
            "status": "s",
            "entry": [{"kind": "sentence"}],
            "apart": {"labour": labour},
        }]}))
    };
    let transition = |labour: &[&str]| {
        society(json!({"transitions": [{
            "id": "t",
            "from": "a",
            "to": "b",
            "prompt": {"kind": "rate", "rate": 10},
            "labour": labour,
        }]}))
    };
    work.resolve_society(&apart("boon-work")).unwrap();
    assert_eq!(
        work.resolve_society(&apart("carrying")),
        Err(error(
            "bonds[b].apart.labour",
            "a household apart owes its master days, and the labour obligation `carrying` is \
             not owed to a household"
        ))
    );
    assert_eq!(
        work.resolve_society(&apart("cartage")),
        Err(error(
            "bonds[b].apart.labour",
            "there is no labour obligation `cartage`"
        ))
    );
    assert_eq!(
        work.resolve_society(&transition(&["cartage"])),
        Err(error(
            "transitions[t].labour[0]",
            "there is no labour obligation `cartage`"
        ))
    );
    assert_eq!(
        work.resolve_society(&transition(&["boon-work"])),
        Err(error(
            "transitions[t].labour[0]",
            "the labour obligation `boon-work` does not arise from a transition"
        ))
    );
    let mut freed = full();
    freed["labour_obligations"][0]["source"] = json!({"kind": "transition"});
    section(&freed)
        .resolve_society(&transition(&["boon-work"]))
        .unwrap();

    // A freed man owes a man's days and a freed woman a woman's, and nobody owes both.
    let mut womens = freed["labour_obligations"][0].clone();
    womens["id"] = json!("womens-work");
    womens["terms"]["denomination"]["group"] = json!("woman");
    freed["labour_obligations"]
        .as_array_mut()
        .unwrap()
        .push(womens);
    section(&freed)
        .resolve_society(&transition(&["boon-work", "womens-work"]))
        .unwrap();
    let last = freed["labour_obligations"].as_array().unwrap().len() - 1;
    let both = Err(error(
        "transitions[t].labour[1]",
        "one person would owe both `boon-work` and `womens-work`: the labour obligations of a \
         transition are each in days of a different labour group",
    ));
    let mut mens = freed.clone();
    mens["labour_obligations"][last]["terms"]["denomination"]["group"] = json!("man");
    assert_eq!(
        section(&mens).resolve_society(&transition(&["boon-work", "womens-work"])),
        both
    );
    // A duty of keep is of no labour group, so it falls on men and women alike.
    freed["labour_obligations"][last] = json!({
        "id": "womens-work",
        "source": {"kind": "transition"},
        "base": {"kind": "household"},
        "creditor": {"kind": "household"},
        "use": freed["labour_obligations"][0]["use"],
        "keep": {"good": "horse", "heads": 1},
    });
    assert_eq!(
        section(&freed).resolve_society(&transition(&["boon-work", "womens-work"])),
        both
    );
}

#[test]
fn the_kinds_of_store_and_leg_that_labour_obligations_name_resolve_against_markets() {
    let markets: MarketsSection = serde_json::from_value(json!({
        "groups": [],
        "market_rule": {"damping": 100, "step": 50, "carry_over": 60, "days": 30},
        "stores": [{"id": "granary", "attached": [{"kind": "building"}], "capacity": 1000}],
        "legs": {"fielded": 250, "kinds": [{"id": "road"}]},
    }))
    .unwrap();
    let with = |change: &dyn Fn(&mut Value)| section(&changed(change));
    with(&|_| {}).resolve_against_markets(&markets).unwrap();
    let delivered = with(&|obligation| {
        obligation["terms"]["settlement"]["media"][0] = json!({
            "denomination": {"kind": "good", "good": "bread"},
            "rate": {"kind": "day-rate", "per_day": 2},
        });
        obligation["terms"]["delivery"] = json!({"place": {"kind": "store", "store_kind": "barn"}});
    });
    assert_eq!(
        delivered.resolve_against_markets(&markets),
        Err(error(
            "labour_obligations[boon-work].terms.delivery.place.store_kind",
            "there is no kind of store `barn`"
        ))
    );
    let relay = with(&|obligation| obligation["use"] = json!({"kind": "leg", "leg_kind": "river"}));
    assert_eq!(
        relay.resolve_against_markets(&markets),
        Err(error(
            "labour_obligations[boon-work].use.leg_kind",
            "there is no kind of leg `river`"
        ))
    );
    with(&|obligation| obligation["use"] = json!({"kind": "leg", "leg_kind": "road"}))
        .resolve_against_markets(&markets)
        .unwrap();
}

/// `full()` with its labour obligation at `at` changed by `change`, checked.
fn checked_at(at: usize, change: &dyn Fn(&mut Value)) -> Result<(), FieldError> {
    let mut json = full();
    change(&mut json["labour_obligations"][at]);
    check(&json)
}

#[test]
fn capital_serves_with_the_persons_in_counted_heads() {
    refused(vec![
        (
            &|obligation| obligation["with"][0]["good"] = json!("wheat"),
            ".with[0].good",
            "a head of capital is counted, and `wheat` is not counted in items",
        ),
        (
            &|obligation| obligation["with"][0]["good"] = json!("cart"),
            ".with[0].good",
            "there is no good `cart`",
        ),
        (
            &|obligation| obligation["with"][0]["number"] = json!(0),
            ".with[0].number",
            "a number of heads is at least 1",
        ),
        (
            &|obligation| {
                obligation["with"] =
                    json!([{"good": "ox", "number": 2}, {"good": "ox", "number": 1}]);
            },
            ".with[1].good",
            "`ox` is given twice",
        ),
    ]);
}

#[test]
fn an_obligation_of_hours_gives_an_amount_and_terms() {
    refused(vec![
        (
            &|obligation| {
                obligation.as_object_mut().unwrap().remove("amount");
            },
            ".amount",
            "the obligation owes hours, so it gives how many",
        ),
        (
            &|obligation| {
                obligation.as_object_mut().unwrap().remove("terms");
            },
            ".terms",
            "the obligation owes days of labour, so it gives the terms of its rows",
        ),
    ]);
}

#[test]
fn a_duty_of_keep_is_owed_in_place_of_hours() {
    let work = section(&full());
    let stud = work.labour_obligation(&id("stud"), "o").unwrap();
    assert_eq!(stud.keep.as_ref().unwrap().relief[0].as_str(), "heriot");
    let cases: Vec<(&str, Value, &str)> = vec![
        ("amount", json!({"kind": "task"}), "an amount of days"),
        (
            "with",
            json!([{"good": "ox", "number": 1}]),
            "capital that serves",
        ),
        ("calls", json!({"season": "harvest"}), "days to call"),
        ("terms", days(), "rows of days"),
        ("substitute", json!(true), "substitute"),
        ("proceeds_hire", json!(true), "proceeds to spend on hire"),
        (
            "during",
            json!({"kind": "fare", "per_day": 1}),
            "ration or fare",
        ),
    ];
    for (field, value, what) in cases {
        assert_eq!(
            checked_at(2, &|obligation| obligation[field] = value.clone()),
            Err(error(
                &format!("labour_obligations[stud].{field}"),
                &format!("the obligation is a duty of keep in place of hours, so it has no {what}")
            )),
            "{field}"
        );
    }
    let keep_cases: Vec<(Value, &str, &str)> = vec![
        (
            json!({"good": "bath", "heads": 1}),
            "keep.good",
            "`bath` is a flow good, which is never stocked, so no one has a head of it",
        ),
        (
            json!({"good": "ox", "heads": 0}),
            "keep.heads",
            "a number of heads is at least 1",
        ),
        (
            json!({"good": "ox", "heads": 1, "relief": ["heriot", "heriot"]}),
            "keep.relief[1]",
            "`heriot` is given twice",
        ),
    ];
    for (keep, field, message) in keep_cases {
        assert_eq!(
            checked_at(2, &|obligation| obligation["keep"] = keep.clone()),
            Err(error(&format!("labour_obligations[stud].{field}"), message)),
            "{message}"
        );
    }
}

#[test]
fn calls_give_a_condition_on_declared_marks() {
    refused(vec![
        (
            &|obligation| obligation["calls"] = json!({}),
            ".calls",
            "it gives no condition on the days",
        ),
        (
            &|obligation| obligation["calls"]["season"] = json!("lent"),
            ".calls.season",
            "there is no mark `lent`",
        ),
        (
            &|obligation| obligation["calls"]["not_on"] = json!(["martinmas", "lent"]),
            ".calls.not_on[1]",
            "there is no mark `lent`",
        ),
        (
            &|obligation| obligation["calls"]["not_on"] = json!(["martinmas", "martinmas"]),
            ".calls.not_on[1]",
            "`martinmas` is given twice",
        ),
        (
            &|obligation| obligation["calls"]["task_dates"] = json!(true),
            ".calls.task_dates",
            "the days are called on the task's own dates in place of a season, and a season is \
             given",
        ),
        (
            &|obligation| obligation["calls"] = json!({"task_dates": true}),
            ".calls.task_dates",
            "only what a task needs is called on the task's own dates, and the amount is not what \
             a task needs under every value of its switch",
        ),
    ]);
    let mut json = full();
    json["labour_obligations"][1]["amount"] = json!({"switch": "statute", "values": {"enacted": {"kind": "task"}}, "default": {"kind": "need", "cap": 5}});
    assert_eq!(
        check(&json),
        Err(error(
            "labour_obligations[carrying].calls.task_dates",
            "only what a task needs is called on the task's own dates, and the amount is not what \
             a task needs under every value of its switch"
        ))
    );
    json["labour_obligations"][1]["amount"]["default"] = json!({"kind": "task"});
    check(&json).unwrap();
}

#[test]
fn exemptions_name_declared_statuses_and_classes_bounds_and_a_rate_below_the_whole() {
    let exemption = |by: Value| json!([{"by": by}]);
    refused(vec![
        (
            &|obligation| {
                obligation["exemptions"] = exemption(json!({"kind": "status", "status": "baron"}))
            },
            ".exemptions[0].by.status",
            "there is no status `baron`",
        ),
        (
            &|obligation| {
                obligation["exemptions"] = exemption(json!({"kind": "class", "class": "gentry"}))
            },
            ".exemptions[0].by.class",
            "there is no class `gentry`",
        ),
        (
            &|obligation| obligation["exemptions"] = exemption(json!({"kind": "age", "age": {}})),
            ".exemptions[0].by.age",
            "it gives no bound",
        ),
        (
            &|obligation| {
                obligation["exemptions"] =
                    exemption(json!({"kind": "household", "members": {"at_least": 2, "below": 2}}));
            },
            ".exemptions[0].by.members.below",
            "no value is both at least the lower bound and below the upper",
        ),
        (
            &|obligation| {
                obligation["exemptions"] = json!([
                    {"by": {"kind": "owed-elsewhere"}},
                    {"by": {"kind": "owed-elsewhere"}, "rate": 500},
                ]);
            },
            ".exemptions[1].by",
            "an earlier exemption applies to some of the same persons",
        ),
        (
            &|obligation| obligation["exemptions"][1]["rate"] = json!(0),
            ".exemptions[1].rate",
            "a reduced rate is at least 1",
        ),
        (
            &|obligation| obligation["exemptions"][1]["rate"] = json!(1000),
            ".exemptions[1].rate",
            "1000 is too large for a reduced rate, which is at most 999",
        ),
    ]);
}

#[test]
fn those_who_serve_are_given_a_ration_a_fare_below_the_wage_or_an_official_rate() {
    refused(vec![
        (
            &|obligation| obligation["during"]["per_day"] = json!(2400),
            ".during.per_day",
            "a fare is below the wage, and the reference day wage of `man` is 2400",
        ),
        (
            &|obligation| obligation["during"]["per_day"] = json!(0),
            ".during.per_day",
            "a fare is at least 1, not 0",
        ),
        (
            &|obligation| obligation["during"] = json!({"kind": "official-rate", "mode": "cart"}),
            ".during",
            "an official rate is paid for carriage, and the obligation is not used for carriage",
        ),
        (
            &|obligation| obligation["during"] = json!({"kind": "ration", "goods": []}),
            ".during.goods",
            "the ration has no good",
        ),
        (
            &|obligation| {
                obligation["during"] =
                    json!({"kind": "ration", "goods": [{"good": "bath", "quantity": 1}]});
            },
            ".during.goods[0].good",
            "`bath` is a flow good, which is never stocked, so there is none to give",
        ),
        (
            &|obligation| {
                obligation["during"] =
                    json!({"kind": "ration", "goods": [{"good": "beer", "quantity": 1}]});
            },
            ".during.goods[0].good",
            "there is no good `beer`",
        ),
        (
            &|obligation| {
                obligation["during"] = json!({"kind": "ration", "goods": [{"good": "bread", "quantity": 1}, {"good": "bread", "quantity": 2}]});
            },
            ".during.goods[1].good",
            "`bread` is given twice",
        ),
        (
            &|obligation| {
                obligation["during"] =
                    json!({"kind": "ration", "goods": [{"good": "bread", "quantity": 0}]});
            },
            ".during.goods[0].quantity",
            "a quantity is at least 1",
        ),
    ]);
    checked_at(1, &|obligation| {
        obligation["during"] = json!({"kind": "official-rate", "mode": "cart"});
    })
    .unwrap();
}

#[test]
fn only_a_holding_is_forfeit() {
    refused(vec![(
        &|obligation| obligation["default"] = json!({"kind": "forfeit"}),
        ".default",
        "only a holding can be forfeit, and the obligation does not arise from one",
    )]);
}

#[test]
fn the_mode_whose_official_rate_is_paid_resolves_against_markets() {
    let markets: MarketsSection = serde_json::from_value(json!({
        "groups": [],
        "market_rule": {"damping": 100, "step": 50, "carry_over": 60, "days": 30},
        "carriage": {
            "walking_speed": 4000,
            "modes": [{"id": "cart", "legs": ["road"], "load": {"kind": "goods", "kilograms": 500}, "crew": [], "speed": 3000, "tariff": {"money": 1, "per": 4}}],
        },
    }))
    .unwrap();
    let paid = |mode: &str| {
        let mut json = full();
        json["labour_obligations"][1]["during"] = json!({"kind": "official-rate", "mode": mode});
        section(&json).resolve_against_markets(&markets)
    };
    paid("cart").unwrap();
    assert_eq!(
        paid("barge"),
        Err(error(
            "labour_obligations[carrying].during.mode",
            "there is no mode of carriage `barge`"
        ))
    );
}

#[test]
fn the_mode_whose_official_rate_is_paid_on_a_leg_travels_on_its_kind() {
    let markets: MarketsSection = serde_json::from_value(json!({
        "groups": [],
        "market_rule": {"damping": 100, "step": 50, "carry_over": 60, "days": 30},
        "legs": {"fielded": 250, "kinds": [{"id": "road"}, {"id": "river"}]},
        "carriage": {
            "walking_speed": 4000,
            "modes": [{"id": "cart", "legs": ["road"], "load": {"kind": "goods", "kilograms": 500}, "crew": [], "speed": 3000, "tariff": {"money": 1, "per": 4}}],
        },
    }))
    .unwrap();
    let relay = |leg_kind: &str| {
        let mut json = full();
        json["labour_obligations"][1]["use"] = json!({"kind": "leg", "leg_kind": leg_kind});
        json["labour_obligations"][1]["during"] = json!({"kind": "official-rate", "mode": "cart"});
        section(&json).resolve_against_markets(&markets)
    };
    relay("road").unwrap();
    assert_eq!(
        relay("river"),
        Err(error(
            "labour_obligations[carrying].during.mode",
            "the obligation is used on legs of the kind `river`, and `cart` does not travel on \
             them"
        ))
    );
}

#[test]
fn exemptions_whose_bounds_overlap_apply_to_some_of_the_same_persons() {
    let exempting = |exemptions: Value| {
        checked_at(0, &|obligation| {
            obligation["exemptions"] = exemptions.clone()
        })
    };
    let overlap = Err(error(
        "labour_obligations[boon-work].exemptions[1].by",
        "an earlier exemption applies to some of the same persons",
    ));
    assert_eq!(
        exempting(json!([
            {"by": {"kind": "age", "age": {"at_least": 60}}},
            {"by": {"kind": "age", "age": {"at_least": 50, "below": 70}}, "rate": 500},
        ])),
        overlap
    );
    assert_eq!(
        exempting(json!([
            {"by": {"kind": "household", "members": {"below": 1}}},
            {"by": {"kind": "household", "members": {"below": {"value": 1, "note": "a widow's household"}}}},
        ])),
        overlap
    );
    exempting(json!([
        {"by": {"kind": "age", "age": {"below": 14}}},
        {"by": {"kind": "age", "age": {"at_least": 14, "below": 16}}, "rate": 500},
        {"by": {"kind": "household", "members": {"below": 1}}},
        {"by": {"kind": "household", "members": {"at_least": 1, "below": 2}}, "rate": 500},
    ]))
    .unwrap();
}

#[test]
fn a_duty_of_keep_has_no_household_exemption_or_reduced_rate() {
    let exempting = |exemption: Value| {
        checked_at(2, &|obligation| {
            obligation["exemptions"] = json!([exemption.clone()])
        })
    };
    assert_eq!(
        exempting(json!({"by": {"kind": "household", "members": {"below": 1}}})),
        Err(error(
            "labour_obligations[stud].exemptions[0].by",
            "a duty of keep owes no days of a labour group, so there are no members of one to \
             count"
        ))
    );
    assert_eq!(
        exempting(json!({"by": {"kind": "owed-elsewhere"}, "rate": 500})),
        Err(error(
            "labour_obligations[stud].exemptions[0].rate",
            "a duty of keep owes no amount of days, so there is no rate to reduce"
        ))
    );
    exempting(json!({"by": {"kind": "age", "age": {"at_least": 60}}})).unwrap();
}
