//! `tenure schema`: prints the JSON Schema of the ruleset format, so that agents can write
//! rulesets against it.

use crate::error::Error;
use crate::output::Output;

#[derive(clap::Args)]
pub struct Args {}

pub fn run(_args: &Args) -> Result<Output, Error> {
    Err(Error::not_implemented("schema"))
}
