//! The ruleset: a directory, loaded from a path, that supplies the instances and parameters of
//! the simulation's fixed set of mechanisms. Loading a ruleset directory into these types, and
//! generating the JSON Schema of the ruleset format from them, will go here.

pub mod calendar;
pub mod manifest;
pub mod mechanisms;
pub mod number;
