use serde_json::{Value, json};

use super::*;

fn calendar(year: Value) -> Calendar {
    serde_json::from_value(json!({
        "year": year,
        "marks": [
            {"id": "sunday", "date": {"kind": "date", "month": 1, "day": 1}},
            {"id": "winter", "date": {"kind": "range", "from": {"kind": "date", "month": 11, "day": 1}, "to": {"kind": "date", "month": 2, "day": 28}}},
            {"id": "summer", "date": {"kind": "range", "from": {"kind": "date", "month": 5, "day": 1}, "to": {"kind": "date", "month": 8, "day": 31}}},
        ],
    }))
    .unwrap()
}

fn modern() -> Calendar {
    calendar(json!({"kind": "modern"}))
}

fn switches() -> Switches {
    serde_json::from_value(json!([
        {"id": "reform", "values": ["old", "new"], "default": "old", "set_by": ["scenario-start"]},
    ]))
    .unwrap()
}

/// Working time with every field, written as it serialises.
fn full() -> Value {
    json!({
        "daylight": {"kind": "table", "months": [540, 600, 690, 780, 870, 930, 900, 810, 720, 630, 555, {"value": 510, "note": "December"}]},
        "allowance": 60,
        "seasons": [
            {"mark": "winter", "allowance": {"switch": "reform", "values": {"new": 0}, "default": 30}},
            {"mark": "summer", "allowance": 120},
        ],
        "after_dark": {"switch": "reform", "values": {"old": ["bakery"], "new": ["bakery", "tavern"]}},
        "stoppages": [
            {
                "id": "sunday-rest",
                "mark": "sunday",
                "share": 1000,
                "markets_close": true,
            },
            {
                "id": "saints-days",
                "when": {"switch": "reform", "values": ["old"]},
                "mark": "summer",
                "establishment_kinds": ["smithy"],
                "occupations": ["mason"],
                "area": "town",
                "share": {"switch": "reform", "values": {"old": 500}, "default": 0},
                "cut": 180,
                "markets_close": {"switch": "reform", "values": {"old": true, "new": false}},
                "owed_labour": true,
            },
        ],
    })
}

fn working_time(json: &Value) -> WorkingTime {
    serde_json::from_value(json.clone()).unwrap()
}

/// The error from checking working time `json` against the modern calendar.
fn error_of(json: &Value) -> FieldError {
    working_time(json)
        .validate(&modern(), &switches())
        .expect_err("working time is refused")
}

fn error(field: &str, message: &str) -> FieldError {
    FieldError::new(field, message)
}

#[test]
fn working_time_with_every_field_is_read_and_written_back() {
    let json = full();
    let working_time = working_time(&json);
    working_time.validate(&modern(), &switches()).unwrap();
    assert_eq!(serde_json::to_value(&working_time).unwrap(), json);
    let stoppage = working_time.stoppages.get("saints-days").unwrap();
    assert_eq!(stoppage.area, Some(Area::Town));
    assert_eq!(
        stoppage.share.as_ref().unwrap().get("new").unwrap().get(),
        0
    );
    let latitude = json!({"daylight": {"kind": "latitude"}});
    let minimal = self::working_time(&latitude);
    minimal.validate(&modern(), &Switches::default()).unwrap();
    assert_eq!(serde_json::to_value(&minimal).unwrap(), latitude);
}

#[test]
fn a_daylight_table_has_an_entry_for_each_month_and_the_extra_days() {
    let mut json = full();
    json["daylight"]["months"] = json!([600, 600]);
    assert_eq!(
        error_of(&json),
        error(
            "daylight.months",
            "there are 2 entries for a year of 12 months and extra days"
        )
    );
    json["daylight"]["months"][1] = json!(1441);
    let declared = calendar(json!({
        "kind": "declared",
        "months": [{"id": "first", "days": 180}, {"id": "second", "days": 180}],
        "extra_days": {"id": "nemontemi", "days": 5},
        "first_year": 1,
        "first_day": {"year": 1000, "month": 1, "day": 1},
    }));
    let error_declared = working_time(&json)
        .validate(&declared, &switches())
        .unwrap_err();
    assert_eq!(
        error_declared,
        error(
            "daylight.months",
            "there are 2 entries for a year of 3 months and extra days"
        )
    );
    json["daylight"]["months"] = json!([600, 1441, 0]);
    assert_eq!(
        working_time(&json)
            .validate(&declared, &switches())
            .unwrap_err(),
        error(
            "daylight.months[1]",
            "1441 is too large for a number of minutes in a day, which is at most 1440"
        )
    );
}

#[test]
fn allowances_are_minutes_in_a_day_under_every_switch_value() {
    let mut json = full();
    json["allowance"] = json!(1500);
    assert_eq!(
        error_of(&json),
        error(
            "allowance",
            "1500 is too large for a number of minutes in a day, which is at most 1440"
        )
    );
    let mut json = full();
    json["seasons"][0]["allowance"]["values"]["new"] = json!(2000);
    assert_eq!(
        error_of(&json),
        error(
            "seasons[0].allowance.values.new",
            "2000 is too large for a number of minutes in a day, which is at most 1440"
        )
    );
    let mut json = full();
    json["seasons"][0]["allowance"] = json!({"switch": "reform", "values": {"new": 0}});
    assert_eq!(
        error_of(&json),
        error(
            "seasons[0].allowance.values",
            "there is no value for `old` of the switch `reform`, and no default"
        )
    );
}

#[test]
fn a_season_is_a_mark_given_once() {
    let mut json = full();
    json["seasons"][1]["mark"] = json!("winter");
    assert_eq!(
        error_of(&json),
        error("seasons[1].mark", "the mark `winter` is a season twice")
    );
    json["seasons"][1]["mark"] = json!("spring");
    assert_eq!(
        error_of(&json),
        error(
            "seasons[1].mark",
            "there is no mark `spring` in the calendar"
        )
    );
}

#[test]
fn the_kinds_that_work_after_dark_are_given_once_under_each_value() {
    let mut json = full();
    json["after_dark"]["values"]["new"] = json!(["tavern", "tavern"]);
    assert_eq!(
        error_of(&json),
        error("after_dark.values.new[1]", "`tavern` is given twice")
    );
    json["after_dark"] = json!(["tavern", "tavern"]);
    assert_eq!(
        error_of(&json),
        error("after_dark[1]", "`tavern` is given twice")
    );
    json["after_dark"] = json!({"switch": "reform", "values": {"newer": []}, "default": []});
    assert_eq!(
        error_of(&json),
        error(
            "after_dark.values.newer",
            "`newer` is not a value of the switch `reform`"
        )
    );
}

/// The error from checking `full()` with its second stoppage's `field` set to `value`.
fn stoppage_error(field: &str, value: Value) -> FieldError {
    let mut json = full();
    json["stoppages"][1][field] = value;
    error_of(&json)
}

#[test]
fn a_stoppage_keeps_its_bounds() {
    let cases = [
        (
            "mark",
            json!("lent"),
            error(
                "stoppages[saints-days].mark",
                "there is no mark `lent` in the calendar",
            ),
        ),
        (
            "when",
            json!({"switch": "dearth", "values": ["declared"]}),
            error(
                "stoppages[saints-days].when.switch",
                "there is no switch `dearth`",
            ),
        ),
        (
            "establishment_kinds",
            json!(["smithy", "smithy"]),
            error(
                "stoppages[saints-days].establishment_kinds[1]",
                "`smithy` is given twice",
            ),
        ),
        (
            "occupations",
            json!(["mason", "mason"]),
            error(
                "stoppages[saints-days].occupations[1]",
                "`mason` is given twice",
            ),
        ),
        (
            "share",
            json!({"switch": "reform", "values": {"old": 1001}, "default": 0}),
            error(
                "stoppages[saints-days].share.values.old",
                "1001 is too large for a share in thousandths, which is at most 1000",
            ),
        ),
        (
            "cut",
            json!(1441),
            error(
                "stoppages[saints-days].cut",
                "1441 is too large for a number of minutes in a day, which is at most 1440",
            ),
        ),
        (
            "markets_close",
            json!({"switch": "reform", "values": {"old": true}}),
            error(
                "stoppages[saints-days].markets_close.values",
                "there is no value for `new` of the switch `reform`, and no default",
            ),
        ),
        (
            "owed_labour",
            json!({"switch": "unknown", "values": {"old": true}}),
            error(
                "stoppages[saints-days].owed_labour.switch",
                "there is no switch `unknown`",
            ),
        ),
    ];
    for (field, value, expected) in cases {
        assert_eq!(
            stoppage_error(field, value.clone()),
            expected,
            "{field}: {value}"
        );
    }
}

#[test]
fn a_malformed_working_time_is_refused_when_read() {
    let cases = [
        (json!({}), "missing field `daylight`"),
        (
            json!({"daylight": {"kind": "latitude", "degrees": 48}}),
            "unknown field `degrees`",
        ),
        (
            json!({"daylight": {"kind": "table", "months": [{"switch": "reform", "values": {"old": 1}}]}}),
            "this number cannot depend on a switch",
        ),
        (
            json!({"daylight": {"kind": "latitude"}, "stoppages": [{"id": "x", "mark": "sunday", "area": "village"}]}),
            "unknown variant `village`",
        ),
    ];
    for (json, expected) in cases {
        let error = serde_json::from_value::<WorkingTime>(json.clone()).unwrap_err();
        assert!(error.to_string().contains(expected), "{json}: {error}");
    }
}
