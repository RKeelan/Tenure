//! The simulation. It takes a city, a ruleset and commands, and advances the city a day at a
//! time. It does no file, network or thread work of its own.
//!
//! What a run changes is its run state, held in tables and specified in `docs/specs/run-state.md`:
//!
//! - [`id`]: the 64-bit identifiers of what a run creates;
//! - [`groups`]: rows stored together by the row that owns them;
//! - [`population`]: the households, their people and their homes;
//! - [`digest`]: a number that stands for the whole of a run state, for comparing two.

pub mod digest;
pub mod groups;
pub mod id;
pub mod population;
