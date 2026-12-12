//! One module for each subcommand. Each has an `Args` struct, which clap parses, and a `run`
//! function, which returns the command's output or error.

pub mod export;
pub mod query;
pub mod schema;
pub mod version;
