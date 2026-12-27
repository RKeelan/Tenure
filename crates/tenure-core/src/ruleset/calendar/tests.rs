use serde_json::{Value, json};

use super::*;

/// A calendar on the modern year with a week, a five-day market cycle, a lunisolar reckoning and
/// a mark of every form, written as it serialises.
fn full() -> Value {
    json!({
        "year": {"kind": "modern"},
        "cycles": [
            {
                "id": "week",
                "length": 7,
                "names": ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"],
                "epoch": {"year": 2026, "month": 1, "day": 4},
            },
            {
                "id": "market",
                "length": {"value": 5, "note": "a market every fifth day"},
                "epoch": {"reckoning": "julian", "year": 1100, "month": 1, "day": 1},
            },
        ],
        "lunisolar": {
            "table": [
                {
                    "begins": {"year": 1069, "month": 1, "day": 25},
                    "months": [30, 29, 30, 29, 30, 29, 30, 29, 30, 29, 30, 29],
                },
                {
                    "begins": {"year": 1070, "month": 1, "day": 14},
                    "months": [30, 29, 30, 29, 30, 29, 30, 29, 30, 29, 30, 29, 30],
                    "leap": 7,
                },
            ],
            "rule": "solar-terms",
        },
        "marks": [
            {
                "id": "michaelmas",
                "date": {"kind": "date", "reckoning": "julian", "month": 9, "day": 29},
                "tags": ["term-day"],
            },
            {
                "id": "ash-wednesday",
                "date": {"kind": "offset", "from": {"kind": "anchor", "anchor": "easter"}, "days": -46},
                "tags": ["fast"],
            },
            {
                "id": "advent-sunday",
                "date": {
                    "kind": "offset",
                    "from": {"kind": "anchor", "anchor": "winter-solstice"},
                    "days": {"value": -22, "source": "a computus"},
                    "moved": {"cycle": "week", "day": "sunday", "direction": "nearest"},
                },
            },
            {
                "id": "qingming",
                "date": {"kind": "anchor", "anchor": {"solar-term": 15}},
            },
            {
                "id": "new-year",
                "date": {"kind": "anchor", "anchor": "lunisolar-new-year"},
            },
            {
                "id": "harvest",
                "date": {
                    "kind": "range",
                    "from": {"kind": "anchor", "anchor": {"harvest-start": "wheat"}},
                    "to": {"kind": "anchor", "anchor": {"harvest-end": "wheat"}},
                },
                "settlement_kinds": ["village"],
            },
            {
                "id": "sunday",
                "date": {"kind": "cycle-day", "cycle": "week", "day": 1},
            },
            {
                "id": "lantern-festival",
                "date": {"kind": "date", "reckoning": "lunisolar", "month": 1, "day": 15},
            },
            {
                "id": "second-ululu",
                "date": {"kind": "date", "reckoning": "lunisolar", "month": 6, "day": 1, "leap": true},
            },
            {
                "id": "offering-days",
                "date": {"kind": "lunar-days", "days": [1, 7, 15, "last"]},
            },
            {
                "id": "triennial-sacrifice",
                "date": {
                    "kind": "every",
                    "years": 3,
                    "offset": 1,
                    "date": {"kind": "mark", "mark": "michaelmas"},
                },
            },
            {
                "id": "winter",
                "date": {
                    "kind": "range",
                    "from": {"kind": "mark", "mark": "michaelmas"},
                    "to": {"kind": "date", "month": 3, "day": 25},
                },
            },
            {
                "id": "market-day",
                "date": {
                    "kind": "slot",
                    "default": {"kind": "cycle-day", "cycle": "market", "day": 1},
                },
            },
            {
                "id": "fair",
                "date": {"kind": "slot"},
            },
        ],
    })
}

/// A world calendar of 18 months of 20 days and 5 extra days, with a leap day every four years.
fn world() -> Value {
    let months: Vec<Value> = (1..=18)
        .map(|n| json!({"id": format!("veintena-{n}"), "days": 20}))
        .collect();
    json!({
        "year": {
            "kind": "world",
            "months": months,
            "extra_days": {"id": "nemontemi", "days": 5},
            "leap": {"month": "nemontemi", "rules": [{"every": 4, "days": 1}]},
            "spring_equinox": {"month": "veintena-2", "day": 1},
            "summer_solstice": {"month": "veintena-6", "day": 13},
            "autumn_equinox": {"month": "veintena-11", "day": 5},
            "winter_solstice": {"month": "veintena-15", "day": 17},
        },
        "cycles": [{
            "id": "week",
            "length": 5,
            "epoch": {"year": 1, "month": "veintena-1", "day": 1},
        }],
        "marks": [
            {"id": "new-fire", "date": {"kind": "date", "month": "nemontemi", "day": 6}},
            {"id": "midsummer", "date": {"kind": "anchor", "anchor": "summer-solstice"}},
        ],
    })
}

fn read(json: Value) -> Calendar {
    serde_json::from_value(json).expect("the calendar reads")
}

/// The error checking `json` gives, as `field: message`.
fn error(json: Value) -> String {
    let error = read(json).validate().expect_err("the calendar is refused");
    format!("{}: {}", error.field, error.message)
}

/// `full()` with its marks replaced by a date, a slot and a mark whose date is `date`.
fn with_mark(date: Value) -> Value {
    let mut json = full();
    json["marks"] = json!([
        {"id": "michaelmas", "date": {"kind": "date", "month": 9, "day": 29}},
        {"id": "market-day", "date": {"kind": "slot"}},
        {"id": "under-test", "date": date},
    ]);
    json
}

/// Sets the value at a JSON pointer, adding the last key if it is missing.
fn set(json: &mut Value, pointer: &str, value: Value) {
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    let parent = json.pointer_mut(parent).unwrap();
    match parent {
        Value::Array(items) => items[key.parse::<usize>().unwrap()] = value,
        _ => parent[key] = value,
    }
}

#[test]
fn every_form_reads_checks_and_writes_back() {
    for json in [full(), world()] {
        let calendar = read(json.clone());
        calendar.validate().unwrap();
        assert_eq!(serde_json::to_value(&calendar).unwrap(), json);
        let again: Calendar =
            serde_json::from_value(serde_json::to_value(&calendar).unwrap()).unwrap();
        assert_eq!(again, calendar);
    }
}

#[test]
fn a_declared_year_is_laid_over_the_modern_calendar() {
    let json = json!({
        "year": {
            "kind": "declared",
            "months": [{"id": "first", "days": 180}, {"id": "second", "days": 185}],
            "leap": {"month": "second", "rules": [{"every": 4, "offset": 1, "days": 1}]},
            "first_year": 1519,
            "first_day": {"reckoning": "julian", "year": 1519, "month": 2, "day": 2},
        },
        "cycles": [{
            "id": "count",
            "length": 260,
            "epoch": {"reckoning": "declared", "year": 1521, "month": "second", "day": 186},
        }],
        "marks": [
            {"id": "a", "date": {"kind": "date", "reckoning": "declared", "month": "first", "day": 180}},
            {"id": "b", "date": {"kind": "date", "month": 2, "day": 29}},
            {"id": "c", "date": {"kind": "anchor", "anchor": "easter"}},
        ],
    });
    let calendar = read(json.clone());
    calendar.validate().unwrap();
    assert_eq!(calendar.default_reckoning(), Reckoning::Modern);
    assert_eq!(serde_json::to_value(&calendar).unwrap(), json);
    let BaseYear::Declared { leap, .. } = &calendar.year else {
        panic!("the year is declared");
    };
    let leap = leap.as_ref().unwrap();
    assert_eq!(leap.days_in(1521), 1);
    assert_eq!(leap.days_in(1520), 0);
    assert_eq!(calendar.longest_year(), 366);
    assert_eq!(calendar.shortest_year(), 365);
    assert_eq!(read(full()).longest_year(), 366);
    assert_eq!(read(full()).shortest_year(), 365);
    let mut short = json.clone();
    short["year"]["months"][1]["days"] = json!(180);
    assert_eq!(read(short.clone()).longest_year(), 361);
    assert_eq!(read(short).shortest_year(), 360);
    // 1522 is not a leap year of the declared year, so the 186th day of its second month is not
    // a day.
    let mut json = json;
    json["cycles"][0]["epoch"]["year"] = json!(1522);
    assert_eq!(
        error(json),
        "cycles[count].epoch.day: 186 is not a day of the month `second`, which has 185"
    );
}

#[test]
fn a_world_year_reckons_in_its_own_months() {
    let calendar = read(world());
    assert_eq!(calendar.default_reckoning(), Reckoning::Declared);
}

#[test]
fn day_numbers_agree_between_the_modern_and_julian_calendars() {
    assert_eq!(days_from_modern(1970, 1, 1), 0);
    assert_eq!(days_from_modern(2000, 3, 1), 11_017);
    assert_eq!(days_from_modern(1969, 12, 31), -1);
    assert_eq!(days_from_julian(1969, 12, 19), 0);
    // The Gregorian reform: the day after 4 October 1582 (Julian) was 15 October (Gregorian).
    assert_eq!(
        days_from_julian(1582, 10, 4) + 1,
        days_from_modern(1582, 10, 15)
    );
    assert_eq!(days_from_julian(2000, 2, 17), days_from_modern(2000, 3, 1));
    // In the first century the Julian calendar ran two days ahead of the proleptic Gregorian.
    assert_eq!(days_from_julian(50, 12, 17), days_from_modern(50, 12, 15));
    // Year 0 and before.
    assert_eq!(days_from_modern(0, 3, 1) - days_from_modern(0, 2, 28), 2);
    assert_eq!(days_from_julian(-1, 3, 1) - days_from_julian(-1, 2, 28), 1);
    assert_eq!(days_from_julian(-4, 3, 1) - days_from_julian(-4, 2, 28), 2);
    assert!(!gregorian_leap(1900) && gregorian_leap(2000) && gregorian_leap(-4));
}

#[test]
fn unknown_fields_and_kinds_are_refused() {
    let cases = [
        json!({"year": {"kind": "modern", "months": []}}),
        json!({"year": {"kind": "metric"}}),
        json!({"year": {"kind": "modern"}, "weeks": []}),
        json!({"year": {"kind": "modern"}, "marks": [{"id": "a", "date": {"kind": "date", "month": 1, "day": 1, "hour": 3}}]}),
        json!({"year": {"kind": "modern"}, "marks": [{"id": "a", "date": {"kind": "anchor", "anchor": "candlemas"}}]}),
        json!({"year": {"kind": "modern"}, "marks": [{"id": "a", "date": {"kind": "date", "month": "Jan", "day": 1}}]}),
        json!({"year": {"kind": "modern"}, "marks": [{"id": "a", "date": {"kind": "date", "month": true, "day": 1}}]}),
        json!({"year": {"kind": "modern"}, "marks": [{"id": "a", "date": {"kind": "slot"}}, {"id": "a", "date": {"kind": "slot"}}]}),
    ];
    for json in cases {
        assert!(
            serde_json::from_value::<Calendar>(json.clone()).is_err(),
            "{json} was read"
        );
    }
}

#[test]
fn the_base_year_is_checked() {
    let declared = |months: Value, leap: Value| {
        json!({"year": {
            "kind": "declared",
            "months": months,
            "leap": leap,
            "first_year": 1,
            "first_day": {"year": 1, "month": 1, "day": 1},
        }})
    };
    let one = json!([{"id": "only", "days": 365}]);
    let rule = |month: &str, every: u32, days: i32| json!({"month": month, "rules": [{"every": every, "days": days}]});
    let cases = [
        (
            declared(json!([]), rule("only", 4, 1)),
            "year.months: the year has no months",
        ),
        (
            declared(json!([{"id": "only", "days": 0}]), rule("only", 4, 1)),
            "year.months[only].days: a month has at least 1 day",
        ),
        (
            declared(one.clone(), rule("other", 4, 1)),
            "year.leap.month: there is no month `other`",
        ),
        (
            declared(one.clone(), json!({"month": "only", "rules": []})),
            "year.leap.rules: there are no rules",
        ),
        (
            declared(one.clone(), rule("only", 0, 1)),
            "year.leap.rules[0].every: it must be at least 1",
        ),
        (
            declared(one.clone(), rule("only", 4, -365)),
            "year.leap.rules: the rules can leave the month `only` with 0 days; a month has at least 1",
        ),
    ];
    for (json, expected) in cases {
        assert_eq!(error(json), expected);
    }

    let mut json = declared(one.clone(), rule("only", 4, 1));
    json["year"]["first_day"]["reckoning"] = json!("declared");
    assert_eq!(
        error(json),
        "year.first_day.reckoning: this date cannot be given in the declared year"
    );
    let mut json = declared(one, rule("only", 4, 1));
    json["year"]["first_day"]["day"] = json!(32);
    assert_eq!(
        error(json),
        "year.first_day.day: 32 is not a day of the month, which has 31"
    );

    let mut json = world();
    json["year"]["summer_solstice"]["month"] = json!("veintena-19");
    assert_eq!(
        error(json),
        "year.summer_solstice.month: there is no month `veintena-19`"
    );
    let mut json = world();
    json["year"]["winter_solstice"]["day"] = json!(21);
    assert_eq!(
        error(json),
        "year.winter_solstice.day: 21 is not a day of the month `veintena-15`, which has 20"
    );
}

#[test]
fn cycles_are_checked() {
    let cases = [
        (
            "/cycles/1/length",
            json!(0),
            "cycles[market].length: a cycle has at least 1 day",
        ),
        (
            "/cycles/1/length",
            json!(MAX_CYCLE_LENGTH + 1),
            "cycles[market].length: 36526 days is more than the 36525 that a cycle may have",
        ),
        (
            "/cycles/1/names",
            json!(["a", "b"]),
            "cycles[market].names: there are 2 names for a cycle of 5 days",
        ),
        (
            "/cycles/1/names",
            json!(["a", "b", "c", "d", "a"]),
            "cycles[market].names[4]: `a` is given twice",
        ),
        (
            "/cycles/0/epoch/month",
            json!(13),
            "cycles[week].epoch.month: 13 is not a month of the modern calendar, which are numbered 1 to 12",
        ),
        (
            "/cycles/0/epoch/month",
            json!("march"),
            "cycles[week].epoch.month: `march` is a name, and the months of the modern calendar are numbered 1 to 12",
        ),
        (
            "/cycles/0/epoch/reckoning",
            json!("declared"),
            "cycles[week].epoch.reckoning: the base year is the modern calendar, so there is no declared year",
        ),
        (
            "/cycles/0/epoch/reckoning",
            json!("lunisolar"),
            "cycles[week].epoch.reckoning: this date cannot be given in the lunisolar reckoning",
        ),
        (
            "/cycles/1/epoch/day",
            json!(30),
            "cycles[market].epoch.day: 30 is not a day of the month, which has 29",
        ),
    ];
    for (pointer, value, expected) in cases {
        let mut json = full();
        json["cycles"][1]["epoch"]["month"] = json!(2);
        set(&mut json, pointer, value);
        assert_eq!(error(json), expected, "{pointer}");
    }
    // 1100 is a leap year in the Julian calendar but would not be in the modern.
    let mut json = full();
    json["cycles"][1]["epoch"]["month"] = json!(2);
    json["cycles"][1]["epoch"]["day"] = json!(29);
    read(json).validate().unwrap();
}

#[test]
fn the_lunisolar_reckoning_is_checked() {
    let cases = [
        (
            "/lunisolar",
            json!({}),
            "lunisolar: the reckoning has neither a table nor a rule",
        ),
        (
            "/lunisolar/table/1/begins/day",
            json!(15),
            "lunisolar.table[1].begins: the year must begin on the day after the year before ends, and it begins 1 day later",
        ),
        (
            "/lunisolar/table/0/months/3",
            json!(31),
            "lunisolar.table[0].months[3]: a lunisolar month has 29 or 30 days, not 31",
        ),
        (
            "/lunisolar/table/0/months",
            json!([30, 29]),
            "lunisolar.table[0].months: a lunisolar year has 12 or 13 months, not 2",
        ),
        (
            "/lunisolar/table/0/leap",
            json!(3),
            "lunisolar.table[0].leap: a year of 12 months has no intercalary month",
        ),
        (
            "/lunisolar/table/1/leap",
            json!(1),
            "lunisolar.table[1].leap: the intercalary month is the 2nd to the 13th, not 1",
        ),
        (
            "/lunisolar/table/0/begins/reckoning",
            json!("lunisolar"),
            "lunisolar.table[0].begins.reckoning: this date cannot be given in the lunisolar reckoning",
        ),
    ];
    for (pointer, value, expected) in cases {
        let mut json = full();
        set(&mut json, pointer, value);
        assert_eq!(error(json), expected, "{pointer}");
    }

    let mut json = full();
    json["lunisolar"]["table"][1]
        .as_object_mut()
        .unwrap()
        .remove("leap");
    assert_eq!(
        error(json),
        "lunisolar.table[1].leap: a year of 13 months says which is intercalary"
    );

    let mut json = world();
    json["lunisolar"] = json!({"rule": "spring-equinox"});
    assert_eq!(
        error(json),
        "lunisolar: a lunisolar reckoning follows the Earth's moon and sun, and the base year is the world's own"
    );
}

#[test]
fn date_expressions_are_checked() {
    let cases = [
        (
            json!({"kind": "date", "month": 2, "day": 30}),
            "day: 30 is not a day of the month, which has 29",
        ),
        (
            json!({"kind": "date", "month": 4, "day": 0}),
            "day: 0 is not a day of the month, which has 30",
        ),
        (
            json!({"kind": "date", "month": 4, "day": 1, "leap": true}),
            "leap: only a month of the lunisolar reckoning can be intercalary",
        ),
        (
            json!({"kind": "date", "reckoning": "lunisolar", "month": 1, "day": 31}),
            "day: 31 is not a day of a lunisolar month, which has 30",
        ),
        (
            json!({"kind": "date", "reckoning": "lunisolar", "month": 13, "day": 1}),
            "month: 13 is not a month of the lunisolar reckoning, which are numbered 1 to 12",
        ),
        (
            json!({"kind": "anchor", "anchor": {"solar-term": 20}}),
            "anchor.solar-term: 20 is not the longitude of a solar term, a multiple of 15 from 0 to 345",
        ),
        (
            json!({"kind": "anchor", "anchor": {"solar-term": 360}}),
            "anchor.solar-term: 360 is not the longitude of a solar term, a multiple of 15 from 0 to 345",
        ),
        (
            json!({"kind": "offset", "from": {"kind": "anchor", "anchor": "easter"}, "moved": {"cycle": "fortnight", "day": 1, "direction": "on-or-after"}}),
            "moved.cycle: there is no cycle `fortnight`",
        ),
        (
            json!({"kind": "offset", "from": {"kind": "anchor", "anchor": "easter"}, "moved": {"cycle": "week", "day": 8, "direction": "on-or-before"}}),
            "moved.day: 8 is not a day of the cycle `week`, from 1 to 7",
        ),
        (
            json!({"kind": "cycle-day", "cycle": "week", "day": "sabbath"}),
            "day: the cycle `week` has no day `sabbath`",
        ),
        (
            json!({"kind": "cycle-day", "cycle": "market", "day": "first"}),
            "day: the cycle `market` has no day `first`",
        ),
        (
            json!({"kind": "lunar-days", "days": []}),
            "days: there are no days",
        ),
        (
            json!({"kind": "lunar-days", "days": [1, 31]}),
            "days[1]: 31 is not a day of a lunisolar month, from 1 to 30",
        ),
        (
            json!({"kind": "lunar-days", "days": [15, 7]}),
            "days[1]: 7 does not come after 15: the days must ascend",
        ),
        (
            json!({"kind": "range", "from": {"kind": "cycle-day", "cycle": "week", "day": 1}, "to": {"kind": "date", "month": 1, "day": 1}}),
            "from: an end of a range must be a date, an anchor, an offset, or a mark that is one of these",
        ),
        (
            json!({"kind": "range", "from": {"kind": "date", "month": 1, "day": 1}, "to": {"kind": "mark", "mark": "market-day"}}),
            "to: an end of a range must be a date, an anchor, an offset, or a mark that is one of these",
        ),
        (
            json!({"kind": "range", "from": {"kind": "date", "month": 1, "day": 1}, "to": {"kind": "date", "month": 1, "day": 32}}),
            "to.day: 32 is not a day of the month, which has 31",
        ),
        (
            json!({"kind": "every", "years": 0, "date": {"kind": "date", "month": 1, "day": 1}}),
            "years: it must be at least 1",
        ),
        (
            json!({"kind": "every", "years": 2, "date": {"kind": "from-start", "days": 30}}),
            "date: a day counted from the start of an obligation does not repeat by years",
        ),
        (
            json!({"kind": "every", "years": 2, "date": {"kind": "lunar-days", "days": [0]}}),
            "date.days[0]: 0 is not a day of a lunisolar month, from 1 to 30",
        ),
        (
            json!({"kind": "from-start", "days": 30}),
            ": only an obligation's own dates can be counted from its start",
        ),
        (
            json!({"kind": "mark", "mark": "lammas"}),
            "mark: there is no mark `lammas`",
        ),
        (
            json!({"kind": "slot", "default": {"kind": "slot"}}),
            "default: only a mark's whole expression can be a slot",
        ),
        (
            json!({"kind": "every", "years": 2, "date": {"kind": "slot"}}),
            "date: only a mark's whole expression can be a slot",
        ),
    ];
    for (date, expected) in cases {
        let expected = format!("marks[under-test].date.{expected}").replace(".date.:", ".date:");
        assert_eq!(error(with_mark(date.clone())), expected, "{date}");
    }
}

#[test]
fn reckonings_and_anchors_must_exist_in_the_calendar() {
    let mut json = full();
    json.as_object_mut().unwrap().remove("lunisolar");
    json["marks"] =
        json!([{"id": "a", "date": {"kind": "anchor", "anchor": "lunisolar-new-year"}}]);
    assert_eq!(
        error(json.clone()),
        "marks[a].date.anchor: the calendar has no lunisolar reckoning"
    );
    json["marks"] = json!([{"id": "a", "date": {"kind": "lunar-days", "days": [1]}}]);
    assert_eq!(
        error(json.clone()),
        "marks[a].date: the calendar has no lunisolar reckoning"
    );
    json["marks"] = json!([{"id": "a", "date": {"kind": "date", "reckoning": "lunisolar", "month": 1, "day": 1}}]);
    assert_eq!(
        error(json.clone()),
        "marks[a].date.reckoning: the calendar has no lunisolar reckoning"
    );
    json["marks"] = json!([{"id": "a", "date": {"kind": "date", "month": "first", "day": 1}}]);
    assert_eq!(
        error(json),
        "marks[a].date.month: `first` is a name, and the months of the modern calendar are numbered 1 to 12"
    );

    let cases = [
        (
            json!({"kind": "anchor", "anchor": "easter"}),
            "marks[a].date.anchor: Easter is reckoned on the Earth's year, and the base year is the world's own",
        ),
        (
            json!({"kind": "anchor", "anchor": {"solar-term": 0}}),
            "marks[a].date.anchor: the solar terms are the Earth's, and the base year is the world's own",
        ),
        (
            json!({"kind": "date", "reckoning": "modern", "month": 1, "day": 1}),
            "marks[a].date.reckoning: the base year is the world's own, so there are no modern or Julian dates",
        ),
        (
            json!({"kind": "date", "month": 1, "day": 1}),
            "marks[a].date.month: the months of the declared year are given by name",
        ),
        (
            json!({"kind": "date", "month": "nemontemi", "day": 7}),
            "marks[a].date.day: 7 is not a day of the month `nemontemi`, which has 6",
        ),
    ];
    for (date, expected) in cases {
        let mut json = world();
        json["marks"] = json!([{"id": "a", "date": date}]);
        assert_eq!(error(json), expected);
    }
    let mut json = world();
    json["cycles"][0]["epoch"]["month"] = json!(1);
    assert_eq!(
        error(json),
        "cycles[week].epoch.month: the months of the declared year are given by name"
    );
}

#[test]
fn marks_are_checked() {
    let mut json = full();
    json["marks"] = json!([
        {"id": "a", "date": {"kind": "range", "from": {"kind": "mark", "mark": "b"}, "to": {"kind": "date", "month": 1, "day": 1}}},
        {"id": "b", "date": {"kind": "every", "years": 2, "date": {"kind": "mark", "mark": "a"}}},
    ]);
    assert_eq!(error(json), "marks[a].date: the mark refers back to itself");

    let mut json = full();
    json["marks"] = json!([
        {"id": "a", "date": {"kind": "slot", "default": {"kind": "mark", "mark": "a"}}},
    ]);
    assert_eq!(error(json), "marks[a].date: the mark refers back to itself");

    let mut json = full();
    json["marks"] = json!([
        {"id": "a", "date": {"kind": "date", "month": 1, "day": 1}},
        {"id": "b", "date": {"kind": "mark", "mark": "a"}},
        {"id": "c", "date": {"kind": "range", "from": {"kind": "mark", "mark": "b"}, "to": {"kind": "mark", "mark": "a"}}},
        {"id": "d", "date": {"kind": "slot", "default": {"kind": "every", "years": 2, "date": {"kind": "mark", "mark": "c"}}}},
    ]);
    read(json).validate().unwrap();

    let mut json = full();
    json["marks"][0]["tags"] = json!(["term-day", "term-day"]);
    assert_eq!(
        error(json),
        "marks[michaelmas].tags[1]: `term-day` is given twice"
    );
    let mut json = full();
    json["marks"][0]["settlement_kinds"] = json!(["town", "town"]);
    assert_eq!(
        error(json),
        "marks[michaelmas].settlement_kinds[1]: `town` is given twice"
    );
    let mut json = full();
    json["marks"] = json!([{"id": "a", "date": {"kind": "slot", "default": {"kind": "date", "month": 2, "day": 30}}}]);
    assert_eq!(
        error(json),
        "marks[a].date.default.day: 30 is not a day of the month, which has 29"
    );
}

#[test]
fn an_obligation_may_count_days_from_its_start() {
    let calendar = read(full());
    let expr: DateExpr =
        serde_json::from_value(json!({"kind": "from-start", "days": 180})).unwrap();
    calendar.check_expr(&expr, Holder::Obligation).unwrap();
    assert!(calendar.check_expr(&expr, Holder::Shared).is_err());
    let range: DateExpr = serde_json::from_value(json!({
        "kind": "range",
        "from": {"kind": "date", "month": 1, "day": 1},
        "to": {"kind": "from-start", "days": 10},
    }))
    .unwrap();
    assert_eq!(
        calendar
            .check_expr(&range, Holder::Obligation)
            .unwrap_err()
            .field,
        "to"
    );
}

#[test]
fn reckonings_have_names_for_messages() {
    assert_eq!(Reckoning::Julian.to_string(), "the Julian calendar");
    assert_eq!(Reckoning::Declared.to_string(), "the declared year");
}

/// A declared year with a February of 28 days and the Gregorian leap rule, and a mark on
/// February `day`.
fn gregorian_february(day: u32) -> Value {
    json!({
        "year": {
            "kind": "declared",
            "months": [{"id": "jan", "days": 31}, {"id": "feb", "days": 28}, {"id": "rest", "days": 306}],
            "leap": {"month": "feb", "rules": [
                {"every": 4, "days": 1},
                {"every": 100, "days": -1},
                {"every": 400, "days": 1},
            ]},
            "first_year": 2000,
            "first_day": {"year": 2000, "month": 1, "day": 1},
        },
        "marks": [{"id": "a", "date": {"kind": "date", "reckoning": "declared", "month": "feb", "day": day}}],
    })
}

#[test]
fn a_yearly_day_must_fall_in_some_year_of_the_leap_rule() {
    read(gregorian_february(29)).validate().unwrap();
    assert_eq!(
        error(gregorian_february(30)),
        "marks[a].date.day: 30 is not a day of the month `feb`, which has 29"
    );
    let rule: LeapRule = serde_json::from_value(json!({"month": "feb", "rules": [
        {"every": 4, "days": 1},
        {"every": 100, "days": -1},
        {"every": 400, "days": 1},
    ]}))
    .unwrap();
    assert_eq!(rule.period(), Some(400));
    assert_eq!(rule.extremes(), Some((0, 1)));
    // Offsets shift which years a rule picks, so two rules may never pick the same year.
    let rule: LeapRule = serde_json::from_value(json!({"month": "feb", "rules": [
        {"every": 2, "days": 1},
        {"every": 2, "offset": 1, "days": 1},
    ]}))
    .unwrap();
    assert_eq!(rule.extremes(), Some((1, 1)));
}

#[test]
fn leap_rules_must_repeat_within_the_limit() {
    let mut json = gregorian_february(1);
    json["year"]["leap"]["rules"] = json!([{"every": 9973, "days": 1}, {"every": 9967, "days": 1}]);
    assert_eq!(
        error(json),
        "year.leap.rules: the rules repeat only over more than 10000 years; the least common \
         multiple of their `every` may be at most 10000"
    );
}

#[test]
fn an_offset_counts_from_any_single_day() {
    // Ember Wednesday: the Wednesday after Holy Cross, a fixed Julian feast.
    let mut json = full();
    json["marks"] = json!([
        {"id": "holy-cross", "date": {"kind": "date", "reckoning": "julian", "month": 9, "day": 14}},
        {"id": "ember-wednesday", "date": {
            "kind": "offset",
            "from": {"kind": "mark", "mark": "holy-cross"},
            "days": 1,
            "moved": {"cycle": "week", "day": "wednesday", "direction": "on-or-after"},
        }},
        {"id": "ember-friday", "date": {"kind": "offset", "from": {"kind": "mark", "mark": "ember-wednesday"}, "days": 2}},
        {"id": "ember-days", "date": {
            "kind": "range",
            "from": {"kind": "mark", "mark": "ember-wednesday"},
            "to": {"kind": "mark", "mark": "ember-friday"},
        }},
    ]);
    read(json).validate().unwrap();

    let cases = [
        (
            json!({"kind": "offset", "from": {"kind": "anchor", "anchor": "easter"}}),
            "marks[under-test].date: an offset has `days`, `moved` or both",
        ),
        (
            json!({"kind": "offset", "from": {"kind": "cycle-day", "cycle": "week", "day": 1}, "days": 1}),
            "marks[under-test].date.from: an offset is counted from a date, an anchor, an offset, or a mark that is one of these",
        ),
        (
            json!({"kind": "offset", "from": {"kind": "date", "month": 2, "day": 30}, "days": 1}),
            "marks[under-test].date.from.day: 30 is not a day of the month, which has 29",
        ),
    ];
    for (date, expected) in cases {
        assert_eq!(error(with_mark(date)), expected);
    }

    let mut json = full();
    json["marks"] = json!([
        {"id": "a", "date": {"kind": "offset", "from": {"kind": "mark", "mark": "b"}, "days": 1}},
        {"id": "b", "date": {"kind": "offset", "from": {"kind": "mark", "mark": "a"}, "days": 1}},
    ]);
    assert_eq!(error(json), "marks[a].date: the mark refers back to itself");
}

#[test]
fn lunar_days_may_end_with_the_last_day() {
    for (days, expected) in [
        (
            json!(["last", 1]),
            "marks[under-test].date.days[0]: `last` may come only at the end of the days",
        ),
        (
            json!([1, "last", "last"]),
            "marks[under-test].date.days[1]: `last` may come only at the end of the days",
        ),
    ] {
        assert_eq!(
            error(with_mark(json!({"kind": "lunar-days", "days": days}))),
            expected
        );
    }
    read(with_mark(json!({"kind": "lunar-days", "days": ["last"]})))
        .validate()
        .unwrap();
    let wrong = with_mark(json!({"kind": "lunar-days", "days": ["first"]}));
    let error = serde_json::from_value::<Calendar>(wrong).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("`first` is not a day of a lunisolar month"),
        "{error}"
    );
}

#[test]
fn the_seasons_of_a_world_year_are_in_order_on_days_of_every_year() {
    let message = "year: the equinoxes and solstices must be four different days, falling in the \
                   order spring equinox, summer solstice, autumn equinox, winter solstice around \
                   the year";
    let set = |key: &str, month: &str, day: u32| {
        let mut json = world();
        json["year"][key] = json!({"month": month, "day": day});
        json
    };
    // The order may pass the end of the year anywhere.
    read(set("spring_equinox", "nemontemi", 2))
        .validate()
        .unwrap();
    assert_eq!(error(set("summer_solstice", "veintena-2", 1)), message);
    assert_eq!(error(set("autumn_equinox", "veintena-3", 1)), message);
    assert_eq!(error(set("winter_solstice", "veintena-8", 1)), message);
    read(set("winter_solstice", "veintena-1", 1))
        .validate()
        .unwrap();
    // The sixth extra day falls only in leap years.
    assert_eq!(
        error(set("winter_solstice", "nemontemi", 6)),
        "year.winter_solstice.day: 6 is not a day of the month `nemontemi`, which has 5"
    );
}

#[test]
fn extra_days_belong_to_no_month() {
    let calendar = read(world());
    let BaseYear::World {
        extra_days, months, ..
    } = &calendar.year
    else {
        panic!("the year is a world year");
    };
    assert_eq!(months.len(), 18);
    assert_eq!(extra_days.as_ref().unwrap().days.get(), 5);

    let mut json = world();
    json["year"]["extra_days"]["id"] = json!("veintena-3");
    assert_eq!(
        error(json),
        "year.extra_days.id: `veintena-3` is already the name of a month"
    );
    let mut json = world();
    json["year"]["extra_days"]["days"] = json!(0);
    assert_eq!(
        error(json),
        "year.extra_days.days: there is at least 1 extra day"
    );
}

/// A calendar of `count` marks, each dated by the next but for the last, which has the date
/// `last`.
fn chain_of_marks(count: usize, last: &str) -> Calendar {
    let mark = |at: usize| {
        format!(
            r#"{{"id":"m{at}","date":{{"kind":"mark","mark":"m{}"}}}}"#,
            at + 1
        )
    };
    let mut marks: Vec<String> = (1..count).map(mark).collect();
    marks.push(format!(r#"{{"id":"m{count}","date":{last}}}"#));
    let marks = marks.join(",");
    // More than the 4 MB that a ruleset has at most in a snapshot.
    assert!(count < 80_000 || marks.len() > 4 << 20);
    serde_json::from_str(&format!(
        r#"{{"year":{{"kind":"modern"}},"marks":[{marks}]}}"#
    ))
    .unwrap()
}

#[test]
fn a_chain_of_marks_has_an_end_and_is_not_long() {
    let date = r#"{"kind":"date","month":1,"day":1}"#;
    let calendar = chain_of_marks(MAX_MARK_CHAIN, date);
    calendar.validate().unwrap();
    let first = serde_json::from_value(json!({"kind": "mark", "mark": "m1"})).unwrap();
    assert!(calendar.is_single_day(&first));
    calendar.check_span(&first).unwrap();

    for count in [MAX_MARK_CHAIN + 1, 80_000] {
        let calendar = chain_of_marks(count, date);
        let error = calendar.validate().unwrap_err();
        assert_eq!(error.field, "marks[m1].date");
        assert_eq!(
            error.message,
            format!(
                "the mark starts a chain of {count} marks, each dated by the next, and a chain has \
                 at most 100"
            )
        );
        // The walks themselves come to the end of any chain.
        assert!(calendar.is_single_day(&first));
        assert!(calendar.is_span(&first));
    }

    let calendar = chain_of_marks(80_000, r#"{"kind":"mark","mark":"m70000"}"#);
    let error = calendar.validate().unwrap_err();
    assert_eq!(error.field, "marks[m70000].date");
    assert_eq!(error.message, "the mark refers back to itself");
}
