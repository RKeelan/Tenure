//! A city at the ceiling of the design, for measuring the simulation: regular and dull, with the
//! right number of everything.
//!
//! [`city`] makes its document from a seed and a [`Size`], and [`ruleset`] its ruleset from a seed,
//! each as the files of a directory. The seed changes details, such as heights and prices, and no
//! count but that of the households in each rural unit, so a measurement of one seed stands for any
//! other. `docs/specs/synthetic-city.md` specifies both. The module is behind the `synthetic`
//! feature, since the game has no use for it.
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
//!
//! let city = synthetic::city(Seed(1), &synthetic::Size::tenth());
//! assert!(city.contains_key("authored/parcels.jsonl"));
//! ```

use std::collections::BTreeMap;

mod city;
mod ruleset;

pub use city::{Size, city};
pub use ruleset::{SETTLEMENT_KIND, ruleset};

/// The files of a directory, by path from its root with `/` between the parts.
pub type Files = BTreeMap<String, Vec<u8>>;
