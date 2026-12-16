use serde_json::{Value, json};

use super::*;
use crate::ruleset::actors::tests::with_more;
use crate::ruleset::levies::LeviesSection;

/// Loads the fixture with a direct levy `extra` added, laid by the crown in money at Michaelmas
/// on each household at 5, with `base` merged into its base and `fields` into the levy.
fn direct(base: Value, fields: Value) -> Result<(), String> {
    let mut levy = json!({
        "id": "extra",
        "actor_kind": "crown",
        "base": {"kind": "direct", "payer": {"kind": "household"}, "rate": {"kind": "sum", "amount": 5}},
        "terms": {"denomination": {"kind": "money"}},
        "dates": [{"kind": "mark", "mark": "michaelmas"}],
    });
    for (key, value) in base.as_object().unwrap() {
        levy["base"][key] = value.clone();
    }
    for (key, value) in fields.as_object().unwrap() {
        levy[key] = value.clone();
    }
    with_more("levies.json", "/levies", levy)
}

/// A direct levy `extra` with the payer `payer` and the rate `rate`.
fn charged(payer: Value, rate: Value) -> Result<(), String> {
    direct(json!({"payer": payer, "rate": rate}), json!({}))
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!(
        "levies.json: levies[extra].base.{field}: {message}"
    ))
}

#[test]
fn a_direct_levy_reads_and_writes_every_field() {
    let json = json!({"levies": [{
        "id": "poll",
        "actor_kind": "crown",
        "base": {
            "kind": "direct",
            "payer": {"kind": "person", "age": {"at_least": 14, "below": 60}, "sex": "male"},
            "rate": {"kind": "income", "steps": [{"above": 0, "rate": 10}, {"above": 100, "rate": 20}]},
            "chance": 50,
            "gives": {"kind": "relief", "levies": ["cens"]},
        },
        "terms": {"denomination": {"kind": "money"}},
        "dates": [{"kind": "mark", "mark": "michaelmas"}],
    }]});
    let section: LeviesSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    let poll = section.levies.get("poll").unwrap();
    assert!(poll.direct().is_some());
    assert!(poll.due().is_none() && poll.apportioned().is_none());
    for value in [
        json!({"kind": "household"}),
        json!({"kind": "establishment", "establishment_kind": "bakery"}),
        json!({"kind": "member", "actor_kind": "ward"}),
        json!({"kind": "office", "offices": ["reeve"]}),
    ] {
        let payer: LevyPayer = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(&payer).unwrap(), value);
    }
    for value in [
        json!({"kind": "band", "sums": [{"band": "lesser", "amount": 3}]}),
        json!({"kind": "assessment", "rate": 50}),
        json!({"kind": "movables", "rate": 50}),
        json!({"kind": "office", "rate": 100}),
        json!({"kind": "establishment", "amount": 3, "licensed": true}),
    ] {
        let rate: DirectRate = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(&rate).unwrap(), value);
    }
    let licence: Gives = serde_json::from_value(json!({"kind": "licence"})).unwrap();
    assert_eq!(licence, Gives::Licence {});
}

#[test]
fn the_payer_is_checked() {
    let sum = json!({"kind": "sum", "amount": 5});
    let payer = |payer: Value| charged(payer, sum.clone());
    assert_eq!(
        payer(json!({"kind": "person", "age": {"at_least": 14}, "sex": "female"})),
        Ok(())
    );
    assert_eq!(
        payer(json!({"kind": "person", "age": {}})),
        failure("payer.age", "it gives no bound")
    );
    assert_eq!(
        payer(json!({"kind": "establishment", "establishment_kind": "nowhere"})),
        failure(
            "payer.establishment_kind",
            "there is no kind of establishment `nowhere`"
        )
    );
    assert_eq!(
        payer(json!({"kind": "member", "actor_kind": "ward"})),
        Ok(())
    );
    assert_eq!(
        payer(json!({"kind": "member", "actor_kind": "crown"})),
        failure("payer.actor_kind", "`crown` has no members")
    );
    assert_eq!(
        payer(json!({"kind": "member", "actor_kind": "nowhere"})),
        failure("payer.actor_kind", "there is no kind of actor `nowhere`")
    );
    assert_eq!(payer(json!({"kind": "office"})), Ok(()));
    assert_eq!(
        payer(json!({"kind": "office", "offices": ["reeve", "reeve"]})),
        failure("payer.offices[1]", "`reeve` is given twice")
    );
    assert_eq!(
        payer(json!({"kind": "office", "offices": ["nowhere"]})),
        failure("payer.offices[0]", "there is no office `nowhere`")
    );
}

#[test]
fn the_rate_suits_the_payer_and_the_terms() {
    let household = json!({"kind": "household"});
    let person = json!({"kind": "person"});
    let rate = |rate: Value| charged(household.clone(), rate);
    assert_eq!(
        rate(json!({"kind": "sum", "amount": 0})),
        failure("rate.amount", "an amount is at least 1")
    );
    let bands = |sums: Value| rate(json!({"kind": "band", "sums": sums}));
    assert_eq!(bands(json!([{"band": "lesser", "amount": 3}])), Ok(()));
    assert_eq!(
        charged(
            person.clone(),
            json!({"kind": "band", "sums": [{"band": "lesser", "amount": 3}]})
        ),
        failure("rate.kind", "only a household is charged at this rate")
    );
    assert_eq!(bands(json!([])), failure("rate.sums", "it gives no sum"));
    assert_eq!(
        bands(json!([{"band": "nowhere", "amount": 3}])),
        failure(
            "rate.sums[0].band",
            "no scale of the assessment has a band `nowhere`"
        )
    );
    assert_eq!(
        bands(json!([{"band": "lesser", "amount": 3}, {"band": "lesser", "amount": 4}])),
        failure("rate.sums[1].band", "`lesser` is given twice")
    );
    assert_eq!(
        bands(json!([{"band": "lesser", "amount": 0}])),
        failure("rate.sums[0].amount", "an amount is at least 1")
    );
    assert_eq!(rate(json!({"kind": "assessment", "rate": 50})), Ok(()));
    assert_eq!(
        rate(json!({"kind": "assessment", "rate": 0})),
        failure("rate.rate", "a rate is at least 1")
    );
    assert_eq!(
        direct(
            json!({"rate": {"kind": "assessment", "rate": 50}}),
            json!({"terms": {"denomination": {"kind": "good", "good": "wheat"}}})
        ),
        failure(
            "rate",
            "a rate on the assessment is in the assessment's unit, and the terms are not"
        )
    );
    let wheat = json!({"terms": {"denomination": {"kind": "good", "good": "wheat"}}});
    assert_eq!(rate(json!({"kind": "movables", "rate": 50})), Ok(()));
    assert_eq!(
        direct(
            json!({"rate": {"kind": "movables", "rate": 50}}),
            wheat.clone()
        ),
        failure(
            "rate",
            "a rate on movables is in money, and the terms are not"
        )
    );
    assert_eq!(
        rate(json!({"kind": "movables", "rate": 1001})),
        failure(
            "rate.rate",
            "1001 is too large for a rate, which is at most 1000"
        )
    );
    let income = |steps: Value| rate(json!({"kind": "income", "steps": steps}));
    assert_eq!(
        income(json!([{"above": 0, "rate": 10}, {"above": 100, "rate": 20}])),
        Ok(())
    );
    assert_eq!(income(json!([])), failure("rate.steps", "it gives no step"));
    assert_eq!(
        income(json!([{"above": 5, "rate": 10}])),
        failure(
            "rate.steps[0].above",
            "the first step is from 0, so that every income has a rate"
        )
    );
    assert_eq!(
        income(json!([{"above": 0, "rate": 10}, {"above": 0, "rate": 20}])),
        failure("rate.steps[1].above", "a step is above the step before it")
    );
    assert_eq!(
        income(json!([{"above": 0, "rate": 0}])),
        failure("rate.steps[0].rate", "a rate is at least 1")
    );
    assert_eq!(
        direct(
            json!({"rate": {"kind": "income", "steps": [{"above": 0, "rate": 10}]}}),
            wheat.clone()
        ),
        failure(
            "rate",
            "a rate on income is in money, and the terms are not"
        )
    );
    let office = json!({"kind": "office"});
    assert_eq!(
        charged(office.clone(), json!({"kind": "office", "rate": 100})),
        Ok(())
    );
    assert_eq!(
        rate(json!({"kind": "office", "rate": 100})),
        failure(
            "rate.kind",
            "only the holder of an office is charged at this rate"
        )
    );
    assert_eq!(
        charged(office, json!({"kind": "office", "rate": 0})),
        failure("rate.rate", "a rate is at least 1")
    );
    let bakery = json!({"kind": "establishment", "establishment_kind": "bakery"});
    assert_eq!(
        charged(
            bakery.clone(),
            json!({"kind": "establishment", "amount": 3, "licensed": true})
        ),
        Ok(())
    );
    assert_eq!(
        charged(bakery, json!({"kind": "establishment", "amount": 0})),
        failure("rate.amount", "an amount is at least 1")
    );
    assert_eq!(
        rate(json!({"kind": "establishment", "amount": 3})),
        failure("rate.kind", "only an establishment is charged at this rate")
    );
}

#[test]
fn the_chance_and_what_payment_gives_are_checked() {
    let base = |fields: Value| direct(fields, json!({}));
    assert_eq!(base(json!({"chance": 50})), Ok(()));
    assert_eq!(
        base(json!({"chance": 1000})),
        failure(
            "chance",
            "1000 is too large for a chance, which is at most 999"
        )
    );
    let relief = |levies: Value| base(json!({"gives": {"kind": "relief", "levies": levies}}));
    assert_eq!(relief(json!(["cens", "tithe"])), Ok(()));
    assert_eq!(
        relief(json!([])),
        failure("gives.levies", "it gives no levy")
    );
    assert_eq!(
        relief(json!(["cens", "cens"])),
        failure("gives.levies[1]", "`cens` is given twice")
    );
    assert_eq!(
        relief(json!(["nowhere"])),
        failure("gives.levies[0]", "there is no levy `nowhere`")
    );
    assert_eq!(
        relief(json!(["tallage"])),
        failure(
            "gives.levies[0]",
            "`tallage` is not a due, a levy on a holding"
        )
    );
    assert_eq!(
        base(json!({"gives": {"kind": "licence"}})),
        failure("gives", "only an establishment needs a licence to work")
    );
    assert_eq!(
        base(json!({
            "payer": {"kind": "establishment", "establishment_kind": "bakery"},
            "rate": {"kind": "establishment", "amount": 3},
            "gives": {"kind": "licence"},
        })),
        Ok(())
    );
}
