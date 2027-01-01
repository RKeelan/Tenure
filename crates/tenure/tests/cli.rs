use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::{Value, json};

fn tenure(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tenure"))
        .args(args)
        .output()
        .expect("failed to run tenure")
}

/// The fixture city of `tenure-core`'s tests.
fn city() -> String {
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tenure-core/tests/fixtures/city"
    )
    .to_owned()
}

/// The JSON a successful command printed.
fn json_of(output: &Output) -> Value {
    assert!(output.status.success(), "{}", stderr(output));
    serde_json::from_str(&stdout(output)).expect("stdout is JSON")
}

/// The JSON error a failed command printed.
fn error_of(output: &Output) -> Value {
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(output), "");
    serde_json::from_str(&stderr(output)).expect("stderr is JSON")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).trim().to_owned()
}

#[test]
fn prints_help_and_fails_with_no_arguments() {
    let output = tenure(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("Usage: tenure"));
}

#[test]
fn help_lists_every_subcommand() {
    let output = tenure(&["--help"]);
    assert!(output.status.success());
    let help = stdout(&output);
    for subcommand in ["version", "query", "draw", "prepare", "schema", "validate"] {
        assert!(help.contains(subcommand), "help does not list {subcommand}");
    }
}

#[test]
fn prepare_reports_an_unreadable_tileset() {
    let output = tenure(&["prepare", "no-such-tileset"]);
    assert_eq!(error_of(&output)["error"]["kind"], "invalid-tileset");
}

#[test]
fn prepare_takes_only_known_examples() {
    let output = tenure(&["prepare", "tileset", "village"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("weavers"));
    assert!(stderr(&output).contains("rome"));
}

#[test]
fn version_flag_prints_the_version() {
    let output = tenure(&["--version"]);
    assert!(output.status.success());
    assert_eq!(stdout(&output), "tenure 0.1.0");
}

#[test]
fn version_prints_json_by_default() {
    let output = tenure(&["version"]);
    assert!(output.status.success());
    let value: Value = serde_json::from_str(&stdout(&output)).expect("stdout is JSON");
    assert_eq!(value, json!({ "name": "tenure", "version": "0.1.0" }));
}

#[test]
fn version_prints_text_when_asked() {
    let output = tenure(&["--format", "text", "version"]);
    assert!(output.status.success());
    assert_eq!(stdout(&output), "tenure 0.1.0");
}

#[test]
fn validate_prints_no_findings_for_a_valid_city() {
    // The fixture city has ruleset keys, so without a ruleset the output notes that the checks
    // that need one were not made.
    let note = "No ruleset was given, so the checks that need one were not made. Give one with \
                --ruleset.";
    let output = tenure(&["validate", &city()]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        json_of(&output),
        json!({ "errors": 0, "warnings": 0, "findings": [], "note": note })
    );
    let output = tenure(&["--format", "text", "validate", &city()]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), format!("0 errors, 0 warnings\n{note}"));
}

/// A city of one district whose ring runs clockwise and one whose ring crosses itself.
fn city_with_errors(test: &str) -> PathBuf {
    let city = scratch(test, "city");
    std::fs::create_dir_all(city.join("authored")).unwrap();
    std::fs::write(
        city.join("authored/districts.jsonl"),
        "{\"id\":\"bow\",\"status\":\"canon\",\"ring\":[[0,0],[10,10],[10,0],[0,10]]}\n\
         {\"id\":\"town\",\"status\":\"canon\",\"ring\":[[0,0],[0,10],[10,10]]}\n",
    )
    .unwrap();
    city
}

#[test]
fn validate_prints_the_findings_and_exits_with_status_3_for_errors() {
    let city = city_with_errors("validate-json");
    let output = tenure(&["validate", &city.display().to_string()]);
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(stderr(&output), "");
    let value: Value = serde_json::from_str(&stdout(&output)).expect("stdout is JSON");
    assert_eq!(
        value,
        json!({
            "errors": 2,
            "warnings": 0,
            "findings": [
                {
                    "severity": "error",
                    "code": "ring-self-intersection",
                    "features": ["bow"],
                    "numbers": {"first": 0, "second": 2},
                    "message": "The ring of district `bow` crosses itself: edges 0 and 2 meet, \
                                where only consecutive edges may meet, at the vertex they share. \
                                Edge i runs from vertex i to the next. Move the vertices so that \
                                the edges do not meet.",
                },
                {
                    "severity": "error",
                    "code": "ring-clockwise",
                    "features": ["town"],
                    "numbers": {},
                    "message": "The ring of district `town` runs clockwise. Reverse the order of \
                                its vertices so that they run counter-clockwise.",
                },
            ],
        })
    );
}

#[test]
fn validate_prints_one_line_for_each_finding_as_text() {
    let city = city_with_errors("validate-text");
    let output = tenure(&["--format", "text", "validate", &city.display().to_string()]);
    assert_eq!(output.status.code(), Some(3));
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert!(lines[0].starts_with("error ring-self-intersection bow: The ring of district `bow`"));
    assert!(lines[1].starts_with("error ring-clockwise town: "));
    assert_eq!(lines[2], "2 errors, 0 warnings");
}

#[test]
fn validate_reports_a_city_that_cannot_be_loaded() {
    let city = scratch("validate-unloadable", "city");
    std::fs::create_dir_all(city.join("authored")).unwrap();
    std::fs::write(city.join("authored/districts.jsonl"), "not json\n").unwrap();
    let output = tenure(&["validate", &city.display().to_string()]);
    assert_eq!(error_of(&output)["error"]["kind"], "invalid-city");
}

/// The fixture ruleset of `tenure-core`'s tests.
fn ruleset() -> String {
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tenure-core/tests/fixtures/ruleset"
    )
    .to_owned()
}

#[test]
fn validate_validates_against_a_ruleset_when_given_one() {
    let output = tenure(&["validate", &city(), "--ruleset", &ruleset()]);
    assert_eq!(
        json_of(&output),
        json!({ "errors": 0, "warnings": 0, "findings": [] })
    );
}

#[test]
fn validate_reports_a_ruleset_that_cannot_be_loaded() {
    let missing = scratch("validate-no-ruleset", "ruleset");
    let output = tenure(&[
        "validate",
        &city(),
        "--ruleset",
        &missing.display().to_string(),
    ]);
    assert_eq!(error_of(&output)["error"]["kind"], "invalid-ruleset");
}

fn checked_in_schema() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../schema/ruleset-v1.json");
    std::fs::read_to_string(path).expect("the schema is checked in")
}

#[test]
fn schema_prints_the_ruleset_schema_as_one_line_of_json() {
    let output = tenure(&["schema"]);
    assert!(output.status.success());
    let printed = stdout(&output);
    assert_eq!(printed.lines().count(), 1);
    let value: Value = serde_json::from_str(&printed).expect("stdout is JSON");
    let expected: Value = serde_json::from_str(&checked_in_schema()).unwrap();
    assert_eq!(value, expected);
    assert_eq!(value["title"], "Tenure ruleset, format 1");
}

#[test]
fn schema_prints_the_checked_in_file_as_text() {
    let output = tenure(&["--format", "text", "schema"]);
    assert!(output.status.success());
    let printed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(printed, checked_in_schema());
}

#[test]
fn errors_print_as_text_when_asked() {
    let out = scratch("text-error", "sheet.svg");
    let missing = out.with_file_name("no-such-city").display().to_string();
    let output = tenure(&[
        "--format",
        "text",
        "draw",
        "map",
        &missing,
        "--output",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).starts_with("error: "),
        "{}",
        stderr(&output)
    );
}

/// A path for a test's output, in a directory of its own that starts empty.
fn scratch(test: &str, file: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(file)
}

fn golden(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../tenure-draw/tests/fixtures")
        .join(name);
    std::fs::read(path).unwrap()
}

#[test]
fn draw_writes_the_review_sheet_and_reports_it_in_json() {
    let out = scratch("draw-review-sheet", "sheet.svg");
    let out_arg = out.display().to_string();
    let output = tenure(&["draw", "review-sheet", &city(), "--output", &out_arg]);
    assert!(output.status.success(), "{}", stderr(&output));
    let svg = std::fs::read(&out).unwrap();
    assert_eq!(svg, golden("review-sheet.svg"));
    let value: Value = serde_json::from_str(&stdout(&output)).expect("stdout is JSON");
    assert_eq!(
        value,
        json!({
            "sheet": "review-sheet",
            "output": out_arg,
            "scale": 1000,
            "page": { "width_mm": 220, "height_mm": 245 },
            "bytes": svg.len(),
        })
    );
}

#[test]
fn draw_renders_the_map_at_the_scale_asked_for_and_reports_it_in_text() {
    let out = scratch("draw-map", "map.svg");
    let out_arg = out.display().to_string();
    let output = tenure(&[
        "--format",
        "text",
        "draw",
        "map",
        &city(),
        "-o",
        &out_arg,
        "--scale",
        "2500",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(std::fs::read(&out).unwrap(), golden("map.svg"));
    assert_eq!(
        stdout(&output),
        format!("Wrote the map at 1:2500 on a page 140 mm by 125 mm to {out_arg}")
    );
}

#[test]
fn draw_reports_a_city_that_cannot_be_loaded() {
    let out = scratch("draw-missing-city", "sheet.svg");
    let missing = out.with_file_name("no-such-city").display().to_string();
    let output = tenure(&[
        "draw",
        "map",
        &missing,
        "--output",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    let value: Value = serde_json::from_str(&stderr(&output)).expect("stderr is JSON");
    assert_eq!(value["error"]["kind"], "invalid-city");
    assert!(!out.exists());
}

#[test]
fn draw_reports_an_output_it_cannot_write() {
    let out = scratch("draw-unwritable", "missing-dir").join("sheet.svg");
    let out_arg = out.display().to_string();
    let output = tenure(&["draw", "review-sheet", &city(), "--output", &out_arg]);
    assert_eq!(output.status.code(), Some(1));
    let value: Value = serde_json::from_str(&stderr(&output)).expect("stderr is JSON");
    assert_eq!(value["error"]["kind"], "write");
    let message = value["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with(&format!("{out_arg}: cannot write: ")),
        "{message}"
    );
}

#[test]
fn draw_refuses_a_scale_out_of_range() {
    for scale in ["99", "1000001", "0"] {
        let output = tenure(&[
            "draw",
            "map",
            &city(),
            "--output",
            "unused.svg",
            "--scale",
            scale,
        ]);
        assert_eq!(output.status.code(), Some(2), "scale {scale}");
    }
}

#[test]
fn unknown_subcommands_are_usage_errors() {
    let output = tenure(&["frobnicate"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn query_at_lists_the_features_at_a_point() {
    let city = city();
    let value = json_of(&tenure(&["query", "at", &city, "1040,700"]));
    assert_eq!(
        value,
        json!({
            "point": [1040, 700],
            "features": [
                { "layer": "districts", "id": "east-ward", "where": "inside" },
                { "layer": "districts", "id": "town", "where": "inside" },
                { "layer": "street-segments", "id": "high-street-1", "where": "edge" },
                { "layer": "city-blocks", "id": "market-1", "where": "edge" },
                { "layer": "parcels", "id": "guildhall", "where": "edge" },
            ],
        })
    );
    let text = tenure(&["--format", "text", "query", "at", &city, "1100,900"]);
    assert!(text.status.success());
    assert!(stdout(&text).contains("town-well (water, on)"));
}

#[test]
fn query_at_reports_nothing_there() {
    let city = city();
    let value = json_of(&tenure(&["query", "at", &city, "-100,-100"]));
    assert_eq!(value, json!({ "point": [-100, -100], "features": [] }));
    let text = tenure(&["--format", "text", "query", "at", &city, "-100,-100"]);
    assert_eq!(stdout(&text), "No features at -100,-100");
}

#[test]
fn query_along_gives_the_position_along_a_street() {
    let city = city();
    let value = json_of(&tenure(&["query", "along", &city, "1100,700"]));
    assert_eq!(
        value,
        json!({
            "point": [1100, 700],
            "along": "high-street-1",
            "side": "right",
            "offset": 200,
            "length": 600,
            "distance": 100,
        })
    );
    let named = tenure(&[
        "--format",
        "text",
        "query",
        "along",
        &city,
        "1000,1100",
        "--street",
        "high-street-2",
    ]);
    assert_eq!(
        stdout(&named),
        "high-street-2 at 0 of 700 dm, centre, 0 dm from the centreline"
    );
    let left = tenure(&["--format", "text", "query", "along", &city, "900,700"]);
    assert!(stdout(&left).contains("left side"));
}

#[test]
fn query_distance_gives_the_route_and_walking_time() {
    let city = city();
    let value = json_of(&tenure(&[
        "query",
        "distance",
        &city,
        "guildhall-hall",
        "west-1-g1-1",
    ]));
    assert_eq!(
        value,
        json!({
            "from": "guildhall-hall",
            "to": "west-1-g1-1",
            "distance": 808,
            "time": 58,
            "speed": 5000,
            "steps": [
                { "along": "high-street-1", "offset": 250, "distance": 0 },
                { "node": "market-cross", "by": "high-street-1", "distance": 350 },
                { "along": "back-lane", "offset": 150, "distance": 808 },
            ],
        })
    );
    let text = tenure(&[
        "--format",
        "text",
        "query",
        "distance",
        &city,
        "high-street-s",
        "1000,1000",
        "--speed",
        "100",
        "--kind",
        "road",
    ]);
    assert_eq!(
        stdout(&text),
        [
            "500 dm, 30 min 0 s at 100 m an hour",
            "       0 dm  high-street-s",
            "     500 dm  high-street-1@500",
            "     500 dm  1000,1000",
        ]
        .join("\n")
    );
    let long = tenure(&[
        "--format",
        "text",
        "query",
        "distance",
        &city,
        "high-street-s",
        "high-street-n",
        "--speed",
        "100",
    ]);
    assert!(stdout(&long).starts_with("1300 dm, 1 h 18 min 0 s at 100 m an hour"));
    let still = tenure(&[
        "--format",
        "text",
        "query",
        "distance",
        &city,
        "market-cross",
        "market-cross",
    ]);
    assert!(stdout(&still).starts_with("0 dm, 0 s at 5000 m an hour"));
}

#[test]
fn query_errors_are_printed_as_json() {
    let city = city();
    let cases: [(&[&str], &str, &str); 6] = [
        (
            &["at", "no-such-city", "0,0"],
            "invalid-city",
            ".: cannot read: the city directory does not exist",
        ),
        (
            &["along", &city, "0,0", "--street", "nowhere"],
            "unknown-feature",
            "there is no feature `nowhere`",
        ),
        (
            &["distance", &city, "town", "market-cross"],
            "invalid-argument",
            "`town` is in districts, not structures, parcels or street-nodes",
        ),
        (
            &["distance", &city, "high-street-1@601", "market-cross"],
            "invalid-argument",
            "the offset 601 is beyond the end of `high-street-1`, which is 600 dm long",
        ),
        (
            &["distance", &city, "0,0", "market-cross", "--kind", "canal"],
            "no-street",
            "there is no street segment to measure along or walk to",
        ),
        (
            &["at", &city, "0,16777217"],
            "invalid-argument",
            "the point [0, 16777217] is beyond the coordinate limit",
        ),
    ];
    for (args, kind, message) in cases {
        let mut full = vec!["query"];
        full.extend_from_slice(args);
        assert_eq!(
            error_of(&tenure(&full)),
            json!({ "error": { "kind": kind, "message": message } }),
            "{args:?}"
        );
    }
}

#[test]
fn query_reports_unreachable_places() {
    let dir = std::env::temp_dir().join(format!("tenure-cli-unreachable-{}", std::process::id()));
    let authored = dir.join("authored");
    std::fs::create_dir_all(&authored).unwrap();
    std::fs::write(
        authored.join("street-nodes.jsonl"),
        concat!(
            "{\"id\":\"a\",\"status\":\"canon\",\"at\":[0,0]}\n",
            "{\"id\":\"b\",\"status\":\"canon\",\"at\":[100,0]}\n",
            "{\"id\":\"c\",\"status\":\"canon\",\"at\":[500,0]}\n",
        ),
    )
    .unwrap();
    std::fs::write(
        authored.join("street-segments.jsonl"),
        "{\"id\":\"ab\",\"status\":\"canon\",\"from\":\"a\",\"to\":\"b\",\"kind\":\"road\",\"width\":10}\n",
    )
    .unwrap();
    let output = tenure(&["query", "distance", dir.to_str().unwrap(), "a", "c"]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        error_of(&output),
        json!({
            "error": {
                "kind": "unreachable",
                "message": "no way along the streets joins the two places",
            }
        })
    );
}

#[test]
fn query_text_errors_and_usage() {
    let city = city();
    let output = tenure(&["--format", "text", "query", "distance", &city, "a", "b"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stderr(&output), "error: there is no feature `a`");
    // A malformed point or a missing query is a usage error.
    assert_eq!(
        tenure(&["query", "at", &city, "1;2"]).status.code(),
        Some(2)
    );
    assert_eq!(tenure(&["query"]).status.code(), Some(2));
    assert_eq!(
        tenure(&["query", "distance", &city, "a", "b", "--speed", "0"])
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn query_refuses_a_city_with_an_unfinished_save() {
    let dir = std::env::temp_dir().join(format!("tenure-cli-journal-{}", std::process::id()));
    std::fs::create_dir_all(dir.join(".tenure")).unwrap();
    std::fs::create_dir_all(dir.join("authored")).unwrap();
    std::fs::write(dir.join(".tenure/journal"), "").unwrap();
    let output = tenure(&["query", "at", dir.to_str().unwrap(), "0,0"]);
    std::fs::remove_file(dir.join(".tenure/journal")).unwrap();
    let after = tenure(&["query", "at", dir.to_str().unwrap(), "0,0"]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        error_of(&output),
        json!({
            "error": {
                "kind": "invalid-city",
                "message": ".tenure/journal: a save is in progress or was interrupted; open the city to finish it",
            }
        })
    );
    assert_eq!(json_of(&after), json!({ "point": [0, 0], "features": [] }));
}

#[test]
fn draw_refuses_a_page_larger_than_a_kilometre() {
    // Two spot heights 200 km apart need a page 2 km across at 1:100.
    let out = scratch("draw-too-large", "sheet.svg");
    let city = out.with_file_name("city");
    std::fs::create_dir_all(city.join("authored")).unwrap();
    std::fs::write(
        city.join("authored/spot-heights.jsonl"),
        "{\"id\":\"a\",\"status\":\"canon\",\"height\":0,\"at\":[0,0]}\n\
         {\"id\":\"b\",\"status\":\"canon\",\"height\":0,\"at\":[2000000,0]}\n",
    )
    .unwrap();
    let output = tenure(&[
        "draw",
        "map",
        &city.display().to_string(),
        "--output",
        &out.display().to_string(),
        "--scale",
        "100",
    ]);
    assert_eq!(output.status.code(), Some(1));
    let value: Value = serde_json::from_str(&stderr(&output)).expect("stderr is JSON");
    assert_eq!(
        value,
        json!({
            "error": {
                "kind": "page-too-large",
                "message": "at 1:100 the page would be 2000020 mm by 85 mm, larger than 1000000 \
                            mm on a side; draw at a smaller scale",
            }
        })
    );
    assert!(!out.exists());
}

#[test]
fn draw_refuses_a_city_with_an_unfinished_save() {
    let out = scratch("draw-unfinished-save", "sheet.svg");
    let city = out.with_file_name("city");
    std::fs::create_dir_all(city.join(".tenure")).unwrap();
    std::fs::write(city.join(".tenure/journal"), "{}\n").unwrap();
    let output = tenure(&[
        "draw",
        "review-sheet",
        &city.display().to_string(),
        "--output",
        &out.display().to_string(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    let value: Value = serde_json::from_str(&stderr(&output)).expect("stderr is JSON");
    assert_eq!(
        value,
        json!({
            "error": {
                "kind": "invalid-city",
                "message": ".tenure/journal: a save is in progress or was interrupted; open the \
                            city to finish it",
            }
        })
    );
    assert!(!out.exists());
}
