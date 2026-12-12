//! `tenure validate`: validates a city directory against its ruleset and prints the findings.

use crate::error::Error;
use crate::output::Output;

#[derive(clap::Args)]
pub struct Args {}

pub fn run(_args: &Args) -> Result<Output, Error> {
    Err(Error::not_implemented("validate"))
}
