//! `tenure query`: what is at a point, where a point lies along a street, and the distance and
//! walking time between two places, answered from a city directory without the server or the
//! simulation.

use crate::error::Error;
use crate::output::Output;

#[derive(clap::Args)]
pub struct Args {}

pub fn run(_args: &Args) -> Result<Output, Error> {
    Err(Error::not_implemented("query"))
}
