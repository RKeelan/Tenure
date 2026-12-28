use serde_json::{Value, json};

use super::*;

/// A calendar with a mark of each kind that the tests name.
fn calendar() -> Calendar {
    let calendar = json!({
        "year": {"kind": "modern"},
        "cycles": [
            {
                "id": "seven",
                "length": 7,
                "names": ["sun", "mon", "tue", "wed", "thu", "fri", "sat"],
                "epoch": {"year": 1970, "month": 1, "day": 4},
            },
            {"id": "eight", "length": 8, "epoch": {"year": 1970, "month": 1, "day": 1}},
            {"id": "one", "length": 1, "epoch": {"year": 1970, "month": 1, "day": 1}},
        ],
        "marks": [
            {"id": "harvest", "date": range(date(7, 25), date(9, 7))},
            {"id": "easter", "date": {"kind": "anchor", "anchor": "easter"}},
        ],
    });
    serde_json::from_value(calendar).unwrap()
}

fn date(month: u32, day: u32) -> Value {
    json!({"kind": "date", "month": month, "day": day})
}

fn range(from: Value, to: Value) -> Value {
    json!({"kind": "range", "from": from, "to": to})
}

fn anchor(anchor: Value) -> Value {
    json!({"kind": "anchor", "anchor": anchor})
}

/// A crop named rye, harvested on the days of the mark.
fn crops() -> Declarations<Crop> {
    let rye = json!([{
        "id": "rye",
        "land_kind": "arable",
        "group": "grain",
        "outputs": [{"good": "rye", "quantity": 1}],
        "harvest": {"kind": "mark", "mark": "harvest"},
        "tasks": [],
    }]);
    serde_json::from_value(rye).unwrap()
}

/// The first end of `span` from a modern date on.
fn next(span: Value, from: (i64, u32, u32)) -> Option<i64> {
    let span = serde_json::from_value(span).unwrap();
    let (year, month, day) = from;
    calendar().next_last_day(&span, &crops(), days_from_modern(year, month, day))
}

#[test]
fn a_date_falls_on_the_day_itself_or_in_the_year_after() {
    for year in [-401, 0, 99, 1200, 1969, 1970, 2024, 2_000_000_000] {
        for (month, day) in [(1, 1), (2, 28), (7, 25), (12, 31)] {
            let this = days_from_modern(year, month, day);
            assert_eq!(next(date(month, day), (year, month, day)), Some(this));
            let later = calendar().next_last_day(
                &serde_json::from_value(date(month, day)).unwrap(),
                &crops(),
                this + 1,
            );
            assert_eq!(later, Some(days_from_modern(year + 1, month, day)));
        }
    }
}

#[test]
fn the_last_day_of_february_in_a_leap_year_waits_for_one() {
    let leap = |year| Some(days_from_modern(year, 2, 29));
    assert_eq!(next(date(2, 29), (2021, 1, 1)), leap(2024));
    // 1900 was not a leap year.
    assert_eq!(next(date(2, 29), (1896, 3, 1)), leap(1904));
}

#[test]
fn a_julian_date_falls_later_in_the_modern_calendar_as_the_centuries_pass() {
    let michaelmas = json!({"kind": "date", "reckoning": "julian", "month": 9, "day": 29});
    let expected = Some(days_from_modern(1250, 10, 6));
    assert_eq!(next(michaelmas.clone(), (1250, 1, 1)), expected);
    let expected = Some(days_from_modern(1900, 10, 12));
    assert_eq!(next(michaelmas.clone(), (1900, 1, 1)), expected);
    // A million years on, the two are 20 years apart.
    let day = next(michaelmas, (1_000_000, 1, 1)).unwrap();
    assert!((0..=366).contains(&(day - days_from_modern(1_000_000, 1, 1))));
}

#[test]
fn a_range_ends_on_its_last_day_even_across_a_new_year() {
    let harvest = json!({"kind": "mark", "mark": "harvest"});
    let expected = Some(days_from_modern(101, 9, 7));
    assert_eq!(next(harvest, (100, 9, 8)), expected);
    let olives = range(date(11, 1), date(2, 28));
    let expected = Some(days_from_modern(100, 2, 28));
    assert_eq!(next(olives, (100, 1, 1)), expected);
}

#[test]
fn an_offset_and_a_harvest_are_counted_from_their_days() {
    let new_year = json!({"kind": "offset", "from": date(1, 1), "days": -1});
    let expected = Some(days_from_modern(100, 12, 31));
    assert_eq!(next(new_year, (100, 1, 1)), expected);

    let start =
        json!({"kind": "offset", "from": anchor(json!({"harvest-start": "rye"})), "days": 3});
    let expected = Some(days_from_modern(100, 7, 28));
    assert_eq!(next(start, (100, 7, 26)), expected);
    let gleaning = range(
        anchor(json!({"harvest-start": "rye"})),
        anchor(json!({"harvest-end": "rye"})),
    );
    let expected = Some(days_from_modern(100, 9, 7));
    assert_eq!(next(gleaning, (100, 8, 1)), expected);
}

#[test]
fn what_the_calendar_cannot_work_out_has_no_day() {
    let moved = json!({"cycle": "week", "day": 1, "direction": "nearest"});
    let undated = [
        anchor(json!("spring-equinox")),
        anchor(json!({"solar-term": 15})),
        json!({"kind": "offset", "from": date(1, 1), "moved": moved}),
        json!({"kind": "date", "reckoning": "lunisolar", "month": 8, "day": 15}),
        json!({"kind": "date", "month": "thaw", "day": 15}),
        json!({"kind": "cycle-day", "cycle": "week", "day": 1}),
    ];
    for span in undated {
        assert_eq!(next(span.clone(), (100, 1, 1)), None, "{span}");
    }
}

/// Whether an expression falls on a day.
fn falls(date: &Value, day: i64) -> Option<bool> {
    let date = serde_json::from_value(date.clone()).unwrap();
    calendar().falls_on(&date, &crops(), day)
}

#[test]
fn easter_is_the_sunday_of_the_julian_computus() {
    let easter = anchor(json!("easter"));
    let sunday = json!({"kind": "cycle-day", "cycle": "seven", "day": "sun"});
    // Known dates of Easter in the Julian calendar.
    for (year, month, day) in [
        (1066, 4, 16),
        (1204, 4, 25),
        (1250, 3, 27),
        (1300, 4, 10),
        (2024, 4, 22),
    ] {
        let expected = days_from_julian(year, month, day);
        assert_eq!(next(easter.clone(), (year, 1, 20)), Some(expected));
        assert_eq!(falls(&easter, expected), Some(true));
        assert_eq!(falls(&easter, expected + 1), Some(false));
    }
    for year in -700..2100 {
        let first = days_from_julian(year, 3, 22);
        let day = next_from(&easter, first);
        assert!((first..first + 35).contains(&day), "{year}");
        assert_eq!(falls(&sunday, day), Some(true), "{year}");
    }
}

/// The first day from `from` on that is the last of `span`.
fn next_from(span: &Value, from: i64) -> i64 {
    let span = serde_json::from_value(span.clone()).unwrap();
    calendar().next_last_day(&span, &crops(), from).unwrap()
}

#[test]
fn a_day_of_a_cycle_comes_round_for_ever() {
    let named = json!({"kind": "cycle-day", "cycle": "seven", "day": "sat"});
    let numbered = json!({"kind": "cycle-day", "cycle": "eight", "day": 3});
    for day in -100..100 {
        assert_eq!(falls(&named, day), Some((day - 2) % 7 == 0), "{day}");
        assert_eq!(falls(&numbered, day), Some((day - 2) % 8 == 0), "{day}");
    }
}

/// The day of a cycle to which `day` moves, found by looking at the days about it.
fn moved_by_search(cycle: &str, day: i64, direction: &str) -> i64 {
    let first = json!({"kind": "cycle-day", "cycle": cycle, "day": 1});
    let mut after = day..;
    let after = after.find(|&day| falls(&first, day).unwrap()).unwrap();
    let mut before = (0..).map(|back| day - back);
    let before = before.find(|&day| falls(&first, day).unwrap()).unwrap();
    match direction {
        "on-or-after" => after,
        "on-or-before" => before,
        _ if after - day <= day - before => after,
        _ => before,
    }
}

#[test]
fn an_offset_moves_to_a_day_of_a_cycle() {
    for cycle in ["one", "seven", "eight"] {
        for direction in ["on-or-after", "on-or-before", "nearest"] {
            let moved = json!({"cycle": cycle, "day": 1, "direction": direction});
            let wake = json!({"kind": "offset", "from": date(1, 3), "days": -5, "moved": moved});
            let years = 1998..2004;
            let expected: Vec<i64> = years
                .map(|year| moved_by_search(cycle, days_from_modern(year, 1, 3) - 5, direction))
                .collect();
            let days = days_from_modern(1998, 6, 1)..days_from_modern(2002, 6, 1);
            for day in days {
                let on = expected.contains(&day);
                assert_eq!(falls(&wake, day), Some(on), "{cycle} {direction} {day}");
                let next = expected.iter().find(|&&date| date >= day);
                assert_eq!(Some(&next_from(&wake, day)), next, "{cycle} {direction}");
            }
        }
    }
}

#[test]
fn a_range_holds_the_days_from_one_end_to_the_next_occurrence_of_the_other() {
    let moved = |month: u32, day: u32, direction: &str| {
        let moved = json!({"cycle": "seven", "day": 1, "direction": direction});
        json!({"kind": "offset", "from": date(month, day), "moved": moved})
    };
    for direction in ["on-or-after", "on-or-before", "nearest"] {
        let ends = [
            (date(3, 1), date(5, 31)),
            (date(11, 1), date(2, 28)),
            (date(2, 29), date(3, 2)),
            (date(6, 1), date(6, 1)),
            (moved(12, 28, direction), moved(1, 5, direction)),
        ];
        for (from, to) in ends {
            let whole = range(from.clone(), to.clone());
            let mut inside = false;
            for day in days_from_modern(1995, 7, 1)..days_from_modern(2005, 7, 1) {
                inside |= falls(&from, day).unwrap();
                assert_eq!(falls(&whole, day), Some(inside), "{whole} {day}");
                inside &= !falls(&to, day).unwrap();
            }
        }
    }
}

#[test]
fn an_expression_may_hold_only_in_some_years() {
    let days = range(date(12, 30), date(1, 2));
    let games = json!({"kind": "every", "years": 4, "offset": 2, "date": days});
    let on = |year, month, day| falls(&games, days_from_modern(year, month, day));
    assert_eq!(on(1998, 12, 31), Some(true));
    // The days after the new year are in another year.
    assert_eq!(on(1999, 1, 1), Some(false));
    assert_eq!(on(1998, 1, 1), Some(true));
    assert_eq!(on(2002, 12, 29), Some(false));
    assert_eq!(on(-2, 12, 31), Some(true));
}

#[test]
fn a_slot_falls_on_its_default_or_never() {
    let filled = json!({"kind": "slot", "default": date(5, 1)});
    let day = days_from_modern(1300, 5, 1);
    assert_eq!(falls(&filled, day), Some(true));
    assert_eq!(falls(&filled, day + 1), Some(false));
    assert_eq!(falls(&json!({"kind": "slot"}), day), Some(false));
}

#[test]
fn the_marks_of_a_day_are_those_that_apply_and_fall_on_it() {
    let calendar: Calendar = serde_json::from_value(json!({
        "year": {"kind": "modern"},
        "marks": [
            {"id": "may-day", "date": date(5, 1)},
            {"id": "equinox", "date": anchor(json!("spring-equinox"))},
            {"id": "spring", "date": range(date(3, 1), date(5, 31))},
            {"id": "winter", "date": range(date(12, 1), date(2, 28))},
        ],
    }))
    .unwrap();
    let day = days_from_modern(1300, 5, 1);
    let crops = crops();
    let marks = calendar.marks_on(&crops, day, |mark| mark.id.as_str() != "equinox");
    let marks: Vec<&str> = marks.unwrap().iter().map(|mark| mark.id.as_str()).collect();
    assert_eq!(marks, ["may-day", "spring"]);
    let unknown = calendar.marks_on(&crops, day, |_| true).unwrap_err();
    assert_eq!(unknown.id.as_str(), "equinox");
}

#[test]
fn whether_an_expression_that_is_not_worked_out_falls_on_a_day_is_not_known() {
    for date in [
        anchor(json!("winter-solstice")),
        json!({"kind": "lunar-days", "days": [1, 15]}),
        json!({"kind": "from-start", "days": 3}),
        json!({"kind": "cycle-day", "cycle": "week", "day": 1}),
        json!({"kind": "cycle-day", "cycle": "seven", "day": "moonday"}),
        json!({"kind": "mark", "mark": "unknown"}),
        range(date(1, 1), anchor(json!("summer-solstice"))),
    ] {
        assert_eq!(falls(&date, 0), None, "{date}");
    }
}

#[test]
fn only_a_modern_year_has_a_first_day() {
    let mut calendar = calendar();
    let first = Some(days_from_modern(100, 1, 1));
    assert_eq!(calendar.first_day_of(100), first);
    let day = json!({"month": "thaw", "day": 1});
    calendar.year = serde_json::from_value(json!({
        "kind": "world",
        "months": [{"id": "thaw", "days": 300}],
        "spring_equinox": day,
        "summer_solstice": day,
        "autumn_equinox": day,
        "winter_solstice": day,
    }))
    .unwrap();
    assert_eq!(calendar.first_day_of(100), None);
    let every = json!({"kind": "every", "years": 1, "date": {"kind": "slot"}});
    let every = serde_json::from_value(every).unwrap();
    assert_eq!(calendar.falls_on(&every, &crops(), 0), None);
    assert!(!calendar.is_dated(&every, &crops()));
}

#[test]
fn a_chain_of_harvests_may_be_as_long_as_a_ruleset() {
    let count = 25_000;
    // Each harvest ends the day after the next crop's.
    let crop = |at: usize, harvest: &str| {
        format!(
            r#"{{"id":"c{at}","land_kind":"arable","group":"grain","outputs":[{{"good":"rye","quantity":1}}],"harvest":{harvest},"tasks":[]}}"#
        )
    };
    let after = |at: usize| {
        format!(
            r#"{{"kind":"offset","from":{{"kind":"anchor","anchor":{{"harvest-end":"c{at}"}}}},"days":1}}"#
        )
    };
    let mut crops: Vec<String> = (1..count).map(|at| crop(at, &after(at + 1))).collect();
    crops.push(crop(count, &date(1, 1).to_string()));
    let crops = format!("[{}]", crops.join(","));
    // More than the 4 MB that a ruleset has at most in a snapshot.
    assert!(crops.len() > 4 << 20);
    let crops: Declarations<Crop> = serde_json::from_str(&crops).unwrap();
    let span = serde_json::from_value(anchor(json!({"harvest-end": "c1"}))).unwrap();
    let day = days_from_modern(2000, 1, 1) + 24_999;
    assert_eq!(calendar().next_last_day(&span, &crops, day), Some(day));
}
