//! What the establishments make.
//!
//! "Production" in `docs/specs/economy.md` specifies the rules. A batch of a recipe may take longer
//! than a day, so [`Batches`] keeps how much is done of those that are begun.

use std::num::NonZeroU32;
use std::sync::Arc;

use tenure_core::document::Id;
use tenure_core::fixed::Price;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::goods::Good as DeclaredGood;
use tenure_core::ruleset::production::{Recipe, Venue};

use crate::digest::Digest;
use crate::establishments::EstablishmentId;
use crate::step::{Rows, Run};

mod asked;
mod day;
pub mod plan;
mod saved;
pub(crate) mod wages;

use plan::Plan;

pub(crate) use asked::Selling;

/// The parts in which the work of a batch is counted.
pub const WHOLE_BATCH: u32 = 1_000_000;

/// The most recipes that a ruleset may declare for a run. A snapshot has two bytes for the position
/// of one, and 0 stands for none.
pub const MOST_RECIPES: usize = u16::MAX as usize;

/// The kind of establishment that works a recipe for itself, or `None` if none does.
pub(crate) fn maker_kind(recipe: &Recipe) -> Option<&Id> {
    match &recipe.venue {
        Venue::Establishment { establishment_kind } if !recipe.custom => Some(establishment_kind),
        _ => None,
    }
}

/// Has the establishments make on `day` what the markets lack of their level, as far as the hands
/// and the inputs go, and enters what they owe for the work.
pub(crate) fn work(run: &mut Run, day: u32, rows: &mut Rows) {
    let ruleset = Arc::clone(&run.ruleset);
    let plan = plan_of(run, &ruleset, day, &reference_prices(&ruleset));
    let selling = run.selling.take().filter(|selling| selling.is_of(run));
    let selling = selling.unwrap_or_else(|| Selling::read(run));
    let asked = asked::Asked::read(run, &selling, &plan, day, rows);
    let wanted = |establishment, good| asked.of(establishment, good);
    let calls = day::make_goods(run, day, &plan, wanted, rows);
    wages::enter(run, day, &plan, &calls, rows);
    run.selling = Some(selling);
}

/// The plan of a day of the run, whose ruleset is `ruleset`. `prices` has the price of each of its
/// goods, by which it is worked out whether a hand is worth their pay.
///
/// # Panics
///
/// If `prices` has fewer goods than the ruleset.
fn plan_of<'a>(run: &Run, ruleset: &'a Ruleset, day: u32, prices: &[Price]) -> Plan<'a> {
    let kind = settlement_kind(ruleset, run.settlement_kind);
    let date = run.first_day + i64::from(day);
    Plan::read(ruleset, kind, run.latitude, date, prices)
}

/// The kind of settlement at a position among the ruleset's.
fn settlement_kind(ruleset: &Ruleset, position: Option<u32>) -> Option<&Id> {
    let mut kinds = ruleset.mechanisms.settlements.settlement_kinds.iter();
    let kind = kinds.nth(position? as usize);
    kind.map(|kind| &kind.id)
}

/// The reference price of each of the ruleset's goods, which is nothing for one that has none, such
/// as a flow good.
#[must_use]
pub(crate) fn reference_prices(ruleset: &Ruleset) -> Vec<Price> {
    let goods = ruleset.mechanisms.goods.goods.iter();
    let prices = goods.map(|good| reference_price(ruleset, good).unwrap_or(Price::ZERO));
    prices.collect()
}

/// The reference price of a good, or the par of the money good. It is `None` for one that has
/// neither.
pub(crate) fn reference_price(ruleset: &Ruleset, good: &DeclaredGood) -> Option<Price> {
    let mechanisms = &ruleset.mechanisms;
    let money_good = mechanisms.money.money_good.as_ref();
    if let Some(money_good) = money_good.filter(|money| money.good == good.id) {
        return Price::from_money(money_good.par.get());
    }
    let mut rules = mechanisms.markets.prices.iter();
    let rule = rules.find(|rule| rule.good == good.id)?;
    rule.reference.to_price(good.unit.is_counted())
}

/// A batch that an establishment has in hand: it has taken the inputs, and has not finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    /// Who makes it.
    pub establishment: EstablishmentId,
    /// The recipe, as a position among the ruleset's, from 0.
    pub recipe: u16,
    /// How much of it is done, in millionths. It is less than [`WHOLE_BATCH`].
    pub done: NonZeroU32,
}

impl Batch {
    /// What tells it from every other, since an establishment has one batch of a recipe in hand at
    /// most.
    const fn key(&self) -> (EstablishmentId, u16) {
        (self.establishment, self.recipe)
    }
}

/// The batches in hand.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Batches {
    /// In the order of their keys.
    batches: Vec<Batch>,
}

impl Batches {
    /// The millionths done of the batch of a recipe that an establishment has in hand, or 0 if it
    /// has none.
    #[must_use]
    pub fn done(&self, establishment: EstablishmentId, recipe: u16) -> u32 {
        let at = self.find(establishment, recipe);
        at.map_or(0, |at| self.batches[at].done.get())
    }

    /// Sets the millionths done of the batch of a recipe that an establishment has in hand. At 0 it
    /// has none.
    ///
    /// # Panics
    ///
    /// If that is a whole batch or more, which is no longer in hand.
    pub fn set(&mut self, establishment: EstablishmentId, recipe: u16, done: u32) {
        assert!(done < WHOLE_BATCH, "a finished batch is not in hand");
        let batch = NonZeroU32::new(done).map(|done| Batch {
            establishment,
            recipe,
            done,
        });
        match (self.find(establishment, recipe), batch) {
            (Ok(at), Some(batch)) => self.batches[at] = batch,
            (Ok(at), None) => {
                self.batches.remove(at);
            }
            (Err(at), Some(batch)) => self.batches.insert(at, batch),
            (Err(_), None) => {}
        }
    }

    /// The batches, in the order of their establishments and then of the recipes.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &Batch> {
        self.batches.iter()
    }

    /// Adds every batch to `digest`, as a row of its establishment.
    pub fn add_to_digest(&self, digest: &mut Digest) {
        for batch in &self.batches {
            // An establishment has a value for each recipe, and the recipe keeps them apart.
            let recipe = (u64::from(batch.recipe) + 1) << 32;
            let done = recipe | u64::from(batch.done.get());
            digest.add("work.done", batch.establishment.get(), done);
        }
    }

    /// Where a batch is, or where it would be.
    fn find(&self, establishment: EstablishmentId, recipe: u16) -> Result<usize, usize> {
        self.batches
            .binary_search_by_key(&(establishment, recipe), Batch::key)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::id::IdAllocator;

    #[test]
    fn an_establishment_has_one_batch_of_a_recipe_in_hand() {
        let mut ids = IdAllocator::default();
        let [first, second] = [(); 2].map(|()| ids.next_id());
        let mut batches = Batches::default();
        for (establishment, recipe, done) in [
            (second, 1, 5),
            (first, 7, 999_999),
            (first, 1, 10),
            (first, 7, 20),
            (second, 4, 0),
        ] {
            batches.set(establishment, recipe, done);
            assert_eq!(batches.done(establishment, recipe), done);
        }
        let keys: Vec<_> = batches.iter().map(Batch::key).collect();
        assert_eq!(keys, [(first, 1), (first, 7), (second, 1)]);
        batches.set(first, 7, 0);
        assert_eq!(batches.done(first, 7), 0);
        assert_eq!(batches.iter().len(), 2);
    }

    #[test]
    #[should_panic(expected = "a finished batch is not in hand")]
    fn a_whole_batch_is_not_in_hand() {
        let establishment = IdAllocator::default().next_id();
        Batches::default().set(establishment, 0, WHOLE_BATCH);
    }

    #[test]
    fn every_value_of_a_batch_counts_in_the_digest() {
        let mut ids = IdAllocator::default();
        let [first, second] = [(); 2].map(|()| ids.next_id());
        let total = |rows: &[(EstablishmentId, u16, u32)]| {
            let mut batches = Batches::default();
            for &(establishment, recipe, done) in rows {
                batches.set(establishment, recipe, done);
            }
            let mut digest = Digest::default();
            batches.add_to_digest(&mut digest);
            digest.total()
        };
        assert_eq!(total(&[]), 0);
        let totals = [
            total(&[(first, 0, 1)]),
            total(&[(second, 0, 1)]),
            total(&[(first, 1, 1)]),
            total(&[(first, 0, 2)]),
            total(&[(first, 0, 1), (first, 1, 2)]),
            total(&[(first, 0, 2), (first, 1, 1)]),
        ];
        assert_eq!(BTreeSet::from(totals).len(), totals.len());
    }
}
