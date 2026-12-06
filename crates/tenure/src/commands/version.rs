//! `tenure version`: prints the version of Tenure.

use serde_json::json;
use tenure_core::VERSION;

use crate::error::Error;
use crate::output::Output;

#[derive(clap::Args)]
pub struct Args {}

pub fn run(_args: &Args) -> Result<Output, Error> {
    Ok(Output::new(
        json!({ "name": "tenure", "version": VERSION }),
        format!("tenure {VERSION}"),
    ))
}
