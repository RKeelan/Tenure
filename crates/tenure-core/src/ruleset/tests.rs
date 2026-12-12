use serde_json::{Value, json};

use super::*;

fn manifest() -> Value {
    json!({"format": 1, "name": "Test", "tileset": "test-tiles"})
}

fn time() -> Value {
    json!({
        "calendar": {
            "year": {"kind": "modern"},
            "marks": [{"id": "lady-day", "date": {"kind": "date", "month": 3, "day": 25}}],
        },
        "working_time": {"daylight": {"kind": "latitude"}},
    })
}

fn money() -> Value {
    json!({"money_of_account": {"base_unit": "as", "accounts_in": "as"}})
}

fn load(files: &[(&str, Value)]) -> Result<Ruleset, LoadError> {
    Ruleset::from_files(
        files
            .iter()
            .map(|(name, json)| ((*name).to_owned(), json.to_string().into_bytes())),
    )
}

fn load_error(files: &[(&str, Value)]) -> String {
    load(files).expect_err("the ruleset is refused").to_string()
}

#[test]
fn a_ruleset_loads_from_its_files() {
    let ruleset = load(&[
        ("ruleset.json", manifest()),
        ("time.json", time()),
        ("money.json", money()),
    ])
    .unwrap();
    assert_eq!(ruleset.manifest.name.as_str(), "Test");
    assert_eq!(ruleset.manifest.tileset.as_str(), "test-tiles");
    assert_eq!(ruleset.mechanisms.time.calendar.marks.len(), 1);
    assert!(
        ruleset
            .mechanisms
            .time
            .calendar
            .marks
            .get("lady-day")
            .is_some()
    );
}

#[test]
fn another_format_number_is_refused_before_anything_else() {
    // The rest of a later format's manifest and files may differ in any way.
    let later = json!({"format": 2, "title": "Test"});
    let error = load(&[
        ("ruleset.json", later),
        ("time.json", json!([])),
        ("seasons.json", json!({})),
    ])
    .unwrap_err();
    assert_eq!(error, LoadError::Format(FormatMismatch { found: 2 }));
    assert_eq!(
        error.to_string(),
        "ruleset.json: the ruleset is written for format 2, which is newer than format 1, the \
         one this build of Tenure reads; it needs a newer build"
    );
    assert_eq!(
        load_error(&[("ruleset.json", json!({"format": 0}))]),
        "ruleset.json: there is no ruleset format 0; formats are numbered from 1, and this build \
         of Tenure reads format 1"
    );
}

#[test]
fn a_format_number_that_is_not_a_whole_number_is_refused() {
    for (format, expected) in [
        (
            json!(null),
            "ruleset.json: format: null is not a format number, a whole number from 1",
        ),
        (
            json!(-1),
            "ruleset.json: format: -1 is not a format number, a whole number from 1",
        ),
        (
            json!("1"),
            "ruleset.json: format: \"1\" is not a format number, a whole number from 1",
        ),
    ] {
        let mut manifest = manifest();
        manifest["format"] = format;
        assert_eq!(load_error(&[("ruleset.json", manifest)]), expected);
    }
    let mut manifest = manifest();
    manifest.as_object_mut().unwrap().remove("format");
    assert_eq!(
        load_error(&[("ruleset.json", manifest)]),
        "ruleset.json: format: it is missing"
    );
    assert_eq!(
        load_error(&[("ruleset.json", json!([1]))]),
        "ruleset.json: the manifest is not a JSON object"
    );
}

#[test]
fn missing_unexpected_and_malformed_files_are_named() {
    assert_eq!(
        load_error(&[("time.json", time()), ("money.json", money())]),
        "ruleset.json: the file is missing"
    );
    // Without a manifest there is no format to judge the other files by.
    assert_eq!(
        load_error(&[("time.json", time()), ("goods.json", json!({}))]),
        "ruleset.json: the file is missing"
    );
    assert_eq!(
        load_error(&[("ruleset.json", manifest())]),
        "time.json: the file is missing"
    );
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time()),
            ("goods.json", json!({})),
        ]),
        "goods.json: there is no such file in format 1 of a ruleset"
    );
    let mut manifest_with_extra = manifest();
    manifest_with_extra["author"] = json!("A");
    let error = load_error(&[
        ("ruleset.json", manifest_with_extra),
        ("time.json", time()),
        ("money.json", money()),
    ]);
    assert!(
        error.starts_with("ruleset.json: unknown field `author`"),
        "{error}"
    );
    let error = load_error(&[("ruleset.json", manifest()), ("time.json", json!({}))]);
    assert!(
        error.starts_with("time.json: missing field `calendar` at line 1 column"),
        "{error}"
    );
    let error = Ruleset::from_files([
        (
            "ruleset.json".to_owned(),
            manifest().to_string().into_bytes(),
        ),
        ("time.json".to_owned(), b"{\"calendar\": ".to_vec()),
    ])
    .unwrap_err();
    assert!(
        matches!(&error, LoadError::Json { file, .. } if file == "time.json"),
        "{error}"
    );
}

#[test]
fn a_field_that_breaks_a_rule_is_named_with_its_file() {
    let mut time = time();
    time["calendar"]["marks"][0]["date"]["month"] = json!(13);
    let error = load(&[
        ("ruleset.json", manifest()),
        ("time.json", time),
        ("money.json", money()),
    ])
    .unwrap_err();
    assert_eq!(
        error,
        LoadError::Invalid {
            file: "time.json".to_owned(),
            field: "calendar.marks[lady-day].date.month".to_owned(),
            message: "13 is not a month of the modern calendar, which are numbered 1 to 12"
                .to_owned(),
        }
    );
    assert_eq!(
        error.to_string(),
        "time.json: calendar.marks[lady-day].date.month: 13 is not a month of the modern \
         calendar, which are numbered 1 to 12"
    );
}

#[test]
fn switches_are_checked_before_the_working_time_that_names_them() {
    let mut time = time();
    time["switches"] = json!([
        {"id": "reform", "values": ["old", "new"], "default": "old", "set_by": ["command"]},
    ]);
    time["working_time"]["allowance"] =
        json!({"switch": "reform", "values": {"old": 60, "new": 1441}});
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time.clone()),
            ("money.json", money())
        ]),
        "time.json: working_time.allowance.values.new: 1441 is too large for a number of minutes \
         in a day, which is at most 1440"
    );
    time["switches"][0]["default"] = json!("newer");
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time),
            ("money.json", money())
        ]),
        "time.json: switches[reform].default: `newer` is not one of the switch's values"
    );
}

#[test]
fn a_mark_may_hold_only_under_some_values_of_a_switch() {
    let mut time = time();
    time["switches"] = json!([
        {"id": "reform", "values": ["old", "new"], "default": "old", "set_by": ["scenario-schedule"]},
    ]);
    time["calendar"]["marks"][0]["when"] = json!({"switch": "reform", "values": ["old"]});
    let ruleset = load(&[
        ("ruleset.json", manifest()),
        ("time.json", time.clone()),
        ("money.json", money()),
    ])
    .unwrap();
    let lady_day = ruleset
        .mechanisms
        .time
        .calendar
        .marks
        .get("lady-day")
        .unwrap();
    assert_eq!(lady_day.when.as_ref().unwrap().switch.as_str(), "reform");
    time["calendar"]["marks"][0]["when"] = json!({"switch": "reform", "values": ["abolished"]});
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time.clone()),
            ("money.json", money())
        ]),
        "time.json: calendar.marks[lady-day].when.values[0]: `abolished` is not a value of the \
         switch `reform`"
    );
    time["calendar"]["marks"][0]["when"] = json!({"switch": "reformation", "values": ["old"]});
    assert_eq!(
        load_error(&[
            ("ruleset.json", manifest()),
            ("time.json", time),
            ("money.json", money())
        ]),
        "time.json: calendar.marks[lady-day].when.switch: there is no switch `reformation`"
    );
}

#[test]
fn the_section_of_money_is_read_after_time_and_checked_against_its_switches() {
    assert_eq!(
        load_error(&[("ruleset.json", manifest()), ("time.json", time())]),
        "money.json: the file is missing"
    );
    let mut time = time();
    time["switches"] = json!([
        {"id": "coinage", "values": ["sound", "debased"], "default": "sound", "set_by": ["command"]},
    ]);
    let mut money = money();
    money["mints"] = json!([{
        "id": "mint",
        "recipe": "strike",
        "actor_kind": "crown",
        "face_value": {"switch": "coinage", "values": {"sound": 100, "debased": 0}},
        "quota": 10000,
    }]);
    let error = load(&[
        ("ruleset.json", manifest()),
        ("time.json", time.clone()),
        ("money.json", money.clone()),
    ])
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "money.json: mints[mint].face_value.values.debased: a face value is at least 1, not 0"
    );
    money["mints"][0]["face_value"]["values"]["debased"] = json!(125);
    let ruleset = load(&[
        ("ruleset.json", manifest()),
        ("time.json", time),
        ("money.json", money),
    ])
    .unwrap();
    assert_eq!(ruleset.mechanisms.money.mints.len(), 1);
}

#[test]
fn errors_name_their_file() {
    let read = LoadError::Read {
        file: ".".to_owned(),
        message: "denied".to_owned(),
    };
    assert_eq!(read.to_string(), ".: cannot read: denied");
}

#[test]
fn field_paths_join_keys_and_list_items() {
    let error = FieldError::new("", "m")
        .within("date")
        .within("[a]")
        .within("marks");
    assert_eq!(error.field, "marks[a].date");
}

#[test]
fn descriptions_are_unwrapped_into_paragraphs() {
    let mut json = json!({
        "description": "one\ntwo\n\nthree",
        "properties": {"description": {"description": "four\nfive"}},
        "anyOf": [{"description": "six\nseven"}],
    });
    unwrap_descriptions(&mut json);
    assert_eq!(
        json,
        json!({
            "description": "one two\n\nthree",
            "properties": {"description": {"description": "four five"}},
            "anyOf": [{"description": "six seven"}],
        })
    );
}

#[test]
fn the_schema_has_a_property_for_every_file() {
    let schema = schema();
    let properties: Vec<&str> = schema["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut files: Vec<&str> = std::iter::once(MANIFEST_FILE)
        .chain(mechanisms::FILES.iter().copied())
        .collect();
    files.sort_unstable();
    assert_eq!(properties, files);
    assert_eq!(schema["required"].as_array().unwrap().len(), files.len());
    assert_eq!(schema["title"], "Tenure ruleset, format 1");
    assert_eq!(
        schema["$defs"]["Manifest"]["properties"]["format"]["const"],
        FORMAT
    );
    assert!(schema_text().ends_with("}\n"));
}
