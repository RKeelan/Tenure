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
    for subcommand in ["version", "query", "export", "schema"] {
        assert!(help.contains(subcommand), "help does not list {subcommand}");
    }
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
fn unimplemented_commands_print_a_json_error_and_fail() {
    let output = tenure(&["export"]);
    assert_eq!(
        error_of(&output),
        json!({
            "error": {
                "kind": "not-implemented",
                "message": "tenure export is not implemented yet",
            }
        })
    );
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
    let output = tenure(&["export", "--format", "text"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stderr(&output),
        "error: tenure export is not implemented yet"
    );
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
