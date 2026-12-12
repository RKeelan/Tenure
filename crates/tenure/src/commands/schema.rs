//! `tenure schema`: prints the JSON Schema of the ruleset format, so that agents can write
//! rulesets against it. As JSON it is one line; as text it is indented, exactly as it is checked
//! in at `schema/ruleset-v1.json`.

use tenure_core::ruleset;

use crate::error::Error;
use crate::output::Output;

#[derive(clap::Args)]
pub struct Args {}

pub fn run(_args: &Args) -> Result<Output, Error> {
    let text = ruleset::schema_text();
    Ok(Output::new(ruleset::schema(), text.trim_end()))
}
