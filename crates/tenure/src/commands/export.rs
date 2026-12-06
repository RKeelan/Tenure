//! `tenure export`: draws the labelled true-scale review sheet or the reader-facing map of a city
//! as SVG, from a city directory without the server or the simulation.

use crate::error::Error;
use crate::output::Output;

#[derive(clap::Args)]
pub struct Args {}

pub fn run(_args: &Args) -> Result<Output, Error> {
    Err(Error::not_implemented("export"))
}
