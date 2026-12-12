//! `tenure validate`: validates a city directory, against a ruleset if one is given, and prints
//! the findings, from the city directory without the server or the simulation.
//! `docs/specs/validation.md` specifies the findings and the command.

use std::fmt::Write as _;
use std::path::PathBuf;

use serde_json::json;
use tenure_core::finding::Severity;
use tenure_core::ruleset::Ruleset;
use tenure_core::validate::Validation;

use crate::city;
use crate::error::Error;
use crate::output::Output;

/// The status `tenure validate` exits with when it finds at least one error in the city.
pub const STATUS_ERRORS: u8 = 3;

/// The note printed when a check needed a ruleset and none was given.
const NO_RULESET: &str =
    "No ruleset was given, so the checks that need one were not made. Give one with --ruleset.";

#[derive(clap::Args)]
pub struct Args {
    /// The city directory.
    city: PathBuf,
    /// The ruleset directory to validate the city against.
    #[arg(long, value_name = "DIR")]
    ruleset: Option<PathBuf>,
}

pub fn run(args: &Args) -> Result<Output, Error> {
    let layers = city::load_layers(&args.city)?;
    let ruleset = match &args.ruleset {
        Some(dir) => Some(Ruleset::read_dir(dir).map_err(|e| Error::invalid_ruleset(&e))?),
        None => None,
    };
    let validation = Validation::new(&layers, ruleset.as_ref());
    let findings = validation.findings();
    let count = |severity| findings.iter().filter(|f| f.severity == severity).count();
    let (errors, warnings) = (count(Severity::Error), count(Severity::Warning));
    let note = (ruleset.is_none() && validation.reads_ruleset()).then_some(NO_RULESET);

    let mut text = String::new();
    for finding in &findings {
        writeln!(text, "{finding}").expect("writing to a string cannot fail");
    }
    write!(
        text,
        "{errors} {}, {warnings} {}",
        if errors == 1 { "error" } else { "errors" },
        if warnings == 1 { "warning" } else { "warnings" },
    )
    .expect("writing to a string cannot fail");

    let mut json = json!({ "errors": errors, "warnings": warnings, "findings": findings });
    if let Some(note) = note {
        write!(text, "\n{note}").expect("writing to a string cannot fail");
        json["note"] = json!(note);
    }
    let output = Output::new(json, text);
    Ok(if errors > 0 {
        output.with_status(STATUS_ERRORS)
    } else {
        output
    })
}
