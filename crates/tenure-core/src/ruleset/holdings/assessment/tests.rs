use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::ruleset::actors::tests::{fixture, load, with};
use crate::ruleset::holdings::HoldingsSection;

/// Loads the fixture ruleset with the assessment's field `field` replaced by `value`.
fn assessment(field: &str, value: Value) -> Result<(), String> {
    with("holdings.json", &format!("/assessment/{field}"), value)
}

/// Loads the fixture ruleset with the price rule replaced by `price`.
fn price(price: Value) -> Result<(), String> {
    with("holdings.json", "/price", price)
}

/// The fixture with the field `field` removed from the assessment.
fn without(field: &str) -> BTreeMap<String, Value> {
    let mut files = fixture();
    files.get_mut("holdings.json").unwrap()["assessment"]
        .as_object_mut()
        .unwrap()
        .remove(field);
    without_bands_read(&mut files);
    files
}

/// Removes what reads the assessment's bands from the fixture, other than what a test sets: the
/// division in life by band of its rules of succession, the compulsory sale to households by
/// band, which is made to every household instead, the caps by band of kinds of loan, the
/// forced loan taken by band, which is taken from households' money instead, and the kinds of
/// loan forced on households by band.
fn without_bands_read(files: &mut BTreeMap<String, Value>) {
    let loans = files.get_mut("credit.json").unwrap()["loans"]
        .as_array_mut()
        .unwrap();
    loans.retain(|loan| loan["borrower"]["kind"] != "compelled");
    for loan in loans {
        if loan["cap"]["kind"] == "bands" {
            loan.as_object_mut().unwrap().remove("cap");
        }
        if loan["lender"]["take"]["kind"] == "bands" {
            loan["lender"]["take"] = json!({"kind": "balance", "share": 100});
        }
    }
    for rule in files.get_mut("holdings.json").unwrap()["succession"]
        .as_array_mut()
        .unwrap()
    {
        rule.as_object_mut().unwrap().remove("division");
    }
    for compulsion in files.get_mut("levies.json").unwrap()["compulsions"]
        .as_array_mut()
        .unwrap()
    {
        if compulsion["parties"]["kind"] == "households" {
            compulsion["parties"] = json!({"kind": "every-household"});
        }
    }
}

/// The fixture with no floor of division by assessment, the prebend's, and the survey `survey`.
fn surveying(survey: Value) -> BTreeMap<String, Value> {
    let mut files = fixture();
    let holdings = files.get_mut("holdings.json").unwrap();
    holdings["tenures"][11]["rights"] = json!({"divide": {}});
    holdings["assessment"]["survey"] = survey;
    files
}

fn failure(field: &str, message: &str) -> Result<(), String> {
    Err(format!("holdings.json: assessment.{field}: {message}"))
}

#[test]
fn the_assessment_and_the_price_rule_read_and_write_every_field() {
    let json = json!({
        "succession": [{"children": {"kind": "all"}, "no_heir": {"kind": "body"}}],
        "assessment": {
            "denomination": {"kind": "good", "good": "wheat"},
            "survey": {"kind": "yield", "rates": [
                {"land": "arable", "grade": "good", "rate": 1200},
                {"land": "arable", "rate": 800},
            ]},
            "surveys": {"kind": "every", "intervals": [
                {"settlement_kinds": ["town"], "years": 10},
                {"years": 20},
            ]},
            "cost": 2,
            "new_land": 5,
            "official": ["domain"],
            "bands": [
                {"settlement_kinds": ["town"], "bands": [{"id": "none", "at_least": 0}]},
                {"bands": [{"id": "none", "at_least": 0}, {"id": "holder", "at_least": 1}]},
            ],
        },
        "price": {"kind": "area", "rates": [
            {"objects": ["dwelling"], "state": "built", "settlement_kinds": ["town"], "money": 100},
            {"money": 10},
        ]},
    });
    let section: HoldingsSection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&section).unwrap(), json);
    for other in [
        json!({"assessment": {
            "denomination": {"kind": "money"},
            "survey": {"kind": "value"},
            "surveys": {"kind": "switch", "on": {"switch": "dearth", "values": ["declared"]}},
        }, "price": {"kind": "purchase", "years": 20}}),
        json!({"assessment": {
            "denomination": {"kind": "money"},
            "survey": {"kind": "wealth"},
            "surveys": {"kind": "command"},
        }}),
    ] {
        let mut other = other;
        other["succession"] = json["succession"].clone();
        let section: HoldingsSection = serde_json::from_value(other.clone()).unwrap();
        assert_eq!(serde_json::to_value(&section).unwrap(), other);
    }
}

#[test]
fn the_denomination_is_money_or_a_good_that_is_stocked() {
    assert_eq!(
        assessment("denomination", json!({"kind": "good", "good": "wheat"})),
        Ok(())
    );
    assert_eq!(
        assessment("denomination", json!({"kind": "good", "good": "manna"})),
        failure("denomination.good", "there is no good `manna`")
    );
    assert_eq!(
        assessment(
            "denomination",
            json!({"kind": "good", "good": "well-water"})
        ),
        failure(
            "denomination.good",
            "`well-water` is a flow good, which is never stocked, so nothing is worth it"
        )
    );
}

#[test]
fn a_survey_of_yield_rates_declared_kinds_and_grades_of_land_once() {
    let rates = |rates: Value| assessment("survey", json!({"kind": "yield", "rates": rates}));
    assert_eq!(
        rates(json!([])),
        failure("survey.rates", "it gives no rate")
    );
    assert_eq!(
        rates(json!([
            {"land": "arable", "grade": "good", "rate": 2},
            {"land": "arable", "grade": "good", "rate": 1},
        ])),
        failure(
            "survey.rates[1]",
            "an earlier rate is for the same kind and grade of land"
        )
    );
    assert_eq!(
        rates(json!([{"land": "moor", "rate": 1}])),
        failure("survey.rates[0].land", "there is no kind of land `moor`")
    );
    assert_eq!(
        rates(json!([{"land": "arable", "grade": "middling", "rate": 1}])),
        failure(
            "survey.rates[0].grade",
            "there is no grade of land `middling`"
        )
    );
    assert_eq!(
        rates(json!([{"land": "arable", "rate": 0}])),
        failure("survey.rates[0].rate", "a rate is at least 1")
    );
}

#[test]
fn a_survey_of_value_or_wealth_is_in_money_and_one_of_value_has_a_price_rule() {
    let mut files = surveying(json!({"kind": "value"}));
    assert_eq!(load(&files), Ok(()));
    files.get_mut("holdings.json").unwrap()["assessment"]["denomination"] =
        json!({"kind": "good", "good": "wheat"});
    assert_eq!(
        load(&files),
        failure(
            "survey",
            "a holding's value is a sum of money, so an assessment of it is in money"
        )
    );
    let mut files = surveying(json!({"kind": "value"}));
    files
        .get_mut("holdings.json")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("price");
    assert_eq!(
        load(&files),
        failure(
            "survey",
            "the section has no price rule, so a holding has no value to assess"
        )
    );
    let mut files = surveying(json!({"kind": "wealth"}));
    files
        .get_mut("holdings.json")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .get_mut("assessment")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("new_land");
    assert_eq!(load(&files), Ok(()));
    files.get_mut("holdings.json").unwrap()["assessment"]["denomination"] =
        json!({"kind": "good", "good": "wheat"});
    assert_eq!(
        load(&files),
        failure(
            "survey",
            "a household's wealth is a sum of money, so an assessment of it is in money"
        )
    );
}

#[test]
fn surveys_are_made_at_intervals_on_command_or_under_a_switch_by_an_office_that_assesses() {
    let surveys = |surveys: Value| assessment("surveys", surveys);
    let every = |intervals: Value| surveys(json!({"kind": "every", "intervals": intervals}));
    assert_eq!(surveys(json!({"kind": "command"})), Ok(()));
    assert_eq!(
        surveys(json!({"kind": "switch", "on": {"switch": "dearth", "values": ["declared"]}})),
        Ok(())
    );
    assert_eq!(
        surveys(json!({"kind": "switch", "on": {"switch": "plague", "values": ["declared"]}})),
        failure("surveys.on.switch", "there is no switch `plague`")
    );
    assert_eq!(
        every(json!([])),
        failure("surveys.intervals", "it gives no interval")
    );
    assert_eq!(
        every(json!([{"years": 10}, {"settlement_kinds": ["town"], "years": 5}])),
        failure(
            "surveys.intervals[0]",
            "an interval without a condition always applies, so it can only be the last"
        )
    );
    assert_eq!(
        every(json!([{"settlement_kinds": ["town"], "years": 5}])),
        failure(
            "surveys.intervals[0]",
            "the last interval has no condition, so that one always applies"
        )
    );
    assert_eq!(
        every(json!([
            {"settlement_kinds": ["town"], "years": 5},
            {"settlement_kinds": ["town"], "years": 6},
            {"years": 10},
        ])),
        failure(
            "surveys.intervals[1]",
            "`intervals[0]` applies wherever this interval does, so this one never applies"
        )
    );
    for later in [json!(["city", "town"]), json!(["city"])] {
        assert_eq!(
            every(json!([
                {"settlement_kinds": ["town", "city"], "years": 5},
                {"settlement_kinds": later, "years": 6},
                {"years": 10},
            ])),
            failure(
                "surveys.intervals[1]",
                "`intervals[0]` applies wherever this interval does, so this one never applies"
            )
        );
    }
    assert_eq!(
        every(json!([
            {"settlement_kinds": ["town"], "years": 5},
            {"settlement_kinds": ["town", "city"], "years": 6},
            {"years": 10},
        ])),
        Ok(())
    );
    assert_eq!(
        every(json!([{"settlement_kinds": ["town", "town"], "years": 5}, {"years": 10}])),
        failure(
            "surveys.intervals[0].settlement_kinds[1]",
            "`town` is given twice"
        )
    );
    assert_eq!(
        every(json!([{"years": 0}])),
        failure(
            "surveys.intervals[0].years",
            "a number of years is at least 1"
        )
    );
    let mut files = fixture();
    files.get_mut("actors.json").unwrap()["actors"][5]["offices"][1]["assesses"] = json!(false);
    assert_eq!(
        load(&files),
        failure("surveys", "no office assesses, so no one makes the surveys")
    );
}

#[test]
fn a_cost_new_land_and_official_figures_are_checked() {
    assert_eq!(
        load(&without("surveys")),
        failure("cost", "no survey is made during a run, so none has a cost")
    );
    assert_eq!(
        assessment("cost", json!(0)),
        failure("cost", "a cost is at least 1")
    );
    let mut files = surveying(json!({"kind": "wealth"}));
    files.get_mut("holdings.json").unwrap()["assessment"]["new_land"] = json!(5);
    assert_eq!(
        load(&files),
        failure(
            "new_land",
            "the assessment is of households' wealth, so no land is assessed"
        )
    );
    assert_eq!(
        assessment("new_land", json!(0)),
        failure("new_land", "a number of years is at least 1")
    );
    assert_eq!(
        assessment("official", json!(["lordship", "lordship"])),
        failure("official[1]", "`lordship` is given twice")
    );
    assert_eq!(
        assessment("official", json!(["nowhere"])),
        failure("official[0]", "there is no kind of actor `nowhere`")
    );
}

#[test]
fn bands_rise_from_zero_in_scales_tried_in_order() {
    let bands = |bands: Value| assessment("bands", json!([{"bands": bands}]));
    assert_eq!(
        bands(json!([])),
        failure("bands[0].bands", "it gives no band")
    );
    assert_eq!(
        bands(json!([{"id": "landed", "at_least": 1}])),
        failure(
            "bands[0].bands[0].at_least",
            "the first band is at 0, so that it holds those with no assessed property"
        )
    );
    assert_eq!(
        bands(json!([
            {"id": "none", "at_least": 0},
            {"id": "small", "at_least": 10},
            {"id": "large", "at_least": 10},
        ])),
        failure(
            "bands[0].bands[2].at_least",
            "a band is higher than the one before, at 10"
        )
    );
    assert_eq!(
        bands(json!([{"id": "none", "at_least": 0}, {"id": "none", "at_least": 1}])),
        failure("bands[0].bands[1].id", "`none` is given twice")
    );
    assert_eq!(
        assessment(
            "bands",
            json!([{"settlement_kinds": ["town"], "bands": [{"id": "none", "at_least": 0}]}])
        ),
        failure(
            "bands[0]",
            "the last scale has no condition, so that one always applies"
        )
    );
    assert_eq!(
        assessment(
            "bands",
            json!([
                {"settlement_kinds": ["town", "town"], "bands": [{"id": "none", "at_least": 0}]},
                {"bands": [{"id": "none", "at_least": 0}]},
            ])
        ),
        failure("bands[0].settlement_kinds[1]", "`town` is given twice")
    );
    assert_eq!(
        assessment(
            "bands",
            json!([
                {"settlement_kinds": ["town", "city"], "bands": [{"id": "none", "at_least": 0}]},
                {"settlement_kinds": ["city", "town"], "bands": [{"id": "none", "at_least": 0}]},
                {"bands": [{"id": "none", "at_least": 0}]},
            ])
        ),
        failure(
            "bands[1]",
            "`bands[0]` applies wherever this scale does, so this one never applies"
        )
    );
}

#[test]
fn the_price_rule_is_checked() {
    let rates = |rates: Value| price(json!({"kind": "area", "rates": rates}));
    let failure =
        |field: &str, message: &str| Err(format!("holdings.json: price.{field}: {message}"));
    // Only a price by area gives one to the empty property that owners sell and builders buy.
    let mut files = fixture();
    let holdings = files.get_mut("holdings.json").unwrap();
    holdings["price"] = json!({"kind": "purchase", "years": 20});
    holdings.as_object_mut().unwrap().remove("empty_property");
    let error = load(&files).unwrap_err();
    assert!(
        error.starts_with("settlements.json: private_building.own_homes: "),
        "{error}"
    );
    assert_eq!(
        price(json!({"kind": "purchase", "years": 0})),
        failure("years", "a number of years is at least 1")
    );
    assert_eq!(rates(json!([])), failure("rates", "it gives no rate"));
    assert_eq!(
        rates(json!([{"money": 1}, {"state": "bare", "money": 1}])),
        failure(
            "rates[0]",
            "a rate without a condition always applies, so it can only be the last"
        )
    );
    assert_eq!(
        rates(json!([{"state": "bare", "money": 1}, {"state": "bare", "money": 2}, {"money": 1}])),
        failure(
            "rates[1]",
            "`rates[0]` applies wherever this rate does, so this one never applies"
        )
    );
    for (earlier, later) in [
        (
            json!({"objects": ["parcel", "dwelling"], "settlement_kinds": ["town", "city"], "money": 1}),
            json!({"objects": ["dwelling", "parcel"], "settlement_kinds": ["city", "town"], "money": 2}),
        ),
        (
            json!({"objects": ["parcel", "dwelling"], "money": 1}),
            json!({"objects": ["dwelling"], "state": "built", "settlement_kinds": ["town"], "money": 2}),
        ),
    ] {
        assert_eq!(
            rates(json!([earlier, later, {"money": 1}])),
            failure(
                "rates[1]",
                "`rates[0]` applies wherever this rate does, so this one never applies"
            )
        );
    }
    assert_eq!(
        rates(json!([
            {"objects": ["dwelling"], "state": "built", "money": 2},
            {"objects": ["dwelling", "parcel"], "money": 1},
            {"money": 1},
        ])),
        Ok(())
    );
    assert_eq!(
        rates(json!([{"objects": ["land", "land"], "money": 1}, {"money": 1}])),
        failure("rates[0].objects[1]", "the kind of object is given twice")
    );
    assert_eq!(
        rates(json!([{"objects": ["office"], "money": 1}, {"money": 1}])),
        failure(
            "rates[0].objects[0]",
            "objects of the kind `office` have no area to price"
        )
    );
    assert_eq!(
        rates(json!([{"settlement_kinds": ["town", "town"], "money": 1}, {"money": 1}])),
        failure("rates[0].settlement_kinds[1]", "`town` is given twice")
    );
    assert_eq!(
        rates(json!([{"money": 0}])),
        failure("rates[0].money", "a sum is at least 1, not 0")
    );
}

#[test]
fn what_reads_the_assessment_needs_what_it_reads() {
    // A floor of division by assessment needs an assessment of holdings.
    let mut files = fixture();
    files.get_mut("holdings.json").unwrap()["assessment"]["survey"] = json!({"kind": "wealth"});
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: tenures[prebend].rights.divide.floor: the assessment is of \
             households' wealth, so a part has no assessment to fall below"
                .to_owned()
        )
    );
    let mut files = fixture();
    files
        .get_mut("holdings.json")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("assessment");
    assert_eq!(
        load(&files),
        Err(
            "holdings.json: tenures[prebend].rights.divide.floor: the ruleset declares no \
             assessment, so a part has no assessment to fall below"
                .to_owned()
        )
    );

    // A labour obligation's base.
    let mut files = surveying(json!({"kind": "wealth"}));
    files.get_mut("holdings.json").unwrap()["assessment"]
        .as_object_mut()
        .unwrap()
        .remove("new_land");
    files.get_mut("work.json").unwrap()["labour_obligations"][3]["base"] =
        json!({"kind": "holding", "by": "assessment", "unit": 1000});
    assert_eq!(
        load(&files),
        Err(
            "work.json: labour_obligations[plough-team].base.by: the assessment is of \
             households' wealth, so a holding has no assessment to measure it by"
                .to_owned()
        )
    );
    let allot = |allot: &str, bands: bool| {
        let mut files = fixture();
        if !bands {
            files.get_mut("holdings.json").unwrap()["assessment"]
                .as_object_mut()
                .unwrap()
                .remove("bands");
            without_bands_read(&mut files);
        }
        files.get_mut("work.json").unwrap()["labour_obligations"][1]["base"] =
            json!({"kind": "community", "allot": allot});
        load(&files)
    };
    assert_eq!(allot("assessment", false), Ok(()));
    assert_eq!(allot("band", true), Ok(()));
    assert_eq!(
        allot("band", false),
        Err(
            "work.json: labour_obligations[market-porterage].base.allot: the assessment has no \
             bands, so a household has no band to allot by"
                .to_owned()
        )
    );

    // A body's key and an office that assesses.
    let mut files = without("bands");
    files.get_mut("actors.json").unwrap()["actors"][5]["rules"]["key"] = json!("band");
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[commune].rules.key: the assessment has no bands, so the members \
             have no band to share by"
                .to_owned()
        )
    );
    let mut files = without("surveys");
    files.get_mut("holdings.json").unwrap()["assessment"]
        .as_object_mut()
        .unwrap()
        .remove("cost");
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[commune].offices[echevin].assesses: no survey is made during a \
             run, so the office has no survey to make"
                .to_owned()
        )
    );
}

#[test]
fn a_body_keyed_by_assessment_needs_one() {
    let mut files = fixture();
    let holdings = files.get_mut("holdings.json").unwrap();
    holdings["tenures"][11]["rights"] = json!({"divide": {}});
    holdings.as_object_mut().unwrap().remove("assessment");
    files.get_mut("levies.json").unwrap()["remittances"][1]["amount"] =
        json!({"kind": "fixed", "amount": 1});
    without_bands_read(&mut files);
    files.get_mut("actors.json").unwrap()["actors"][5]["offices"][1]["assesses"] = json!(false);
    assert_eq!(
        load(&files),
        Err(
            "actors.json: actors[commune].rules.key: the ruleset declares no assessment, so the \
             members have no assessment to share by"
                .to_owned()
        )
    );
}
