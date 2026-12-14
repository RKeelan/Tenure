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
            "the post is filled from owed labour, and no labour obligation is used at `bakery`"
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
    let transition = |labour: &str| {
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
        work.resolve_society(&transition("cartage")),
        Err(error(
            "transitions[t].labour",
            "there is no labour obligation `cartage`"
        ))
    );
    assert_eq!(
        work.resolve_society(&transition("boon-work")),
        Err(error(
            "transitions[t].labour",
            "the labour obligation `boon-work` does not arise from a transition"
        ))
    );
    let mut freed = full();
    freed["labour_obligations"][0]["source"] = json!({"kind": "transition"});
    section(&freed)
        .resolve_society(&transition("boon-work"))
        .unwrap();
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
