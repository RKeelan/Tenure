//! The command-line program, which exposes every command and query, either against a city
//! directory on disk or against a running server.
//!
//! Agents are its main users, so every command prints its result as one line of JSON on standard
//! output unless `--format text` asks for text. A command that fails prints a structured error on
//! standard error instead (see [`error::Error`]) and exits with status 1. Errors in the command line
//! itself are reported by clap, as text, with status 2. `tenure validate` prints its findings as
//! any command prints its result, and exits with status 3 if any of them is an error.

mod city;
mod commands;
mod error;
mod output;
mod tileset;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::output::Format;

#[derive(Parser)]
#[command(
    name = "tenure",
    version,
    about = "A city builder and simulator for pre-modern settlements"
)]
#[command(arg_required_else_help = true)]
struct Cli {
    /// How to print results and errors.
    #[arg(long, global = true, value_enum, default_value_t = Format::Json)]
    format: Format,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print the version of Tenure.
    Version(commands::version::Args),
    /// Find what is at a point, where a point lies along a street, or the distance and walking time
    /// between two places.
    Query(commands::query::Args),
    /// Draw the review sheet or the map of a city as SVG.
    Draw(commands::draw::Args),
    /// Prepare a reference town and its assets for the web client.
    Prepare(commands::prepare::Args),
    /// Print the JSON Schema of the ruleset format.
    Schema(commands::schema::Args),
    /// Validate a city and print the findings.
    Validate(commands::validate::Args),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match &cli.command {
        Command::Version(args) => commands::version::run(args),
        Command::Query(args) => commands::query::run(args),
        Command::Draw(args) => commands::draw::run(args),
        Command::Prepare(args) => commands::prepare::run(args),
        Command::Schema(args) => commands::schema::run(args),
        Command::Validate(args) => commands::validate::run(args),
    };
    output::finish(cli.format, result)
}
