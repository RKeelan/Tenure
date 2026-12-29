//! What is taken to have been sought at the markets in the four weeks before a run starts, as "What
//! a market has and is short of" in `docs/specs/economy.md` specifies.

use std::collections::BTreeMap;

use tenure_core::fixed::Quantity;
use tenure_core::layers::Layers;
use tenure_core::layers::establishments::Premises;
use tenure_core::ruleset::Ruleset;
use tenure_core::table::Handle;

use super::capital::Bought;
use super::{Owners, Supply};
use crate::accounts::Good;
use crate::markets::demand::{MarketDemand, Sought};
use crate::markets::{MarketFinder, MarketId, Site};
use crate::needs::{Amount, Filler, NeedRules};
use crate::populate::PopulateError;
use crate::population::{Household, Population};
use crate::production::capital::{BATCH, DAYS_IN_WEEK};

/// The days of a year over which what a ladder gives by the year is spread.
const DAYS_IN_YEAR: u128 = 365;

/// The parts in which what is sought in a week is counted. They are those of a [batch](BATCH), in
/// which the inputs of the establishments are counted.
const MILLIONTHS: u128 = BATCH;

/// What is needed of a good at the same rate all the time. Each part is added up in a unit in which
/// it is whole, so that nothing is rounded before the sum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Rate {
    /// The quantity in a week, in millionths of a thousandth of a unit or of an item.
    weekly: u128,
    /// The quantity in a year.
    yearly: u128,
}

impl Rate {
    /// Adds the good that fills a need of so much a day, or returns `None` if that is too much to
    /// count.
    pub(super) fn add_need(&mut self, filler: &Filler, amount: Amount) -> Option<()> {
        let day = filler.millionths_to_fill(amount);
        self.add_weekly(day.checked_mul(DAYS_IN_WEEK.into())?)
    }

    /// Adds so many millionths in a week, or returns `None` if that is too much to count.
    fn add_weekly(&mut self, millionths: u128) -> Option<()> {
        self.weekly = self.weekly.checked_add(millionths)?;
        Some(())
    }

    /// Adds what a ladder gives by the year.
    pub(super) fn add_yearly(&mut self, quantity: Quantity) {
        self.yearly += u128::from(quantity.0.unsigned_abs());
    }

    /// What is needed in the first so many weeks, rounded up, or `None` if it is too much to count.
    pub(super) fn in_weeks(&self, weeks: u128) -> Option<u128> {
        // In millionths, times the days of a year.
        let weekly = self.weekly.checked_mul(weeks * DAYS_IN_YEAR)?;
        let days = weeks * u128::from(DAYS_IN_WEEK);
        let yearly = self.yearly.checked_mul(days * MILLIONTHS)?;
        let sum = weekly.checked_add(yearly)?;
        Some(sum.div_ceil(DAYS_IN_YEAR * MILLIONTHS))
    }

    /// What is sought in each of the weeks. They differ only so that together they are rounded up
    /// once.
    fn sought(&self) -> Option<Sought> {
        let mut sought = Sought::default();
        let mut before = 0;
        for (week, weeks) in sought.before.iter_mut().zip(1..) {
            let all = self.in_weeks(weeks)?;
            *week = Quantity(i64::try_from(all - before).ok()?);
            before = all;
        }
        Some(sought)
    }
}

/// The demand with which a run starts, where the establishments use `inputs` in a week.
pub(super) fn opening_demand(
    layers: &Layers,
    ruleset: &Ruleset,
    owners: &Owners<'_>,
    inputs: &[Bought],
) -> Result<MarketDemand, PopulateError> {
    let finder = MarketFinder::new(ruleset, layers, owners.actors, owners.markets);
    let mut rates = BTreeMap::new();
    add_households(layers, ruleset, owners, &finder, &mut rates)?;
    let establishments = owners.establishments.establishments();
    for input in inputs {
        let row = establishments.handle(&input.establishment);
        let row = row.and_then(|row| establishments.table().get(row));
        let row = row.expect("the inputs are those of the run's establishments");
        if let Some(site) = finder.site(row.premises)
            && let Some(market) = finder.buys_at(site, input.good)
        {
            let rate: &mut Rate = rates.entry((market, input.good)).or_default();
            let added = rate.add_weekly(input.parts);
            added.ok_or_else(|| too_much_of(ruleset, input.good))?;
        }
    }
    let mut demand = MarketDemand::default();
    for ((market, good), rate) in rates {
        let sought = rate.sought().ok_or_else(|| too_much_of(ruleset, good))?;
        demand.set(market, good, sought);
    }
    Ok(demand)
}

/// Adds what the households seek: the good that each prefers for each of its needs, and the goods
/// that its ladder gives by the year.
fn add_households(
    layers: &Layers,
    ruleset: &Ruleset,
    owners: &Owners<'_>,
    finder: &MarketFinder<'_>,
    rates: &mut BTreeMap<(MarketId, Good), Rate>,
) -> Result<(), PopulateError> {
    let rules = NeedRules::read(ruleset);
    let supply = Supply::read(ruleset);
    let population = owners.population;
    let mut needs = Vec::new();
    for (_, household) in population.households().index().iter() {
        let Some(row) = supply.needs_of(&rules, population, household, &mut needs) else {
            continue;
        };
        let site = site_of(layers, population, household, finder);
        let market = |good| match site {
            Some(site) => finder.buys_at(site, good),
            None => finder.first_with(good),
        };
        for need in supply.bought(&needs, row.standing) {
            let filler = &need.goods[0];
            let good = Good(filler.good);
            let Some(market) = market(good) else {
                continue;
            };
            let rate = rates.entry((market, good)).or_default();
            let added = rate.add_need(filler, need.amount);
            added.ok_or_else(|| too_much_of(ruleset, good))?;
        }
        for &(good, quantity) in rules.yearly_goods(row.standing) {
            if let Some(market) = market(Good(good)) {
                let rate = rates.entry((market, Good(good))).or_default();
                rate.add_yearly(quantity);
            }
        }
    }
    Ok(())
}

/// Where a household lives, or `None` if it has no home.
fn site_of(
    layers: &Layers,
    population: &Population,
    household: Handle<Household>,
    finder: &MarketFinder<'_>,
) -> Option<Site> {
    let home = population.households().table().get(household)?.home?;
    let home = population.dwellings().table().get(home)?;
    let (_, home) = layers.dwellings.get(home.feature)?;
    finder.site(Premises::Structure(home.structure))
}

/// The error for a good of which more is needed or sought than a run can count.
pub(super) fn too_much_of(ruleset: &Ruleset, good: Good) -> PopulateError {
    let mut goods = ruleset.mechanisms.goods.goods.iter();
    let good = goods.nth(good.0.into());
    PopulateError::TooMuch {
        what: "good",
        id: good.expect("a position is that of a good").id.clone(),
    }
}

#[cfg(test)]
mod tests;
