//! The simulation. It takes a city, a ruleset and commands, and advances the city a day at a
//! time. It does no file, network or thread work of its own.
//!
//! What a run changes is its run state, held in tables and specified in `docs/specs/run-state.md`:
//!
//! - [`id`]: the 64-bit identifiers of what a run creates;
//! - [`groups`]: rows stored together by the row that owns them;
//! - [`population`]: the households, their people and their homes;
//! - [`actors`]: the corporate actors and their funds;
//! - [`holdings`]: who holds each lot and dwelling, on what tenure and of whom;
//! - [`establishments`]: the workplaces, such as bakeries and mills, and who runs each;
//! - [`jobs`]: who works at each establishment, in which of its posts;
//! - [`production`]: the batches that the establishments have in hand;
//! - [`markets`]: where the markets are held, and whose market is whose;
//! - [`rural`]: the rural units, their land and who holds it, and their households and people;
//! - [`populate`]: the run state that a run starts with, made from the city, the ruleset and a seed;
//! - [`accounts`]: all the money and goods, and what moves them;
//! - [`debts`]: what each holder is to pay another, and when;
//! - [`events`]: what is to happen on a day that is already known;
//! - [`digest`]: a number that stands for the whole of a run state, for comparing two.
//!
//! [`command`] is how everything outside a run changes it, as `docs/specs/commands.md` specifies.
//! [`step`] advances a run by one day, as `docs/specs/simulation-step.md` specifies, and [`span`]
//! spreads weekly and monthly work over the days. [`snapshot`] is the file format of a saved run,
//! which `docs/specs/snapshots.md` specifies.
//!
//! [`claims`] settles who gets what when there is not enough for all, as specified in
//! `docs/specs/claims.md`.
//!
//! [`needs`] works out what a household needs in a day, which is not part of the state. [`hours`]
//! works out how long people can work at their jobs.
//!
//! [`travel`] says how long it takes to go from one place in the city to another.

pub mod accounts;
pub mod actors;
pub mod claims;
pub mod command;
pub mod debts;
pub mod digest;
pub mod establishments;
pub mod events;
#[cfg(test)]
mod fixtures;
pub mod groups;
mod herds;
pub mod holdings;
pub mod hours;
pub mod id;
pub mod jobs;
mod labour;
pub mod living;
pub mod markets;
pub mod needs;
pub mod outside;
mod place;
pub mod populate;
pub mod population;
pub mod production;
mod purpose;
pub mod rural;
pub mod snapshot;
pub mod span;
pub mod step;
mod switches;
pub mod travel;
