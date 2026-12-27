use serde_json::json;

use super::super::super::calendar::days_from_modern;
use super::*;

/// The daylight at a latitude in tenths of a degree, on a day of 2026.
fn daylight(tenths: i16, month: u32, day: u32) -> u32 {
    let latitude = Latitude::from_tenths(tenths).unwrap();
    latitude.daylight(days_from_modern(2026, month, day))
}

/// Checks a day's minutes against an almanac's hours and minutes.
fn is_near(minutes: u32, hours: u32, rest: u32) {
    let almanac = hours * 60 + rest;
    assert!(
        minutes.abs_diff(almanac) <= 3,
        "{minutes} minutes against {almanac}"
    );
}

#[test]
fn a_day_is_as_long_as_almanacs_have_it() {
    // The longest and the shortest day of the U.S. Naval Observatory's table "Comparative Lengths of
    // Days and Nights", and those that almanacs give for 2026 in Rome and in Paris.
    let days = [
        (250, (13, 42), (10, 35)),
        (350, (14, 31), (9, 48)),
        (419, (15, 13), (9, 7)),
        (489, (16, 10), (8, 14)),
    ];
    for (latitude, longest, shortest) in days {
        is_near(daylight(latitude, 6, 21), longest.0, longest.1);
        is_near(daylight(latitude, 12, 21), shortest.0, shortest.1);
        // The south has its longest day when the north has its shortest.
        is_near(daylight(-latitude, 12, 21), longest.0, longest.1);
        // At the equinoxes day and night are equal, but for the light that the air bends and the
        // width of the sun.
        for (month, day) in [(3, 20), (9, 23)] {
            is_near(daylight(latitude, month, day), 12, 9);
        }
    }
}

#[test]
fn the_sun_does_not_set_or_rise_near_a_pole() {
    for latitude in [696, 900] {
        assert_eq!(daylight(latitude, 6, 21), 1440);
        assert_eq!(daylight(latitude, 12, 21), 0);
        assert_eq!(daylight(-latitude, 6, 21), 0);
        assert_eq!(daylight(-latitude, 12, 21), 1440);
    }
    assert_eq!(Latitude::from_tenths(901), None);
    assert_eq!(Latitude::from_tenths(-901), None);
    assert_eq!(Latitude::from_tenths(-900).unwrap().tenths(), -900);
}

#[test]
fn every_day_at_every_latitude_has_a_length_that_changes_little_from_the_day_before() {
    for tenths in (-900..=900).step_by(25) {
        let latitude = Latitude::from_tenths(tenths).unwrap();
        let mut before = latitude.daylight(-1);
        for day in 0..=366 {
            let minutes = latitude.daylight(day);
            assert!(minutes <= 1440);
            // Nearer the poles the last days before the sun stays up lengthen fast.
            if tenths.abs() <= 600 {
                assert!(minutes.abs_diff(before) <= 7, "{tenths} on day {day}");
            }
            before = minutes;
        }
    }
    // The first and last days that a number holds in a run, and days long before it.
    let latitude = Latitude::from_tenths(419).unwrap();
    for day in [-10_000_000_000, i64::from(i32::MIN), 10_000_000_000] {
        assert!((540..=920).contains(&latitude.daylight(day)));
    }
}

#[test]
fn the_table_holds_sines() {
    for degrees in 0..=90_usize {
        let (sine, cosine) = (SINES[degrees], SINES[90 - degrees]);
        let error = (sine * sine + cosine * cosine - ONE * ONE).abs();
        assert!(error <= 2 * ONE, "{degrees}");
        // The sine of twice an angle is twice the product of its sine and its cosine.
        if degrees <= 45 {
            let double = SINES[2 * degrees];
            assert!((double - 2 * sine * cosine / ONE).abs() <= 3, "{degrees}");
        }
    }
    assert_eq!(SINES[30], ONE / 2);
    for degrees in -90..=90 {
        assert_eq!(arcsine(sine(degrees * 1000)), degrees * 1000);
    }
}

#[test]
fn a_ruleset_gives_the_daylight_by_latitude_or_by_a_table() {
    let calendar: Calendar = serde_json::from_value(json!({"year": {"kind": "modern"}})).unwrap();
    let working_time = |daylight| -> WorkingTime {
        serde_json::from_value(json!({"daylight": daylight})).unwrap()
    };
    let paris = Latitude::from_tenths(489);
    let rule = working_time(json!({"kind": "latitude"}));
    let june = days_from_modern(100, 6, 21);
    let minutes = rule.daylight_on(&calendar, paris, june).unwrap();
    is_near(minutes, 16, 10);
    assert_eq!(rule.daylight_on(&calendar, None, june), None);

    let months: Vec<u32> = (1..=12).collect();
    let rule = working_time(json!({"kind": "table", "months": months}));
    let on =
        |year, month, day| rule.daylight_on(&calendar, None, days_from_modern(year, month, day));
    for month in 1..=12 {
        assert_eq!(on(100, month, 1), Some(month));
        assert_eq!(on(-4, month, 28), Some(month));
    }
    assert_eq!(on(2024, 2, 29), Some(2));
    assert_eq!(on(2023, 12, 31), Some(12));

    let declared = json!({
        "year": {
            "kind": "declared",
            "months": [{"id": "first", "days": 180}, {"id": "second", "days": 185}],
            "first_year": 1519,
            "first_day": {"year": 1519, "month": 2, "day": 2},
        },
    });
    let declared: Calendar = serde_json::from_value(declared).unwrap();
    assert_eq!(rule.daylight_on(&declared, None, 0), None);
}
