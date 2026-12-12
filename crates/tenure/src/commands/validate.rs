//! `tenure validate`: validates a city directory and prints the findings, from the city directory
//! without the server or the simulation. `docs/specs/validation.md` specifies the findings.

use std::fmt::Write as _;
use std::path::PathBuf;

use serde_json::json;
use tenure_core::finding::Severity;
use tenure_core::validate::validate;

use crate::city;
use crate::error::Error;
use crate::output::Output;

/// The status `tenure validate` exits with when it finds at least one error in the city.
pub const STATUS_ERRORS: u8 = 3;

#[derive(clap::Args)]
pub struct Args {
    /// The city directory.
    city: PathBuf,
}

pub fn run(args: &Args) -> Result<Output, Error> {
    let layers = city::load(&args.city)?;
    let findings = validate(&layers);
    let count = |severity| findings.iter().filter(|f| f.severity == severity).count();
    let (errors, warnings) = (count(Severity::Error), count(Severity::Warning));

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

    let json = json!({ "errors": errors, "warnings": warnings, "findings": findings });
    let output = Output::new(json, text);
    Ok(if errors > 0 {
        output.with_status(STATUS_ERRORS)
    } else {
        output
    })
}
