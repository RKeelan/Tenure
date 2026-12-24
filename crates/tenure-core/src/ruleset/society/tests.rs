use serde_json::{Value, json};

use super::*;
use crate::ruleset::calendar::Calendar;
use crate::ruleset::money::MoneySection;
use crate::ruleset::production::ProductionSection;

/// The section with every field, written as it serialises.
pub(super) fn full() -> Value {
    json!({
        "dimensions": [
            {"id": "freedom", "birth": {"kind": "mother"}, "default": "free"},
            {"id": "estate", "birth": {"kind": "father"}, "default": "commoner"},
            {"id": "town", "birth": {"kind": "household"}, "default": "inhabitant"},
            {
                "id": "service",
                "birth": {
                    "kind": "drawn",
                    "shares": [{"status": "page", "share": 20}, {"status": "none", "share": 980}],
                    "age": 10,
                    "sex": "male",
                },
                "default": "none",
            },
        ],
        "statuses": [
            {"id": "free", "dimension": "freedom"},
            {
                "id": "slave",
                "dimension": "freedom",
                "holds_property": false,
                "bondable": true,
                "own_wages": false,
                "may_leave": false,
                "passes_to_children": false,
                "quarters": ["servants-quarter"],
                "occupations": {"closed": ["notary", "physician"]},
                "offices": {"open": ["steward"]},
                "keys": [{"id": "poll-tax", "rate": {"value": 500, "note": "half rate"}}, {"id": "dole"}],
                "body": "household-of-caesar",
            },
            {"id": "commoner", "dimension": "estate"},
            {"id": "noble", "dimension": "estate", "offices": {"closed": ["juror"]}},
            {"id": "inhabitant", "dimension": "town"},
            {"id": "burgess", "dimension": "town", "occupations": {"open": ["baker"]}},
            {"id": "none", "dimension": "service"},
            {"id": "page", "dimension": "service"},
        ],
        "bonds": [{
            "id": "slavery",
            "status": "slave",
            "entry": [
                {"kind": "purchase", "gateways": ["river-port"]},
                {"kind": "sale", "who": ["head", "child"]},
                {"kind": "pledge", "who": ["child"]},
                {"kind": "default", "who": ["head", "spouse", "child"]},
                {"kind": "sentence"},
                {"kind": "captives"},
            ],
            "price": {
                "terms": {"denomination": {"kind": "good", "good": "cape"}},
                "sums": [
                    {"sex": "male", "age": {"at_least": 15, "below": 40}, "occupation": "dancer", "amount": 40},
                    {"amount": 30},
                ],
            },
            "powers": ["sell", "bequeath", "pledge", "hire-out"],
            "outside_sale": {"gateways": ["river-port"], "returns": 50},
            "term": {"years": 3, "repaid": "price-and-keep"},
            "joint": true,
            "fund": true,
            "apart": {"takings": 500, "labour": "slave-days"},
        }],
        "transitions": [
            {
                "id": "manumission",
                "from": "slave",
                "to": "free",
                "also": ["burgess"],
                "prompt": {"kind": "rate", "rate": {"value": 30, "note": "3% a year"}},
                "when": {"switch": "dearth", "values": ["normal"]},
                "age": {"at_least": 30},
                "master_age": {"at_least": 20},
                "wealth": {"at_least": 1000},
                "statuses": ["none"],
                "refused": 100,
                "payment": {
                    "terms": {"denomination": {"kind": "money"}},
                    "amount": 12_000,
                    "payer": "person",
                    "payee": {"kind": "master"},
                },
                "moves": {"kind": "household", "share": 600},
                "labour": ["operae"],
                "keep": true,
                "passes": "once",
            },
            {
                "id": "freed-by-will",
                "from": "slave",
                "to": "free",
                "prompt": {"kind": "master-death", "share": 200, "children": true},
                "cap": {"bands": [{"at_least": 3, "share": 500}, {"at_least": 11, "share": 333}], "most": 100},
            },
            {"id": "freed-at-death", "from": "slave", "to": "free", "prompt": {"kind": "master-death"}},
            {"id": "redeemed", "from": "slave", "to": "free", "prompt": {"kind": "redemption"}},
            {"id": "released", "from": "slave", "to": "free", "prompt": {"kind": "term-end"}},
            {"id": "returned", "from": "slave", "to": "free", "prompt": {"kind": "return"}},
            {
                "id": "ennoblement",
                "from": "commoner",
                "to": "noble",
                "prompt": {"kind": "purchase"},
                "payment": {
                    "terms": {"denomination": {"kind": "good", "good": "silver"}},
                    "amount": 5000,
                    "payer": "household",
                    "payee": {"kind": "fund", "actor": "crown", "fund": "treasury"},
                    "yearly": 5,
                },
                "household": true,
                "passes": "once",
                "lapses": 10,
            },
            {
                "id": "knighted",
                "from": "commoner",
                "to": "noble",
                "prompt": {"kind": "grant", "actor": "crown", "rate": 1},
                "grant": "knights-fee",
            },
            {"id": "valour", "from": "commoner", "to": "noble", "prompt": {"kind": "campaign", "share": 50, "captives": 2}},
            {"id": "derogation", "from": "noble", "to": "commoner", "prompt": {"kind": "occupation-taken", "occupations": ["butcher"]}},
            {"id": "ruin", "from": "noble", "to": "commoner", "prompt": {"kind": "wealth-lost", "below": 1000}},
            {"id": "admission", "from": "inhabitant", "to": "burgess", "prompt": {"kind": "marriage", "spouse": ["burgess"], "share": 500}},
            {"id": "disfranchised", "from": "burgess", "to": "inhabitant", "prompt": {"kind": "sentence", "share": 100}},
            {"id": "bankrupt", "from": "burgess", "to": "inhabitant", "prompt": {"kind": "default"}},
            {"id": "out-of-office", "from": "burgess", "to": "inhabitant", "prompt": {"kind": "office-ended", "office": "juror"}},
            {"id": "release-of-pages", "from": "page", "to": "none", "prompt": {"kind": "act", "on": {"switch": "dearth", "values": ["famine"]}}},
            {
                "id": "taken-to-court",
                "from": "none",
                "to": "page",
                "prompt": {"kind": "grant", "actor": "court"},
                "moves": {"kind": "institution", "institution": "palace"},
            },
            {
                "id": "year-and-a-day",
                "from": "inhabitant",
                "to": "burgess",
                "prompt": {"kind": "residence", "days": 366},
                "when": {"switch": "dearth", "values": ["normal"]},
            },
            {
                "id": "apprenticed",
                "from": "inhabitant",
                "to": "burgess",
                "prompt": {"kind": "served", "service": {"kind": "hire", "hire": "apprenticeship"}},
            },
            {
                "id": "watchman",
                "from": "inhabitant",
                "to": "burgess",
                "prompt": {"kind": "served", "service": {"kind": "institution", "institution": "watch"}, "years": 6},
            },
            {
                "id": "magistracy",
                "from": "commoner",
                "to": "noble",
                "prompt": {"kind": "served", "service": {"kind": "office", "office": "juror"}},
            },
            {
                "id": "shipmaster",
                "from": "inhabitant",
                "to": "burgess",
                "prompt": {"kind": "establishment", "establishment": "grain-ship", "actor": "crown", "years": 6},
            },
            {
                "id": "builder",
                "from": "inhabitant",
                "to": "burgess",
                "prompt": {"kind": "asset", "asset": "building", "cost": 200_000, "share": 500},
            },
            {
                "id": "examined",
                "from": "commoner",
                "to": "noble",
                "prompt": {
                    "kind": "competition",
                    "on": {"kind": "every", "years": 3, "date": {"kind": "anchor", "anchor": {"harvest-end": "wheat"}}},
                    "passes": 4,
                    "prepared": 3000,
                },
            },
        ],
        "classes": [
            {
                "id": "great",
                "wealth_band": "rich",
                "grades": [
                    {
                        "id": "noble",
                        "by": {"kind": "status", "status": "noble"},
                        "ladder": {"rungs": [{"id": "bread", "want": {"kind": "need", "need": "bread-grain", "quantity": 1500}}]},
                    },
                    {"id": "prelate", "by": {"kind": "office", "office": "bishop"}},
                    {"id": "patrician"},
                ],
                "tests": [
                    {"statuses": ["noble"]},
                    {"wealth": {"at_least": 240_000}, "occupations": ["draper"]},
                ],
                "dependants": [
                    {"hire": "servant-by-year", "number": 12},
                    {"bond": "slavery", "number": 2, "cap": 10},
                ],
                "dwellings": [
                    {"building_type": "hotel", "share": "house"},
                    {"building_type": "palace", "share": "house", "by_grant": true},
                ],
                "ladder": {
                    "rungs": [
                        {"id": "bread", "want": {"kind": "need", "need": "bread-grain", "quantity": 1200, "share": 300}},
                        {"id": "house", "want": {"kind": "dwelling", "building_type": "hotel", "share": "house"}},
                        {
                            "id": "servants",
                            "want": {"kind": "dependant", "hire": "servant-by-year"},
                            "obligatory": [{"kind": "status", "status": "noble"}, {"kind": "grade", "grade": "prelate"}],
                        },
                        {"id": "slaves", "want": {"kind": "dependant", "bond": "slavery"}},
                        {"id": "capes", "want": {"kind": "good", "good": "cape", "quantity": 4}, "marks": ["michaelmas"]},
                        {"id": "baths", "want": {"kind": "good", "good": "bath", "quantity": 52}},
                        {"id": "tutor", "want": {"kind": "premium", "hire": "tutorship"}, "prepares": ["examined"]},
                        {"id": "rank", "want": {"kind": "purchase", "transition": "ennoblement"}},
                        {"id": "alms", "want": {"kind": "gift", "gift": "alms", "amount": 2400}},
                        {"id": "confraternity", "want": {"kind": "dues", "actor": "confraternity", "amount": 1200}},
                        {"id": "land", "want": {"kind": "asset", "asset": "land", "amount": 100_000}},
                    ],
                    "protected": "house",
                    "withhold": "servants",
                    "renewal": {"mark": "michaelmas", "rungs": ["capes"]},
                    "surplus": "lend",
                },
            },
            {
                "id": "artisan",
                "wealth_band": "middling",
                "richer_bands": [{"band": "rich", "at_least": 120_000}],
                "statuses": ["free", "burgess", "inhabitant"],
                "grades": [
                    {"id": "master", "by": {"kind": "occupation", "occupation": "baker", "grade": "master"}},
                ],
                "tests": [
                    {"occupations": ["baker"], "statuses": ["burgess"]},
                    {"tenure": {"tenure": "censive", "area": {"at_least": 10_000, "below": 40_000}}},
                    {"tenure": {"tenure": "lease"}},
                ],
                "dwellings": [
                    {"building_type": "row-house", "share": "floor"},
                    {"building_type": "row-house", "share": "room"},
                ],
                "ladder": {
                    "rungs": [
                        {"id": "bread", "want": {"kind": "need", "need": "bread-grain", "quantity": 1000}},
                        {"id": "room", "want": {"kind": "dwelling", "building_type": "row-house", "share": "room"}},
                        {"id": "floor", "want": {"kind": "dwelling", "building_type": "row-house", "share": "floor"}},
                        {"id": "house", "want": {"kind": "asset", "asset": "building", "amount": 20_000, "transitions": ["builder"]}},
                    ],
                },
                "staple": {"need": "bread-grain", "good": "wheat", "recipe": "bake", "fallback": "rye"},
                "balance": 500,
            },
            {
                "id": "serf-household",
                "wealth_band": "poor",
                "by_birth": true,
                "ladder": {"rungs": [{"id": "bread", "want": {"kind": "need", "need": "bread-grain", "quantity": 900}}]},
            },
            {
                "id": "poor",
                "wealth_band": "poor",
                "tests": [{"idle": true, "wealth": {"below": 60}}],
                "ladder": {"rungs": [{"id": "bread", "want": {"kind": "need", "need": "bread-grain", "quantity": 700}}]},
            },
        ],
        "wealth_bands": [{"id": "poor"}, {"id": "middling"}, {"id": "rich"}],
        "dwelling_shares": [{"id": "house"}, {"id": "floor"}, {"id": "room", "floor_per_person": 4}, {"id": "bed", "by_night": true}],
        "scale": [
            {"sex": "female", "age": {"at_least": 15}, "share": 800},
            {"age": {"below": 15}, "share": 500},
            {"share": 1000},
        ],
    })
}

pub(super) fn section(json: &Value) -> SocietySection {
    serde_json::from_value(json.clone()).unwrap()
}

/// Checks the section `society` against a calendar, switches and sections of money and goods
/// that its bonds' prices may name, and a section of production with a crop and a kind of land.
pub(super) fn check(society: &SocietySection) -> Result<(), FieldError> {
    let calendar: Calendar = serde_json::from_value(json!({
        "year": {"kind": "modern"},
        "marks": [{"id": "michaelmas", "date": {"kind": "date", "month": 9, "day": 29}}],
    }))
    .unwrap();
    let switches: Switches = serde_json::from_value(json!([
        {"id": "dearth", "values": ["normal", "famine"], "default": "normal", "set_by": ["command"]},
    ]))
    .unwrap();
    let money: MoneySection = serde_json::from_value(json!({
        "money_of_account": {"base_unit": "hundredth-denier", "accounts_in": "hundredth-denier"},
        "money_good": {"good": "silver", "par": 22},
    }))
    .unwrap();
    let goods: GoodsSection = serde_json::from_value(json!({
        "goods": [
            {"id": "silver", "unit": "kilogram", "mass": 1000},
            {"id": "cape", "unit": {"count": "piece"}, "mass": 2000},
            {"id": "bath", "unit": {"count": "attendance"}, "flow": {}},
            {"id": "wheat", "unit": "kilogram", "mass": 1000},
            {"id": "rye", "unit": "kilogram", "mass": 1000},
        ],
        "needs": [{
            "id": "bread-grain",
            "members": [{"good": "wheat", "quantity": 1000}, {"good": "rye", "quantity": 1050}],
        }],
    }))
    .unwrap();
    let production: ProductionSection = serde_json::from_value(json!({
        "recipes": [
            {
                "id": "bake",
                "venue": {"kind": "household"},
                "inputs": [{"good": "wheat", "quantity": 1000}],
                "outputs": [{"good": "wheat", "quantity": 1000}],
            },
            {
                "id": "bake-for-sale",
                "venue": {"kind": "establishment", "establishment_kind": "bakery"},
                "inputs": [{"good": "wheat", "quantity": 1000}],
                "outputs": [{"good": "wheat", "quantity": 1000}],
            },
        ],
        "crops": [{
            "id": "wheat",
            "land_kind": "arable",
            "group": "grain",
            "outputs": [{"good": "silver", "quantity": 1}],
            "harvest": {"kind": "date", "month": 8, "day": 1},
            "tasks": [],
        }],
        "land_use": {"kinds": [{"id": "arable"}]},
    }))
    .unwrap();
    society.validate(
        &TermsContext {
            calendar: &calendar,
            switches: &switches,
            money: &money,
            goods: &goods,
        },
        &production,
    )
}

/// The error from checking the section `json`.
pub(super) fn error_of(json: &Value) -> FieldError {
    check(&section(json)).expect_err("the section is refused")
}

pub(super) fn error(field: &str, message: &str) -> FieldError {
    FieldError::new(field, message)
}

#[test]
fn a_section_with_every_field_is_read_and_written_back() {
    let json = full();
    let society = section(&json);
    check(&society).unwrap();
    assert_eq!(serde_json::to_value(&society).unwrap(), json);
    let slave = society.statuses.get("slave").unwrap();
    assert!(!slave.holds_property && slave.bondable && !slave.own_wages);
    assert!(!slave.may_leave && !slave.passes_to_children);
    assert_eq!(
        slave
            .keys
            .get("poll-tax")
            .unwrap()
            .rate
            .as_ref()
            .unwrap()
            .get(),
        500
    );
    let free = society.statuses.get("free").unwrap();
    assert!(free.holds_property && !free.bondable && free.own_wages);
    assert!(free.may_leave && free.passes_to_children);
    let ids: Vec<&str> = society
        .classes
        .iter()
        .map(|class| class.id.as_str())
        .collect();
    assert_eq!(ids, ["great", "artisan", "serf-household", "poor"]);
    assert_eq!(society.dwelling_shares.len(), 4);
    let bands: Vec<&str> = society
        .wealth_bands
        .iter()
        .map(|band| band.id.as_str())
        .collect();
    assert_eq!(bands, ["poor", "middling", "rich"]);
}

#[test]
fn only_the_dimensions_statuses_classes_and_scale_are_required() {
    let json = json!({"dimensions": [], "statuses": [], "classes": [], "scale": [{"share": 1000}]});
    let society = section(&json);
    check(&society).unwrap();
    assert_eq!(serde_json::to_value(&society).unwrap(), json);
    assert!(
        serde_json::from_value::<SocietySection>(
            json!({"dimensions": [], "statuses": [], "scale": [{"share": 1000}]})
        )
        .is_err()
    );
    assert!(
        serde_json::from_value::<SocietySection>(
            json!({"dimensions": [], "statuses": [], "classes": []})
        )
        .is_err()
    );
}

#[test]
fn a_status_identifier_is_unique_across_every_dimension() {
    let mut json = full();
    json["statuses"][2]["id"] = json!("free");
    let error = serde_json::from_value::<SocietySection>(json).unwrap_err();
    assert!(
        error.to_string().contains("`free` is declared twice"),
        "{error}"
    );
}

#[test]
fn a_ruleset_declares_at_most_six_dimensions() {
    let mut json = full();
    for id in ["a", "b", "c"] {
        json["dimensions"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": id, "birth": {"kind": "mother"}, "default": "free"}));
    }
    assert_eq!(
        error_of(&json),
        error(
            "dimensions",
            "there are 7 dimensions of status, and a ruleset declares at most 6"
        )
    );
}

#[test]
fn a_dimension_defaults_to_one_of_its_own_statuses() {
    // The default is checked before the birth rule.
    let mut json = full();
    json["dimensions"][3]["default"] = json!("free");
    json["dimensions"][3]["birth"]["shares"] = json!([]);
    assert_eq!(
        error_of(&json),
        error(
            "dimensions[service].default",
            "`free` is a status of the dimension `freedom`, not `service`"
        )
    );
    let mut json = full();
    json["dimensions"][0]["default"] = json!("serf");
    assert_eq!(
        error_of(&json),
        error("dimensions[freedom].default", "there is no status `serf`")
    );
    json["dimensions"][0]["default"] = json!("noble");
    assert_eq!(
        error_of(&json),
        error(
            "dimensions[freedom].default",
            "`noble` is a status of the dimension `estate`, not `freedom`"
        )
    );
}

#[test]
fn statuses_drawn_at_birth_have_shares_that_come_to_1000() {
    let field = "dimensions[service].birth";
    let mut json = full();
    json["dimensions"][3]["birth"]["shares"] = json!([]);
    assert_eq!(
        error_of(&json),
        error(&format!("{field}.shares"), "it names no status")
    );
    let mut json = full();
    json["dimensions"][3]["birth"]["shares"][0]["status"] = json!("free");
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}.shares[0].status"),
            "`free` is a status of the dimension `freedom`, not `service`"
        )
    );
    let mut json = full();
    json["dimensions"][3]["birth"]["shares"][1]["status"] = json!("page");
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}.shares[1].status"),
            "`page` is given twice"
        )
    );
    let mut json = full();
    json["dimensions"][3]["birth"]["shares"][0]["share"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(&format!("{field}.shares[0].share"), "a share is at least 1")
    );
    let mut json = full();
    json["dimensions"][3]["birth"]["shares"][0]["share"] = json!(30);
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}.shares"),
            "the shares come to 1010, not 1000"
        )
    );
    let mut json = full();
    json["dimensions"][3]["birth"]["age"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}.age"),
            "an age at which a status is found is at least 1"
        )
    );
}

#[test]
fn a_status_is_of_a_declared_dimension() {
    let mut json = full();
    json["statuses"][0]["dimension"] = json!("liberty");
    assert_eq!(
        error_of(&json),
        error(
            "statuses[free].dimension",
            "there is no dimension `liberty`"
        )
    );
}

#[test]
fn a_status_names_its_quarters_occupations_and_offices_once_each() {
    let mut json = full();
    json["statuses"][1]["quarters"] = json!(["a", "a"]);
    assert_eq!(
        error_of(&json),
        error("statuses[slave].quarters[1]", "`a` is given twice")
    );
    let mut json = full();
    json["statuses"][1]["occupations"] = json!({"closed": []});
    assert_eq!(
        error_of(&json),
        error(
            "statuses[slave].occupations.closed",
            "it names no occupation"
        )
    );
    let mut json = full();
    json["statuses"][1]["offices"] = json!({"open": ["steward", "steward"]});
    assert_eq!(
        error_of(&json),
        error(
            "statuses[slave].offices.open[1]",
            "`steward` is given twice"
        )
    );
}

#[test]
fn a_status_bears_a_key_whole_or_at_a_reduced_rate() {
    let mut json = full();
    json["statuses"][1]["keys"][0]["rate"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "statuses[slave].keys[poll-tax].rate",
            "a rate is at least 1"
        )
    );
    json["statuses"][1]["keys"][0]["rate"] = json!(1001);
    assert_eq!(
        error_of(&json),
        error(
            "statuses[slave].keys[poll-tax].rate",
            "1001 is too large for a rate in thousandths, which is at most 1000"
        )
    );
}

#[test]
fn a_class_sits_within_declared_statuses() {
    let mut json = full();
    json["classes"][1]["statuses"] = json!(["free", "free"]);
    assert_eq!(
        error_of(&json),
        error("classes[artisan].statuses[1]", "`free` is given twice")
    );
    json["classes"][1]["statuses"] = json!(["freeman"]);
    assert_eq!(
        error_of(&json),
        error(
            "classes[artisan].statuses[0]",
            "there is no status `freeman`"
        )
    );
}

#[test]
fn only_the_last_grade_lacks_a_condition() {
    let mut json = full();
    json["classes"][0]["grades"][2]["by"] = json!({"kind": "status", "status": "earl"});
    assert_eq!(
        error_of(&json),
        error(
            "classes[great].grades[patrician].by.status",
            "there is no status `earl`"
        )
    );
    let mut json = full();
    json["classes"][0]["grades"][1]
        .as_object_mut()
        .unwrap()
        .remove("by");
    assert_eq!(
        error_of(&json),
        error(
            "classes[great].grades[prelate].by",
            "a grade without a condition takes every household not in an earlier grade, so it \
             can only be the last"
        )
    );
}

#[test]
fn a_grade_is_reachable_and_allowed_by_the_class() {
    let mut json = full();
    json["classes"][0]["grades"][1]["by"] = json!({"kind": "status", "status": "noble"});
    assert_eq!(
        error_of(&json),
        error(
            "classes[great].grades[prelate].by",
            "an earlier grade has the same condition, so no household reaches this one"
        )
    );
    // The artisans sit within free, burgess and inhabitant, so no grade can ask for a slave.
    let mut json = full();
    json["classes"][1]["grades"][0]["by"] = json!({"kind": "status", "status": "slave"});
    assert_eq!(
        error_of(&json),
        error(
            "classes[artisan].grades[master].by.status",
            "the class does not sit within the status `slave`"
        )
    );
}

#[test]
fn a_class_is_taken_by_birth_or_by_its_tests() {
    let mut json = full();
    json["classes"][2]["tests"] = json!([{"idle": true}]);
    assert_eq!(
        error_of(&json),
        error(
            "classes[serf-household].tests",
            "a class taken by birth is not entered by the tests"
        )
    );
    let mut json = full();
    json["classes"][2] = json!({"id": "serf-household"});
    assert_eq!(
        error_of(&json),
        error(
            "classes[serf-household].tests",
            "a class not taken by birth is defined by its tests"
        )
    );
}

#[test]
fn a_test_gives_conditions_that_a_household_can_meet() {
    let field = "classes[artisan].tests[0]";
    let mut json = full();
    json["classes"][1]["tests"][0] = json!({});
    assert_eq!(error_of(&json), error(field, "the test gives no condition"));
    let mut json = full();
    json["classes"][1]["tests"][0]["statuses"] = json!(["burgess", "burgess"]);
    assert_eq!(
        error_of(&json),
        error(&format!("{field}.statuses[1]"), "`burgess` is given twice")
    );
    json["classes"][1]["tests"][0]["statuses"] = json!(["guildsman"]);
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}.statuses[0]"),
            "there is no status `guildsman`"
        )
    );
    // The class sits within free, burgess and inhabitant, so a test cannot ask for a slave.
    json["classes"][1]["tests"][0]["statuses"] = json!(["slave"]);
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}.statuses[0]"),
            "the class does not sit within the status `slave`"
        )
    );
    // It does not limit the estate, so any estate may be asked for.
    json["classes"][1]["tests"][0]["statuses"] = json!(["noble"]);
    check(&section(&json)).unwrap();
    let mut json = full();
    json["classes"][1]["tests"][0]["occupations"] = json!(["baker", "baker"]);
    assert_eq!(
        error_of(&json),
        error(&format!("{field}.occupations[1]"), "`baker` is given twice")
    );
    json["classes"][1]["tests"][0]["idle"] = json!(true);
    json["classes"][1]["tests"][0]["occupations"] = json!(["baker"]);
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}.idle"),
            "a household with no occupation and no holding cannot also need one"
        )
    );
    let mut json = full();
    json["classes"][1]["tests"][0] = json!({"idle": true, "tenure": {"tenure": "lease"}});
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}.idle"),
            "a household with no occupation and no holding cannot also need one"
        )
    );
}

#[test]
fn bounds_on_area_and_wealth_give_a_bound_and_admit_a_value() {
    let mut json = full();
    json["classes"][1]["tests"][1]["tenure"]["area"] = json!({});
    assert_eq!(
        error_of(&json),
        error("classes[artisan].tests[1].tenure.area", "it gives no bound")
    );
    json["classes"][1]["tests"][1]["tenure"]["area"] = json!({"at_least": 5, "below": 5});
    assert_eq!(
        error_of(&json),
        error(
            "classes[artisan].tests[1].tenure.area.below",
            "no value is both at least the lower bound and below the upper"
        )
    );
    let mut json = full();
    json["classes"][3]["tests"][0]["wealth"] = json!({"at_least": 100, "below": -5});
    assert_eq!(
        error_of(&json),
        error(
            "classes[poor].tests[0].wealth.below",
            "no value is both at least the lower bound and below the upper"
        )
    );
    // Wealth less debts may be below nothing.
    json["classes"][3]["tests"][0]["wealth"] = json!({"below": -5});
    check(&section(&json)).unwrap();
}

#[test]
fn a_dependant_is_kept_by_hire_or_a_bond_up_to_its_cap() {
    let field = "classes[great].dependants";
    let mut json = full();
    json["classes"][0]["dependants"][0]["bond"] = json!("slavery");
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}[0]"),
            "a dependant is kept by a term of hire or by a bond, and not both"
        )
    );
    json["classes"][0]["dependants"][0] = json!({"number": 1});
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}[0]"),
            "a dependant is kept by a term of hire or by a bond, and not both"
        )
    );
    let mut json = full();
    json["classes"][0]["dependants"][1] = json!({"hire": "servant-by-year", "number": 1});
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}[1].hire"),
            "`servant-by-year` is given twice among the class's dependants"
        )
    );
    let mut json = full();
    json["classes"][0]["dependants"][1]["number"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}[1].number"),
            "the number kept is at least 1"
        )
    );
    json["classes"][0]["dependants"][1]["number"] = json!(11);
    assert_eq!(
        error_of(&json),
        error(
            &format!("{field}[1].cap"),
            "the most a household may keep, 10, is less than the number it keeps, 11"
        )
    );
    let mut json = full();
    json["classes"][0]["dependants"][1]["bond"] = json!("serfdom");
    assert_eq!(
        error_of(&json),
        error(&format!("{field}[1].bond"), "there is no bond `serfdom`")
    );
}

#[test]
fn a_dwelling_holds_people_by_its_floor_area() {
    let mut json = full();
    let society = section(&json);
    let holds = |share: &str, floor_area| {
        let share = society.dwelling_shares.get(share).unwrap();
        share.holds(floor_area)
    };
    // A room has 4 m² for each person, rounded down, and one person at the least.
    assert_eq!([19, 20].map(|area| holds("room", area)), [Some(4), Some(5)]);
    assert_eq!(holds("room", 1), Some(1));
    assert_eq!(holds("house", 1), None);

    json["dwelling_shares"][2]["floor_per_person"] = json!(0);
    assert_eq!(
        error_of(&json),
        error(
            "dwelling_shares[room].floor_per_person",
            "the floor area for a person is at least 1"
        )
    );
}

#[test]
fn a_class_seeks_declared_shares_of_building_types() {
    let mut json = full();
    json["classes"][1]["dwellings"][1]["share"] = json!("attic");
    assert_eq!(
        error_of(&json),
        error(
            "classes[artisan].dwellings[1].share",
            "there is no dwelling share `attic`"
        )
    );
    json["classes"][1]["dwellings"][1]["share"] = json!("floor");
    assert_eq!(
        error_of(&json),
        error(
            "classes[artisan].dwellings[1]",
            "the dwelling is given twice"
        )
    );
    // A dwelling sought is not also one had by grant.
    let mut json = full();
    json["classes"][0]["dwellings"][1]["building_type"] = json!("hotel");
    assert_eq!(
        error_of(&json),
        error("classes[great].dwellings[1]", "the dwelling is given twice")
    );
}

#[test]
fn every_class_names_a_declared_band_of_wealth_or_none_does() {
    let mut json = full();
    json["classes"][1]["wealth_band"] = json!("comfortable");
    assert_eq!(
        error_of(&json),
        error(
            "classes[artisan].wealth_band",
            "there is no band of wealth `comfortable`"
        )
    );
    json["classes"][1]
        .as_object_mut()
        .unwrap()
        .remove("wealth_band");
    assert_eq!(
        error_of(&json),
        error(
            "classes[artisan].wealth_band",
            "the ruleset declares bands of wealth, and the class names none"
        )
    );

    // A ruleset without bands has classes without them.
    let mut json = full();
    json.as_object_mut().unwrap().remove("wealth_bands");
    assert_eq!(
        error_of(&json),
        error(
            "classes[great].wealth_band",
            "there is no band of wealth `rich`"
        )
    );
    for class in json["classes"].as_array_mut().unwrap() {
        class.as_object_mut().unwrap().remove("wealth_band");
        class.as_object_mut().unwrap().remove("richer_bands");
    }
    check(&section(&json)).unwrap();

    let mut json = full();
    json["wealth_bands"][1]["id"] = json!("poor");
    let error = serde_json::from_value::<SocietySection>(json).unwrap_err();
    assert!(
        error.to_string().contains("`poor` is declared twice"),
        "{error}"
    );
}

#[test]
fn the_richer_bands_of_a_class_rise_with_wealth() {
    let with_bands = |own: &str, bands: Value| {
        let mut json = full();
        json["classes"][1]["wealth_band"] = json!(own);
        json["classes"][1]["richer_bands"] = bands;
        json
    };
    check(&section(&with_bands(
        "poor",
        json!([{"band": "middling", "at_least": 1}, {"band": "rich", "at_least": 2}]),
    )))
    .unwrap();
    for (own, bands, field, message) in [
        (
            "middling",
            json!([{"band": "comfortable", "at_least": 9}]),
            "richer_bands[0].band",
            "there is no band of wealth `comfortable`",
        ),
        (
            "middling",
            json!([{"band": "middling", "at_least": 9}]),
            "richer_bands[0].band",
            "`middling` is not richer than `middling`",
        ),
        (
            "poor",
            json!([{"band": "rich", "at_least": 9}, {"band": "middling", "at_least": 10}]),
            "richer_bands[1].band",
            "`middling` is not richer than `rich`",
        ),
        (
            "middling",
            json!([{"band": "rich", "at_least": 0}]),
            "richer_bands[0].at_least",
            "a wealth of 0 is not above 0",
        ),
        (
            "poor",
            json!([{"band": "middling", "at_least": 9}, {"band": "rich", "at_least": 9}]),
            "richer_bands[1].at_least",
            "a wealth of 9 is not above 9",
        ),
    ] {
        assert_eq!(
            error_of(&with_bands(own, bands)),
            error(&format!("classes[artisan].{field}"), message)
        );
    }
}

#[test]
fn statuses_and_classes_are_found_by_identifier() {
    let society = section(&full());
    let id = |text: &str| Id::try_from(text).unwrap();
    assert_eq!(
        society.status(&id("free"), "status").unwrap().dimension,
        id("freedom")
    );
    assert_eq!(
        society.status(&id("knight"), "status").unwrap_err(),
        error("status", "there is no status `knight`")
    );
    assert!(society.class(&id("poor"), "class").unwrap().tests[0].idle);
    assert_eq!(
        society.class(&id("yeoman"), "class").unwrap_err(),
        error("class", "there is no class `yeoman`")
    );
}

#[test]
fn the_classes_and_statuses_that_goods_name_are_resolved() {
    let society = section(&full());
    let switches: Switches = serde_json::from_value(json!([
        {"id": "dearth", "values": ["normal", "declared"], "default": "normal", "set_by": ["command"]},
    ]))
    .unwrap();
    let goods = |json: Value| -> GoodsSection { serde_json::from_value(json).unwrap() };
    let good = json!({
        "goods": [
            {"id": "wheat", "unit": "kilogram", "mass": 1000},
            {
                "id": "bath",
                "unit": {"count": "attendance"},
                "flow": {"fee": {"switch": "dearth", "values": {"normal": [{"classes": ["poor"]}], "declared": []}}},
            },
        ],
        "needs": [{
            "id": "bread",
            "members": [{"good": "wheat", "quantity": 1000, "forbidden": [{"mark": "lent", "statuses": ["free"]}]}],
            "preferences": [{"classes": ["artisan"], "order": ["wheat"]}],
        }],
        "restrictions": [{
            "id": "bakers",
            "goods": ["wheat"],
            "act": "sell-retail",
            "place": {"kind": "jurisdiction", "actor_kind": "commune"},
            "favoured": [
                {"kind": "status", "status": "burgess"},
                {"kind": "class", "class": "artisan"},
                {"kind": "members", "actor_kind": "guild"},
            ],
            "others": {"kind": "shut-out"},
        }],
    });
    society
        .resolve_goods(&goods(good.clone()), &switches)
        .unwrap();
    let mut unknown = good.clone();
    unknown["goods"][1]["flow"]["fee"]["values"]["normal"][0]["classes"] = json!(["beggar"]);
    assert_eq!(
        society
            .resolve_goods(&goods(unknown), &switches)
            .unwrap_err(),
        error(
            "goods[bath].flow.fee.values.normal[0].classes[0]",
            "there is no class `beggar`"
        )
    );
    let mut unknown = good.clone();
    unknown["needs"][0]["members"][0]["forbidden"][0]["statuses"] = json!(["laity"]);
    assert_eq!(
        society
            .resolve_goods(&goods(unknown), &switches)
            .unwrap_err(),
        error(
            "needs[bread].members[0].forbidden[0].statuses[0]",
            "there is no status `laity`"
        )
    );
    let mut unknown = good.clone();
    unknown["needs"][0]["preferences"][0]["classes"] = json!(["labourer"]);
    assert_eq!(
        society
            .resolve_goods(&goods(unknown), &switches)
            .unwrap_err(),
        error(
            "needs[bread].preferences[0].classes[0]",
            "there is no class `labourer`"
        )
    );
    let mut unknown = good.clone();
    unknown["restrictions"][0]["favoured"][0]["status"] = json!("citizen");
    assert_eq!(
        society
            .resolve_goods(&goods(unknown), &switches)
            .unwrap_err(),
        error(
            "restrictions[bakers].favoured[0].status",
            "there is no status `citizen`"
        )
    );
    let mut unknown = good;
    unknown["restrictions"][0]["favoured"][1]["class"] = json!("merchant");
    assert_eq!(
        society
            .resolve_goods(&goods(unknown), &switches)
            .unwrap_err(),
        error(
            "restrictions[bakers].favoured[1].class",
            "there is no class `merchant`"
        )
    );
}
