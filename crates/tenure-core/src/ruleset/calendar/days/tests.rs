use serde_json::{Value, json};

use super::*;

/// A calendar with a mark of each kind that the tests name.
fn calendar() -> Calendar {
    let calendar = json!({
        "year": {"kind": "modern"},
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
        json!({"kind": "mark", "mark": "easter"}),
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
