//! Loading a ruleset directory, and the JSON Schema of the format checked in at
//! `schema/ruleset-v1.json`.
//!
//! Run with `TENURE_UPDATE_FIXTURES=1` to rewrite the schema from the current types.

use std::path::{Path, PathBuf};

use tenure_core::fixed::Quantity;
use tenure_core::ruleset::calendar::{DateExpr, Ordinal};
use tenure_core::ruleset::number::Number;
use tenure_core::ruleset::{LoadError, Ruleset, schema_text};

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn a_ruleset_directory_loads() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    assert_eq!(ruleset.manifest.name.as_str(), "Test ruleset");
    assert_eq!(ruleset.manifest.tileset.as_str(), "medieval-europe");
    let calendar = &ruleset.mechanisms.time.calendar;
    assert_eq!(calendar.cycles.get("week").unwrap().length.get(), 7);
    let michaelmas = calendar.marks.get("michaelmas").unwrap();
    let DateExpr::Date { month, day, .. } = &michaelmas.date else {
        panic!("Michaelmas is a date");
    };
    assert_eq!(*month, Ordinal::Number(Number::new(9)));
    assert_eq!(day.get(), 29);
    assert_eq!(day.note.as_ref().unwrap().as_str(), "a quarter day");
    assert_eq!(
        day.source.as_ref().unwrap().as_str(),
        "the Book of Common Prayer"
    );
    let ids: Vec<&str> = calendar.marks.iter().map(|mark| mark.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "sunday",
            "michaelmas",
            "ash-wednesday",
            "market-day",
            "winter"
        ]
    );
    assert_eq!(Number::from(Quantity(650)).get(), Quantity(650));
}

#[test]
fn the_fixture_has_working_time_and_switches() {
    let ruleset = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/ruleset")).unwrap();
    let time = &ruleset.mechanisms.time;
    let dearth = time.switches.get("dearth").unwrap();
    assert_eq!(dearth.default.as_str(), "normal");
    assert_eq!(
        dearth.triggers.get("dear-bread").unwrap().value.as_str(),
        "declared"
    );
    let winter = &time.working_time.seasons[0].allowance;
    assert_eq!(winter.switch().unwrap().as_str(), "dearth");
    assert_eq!(winter.get("declared").unwrap().get(), 0);
    assert_eq!(winter.get("normal").unwrap().get(), 30);
    let market_day = time.calendar.marks.get("market-day").unwrap();
    assert_eq!(
        market_day.when.as_ref().unwrap().values[0].as_str(),
        "granted"
    );
    let fair = time.working_time.stoppages.get("michaelmas-fair").unwrap();
    assert_eq!(fair.when.as_ref().unwrap().switch.as_str(), "charter");
    assert_eq!(
        fair.owed_labour.as_ref().unwrap().get("declared"),
        Some(&true)
    );
}

#[test]
fn a_missing_directory_is_reported() {
    let error = Ruleset::read_dir(&manifest_dir().join("tests/fixtures/no-such-ruleset"));
    assert_eq!(
        error.unwrap_err(),
        LoadError::Read {
            file: ".".to_owned(),
            message: "the ruleset directory does not exist".to_owned(),
        }
    );
}

#[test]
fn the_checked_in_schema_is_current() {
    let path: PathBuf = manifest_dir().join("../../schema/ruleset-v1.json");
    let text = schema_text();
    if std::env::var_os("TENURE_UPDATE_FIXTURES").is_some_and(|v| v == "1") {
        std::fs::write(&path, &text).unwrap();
    }
    let expected = std::fs::read(&path).unwrap();
    assert!(
        expected == text.as_bytes(),
        "the schema differs from {}; run with TENURE_UPDATE_FIXTURES=1 to rewrite it",
        path.display()
    );
}
