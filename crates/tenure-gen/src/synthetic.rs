//! A synthetic ruleset, for measuring the simulation: regular and dull, with as many goods as a
//! ruleset may have.
//!
//! [`ruleset`] makes it from a seed, as the files of a directory. The seed changes yields and
//! prices, and never how many there are of anything. `docs/specs/synthetic-city.md` specifies it.
//! The module is behind the `synthetic` feature, since the game has no use for it.
//!
//! # Example
//!
//! ```
//! use tenure_core::random::Seed;
//! use tenure_core::ruleset::Ruleset;
//! use tenure_gen::synthetic;
//!
//! let ruleset = Ruleset::from_files(synthetic::ruleset(Seed(1))).unwrap();
//! assert_eq!(ruleset.mechanisms.goods.goods.len(), 100);
//! ```

use std::collections::BTreeMap;

mod ruleset;

pub use ruleset::{SETTLEMENT_KIND, ruleset};

/// The files of a directory, by path from its root with `/` between the parts.
pub type Files = BTreeMap<String, Vec<u8>>;
