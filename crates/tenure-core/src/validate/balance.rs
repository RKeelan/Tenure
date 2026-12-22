//! Tier 4, balance: bounds, under stated assumptions and with no simulation, on whether the city
//! could work: the food it needs against what its region can grow and carry, and its people
//! against its water.
//!
//! Each balance favours the city wherever the document and the ruleset leave a choice, so a
//! finding means that the city cannot work even then, and a city with none may still fail.
//! `docs/specs/validation.md` states every assumption with its direction, and the balances that
//! the figures do not bound.
//!
//! What people eat and drink is measured in rations: a ration is what a grown man of the class
//! with the easiest wants needs of the good in a day. Amounts are held in billionths of a ration.
//! What is needed is rounded down and what is available up, so rounding makes no finding.

mod food;
mod outside;
mod people;
mod water;
mod worth;

use std::collections::BTreeSet;

use super::Context;
use crate::document::Id;
use crate::finding::Finding;
use crate::ruleset::Ruleset;
use crate::ruleset::settlements::WorkKind;

/// A city that needs more food than its region can grow and outside markets can sell it.
pub const FOOD_SHORT_OF_LAND: &str = "food-short-of-land";
/// A city that needs more food than the routes of its rural units can carry to it.
pub const FOOD_SHORT_OF_CARRIAGE: &str = "food-short-of-carriage";
/// A city that needs more food than can pass its gateways.
pub const FOOD_SHORT_OF_GATEWAYS: &str = "food-short-of-gateways";
/// A city whose people need more water than it provides.
pub const WATER_SHORT: &str = "water-short";

/// A ration, in the billionths in which amounts are held.
const RATION: u128 = 1_000_000_000;

/// The most of something in a day, in billionths of a ration, or `None` where nothing limits it.
type Most = Option<u128>;

/// Every finding of balance, all of them of the city.
pub(crate) fn check(context: &mut Context<'_>) -> Vec<Finding> {
    if context.layer().is_some() {
        return Vec::new();
    }
    food::check(context)
        .into_iter()
        .chain(water::check(context))
        .collect()
}

/// The days over which a year's harvest is eaten, and a year's purchases: those of the shortest
/// year of the ruleset's calendar.
fn days(ruleset: &Ruleset) -> u128 {
    u128::from(ruleset.mechanisms.time.calendar.shortest_year()).max(1)
}

/// The kinds of establishment the city has, and those that its structures can house.
fn establishments(context: &mut Context<'_>, ruleset: &Ruleset) -> BTreeSet<Id> {
    let layers = context.layers();
    let mut kinds = BTreeSet::new();
    for (_, handle) in layers.establishments.index().iter() {
        let row = context.get(&layers.establishments, handle);
        kinds.extend(row.map(|(_, row)| row.kind));
    }
    for (_, handle) in layers.physical.structures.index().iter() {
        if let Some((_, row)) = context.get(&layers.physical.structures, handle) {
            let work = ruleset.mechanisms.settlements.works.get(row.kind.as_str());
            kinds.extend(work.into_iter().flat_map(WorkKind::establishments).cloned());
        }
    }
    kinds
}

/// Whole rations a day, rounded down, for what is needed.
fn needed(amount: u128) -> u128 {
    amount / RATION
}

/// Whole rations a day, rounded up, for what is available.
fn available(amount: u128) -> u128 {
    amount.div_ceil(RATION)
}

#[cfg(test)]
mod tests;
