use std::process::{Command, Output};

use serde_json::{Value, json};

fn tenure(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tenure"))
        .args(args)
        .output()
        .expect("failed to run tenure")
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
    for subcommand in ["query", "export"] {
        let output = tenure(&[subcommand]);
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(stdout(&output), "");
        let value: Value = serde_json::from_str(&stderr(&output)).expect("stderr is JSON");
        assert_eq!(
            value,
            json!({
                "error": {
                    "kind": "not-implemented",
                    "message": format!("tenure {subcommand} is not implemented yet"),
                }
            })
        );
    }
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
