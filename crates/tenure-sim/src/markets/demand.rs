//! What has been sought at the markets, as "What a market has and is short of" in
//! `docs/specs/economy.md` specifies.

use std::collections::BTreeMap;

use tenure_core::fixed::Quantity;

use super::MarketId;
use crate::accounts::Good;
use crate::digest::Digest;

mod saved;

/// The completed weeks whose demand is kept, beside that of the current one.
pub const WEEKS: usize = 4;

/// The days of those weeks.
const DAYS: u128 = 7 * WEEKS as u128;

/// What was sought of a good at a market, whether the buyers got it or not. No quantity is
/// negative.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sought {
    /// In the current week of the run.
    pub week: Quantity,
    /// In each of the weeks before it, the latest first.
    pub before: [Quantity; WEEKS],
}

impl Sought {
    /// The usual demand for `days` days, rounded up: what was sought over the completed weeks,
    /// divided by their days, for each.
    #[must_use]
    pub fn usual(&self, days: u32) -> u128 {
        let before = self.before.iter();
        let sought: u128 = before.map(|week| u128::from(week.0.unsigned_abs())).sum();
        (sought * u128::from(days)).div_ceil(DAYS)
    }

    fn quantities(&self) -> [Quantity; WEEKS + 1] {
        let [first, second, third, fourth] = self.before;
        [self.week, first, second, third, fourth]
    }
}

/// What was sought of each good at each market. A good that was not sought at a market in any of
/// the weeks has no row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarketDemand {
    rows: BTreeMap<(MarketId, Good), Sought>,
}

impl MarketDemand {
    /// Records what was sought of a good at a market, in place of what was recorded before.
    ///
    /// # Panics
    ///
    /// If a quantity is negative.
    pub fn set(&mut self, market: MarketId, good: Good, sought: Sought) {
        let quantities = sought.quantities();
        assert!(
            quantities
                .iter()
                .all(|&quantity| quantity >= Quantity::ZERO),
            "nobody seeks less than nothing"
        );
        if sought == Sought::default() {
            self.rows.remove(&(market, good));
        } else {
            self.rows.insert((market, good), sought);
        }
    }

    /// What was sought of a good at a market.
    #[must_use]
    pub fn of(&self, market: MarketId, good: Good) -> Sought {
        self.rows.get(&(market, good)).copied().unwrap_or_default()
    }

    /// What was sought of each good at each market, in the order of the markets' identifiers and
    /// then of the goods.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (MarketId, Good, &Sought)> {
        let rows = self.rows.iter();
        rows.map(|(&(market, good), sought)| (market, good, sought))
    }

    /// Adds every row to `digest`.
    pub fn add_to_digest(&self, digest: &mut Digest) {
        for (market, good, sought) in self.iter() {
            // An identifier is below 2⁵³, which leaves the bits above it for the good.
            let row = (u64::from(good.0) << 53) | market.get();
            let columns = [
                "market-demand.week",
                "market-demand.week-1",
                "market-demand.week-2",
                "market-demand.week-3",
                "market-demand.week-4",
            ];
            for (column, quantity) in columns.into_iter().zip(sought.quantities()) {
                digest.add(column, row, quantity.0.cast_unsigned());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::IdAllocator;

    #[test]
    fn the_usual_demand_is_that_of_the_four_weeks_before() {
        let sought = Sought {
            week: Quantity(1_000_000),
            before: [100, 0, 300, 160].map(Quantity),
        };
        // 560 in 28 days is 20 a day.
        assert_eq!(
            [0, 1, 7, 30].map(|days| sought.usual(days)),
            [0, 20, 140, 600]
        );
        let little = Sought {
            before: [1, 0, 0, 0].map(Quantity),
            ..Sought::default()
        };
        assert_eq!([1, 28, 29].map(|days| little.usual(days)), [1, 1, 2]);
        let most = Sought {
            week: Quantity::MAX,
            before: [Quantity::MAX; WEEKS],
        };
        let all = u128::from(u32::MAX) * 4 * u128::from(Quantity::MAX.0.unsigned_abs());
        assert_eq!(most.usual(u32::MAX), all.div_ceil(28));
    }

    #[test]
    fn a_good_that_nobody_sought_has_no_row() {
        let market = IdAllocator::default().next_id();
        let sought = Sought {
            week: Quantity(5),
            ..Sought::default()
        };
        let mut demand = MarketDemand::default();
        demand.set(market, Good(3), sought);
        assert_eq!(demand.of(market, Good(3)), sought);
        assert_eq!(demand.of(market, Good(4)), Sought::default());
        assert_eq!(demand.iter().len(), 1);
        demand.set(market, Good(3), Sought::default());
        assert_eq!(demand, MarketDemand::default());
    }
}
