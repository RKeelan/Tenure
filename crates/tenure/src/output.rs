//! Printing a command's result or error in the format the command line asked for.

use std::process::ExitCode;

use clap::ValueEnum;
use serde_json::Value;

use crate::error::Error;

/// How results and errors are printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// One line of JSON.
    Json,
    /// Text for people to read.
    Text,
}

/// What a command produced, in both formats.
pub struct Output {
    pub json: Value,
    pub text: String,
}

impl Output {
    pub fn new(json: Value, text: impl Into<String>) -> Self {
        Self {
            json,
            text: text.into(),
        }
    }
}

/// Prints a command's result on standard output, or its error on standard error, and returns the
/// status to exit with.
pub fn finish(format: Format, result: Result<Output, Error>) -> ExitCode {
    match result {
        Ok(output) => {
            match format {
                Format::Json => println!("{}", output.json),
                Format::Text => println!("{}", output.text),
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            match format {
                Format::Json => eprintln!("{}", error.to_json()),
                Format::Text => eprintln!("error: {error}"),
            }
            ExitCode::FAILURE
        }
    }
}
